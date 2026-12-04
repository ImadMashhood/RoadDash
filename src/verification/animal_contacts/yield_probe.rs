//! Optional one-shot measurement, never a driver or an admission decision.
use super::*;

#[derive(Resource)]
pub(super) struct YieldProbe {
    owner: Entity,
    target: Entity,
    result: Option<Value>,
}
pub(super) fn arm(world: &mut World, owner: Entity, target: Entity) {
    if std::env::var_os("ROADDASH_CAPTURE_RECOVERY_CONTACTS").is_some()
        && !world.contains_resource::<YieldProbe>()
    {
        world.insert_resource(YieldProbe {
            owner,
            target,
            result: None,
        });
    }
}
pub(super) fn report(world: &World) -> Option<&Value> {
    world
        .get_resource::<YieldProbe>()
        .and_then(|p| p.result.as_ref())
}
fn shape_data(shape: &dyn bevy_rapier3d::parry::shape::Shape) -> Value {
    let children = shape.as_compound().map(|compound| json!({
        "count":compound.shapes().len(),"first16":compound.shapes().iter().take(16).enumerate().map(|(i,(p,s))|
            json!({"path":[i],"pose":{"position":p.translation.to_array(),"rotation":p.rotation.to_array()},
                "kind":format!("{:?}",s.shape_type()),"cuboid_half_extents":s.as_cuboid().map(|b|b.half_extents.to_array())})).collect::<Vec<_>>(),
        "omitted":compound.shapes().len().saturating_sub(16)}));
    json!({"kind":format!("{:?}",shape.shape_type()),"cuboid_half_extents":shape.as_cuboid().map(|b|b.half_extents.to_array()),
        "compound":children,"scope":"no vertex arrays; every query uses full actual shape independent of metadata bounds"})
}
fn contact_data(
    a: &bevy_rapier3d::rapier::math::Pose,
    sa: &dyn bevy_rapier3d::parry::shape::Shape,
    b: &bevy_rapier3d::rapier::math::Pose,
    sb: &dyn bevy_rapier3d::parry::shape::Shape,
) -> Result<Value, String> {
    // Zero prediction: this is not an expanded clearance/contact budget.
    bevy_rapier3d::parry::query::contact(a,sa,b,sb,0.)
        .map(|c|c.map_or(json!({"contact":null}),|c|json!({"signed_distance":c.dist,"point1":c.point1.to_array(),
            "point2":c.point2.to_array(),"normal1":c.normal1.to_array(),"normal2":c.normal2.to_array()})))
        .map_err(|e|format!("unsupported contact {e:?}"))
}
fn snapshot(world: &mut World, owner: Entity, target: Entity) -> Result<Value, String> {
    let npc = world.get::<Npc>(target).ok_or("current target missing")?;
    let spawn = npc.spawn;
    let target_active = npc.active();
    let actual_target_shape = world
        .get::<Collider>(target)
        .ok_or("original target root shape missing")?
        .clone();
    let ecs_player = *world
        .get::<Transform>(owner)
        .ok_or("current player Transform missing")?;
    let tick = world.resource::<SimulationClock>().ticks;
    let elapsed = world.resource::<Race>().elapsed;
    let mut params = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = params
        .get(world)
        .map_err(|e| format!("yield context {e}"))?;
    let ctx = read.single().map_err(|_| "yield context missing")?;
    let handle = *ctx
        .rigidbody_set
        .entity2body()
        .get(&owner)
        .ok_or("current player generation body missing")?;
    let body = ctx
        .rigidbody_set
        .bodies
        .get(handle)
        .ok_or("current player backend body missing")?;
    if !body.is_dynamic() || !body.is_enabled() {
        return Err("ordinary player is not enabled Dynamic".into());
    }
    let start = Transform::from_translation(body.translation()).with_rotation(*body.rotation());
    if !start.translation.is_finite() || !start.rotation.is_finite() {
        return Err("nonfinite player body pose".into());
    }
    let reverse = -(start.rotation * Vec3::Z).with_y(0.).normalize_or_zero() * 3.;
    if reverse == Vec3::ZERO || !reverse.is_finite() {
        return Err("invalid current reverse axis".into());
    }
    let end =
        Transform::from_translation(start.translation + reverse).with_rotation(start.rotation);
    let mut player_shapes = vec![];
    let mut own_rows = vec![];
    for (entity, h) in ctx.colliders.entity2collider() {
        if ctx.colliders.collider_parent(ctx.rigidbody_set, *entity) != Some(owner) {
            continue;
        }
        let c = ctx
            .colliders
            .colliders
            .get(*h)
            .ok_or("owned collider handle missing")?;
        if !c.is_enabled() || c.is_sensor() {
            continue;
        }
        let p = start.rotation.inverse() * (c.translation() - start.translation);
        let q = start.rotation.inverse() * c.rotation();
        let mut provenance = Vec::new();
        flatten_query_shape(
            c.shared_shape(),
            p,
            q,
            &mut Vec::new(),
            &mut player_shapes,
            &mut provenance,
        )?;
        own_rows.push(json!({"entity":entity.to_bits(),"handle":format!("{h:?}"),"world_pose":{"position":c.translation().to_array(),"rotation":c.rotation().to_array()},
            "shape":shape_data(c.shape()),"leaf_provenance":provenance,"groups":format!("{:?}",c.collision_groups()),"types":format!("{:?}",c.active_collision_types())}));
    }
    if player_shapes.is_empty() {
        return Err("current actual chassis has no enabled solid shape".into());
    }
    let chassis = Collider::compound(player_shapes);
    let ba = chassis.raw.compute_aabb(&pose(&start));
    let bb = chassis.raw.compute_aabb(&pose(&end));
    let swept_min = ba.mins.min(bb.mins);
    let swept_max = ba.maxs.max(bb.maxs);
    if !swept_min.is_finite() || !swept_max.is_finite() {
        return Err("nonfinite full corridor bounds".into());
    }
    let mut census = 0usize;
    let mut solids = 0usize;
    let mut outside = 0usize;
    let mut tested = 0usize;
    let mut blockers = Vec::new();
    let mut unsupported = Vec::new();
    let mut blocked = 0usize;
    // Enumerate the COMPLETE current backend entity map. No Ground, other
    // actor, own target part or collision-group exclusions. Geometry remains
    // strict even for disabled-by-policy physical pairs.
    let mut entities = ctx.colliders.entity2collider().iter().collect::<Vec<_>>();
    entities.sort_by_key(|(e, _)| e.to_bits());
    for (entity, h) in entities {
        census += 1;
        let Some(c) = ctx.colliders.colliders.get(*h) else {
            return Err("world collider generation missing".into());
        };
        if !c.is_enabled()
            || c.is_sensor()
            || ctx.colliders.collider_parent(ctx.rigidbody_set, *entity) == Some(owner)
        {
            continue;
        }
        solids += 1;
        let bounds = c.compute_aabb();
        if !bounds.mins.is_finite() || !bounds.maxs.is_finite() {
            return Err("nonfinite external full bounds".into());
        }
        if (0..3).any(|i| bounds.maxs[i] < swept_min[i] || bounds.mins[i] > swept_max[i]) {
            outside += 1;
            continue;
        }
        tested += 1;
        let cast = bevy_rapier3d::parry::query::cast_shapes(
            &pose(&start),
            reverse,
            chassis.raw.as_ref(),
            c.position(),
            Vec3::ZERO,
            c.shape(),
            bevy_rapier3d::parry::query::ShapeCastOptions {
                max_time_of_impact: 1.,
                stop_at_penetration: true,
                ..default()
            },
        );
        let a = contact_data(&pose(&start), chassis.raw.as_ref(), c.position(), c.shape());
        let b = contact_data(&pose(&end), chassis.raw.as_ref(), c.position(), c.shape());
        let at_toi = match &cast {
            Ok(Some(hit)) => {
                let p =
                    Transform::from_translation(start.translation + reverse * hit.time_of_impact)
                        .with_rotation(start.rotation);
                Some(
                    json!({"query_pose":pose_json(&p),"contact":contact_data(&pose(&p),chassis.raw.as_ref(),c.position(),c.shape()),
                    "cast_witness1_local":hit.witness1.to_array(),"cast_witness2_local":hit.witness2.to_array(),
                    "cast_normal1_local":hit.normal1.to_array(),"cast_normal2_local":hit.normal2.to_array()}),
                )
            }
            _ => None,
        };
        let failed = cast.is_err() || a.is_err() || b.is_err();
        if failed && unsupported.len() < 32 {
            unsupported.push(json!({"entity":entity.to_bits(),"cast":format!("{cast:?}"),"start":a.as_ref().err(),"end":b.as_ref().err()}));
        }
        if failed || !matches!(cast, Ok(None)) {
            blocked += 1;
            if blockers.len() < 64 {
                blockers.push(json!({"metadata":blocker_metadata(world,&ctx,*entity),"shape":shape_data(c.shape()),
                "owned_body":world.get::<OwnedBody>(*entity).map(|b|json!({"owner":b.owner.to_bits(),"kind":match b.kind {BodyKind::Ragdoll=>"Ragdoll",BodyKind::Wreck=>"Wreck",BodyKind::Runner=>"Runner"}})),
                "active_groups":format!("{:?}",c.collision_groups()),"active_types":format!("{:?}",c.active_collision_types()),
                "cast":format!("{cast:?}"),"start_signed_contact":a,"at_toi":at_toi,"end_signed_contact":b}));
            }
        }
    }
    let ground = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
        world.get::<crate::world::Ground>(e).is_some()
    };
    let mut supports = vec![];
    // Seven stations over the exact diagnostic3m corridor, at the center and
    // actual full chassis AABB corners. Rays are observations ONLY, not proof
    // that the unsampled full ground surface safely supports this motion.
    for j in 0..=6 {
        let p = Transform::from_translation(start.translation + reverse * (j as f32 / 6.))
            .with_rotation(start.rotation);
        let aabb = chassis.raw.compute_aabb(&pose(&p));
        let center = (aabb.mins + aabb.maxs) * 0.5;
        for (x, z) in [
            (center.x, center.z),
            (aabb.mins.x, aabb.mins.z),
            (aabb.mins.x, aabb.maxs.z),
            (aabb.maxs.x, aabb.mins.z),
            (aabb.maxs.x, aabb.maxs.z),
        ] {
            let origin = Vec3::new(x, aabb.maxs.y + 2., z);
            let hit = ctx.cast_ray_and_get_normal(
                origin,
                Vec3::NEG_Y,
                4.,
                false,
                QueryFilter::default().exclude_sensors().predicate(&ground),
            );
            supports.push(json!({"station":j,"origin":origin.to_array(),"max_ray_m":4.,"hit":hit.map(|(e,h)|json!({"entity":e.to_bits(),"metadata":blocker_metadata(world,&ctx,e),"point":h.point.to_array(),"normal":h.normal.to_array(),"toi":h.time_of_impact,"feature":format!("{:?}",h.feature),"subshape":h.subshape}))}));
        }
    }
    let proxy = Collider::cuboid(1.2, 0.9, 0.6);
    let proxy_pose = Transform::from_translation(spawn.translation + Vec3::Y * 0.95)
        .with_rotation(spawn.rotation);
    let endpoint_actual = bevy_rapier3d::parry::query::intersection_test(
        &pose(&end),
        chassis.raw.as_ref(),
        &pose(&spawn),
        actual_target_shape.raw.as_ref(),
    );
    let endpoint_proxy = bevy_rapier3d::parry::query::intersection_test(
        &pose(&end),
        chassis.raw.as_ref(),
        &pose(&proxy_pose),
        proxy.raw.as_ref(),
    );
    let endpoint_actual_intersecting = endpoint_actual.as_ref().ok().map(|hit| hit.intersecting);
    let endpoint_proxy_intersecting = endpoint_proxy.as_ref().ok().map(|hit| hit.intersecting);
    let raw_clear = blocked == 0
        && unsupported.is_empty()
        && matches!(endpoint_actual, Ok(hit) if !hit.intersecting)
        && matches!(endpoint_proxy, Ok(hit) if !hit.intersecting);
    Ok(
        json!({"method":"read-only-after-real-remount-cow-yield/v1","phase":"FixedPostUpdate after existing animal observe","owner":owner.to_bits(),"target":target.to_bits(),"tick":tick,"race_elapsed":elapsed,
        "actual_player_backend_pose":pose_json(&start),"actual_player_ecs_pose":pose_json(&ecs_player),"actual_velocity":body.linvel().to_array(),
        "candidate":"flat actual-heading3m reverse geometry only; no input/path execution or supported-motion claim","requested_endpoint":pose_json(&end),
        "actual_chassis":own_rows,"swept_aabb":{"min":swept_min.to_array(),"max":swept_max.to_array()},
        "complete_world_census":census,"enabled_external_solids":solids,"outside_swept_bounds":outside,"full_shape_pairs_tested":tested,
        "blocker_count":blocked,"first64_blockers":blockers,"omitted_blockers":blocked.saturating_sub(64),"first32_unsupported":unsupported,
        "support_rays":supports,"support_scope":"35 actual current Ground rays; no blanket Ground exemption, no full-surface/continuous-support certificate",
        "original_standing_spawn":pose_json(&spawn),"original_target_actual_shape":shape_data(actual_target_shape.raw.as_ref()),"target_currently_active":target_active,
        "future_proxy":{"pose":pose_json(&proxy_pose),"shape":shape_data(proxy.raw.as_ref())},
        "endpoint_actual_root_intersection":format!("{endpoint_actual:?}"),"endpoint_proxy_intersection":format!("{endpoint_proxy:?}"),
        "endpoint_actual_root_intersecting":endpoint_actual_intersecting,"endpoint_proxy_intersecting":endpoint_proxy_intersecting,
        "raw_allsolid_and_endpoint_clear":raw_clear,"yield_approved":false,"unsupported_until_actual_full_support_and_stopping_envelope_checked":true,
        "physics_authority_or_input_writes":false,"moving_external_geometry":"current snapshot only, no future herd/traffic certificate"}),
    )
}
pub(super) fn observe(world: &mut World) {
    let Some(probe) = world.get_resource::<YieldProbe>() else {
        return;
    };
    if probe.result.is_some() {
        return;
    }
    let (owner, target) = (probe.owner, probe.target);
    let ready = world.get_resource::<Trial>().is_some_and(|s| {
        !s.done
            && s.rider_recovered
            && s.owner == Some(owner)
            && s.target == Some(target)
            && s.case
                .as_ref()
                .is_ok_and(|c| c.species == Species::Cow && !c.near)
    });
    if !ready
        || !world
            .get::<Recovery>(owner)
            .is_some_and(|r| r.stage == RecoveryStage::Riding)
    {
        return;
    }
    let result=snapshot(world,owner,target).unwrap_or_else(|error|json!({"method":"read-only-after-real-remount-cow-yield/v1","error":error,"yield_approved":false,"physics_authority_or_input_writes":false}));
    world.resource_mut::<YieldProbe>().result = Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn actual_backend_scene(ground_in_corridor: bool) -> (App, Entity, Entity) {
        let mut app = crate::game::tests::simulation();
        let owner = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        let ground = app
            .world_mut()
            .query_filtered::<Entity, With<crate::world::Ground>>()
            .iter(app.world())
            .collect::<Vec<_>>();
        for e in ground {
            app.world_mut().despawn(e);
        }
        // Select the existing production factory before its ordinary fixed
        // attach/forces steps. Never substitute a Dynamic component by hand.
        app.insert_resource(VehiclePhysicsAdapter::Dynamic);
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        // Synthetic initial geometry only; the probe itself never writes it.
        let target_pose = Transform::from_xyz(20., 0., 0.);
        let target = app
            .world_mut()
            .spawn((
                Npc::new(crate::npc::NpcKind::Cow, target_pose),
                target_pose,
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::Y * 0.9,
                    Quat::IDENTITY,
                    Collider::cuboid(1.1, 0.7, 0.5),
                )]),
            ))
            .id();
        if ground_in_corridor {
            app.world_mut().spawn((
                RigidBody::Fixed,
                Collider::cuboid(0.5, 4., 0.5),
                Transform::from_xyz(0., 0., -1.5),
                crate::world::Ground,
            ));
        }
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().get::<BikeState>(owner).is_some());
        assert_eq!(
            app.world().get::<RigidBody>(owner),
            Some(&RigidBody::Dynamic)
        );
        assert!(app.world().get::<Ccd>(owner).is_some_and(|ccd| ccd.enabled));
        let mut params = bevy::ecs::system::SystemState::<ReadRapierContext>::new(app.world_mut());
        {
            let read = params.get(app.world()).unwrap();
            let ctx = read.single().unwrap();
            let handle = ctx.rigidbody_set.entity2body()[&owner];
            let body = ctx.rigidbody_set.bodies.get(handle).unwrap();
            assert!(body.is_dynamic() && body.is_enabled() && body.is_ccd_enabled());
            let owned = ctx
                .colliders
                .entity2collider()
                .iter()
                .filter(|(e, _)| {
                    ctx.colliders.collider_parent(ctx.rigidbody_set, **e) == Some(owner)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                owned.len(),
                1,
                "ordinary factory must supply actual full chassis"
            );
            let collider = ctx.colliders.colliders.get(*owned[0].1).unwrap();
            assert!(collider.is_enabled() && !collider.is_sensor());
            assert_eq!(collider.parent(), Some(handle));
            let compound = collider.shape().as_compound().unwrap();
            assert_eq!(compound.shapes().len(), 1);
            let (child, shape) = &compound.shapes()[0];
            assert_eq!(child.translation, Vec3::Y * 0.75);
            assert_eq!(child.rotation, Quat::IDENTITY);
            assert_eq!(
                shape.as_cuboid().unwrap().half_extents,
                Vec3::new(0.36, 0.28, 1.05)
            );
        }
        (app, owner, target)
    }
    #[test]
    fn actual_backend_yield_probe_queries_ground_solids_and_has_no_writes() {
        let (mut app, owner, target) = actual_backend_scene(true);
        let before = *app.world().get::<Transform>(owner).unwrap();
        let velocity = *app.world().get::<Velocity>(owner).unwrap();
        let row = snapshot(app.world_mut(), owner, target).unwrap();
        assert!(row["blocker_count"].as_u64().unwrap() > 0);
        assert!(!row["raw_allsolid_and_endpoint_clear"].as_bool().unwrap());
        assert_eq!(row["support_rays"].as_array().unwrap().len(), 35);
        assert_eq!(*app.world().get::<Transform>(owner).unwrap(), before);
        assert_eq!(*app.world().get::<Velocity>(owner).unwrap(), velocity);
        assert!(
            row["first64_blockers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|b| b["metadata"]["tags"]["ground"] == true)
        );
    }
    #[test]
    fn actual_backend_yield_probe_empty_geometry_is_not_supported_approval() {
        let (mut app, owner, target) = actual_backend_scene(false);
        let row = snapshot(app.world_mut(), owner, target).unwrap();
        assert_eq!(row["blocker_count"], 0);
        // Typed facts from the installed ShapeIntersection result; raw Debug
        // strings remain exported independently for exact query provenance.
        assert_eq!(row["endpoint_actual_root_intersecting"], false);
        assert_eq!(row["endpoint_proxy_intersecting"], false);
        assert_eq!(row["raw_allsolid_and_endpoint_clear"], true);
        assert_eq!(row["yield_approved"], false);
        assert_eq!(
            row["unsupported_until_actual_full_support_and_stopping_envelope_checked"],
            true
        );
        assert!(
            row["support_rays"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["hit"].is_null())
        );
    }
}
