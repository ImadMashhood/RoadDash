use super::*;

fn feet(f: &Fixture) -> Vec<Entity> {
    f.parts
        .iter()
        .copied()
        .filter(|e| {
            f.app.world().get::<Collider>(*e).is_some_and(|s| {
                s.raw
                    .as_cuboid()
                    .is_some_and(|s| s.half_extents == Vec3::new(0.1, 0.06, 0.16))
            })
        })
        .collect()
}
fn qualified(f: &mut Fixture) -> bool {
    let owner = f.owner;
    let wreck = f.wreck;
    let current = f.parts.clone();
    f.app
        .world_mut()
        .run_system_once(move |ctx: ReadRapierContext, owned: Query<&OwnedBody>| {
            grounded_start(
                &ctx.single().unwrap(),
                owner,
                &|e| {
                    current.contains(&e)
                        && owned
                            .get(e)
                            .is_ok_and(|b| b.owner == owner && b.kind == BodyKind::Ragdoll)
                },
                Some(wreck),
            )
        })
        .unwrap()
}
#[test]
fn both_exact_feet_support_but_positive_prediction_gap_is_not_grounding() {
    let mut f = fixture(false, true, false);
    assert!(
        qualified(&mut f),
        "intended1mm pad contacts must be verified by actual Parry query"
    );
    let pad = f.pads[0];
    f.app
        .world_mut()
        .get_mut::<Transform>(pad)
        .unwrap()
        .translation
        .y -= 2. * (0.025 - 0.024);
    sync(&mut f.app);
    assert!(
        !qualified(&mut f),
        "one separated foot is not support, even inside existing3cm prediction"
    );
    assert!(f.place().is_none());
}
#[test]
fn sensors_and_dynamic_or_kinematic_support_cannot_qualify_the_exception() {
    for kind in ["sensor", "dynamic", "kinematic", "disabled"] {
        let mut f = fixture(false, true, false);
        for &pad in &f.pads {
            match kind {
                "sensor" => {
                    f.app.world_mut().entity_mut(pad).insert(Sensor);
                }
                "disabled" => {
                    f.app.world_mut().entity_mut(pad).insert(RigidBodyDisabled);
                }
                "dynamic" => {
                    f.app.world_mut().entity_mut(pad).insert(RigidBody::Dynamic);
                }
                _ => {
                    f.app
                        .world_mut()
                        .entity_mut(pad)
                        .insert(RigidBody::KinematicPositionBased);
                }
            }
        }
        sync(&mut f.app);
        assert!(!qualified(&mut f), "{kind} is not external fixed support");
        assert!(f.place().is_none());
    }
}
#[test]
fn current_own_wreck_is_not_a_fixed_ground_anchor() {
    let mut f = fixture(false, true, false);
    // Same exact contact geometry: identity alone changes its eligibility.
    let pad = f.pads[0];
    f.wreck = pad;
    f.app.world_mut().entity_mut(pad).insert(OwnedBody {
        owner: f.owner,
        kind: BodyKind::Wreck,
    });
    assert!(!qualified(&mut f));
    assert!(f.place().is_none());
}
#[test]
fn wrong_owner_and_stale_current_part_entities_cannot_certify_feet() {
    let mut f = fixture(false, true, false);
    let foot = feet(&f)[0];
    let foreign = f.app.world_mut().spawn_empty().id();
    f.app.world_mut().get_mut::<OwnedBody>(foot).unwrap().owner = foreign;
    assert!(!qualified(&mut f));
    f.app.world_mut().get_mut::<OwnedBody>(foot).unwrap().owner = f.owner;
    assert!(qualified(&mut f));
    let pose = *f.app.world().get::<Transform>(foot).unwrap();
    let shape = f.app.world().get::<Collider>(foot).unwrap().clone();
    f.app.world_mut().despawn(foot);
    let replacement = f
        .app
        .world_mut()
        .spawn((
            pose,
            shape,
            RigidBody::Fixed,
            Velocity::zero(),
            OwnedBody {
                owner: f.owner,
                kind: BodyKind::Ragdoll,
            },
        ))
        .id();
    assert_ne!(replacement, foot, "full Entity generations must differ");
    sync(&mut f.app);
    assert!(
        !qualified(&mut f),
        "fresh collider must not satisfy a stale recovery.parts entry"
    );
}
#[test]
fn deep_fixed_contact_is_not_promoted_to_grounding() {
    let mut f = fixture(false, true, false);
    for &pad in &f.pads {
        f.app
            .world_mut()
            .get_mut::<Transform>(pad)
            .unwrap()
            .translation
            .y += 2. * 0.03;
    }
    sync(&mut f.app);
    assert!(!qualified(&mut f));
    assert!(f.place().is_none());
}
#[test]
fn real_dynamic_feet_settle_under_normal_solver_without_collision_only_or_injected_contacts() {
    let mut f = fixture(false, true, false);
    let feet = feet(&f);
    assert_eq!(feet.len(), 2);
    let config = crate::biomechanics::Settings::default().config;
    for &foot in &feet {
        // Isolated contact probes from the actual captured foot shapes, with
        // accepted foot mass/damping/material. Other frozen geometry is unchanged.
        // This is NOT a claim of an articulated rig's natural settling response.
        f.app.world_mut().entity_mut(foot).insert((
            RigidBody::Dynamic,
            ColliderMassProperties::Mass(config.masses[14]),
            Damping {
                linear_damping: config.linear_damping,
                angular_damping: config.angular_damping,
            },
            Friction::coefficient(0.8),
            Restitution::coefficient(0.02),
            Sleeping::default(),
        ));
    }
    let mut observations = vec![dynamic_foot_observation(
        &mut f,
        &feet,
        0,
        "before_first_dynamic_backend_sync",
    )];
    let mut real_solver_support = false;
    let mut admitted = false;
    let mut iterations = 0;
    for iteration in 1..=600 {
        iterations = iteration;
        f.app.update();
        let ids = feet.clone();
        real_solver_support |= f
            .app
            .world_mut()
            .run_system_once(move |ctx: ReadRapierContext| {
                let ctx = ctx.single().unwrap();
                ids.iter().any(|&foot| {
                    ctx.contact_pairs_with(foot).any(|pair| {
                        if !pair.has_any_active_contact() {
                            return false;
                        }
                        let first = pair.collider1() == Some(foot);
                        pair.manifolds().any(|m| {
                            m.num_solver_contacts() > 0
                                && (if first { -m.normal() } else { m.normal() }).y
                                    >= std::f32::consts::FRAC_1_SQRT_2
                                && m.points().any(|point| point.impulse() > 0.)
                        })
                    })
                })
            })
            .unwrap();
        if iteration % 200 == 0 {
            observations.push(dynamic_foot_observation(
                &mut f,
                &feet,
                iteration,
                "current_200_tick_checkpoint",
            ));
        }
        if qualified(&mut f) {
            admitted = true;
            break;
        }
    }
    if iterations % 200 != 0 {
        observations.push(dynamic_foot_observation(
            &mut f,
            &feet,
            iterations,
            "last_current_tick",
        ));
    }
    eprintln!(
        "ADR254_DYNAMIC_FOOT_OBSERVATION {}",
        serde_json::json!({
        "old_any_contact_any_foot_flag_not_external_filtered":real_solver_support,
        "actual_admitted":admitted,"iterations":iterations,"snapshots":observations})
    );
    assert!(
        real_solver_support,
        "real normal solver must support a moving Dynamic foot"
    );
    assert!(
        admitted,
        "strict geometric witness may fail on positive solver gap: retain this red evidence, do not enlarge its distance bound"
    );
    assert!(f.place().is_some());
}

#[test]
fn grounding_rejects_nonfinite_or_nonunit_poses_without_repairing_them() {
    use bevy_rapier3d::rapier::math::Pose;
    assert!(grounding_pose_valid(&Pose::IDENTITY));
    for (position, rotation) in [
        (Vec3::new(f32::NAN, 0., 0.), Quat::IDENTITY),
        (Vec3::ZERO, Quat::from_xyzw(0., 0., 0., 2.)),
        (Vec3::ZERO, Quat::from_xyzw(0., 0., 0., 0.)),
        (Vec3::ZERO, Quat::from_xyzw(0., f32::INFINITY, 0., 1.)),
    ] {
        assert!(!grounding_pose_valid(&Pose::from_parts(position, rotation)));
    }
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../metro_upright_snapshot.json")).unwrap();
    for part in data["parts"].as_array().unwrap() {
        assert!(grounding_pose_valid(&Pose::from_parts(
            vector(&part["position"]),
            quaternion(&part["rotation"])
        )));
    }
}

// Test observation only. Bounded snapshots, no messages/physics/admission writes.
fn dynamic_foot_observation(
    f: &mut Fixture,
    foot_ids: &[Entity],
    iteration: usize,
    label: &'static str,
) -> serde_json::Value {
    let owner = f.owner;
    let wreck = f.wreck;
    let current = f.parts.clone();
    let feet = foot_ids.to_vec();
    f.app.world_mut().run_system_once(move |
        context:ReadRapierContext,
        owned:Query<&OwnedBody>,
        ecs:Query<(&Transform,Option<&Velocity>,Option<&RigidBody>)>,
        clock:Option<Res<crate::runtime::SimulationClock>>,
    |{
        use serde_json::json;
        let context=context.single().unwrap();
        let current_owned=|e|current.contains(&e)&&owned.get(e)
            .is_ok_and(|o|o.owner==owner&&o.kind==BodyKind::Ragdoll);
        let external_fixed=|e,collider:&bevy_rapier3d::rapier::geometry::Collider|{
            let parent=context.colliders.collider_parent(context.rigidbody_set,e).unwrap_or(e);
            e!=owner&&parent!=owner&&!current_owned(e)&&!current_owned(parent)
                &&e!=wreck&&parent!=wreck&&!collider.is_sensor()&&collider.is_enabled()
                &&grounding_pose_valid(collider.position())
                &&collider.parent().is_none_or(|h|context.rigidbody_set.bodies.get(h)
                    .is_some_and(|b|b.is_enabled()&&b.is_fixed()&&grounding_pose_valid(b.position())))
        };
        let pose_json=|p:&bevy_rapier3d::rapier::math::Pose|json!({
            "translation":p.translation.to_array(),"rotation_xyzw":p.rotation.to_array(),
            "finite_unit":grounding_pose_valid(p)});
        let mut max_linear=0_f32;let mut max_angular=0_f32;let mut missing=vec![];
        let mut invalid_parts=vec![];
        for &entity in &current {
            let collider=context.colliders.entity2collider().get(&entity)
                .and_then(|h|context.colliders.colliders.get(*h));
            let Some(collider)=collider else{missing.push(entity.to_bits());continue;};
            let body=collider.parent().and_then(|h|context.rigidbody_set.bodies.get(h));
            let Some(body)=body else{missing.push(entity.to_bits());continue;};
            max_linear=max_linear.max(body.linvel().length());
            max_angular=max_angular.max(body.angvel().length());
            if !current_owned(entity)||!collider.is_enabled()||collider.is_sensor()
                ||!body.is_enabled()||(!body.is_dynamic()&&!body.is_fixed())
                ||!grounding_pose_valid(collider.position())||!grounding_pose_valid(body.position())
                ||!body.linvel().is_finite()||!body.angvel().is_finite(){invalid_parts.push(entity.to_bits());}
        }
        let mut foot_rows=vec![];
        let mut both_geometry=true;let mut both_solver=true;
        for &foot in &feet {
            let Some(handle)=context.colliders.entity2collider().get(&foot)else{
                foot_rows.push(json!({"entity":foot.to_bits(),"missing":true}));
                both_geometry=false;both_solver=false;continue;
            };
            let collider=context.colliders.colliders.get(*handle).unwrap();
            let body=collider.parent().and_then(|h|context.rigidbody_set.bodies.get(h));
            let body_json=body.map(|b|json!({"type":format!("{:?}",b.body_type()),
                "pose":pose_json(b.position()),"linear_velocity":b.linvel().to_array(),
                "angular_velocity":b.angvel().to_array(),"sleeping":b.is_sleeping(),
                "enabled":b.is_enabled()}));
            let mut pairs=vec![];let mut pair_total=0;let mut solver_candidate=false;
            for pair in context.contact_pairs_with(foot){
                pair_total+=1;
                let first=pair.collider1()==Some(foot);
                let other=if first{pair.collider2()}else{pair.collider1()};
                let other_collider=other.and_then(|e|context.colliders.entity2collider().get(&e))
                    .and_then(|h|context.colliders.colliders.get(*h));
                let external=other.zip(other_collider).is_some_and(|(e,c)|external_fixed(e,c));
                let mut manifolds=vec![];
                for (i,m) in pair.manifolds().enumerate(){
                    let normal=if first{-m.normal()}else{m.normal()};
                    let positive_points=m.points().any(|p|p.impulse().is_finite()&&p.impulse()>0.
                        &&p.dist().is_finite()&&p.dist()>=-0.03&&p.dist()<=0.03);
                    solver_candidate |=external&&pair.has_any_active_contact()&&m.num_solver_contacts()>0
                        &&normal.is_finite()&&normal.y>=std::f32::consts::FRAC_1_SQRT_2&&positive_points;
                    if pairs.len()>=8||i>=2{continue;}
                    let points:Vec<_>=m.points().take(2).map(|p|json!({
                        "signed_distance":p.dist(),"normal_impulse":p.impulse(),
                        "local_point1":p.local_p1().to_array(),"local_point2":p.local_p2().to_array(),
                        "feature1":p.fid1(),"feature2":p.fid2()})).collect();
                    let solver:Vec<_>=m.solver_contacts().take(2).map(|p|json!({
                        "contact_id":p.contact_id(),"signed_distance":p.dist(),"point":p.point().to_array(),
                        "world_point1":p.world_point1().to_array(),"world_point2":p.world_point2().to_array()})).collect();
                    manifolds.push(json!({"normal_toward_foot":normal.to_array(),
                        "subshape1":m.subshape1(),"subshape2":m.subshape2(),
                        "solver_total":m.num_solver_contacts(),"geometric_total":m.num_points(),
                        "geometric_emitted":points.len(),"solver_emitted":solver.len(),
                        "points":points,"solver":solver}));
                }
                if pairs.len()<8 {
                    pairs.push(json!({"other":other.map(|e|e.to_bits()),
                        "other_owned":other.and_then(|e|owned.get(e).ok()).map(|o|json!({
                            "owner":o.owner.to_bits(),"kind":match o.kind{BodyKind::Ragdoll=>"ragdoll",BodyKind::Wreck=>"wreck",BodyKind::Runner=>"runner"}})),
                        "other_pose":other_collider.map(|c|pose_json(c.position())),
                        "other_body_type":other_collider.and_then(|c|c.parent())
                            .and_then(|h|context.rigidbody_set.bodies.get(h)).map(|b|format!("{:?}",b.body_type())),
                        "external_fixed_filtered":external,"active":pair.has_any_active_contact(),
                        "manifolds_total":pair.manifolds_len(),"manifolds_emitted":manifolds.len(),
                        "manifolds":manifolds}));
                }
            }
            let aabb=collider.compute_aabb();let mut geometry=vec![];let mut geometry_total=0;
            let mut geometric_support=false;
            for (&other_entity,handle) in context.colliders.entity2collider(){
                let Some(other)=context.colliders.colliders.get(*handle)else{continue;};
                if !external_fixed(other_entity,other){continue;}
                let b=other.compute_aabb();
                if !b.mins.cmple(aabb.maxs+Vec3::splat(0.03)).all()
                    ||!b.maxs.cmpge(aabb.mins-Vec3::splat(0.03)).all(){continue;}
                geometry_total+=1;
                let contact=bevy_rapier3d::parry::query::contact(collider.position(),collider.shape(),
                    other.position(),other.shape(),0.03);
                let detail=match contact {
                    Ok(Some(c))=>{
                        let strict=c.dist.is_finite()&&c.dist>=-0.03&&c.dist<=0.
                            &&c.point1.is_finite()&&c.point2.is_finite()&&c.normal1.is_finite()&&c.normal2.is_finite()
                            &&c.normal2.y>=std::f32::consts::FRAC_1_SQRT_2;
                        geometric_support|=strict;
                        json!({"status":"contact","signed_distance":c.dist,
                            "point_on_foot":c.point1.to_array(),"point_on_external":c.point2.to_array(),
                            "normal_external_toward_foot":c.normal2.to_array(),"strict_geometric_support":strict})
                    },
                    Ok(None)=>json!({"status":"none_with_existing_0.03_prediction"}),
                    Err(error)=>json!({"status":"unsupported","error":format!("{error:?}")}),
                };
                if geometry.len()<8 {geometry.push(json!({"other":other_entity.to_bits(),
                    "other_pose":pose_json(other.position()),"shape_type":format!("{:?}",other.shape().shape_type()),
                    "contact":detail}));}
            }
            let mut intersect_ids=vec![];let mut intersect_total=0;
            let mut same_query_support=false;
            context.intersect_shape(collider.position().translation,collider.position().rotation,
                collider.shape(),QueryFilter::default().exclude_sensors().predicate(&external_fixed),
                |other_entity,other|{
                    intersect_total+=1;
                    if intersect_ids.len()<8 {intersect_ids.push(other_entity.to_bits());}
                    if let Ok(Some(c))=bevy_rapier3d::parry::query::contact(collider.position(),collider.shape(),
                        other.position(),other.shape(),0.03){
                        same_query_support |=c.dist.is_finite()&&c.dist>=-0.03&&c.dist<=0.
                            &&c.point1.is_finite()&&c.point2.is_finite()&&c.normal1.is_finite()&&c.normal2.is_finite()
                            &&c.normal2.y>=std::f32::consts::FRAC_1_SQRT_2;
                    }
                    true
                });
            both_geometry &=same_query_support;both_solver &=solver_candidate;
            foot_rows.push(json!({"entity":foot.to_bits(),"collider_handle":format!("{handle:?}"),
                "backend_collider_pose":pose_json(collider.position()),"backend_body":body_json,
                "current_owned_part":current_owned(foot),"collider_enabled":collider.is_enabled(),"collider_sensor":collider.is_sensor(),
                "ecs":ecs.get(foot).ok().map(|(p,v,b)|json!({"translation":p.translation.to_array(),
                    "rotation_xyzw":p.rotation.to_array(),"velocity":v.map(|v|json!({
                        "linear":v.linear.to_array(),"angular":v.angular.to_array()})),
                    "body_type":b.map(|b|format!("{b:?}"))})),
                "aabb_exact_contact_support":geometric_support,
                "same_intersect_query_support":same_query_support,
                "same_intersect_query_total":intersect_total,"same_intersect_query_ids_emitted":intersect_ids,
                "foot_cuboid_half_extents":collider.shape().as_cuboid().map(|s|s.half_extents.to_array()),
                "current_external_solver_candidate":solver_candidate,
                "pairs_total":pair_total,"pairs_emitted":pairs.len(),"pairs":pairs,
                "geometry_total":geometry_total,"geometry_emitted":geometry.len(),"geometry":geometry}));
        }
        let rest=max_linear<0.05&&max_angular<0.1&&missing.is_empty()&&invalid_parts.is_empty();
        let qualified=grounded_start(&context,owner,&current_owned,Some(wreck));
        let mut reasons=vec![];
        if !missing.is_empty(){reasons.push("missing_current_backend_parts");}
        if !invalid_parts.is_empty(){reasons.push("invalid_pose_ownership_body_or_velocity");}
        if max_linear>=0.05{reasons.push("whole_rig_linear_not_resting");}
        if max_angular>=0.1{reasons.push("whole_rig_angular_not_resting");}
        if !both_geometry{reasons.push("not_both_feet_have_strict_external_fixed_geometry_contact");}
        json!({"label":label,"iteration":iteration,"fixed_tick":clock.as_ref().map(|c|c.ticks),
            "phase":"test observation after App.update; latest backend snapshot, not a replayed older sample",
            "current_parts":current.len(),"max_linear_mps":max_linear,"max_angular_radps":max_angular,
            "missing_parts":missing,"invalid_parts":invalid_parts,"whole_rig_resting":rest,
            "both_external_geometric_support":both_geometry,"both_current_external_solver_candidates":both_solver,
            "actual_production_geometric_qualification":qualified,"witness_reasons":reasons,
            "limits":{"feet":2,"pairs_per_foot":8,"manifolds_per_pair":2,"points_per_manifold":2,"geometry_per_foot":8},
            "feet":foot_rows})
    }).unwrap()
}

fn test_external_fixed(
    context: &RapierContext<'_>,
    entity: Entity,
    collider: &bevy_rapier3d::rapier::geometry::Collider,
    owner: Entity,
    current: &[Entity],
    wreck: Entity,
) -> bool {
    let parent = context
        .colliders
        .collider_parent(context.rigidbody_set, entity)
        .unwrap_or(entity);
    entity != owner
        && parent != owner
        && !current.contains(&entity)
        && !current.contains(&parent)
        && entity != wreck
        && parent != wreck
        && !collider.is_sensor()
        && collider.is_enabled()
        && grounding_pose_valid(collider.position())
        && collider.parent().is_none_or(|h| {
            context.rigidbody_set.bodies.get(h).is_some_and(|b| {
                b.is_enabled() && b.is_fixed() && grounding_pose_valid(b.position())
            })
        })
}
fn current_solver_flags(f: &mut Fixture) -> Vec<bool> {
    let owner = f.owner;
    let current = f.parts.clone();
    let wreck = f.wreck;
    let ids = feet(f);
    f.app
        .world_mut()
        .run_system_once(move |read: ReadRapierContext| {
            let context = read.single().unwrap();
            ids.iter()
                .map(|&entity| {
                    let foot = context
                        .colliders
                        .entity2collider()
                        .get(&entity)
                        .and_then(|h| context.colliders.colliders.get(*h))
                        .unwrap();
                    current_fixed_solver_support(&context, entity, foot, &|e, c| {
                        test_external_fixed(&context, e, c, owner, &current, wreck)
                    })
                })
                .collect::<Vec<bool>>()
        })
        .unwrap()
}
fn raw_positive_matched_solver_contacts(f: &mut Fixture) -> usize {
    let ids = feet(f);
    f.app
        .world_mut()
        .run_system_once(move |read: ReadRapierContext| {
            let context = read.single().unwrap();
            ids.iter()
                .map(|&foot| {
                    context
                        .contact_pairs_with(foot)
                        .map(|pair| {
                            pair.manifolds()
                                .map(|m| {
                                    m.solver_contacts()
                                        .filter(|s| {
                                            m.point(s.contact_id() as usize).is_some_and(|g| {
                                                g.impulse().is_finite() && g.impulse() > 0.
                                            })
                                        })
                                        .count()
                                })
                                .sum::<usize>()
                        })
                        .sum::<usize>()
                })
                .sum::<usize>()
        })
        .unwrap()
}
fn settled_solver_fixture(bodyless: bool) -> Fixture {
    let mut f = fixture(false, true, false);
    if bodyless {
        let fixed: Vec<_> = f
            .app
            .world_mut()
            .query::<(Entity, &RigidBody)>()
            .iter(f.app.world())
            .filter(|(e, b)| **b == RigidBody::Fixed && !f.parts.contains(e))
            .map(|(e, _)| e)
            .collect();
        for e in fixed {
            f.app.world_mut().entity_mut(e).remove::<RigidBody>();
        }
        sync(&mut f.app);
    }
    let config = crate::biomechanics::Settings::default().config;
    for foot in feet(&f) {
        f.app.world_mut().entity_mut(foot).insert((
            RigidBody::Dynamic,
            ColliderMassProperties::Mass(config.masses[14]),
            Damping {
                linear_damping: config.linear_damping,
                angular_damping: config.angular_damping,
            },
            Friction::coefficient(0.8),
            Restitution::coefficient(0.02),
            Sleeping::default(),
        ));
    }
    let mut ready = false;
    for _ in 0..600 {
        f.app.update();
        if qualified(&mut f) && current_solver_flags(&mut f).iter().all(|&v| v) {
            ready = true;
            break;
        }
    }
    assert!(
        ready,
        "real Dynamic probes must have BOTH current qualified external solver contacts before adversarial mutation"
    );
    assert!(raw_positive_matched_solver_contacts(&mut f) > 0);
    f
}
#[test]
fn current_solver_rejects_a_moved_foot_despite_retained_positive_manifold_impulses() {
    let mut f = settled_solver_fixture(false);
    let foot = feet(&f)[0];
    f.app
        .world_mut()
        .run_system_once(move |mut read: WriteRapierContext| {
            let mut context = read.single_mut().unwrap();
            let handle = context.colliders.entity2collider()[&foot];
            let collider = context.colliders.colliders.get(handle).unwrap();
            let parent = collider.parent();
            let mut pose = *collider.position();
            pose.translation += Vec3::Y;
            if let Some(parent) = parent {
                let body = context.rigidbody_set.bodies.get_mut(parent).unwrap();
                let mut body_pose = *body.position();
                body_pose.translation += Vec3::Y;
                body.set_position(body_pose, true);
            }
            context
                .colliders
                .colliders
                .get_mut(handle)
                .unwrap()
                .set_position(pose);
        })
        .unwrap();
    // No physics/narrowphase update after mutation: stale data really remains.
    assert!(raw_positive_matched_solver_contacts(&mut f) > 0);
    assert!(!current_solver_flags(&mut f)[0]);
    assert!(!qualified(&mut f));
}
fn mutate_external_anchors(f: &mut Fixture, mode: &'static str) {
    let owner = f.owner;
    let current = f.parts.clone();
    let wreck = f.wreck;
    f.app
        .world_mut()
        .run_system_once(move |mut read: WriteRapierContext| {
            let mut context = read.single_mut().unwrap();
            let targets: Vec<_> = {
                // Obtain immutable context views without mutating a single contact.
                let ro = RapierContext {
                    simulation: &context.simulation,
                    colliders: &context.colliders,
                    joints: &context.joints,
                    rigidbody_set: &context.rigidbody_set,
                };
                ro.colliders
                    .entity2collider()
                    .iter()
                    .filter_map(|(&entity, &handle)| {
                        let c = ro.colliders.colliders.get(handle)?;
                        if !test_external_fixed(&ro, entity, c, owner, &current, wreck) {
                            return None;
                        }
                        let pivot = ro
                            .contact_pairs_with(entity)
                            .find_map(|pair| {
                                let first = pair.collider1() == Some(entity);
                                let other = if first {
                                    pair.collider2()
                                } else {
                                    pair.collider1()
                                }?;
                                if !current.contains(&other) {
                                    return None;
                                }
                                pair.manifolds().find_map(|m| {
                                    m.solver_contacts().find_map(|solver| {
                                        let point = m.point(solver.contact_id() as usize)?;
                                        if point.impulse() <= 0. {
                                            return None;
                                        }
                                        let sub = if first {
                                            m.raw.subshape_pos1()
                                        } else {
                                            m.raw.subshape_pos2()
                                        }
                                        .copied()
                                        .unwrap_or(bevy_rapier3d::rapier::math::Pose::IDENTITY);
                                        let local = if first {
                                            point.local_p1()
                                        } else {
                                            point.local_p2()
                                        };
                                        Some((*c.position() * sub).transform_point(local))
                                    })
                                })
                            })
                            .unwrap_or(c.position().translation);
                        Some((handle, c.parent(), pivot))
                    })
                    .collect()
            };
            for (handle, parent, pivot) in targets {
                match mode {
                    "move" => {
                        let mut pose = *context.colliders.colliders.get(handle).unwrap().position();
                        pose.translation += Vec3::Y;
                        if let Some(parent) = parent {
                            let body = context.rigidbody_set.bodies.get_mut(parent).unwrap();
                            let mut p = *body.position();
                            p.translation += Vec3::Y;
                            body.set_position(p, true);
                        }
                        context
                            .colliders
                            .colliders
                            .get_mut(handle)
                            .unwrap()
                            .set_position(pose);
                    }
                    "rotate_at_witness" => {
                        let rotation = Quat::from_rotation_x(std::f32::consts::PI);
                        let mut pose = *context.colliders.colliders.get(handle).unwrap().position();
                        pose.translation = pivot + rotation * (pose.translation - pivot);
                        pose.rotation = rotation * pose.rotation;
                        if let Some(parent) = parent {
                            let body = context.rigidbody_set.bodies.get_mut(parent).unwrap();
                            let mut p = *body.position();
                            p.translation = pivot + rotation * (p.translation - pivot);
                            p.rotation = rotation * p.rotation;
                            body.set_position(p, true);
                        }
                        context
                            .colliders
                            .colliders
                            .get_mut(handle)
                            .unwrap()
                            .set_position(pose);
                    }
                    "disable" => {
                        context
                            .colliders
                            .colliders
                            .get_mut(handle)
                            .unwrap()
                            .set_enabled(false);
                        if let Some(parent) = parent {
                            context
                                .rigidbody_set
                                .bodies
                                .get_mut(parent)
                                .unwrap()
                                .set_enabled(false);
                        }
                    }
                    "moving_foreign" => {
                        if let Some(parent) = parent {
                            context
                                .rigidbody_set
                                .bodies
                                .get_mut(parent)
                                .unwrap()
                                .set_body_type(
                                    bevy_rapier3d::rapier::dynamics::RigidBodyType::Dynamic,
                                    true,
                                );
                        } else {
                            context
                                .colliders
                                .colliders
                                .get_mut(handle)
                                .unwrap()
                                .set_enabled(false);
                        }
                    }
                    _ => unreachable!(),
                }
            }
        })
        .unwrap();
}
#[test]
fn current_solver_rejects_moved_fixed_and_bodyless_anchors_without_a_narrowphase_refresh() {
    for bodyless in [false, true] {
        let mut f = settled_solver_fixture(bodyless);
        mutate_external_anchors(&mut f, "move");
        assert!(raw_positive_matched_solver_contacts(&mut f) > 0);
        assert!(current_solver_flags(&mut f).iter().all(|&v| !v));
        assert!(!qualified(&mut f));
    }
}
#[test]
fn current_solver_does_not_reuse_disabled_or_now_dynamic_foreign_support() {
    for mode in ["disable", "moving_foreign"] {
        let mut f = settled_solver_fixture(false);
        mutate_external_anchors(&mut f, mode);
        assert!(raw_positive_matched_solver_contacts(&mut f) > 0);
        assert!(current_solver_flags(&mut f).iter().all(|&v| !v));
        assert!(!qualified(&mut f));
    }
}
#[test]
fn unforced_positive_prediction_gap_has_no_solver_impulse_and_stays_unsupported() {
    let mut f = fixture(false, true, false);
    for &pad in &f.pads {
        f.app
            .world_mut()
            .get_mut::<Transform>(pad)
            .unwrap()
            .translation
            .y -= 2. * (0.025 - 0.024);
    }
    sync(&mut f.app);
    assert_eq!(raw_positive_matched_solver_contacts(&mut f), 0);
    assert!(current_solver_flags(&mut f).iter().all(|&v| !v));
    assert!(!qualified(&mut f));
}
#[test]
fn current_solver_cannot_certify_wrong_owner_or_current_own_wreck_support() {
    let mut f = settled_solver_fixture(false);
    let foot = feet(&f)[0];
    let foreign = f.app.world_mut().spawn_empty().id();
    f.app.world_mut().get_mut::<OwnedBody>(foot).unwrap().owner = foreign;
    assert!(!qualified(&mut f));
    f.app.world_mut().get_mut::<OwnedBody>(foot).unwrap().owner = f.owner;
    assert!(qualified(&mut f));
    let old_wreck = f.wreck;
    let (before, facts) = foot_anchor_facts(&mut f);
    eprintln!("ADR254_OWN_WRECK_SOLE_ANCHOR_BEFORE {facts}");
    let (unsupported_foot, anchors) = before
        .iter()
        .find(|(_, anchors)| anchors.len() == 1)
        .expect("negative requires an actual foot with exactly ONE qualifying external anchor");
    let unsupported_foot = *unsupported_foot;
    let anchor = anchors[0];
    // This is a measured current sole anchor. Another foot may legitimately
    // retain floor/pad alternatives; do not reject those production supports.
    assert!(current_solver_flags(&mut f).iter().all(|&v| v));
    f.wreck = anchor;
    f.app.world_mut().entity_mut(anchor).insert(OwnedBody {
        owner: f.owner,
        kind: BodyKind::Wreck,
    });
    let owner = f.owner;
    let current = f.parts.clone();
    let old_wreck_still_not_external = f
        .app
        .world_mut()
        .run_system_once(move |read: ReadRapierContext| -> bool {
            let context = read.single().unwrap();
            let collider = context
                .colliders
                .entity2collider()
                .get(&old_wreck)
                .and_then(|h| context.colliders.colliders.get(*h))
                .unwrap();
            !test_external_fixed(&context, old_wreck, collider, owner, &current, anchor)
        })
        .unwrap();
    assert!(
        old_wreck_still_not_external,
        "changing current wreck must not reveal an unexamined old Fixed-wreck alternative"
    );
    let (after, facts) = foot_anchor_facts(&mut f);
    eprintln!("ADR254_OWN_WRECK_SOLE_ANCHOR_AFTER {facts}");
    assert!(
        after
            .iter()
            .find(|(foot, _)| *foot == unsupported_foot)
            .unwrap()
            .1
            .is_empty(),
        "the selected foot must have NO qualifying external alternative after current-wreck exclusion"
    );
    assert!(!qualified(&mut f));
}

#[test]
fn current_solver_rebuilds_external_normals_after_rotation_about_retained_witnesses() {
    let mut f = settled_solver_fixture(false);
    mutate_external_anchors(&mut f, "rotate_at_witness");
    assert!(raw_positive_matched_solver_contacts(&mut f) > 0);
    // A cached world normal/impulse must not certify the rotated feature. This
    // isolates solver evidence; legitimate new geometric contacts stay separate.
    assert!(current_solver_flags(&mut f).iter().all(|&v| !v));
}

/// Enumerate every qualifying external anchor for each CURRENT foot, using the
/// same geometric branch and current matched-point solver branch as production.
/// The negative selects a proven sole anchor, never a first HashMap/pair entry.
fn foot_anchor_facts(f: &mut Fixture) -> (Vec<(Entity, Vec<Entity>)>, serde_json::Value) {
    let owner = f.owner;
    let current = f.parts.clone();
    let wreck = f.wreck;
    let ids = feet(f);
    f.app.world_mut().run_system_once(move |read:ReadRapierContext| -> (Vec<(Entity,Vec<Entity>)>,serde_json::Value) {
        let context=read.single().unwrap();
        let mut rows=vec![];let mut result=vec![];
        for &foot in &ids {
            let collider=context.colliders.entity2collider().get(&foot)
                .and_then(|h|context.colliders.colliders.get(*h)).unwrap();
            let mut anchors=vec![];let mut details=vec![];
            let mut external:Vec<_>=context.colliders.entity2collider().iter().filter_map(|(&e,&h)|{
                let c=context.colliders.colliders.get(h)?;
                test_external_fixed(&context,e,c,owner,&current,wreck).then_some(e)
            }).collect();
            external.sort_unstable_by_key(|e|e.to_bits());
            for anchor in external {
                let one_anchor=|e,c:&bevy_rapier3d::rapier::geometry::Collider|
                    e==anchor&&test_external_fixed(&context,e,c,owner,&current,wreck);
                let solver=current_fixed_solver_support(&context,foot,collider,&one_anchor);
                let mut geometric=false;
                context.intersect_shape(collider.position().translation,collider.position().rotation,
                    collider.shape(),QueryFilter::default().exclude_sensors().predicate(&one_anchor),
                    |_,other|{
                        if let Ok(Some(c))=bevy_rapier3d::parry::query::contact(collider.position(),collider.shape(),
                            other.position(),other.shape(),0.03){
                            geometric |=c.dist.is_finite()&&c.dist>=-0.03&&c.dist<=0.
                                &&c.point1.is_finite()&&c.point2.is_finite()&&c.normal1.is_finite()&&c.normal2.is_finite()
                                &&c.normal2.y>=std::f32::consts::FRAC_1_SQRT_2;
                        }
                        true
                    });
                if geometric||solver {
                    anchors.push(anchor);
                    let mut point_evidence=vec![];
                    if let Some(pair)=context.contact_pair(foot,anchor){
                        for manifold in pair.manifolds(){
                            for solver_contact in manifold.solver_contacts(){
                                if let Some(point)=manifold.point(solver_contact.contact_id()as usize)
                                    &&point_evidence.len()<8 {
                                    point_evidence.push(serde_json::json!({"id":solver_contact.contact_id(),
                                        "impulse":point.impulse(),"geometric_distance":point.dist(),
                                        "solver_distance":solver_contact.dist()}));
                                }
                            }
                        }
                    }
                    let anchor_collider=context.colliders.entity2collider().get(&anchor)
                        .and_then(|h|context.colliders.colliders.get(*h)).unwrap();
                    details.push(serde_json::json!({"anchor":anchor.to_bits(),"strict_geometric":geometric,
                        "current_matched_solver":solver,"point_evidence":point_evidence,
                        "anchor_pose":anchor_collider.position().translation.to_array(),
                        "anchor_body_type":anchor_collider.parent().and_then(|h|context.rigidbody_set.bodies.get(h))
                            .map(|b|format!("{:?}",b.body_type()))}));
                }
            }
            anchors.sort_unstable_by_key(|e|e.to_bits());
            rows.push(serde_json::json!({"foot":foot.to_bits(),"qualifying_anchors":details}));
            result.push((foot,anchors));
        }
        result.sort_unstable_by_key(|(e,_)|e.to_bits());
        (result,serde_json::json!({"current_wreck":wreck.to_bits(),"feet":rows}))
    }).unwrap()
}
