use super::*;
use bevy::ecs::system::RunSystemOnce;

fn scene(track: Track) -> App {
    let mut app = crate::game::tests::simulation();
    app.insert_resource(track);
    app
}
fn owner(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .single(app.world())
        .unwrap()
}
fn placement(app: &mut App, torso: Vec3) -> Option<Vec3> {
    let owner = owner(app);
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext, track: Res<Track>| {
            place(
                &ctx.single().unwrap(),
                &track,
                torso,
                Quat::IDENTITY,
                owner,
                None,
                |_| false,
                None,
            )
        })
        .unwrap()
}
fn previous_origin(app: &mut App, torso: Vec3) -> Vec3 {
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            let (_, distance) = ctx
                .single()
                .unwrap()
                .cast_ray(
                    torso + Vec3::Y * 0.2,
                    Vec3::NEG_Y,
                    4.,
                    true,
                    QueryFilter::from(
                        QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_SENSORS,
                    ),
                )
                .unwrap();
            let floor = torso.y + 0.2 - distance;
            Vec3::new(torso.x, floor + 0.03, torso.z) + Vec3::Y * 0.95
        })
        .unwrap()
}
fn sync(app: &mut App) {
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    for _ in 0..3 {
        app.update();
    }
}

/// The exact authored building used by the rejected native station-3000 setup.
/// Reproduce its closed resident envelope, not a solid box that would trivially
/// detect containment and hide the real production placement bug.
fn building(app: &mut App) -> (Vec3, f32, f32) {
    let track = app.world().resource::<Track>();
    let b = track
        .metropolis
        .as_ref()
        .unwrap()
        .buildings
        .iter()
        .find(|b| b.id == "LC-S0007-F069-0")
        .unwrap();
    let outline: Vec<_> = b.shape.vertices().collect();
    let center = outline.iter().map(|p| Vec2::from_array(*p)).sum::<Vec2>() / outline.len() as f32;
    let roof = outline
        .iter()
        .map(|[x, z]| track.terrain_height(*x, *z))
        .fold(f32::NEG_INFINITY, f32::max)
        + 0.12
        + b.height;
    let floor = track.terrain_height(center.x, center.y) + 0.025;
    let mut vertices: Vec<_> = outline
        .iter()
        .map(|[x, z]| Vec3::new(*x, track.terrain_height(*x, *z) - 0.8, *z))
        .collect();
    vertices.extend(outline.iter().map(|[x, z]| Vec3::new(*x, roof, *z)));
    let n = outline.len() as u32;
    let mut triangles = b.shape.triangles.clone();
    triangles.extend(
        b.shape
            .triangles
            .iter()
            .map(|[a, b, c]| [a + n, c + n, b + n]),
    );
    let mut base = 0;
    for ring in &b.shape.rings {
        for i in 0..ring.len() as u32 {
            let a = base + i;
            let b = base + (i + 1) % ring.len() as u32;
            triangles.extend([[a, b, b + n], [a, b + n, a + n]]);
        }
        base += ring.len() as u32;
    }
    app.world_mut().spawn((
        Collider::trimesh(vertices, triangles).unwrap(),
        Transform::IDENTITY,
        Obstacle,
    ));
    app.world_mut().spawn((
        Collider::cuboid(40., 0.5, 40.),
        RigidBody::Fixed,
        world::Ground,
        Transform::from_xyz(center.x, floor - 0.5, center.y),
    ));
    (Vec3::new(center.x, floor + 0.35, center.y), floor, roof)
}

#[test]
fn real_closed_building_interior_is_rejected_while_its_roof_is_unchanged() {
    let mut app = scene(Track::metropolis().unwrap());
    let (torso, floor, roof) = building(&mut app);
    sync(&mut app);
    // The old surface-only check accepts this whole capsule, reproducing the
    // invalid native production start: it touches none of the envelope faces.
    let original = Vec3::new(torso.x, floor + 0.03, torso.z) + Vec3::Y * 0.95;
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            let mut any = false;
            ctx.single().unwrap().intersect_shape(
                original,
                Quat::IDENTITY,
                Collider::capsule_y(0.65, 0.28).raw.as_ref(),
                QueryFilter::default(),
                |_, _| {
                    any = true;
                    false
                },
            );
            assert!(!any, "surface overlap must reproduce the hollow-volume gap");
        })
        .unwrap();
    assert!(
        placement(&mut app, torso).is_none(),
        "standing search must not cross closed walls"
    );
    let roof_torso = torso.with_y(roof + 0.35);
    let expected = previous_origin(&mut app, roof_torso);
    assert_eq!(
        placement(&mut app, roof_torso),
        Some(expected),
        "legitimate roof origin changes bits"
    );
}

#[test]
fn car_roof_support_keeps_the_exact_original_standing_origin() {
    let mut app = scene(Track::default());
    app.world_mut().spawn((
        RigidBody::KinematicPositionBased,
        Collider::cuboid(1., 1., 2.),
        Transform::from_xyz(20., 1., 0.),
    ));
    sync(&mut app);
    let torso = Vec3::new(20., 2.35, 0.);
    let expected = previous_origin(&mut app, torso);
    assert_eq!(placement(&mut app, torso), Some(expected));
}

#[test]
fn blocked_standing_volume_can_use_a_local_collision_clear_prone_approach() {
    let mut app = scene(Track::default());
    // A low opening admits the fallen body, but the old centre ray would place
    // a standing capsule in this solid wall. There is free space to the left.
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(0.2, 1.1, 3.),
        Transform::from_xyz(20.4, 1.8, 0.),
    ));
    sync(&mut app);
    let torso = Vec3::new(20., 0.35, 0.);
    let chosen = placement(&mut app, torso).expect("reachable local stand-up location");
    assert!(chosen.x < torso.x - 0.3 && chosen.xz().distance(torso.xz()) <= 3.0001);
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            let mut any = false;
            ctx.single().unwrap().intersect_shape(
                chosen,
                Quat::IDENTITY,
                Collider::capsule_y(0.65, 0.28).raw.as_ref(),
                QueryFilter::default(),
                |_, _| {
                    any = true;
                    false
                },
            );
            assert!(!any);
        })
        .unwrap();
}

#[test]
fn production_falling_inside_closed_building_ends_explicitly_without_wreck_teleport() {
    let mut app = scene(Track::metropolis().unwrap());
    let (torso, _, _) = building(&mut app);
    let owner = owner(&mut app);
    let torso_entity = app
        .world_mut()
        .spawn((
            Transform::from_translation(torso),
            RigidBody::Fixed,
            Velocity::zero(),
            Debris(f32::INFINITY),
            Collider::ball(0.2),
            OwnedBody {
                owner,
                kind: BodyKind::Ragdoll,
            },
        ))
        .id();
    let wreck_pose = Transform::from_translation(torso + Vec3::X * 30.);
    let wreck = app
        .world_mut()
        .spawn((
            wreck_pose,
            Debris(f32::INFINITY),
            RigidBody::Fixed,
            Collider::cuboid(0.3, 0.4, 1.),
            OwnedBody {
                owner,
                kind: BodyKind::Wreck,
            },
        ))
        .id();
    app.world_mut().entity_mut(owner).insert(ColliderDisabled);
    {
        let mut r = app.world_mut().get_mut::<Rider>(owner).unwrap();
        r.crashed = 1.;
        r.immunity = 1000.;
        let mut rec = app.world_mut().get_mut::<Recovery>(owner).unwrap();
        rec.stage = RecoveryStage::Falling;
        rec.elapsed = 7.;
        rec.torso = Some(torso_entity);
        rec.parts = vec![torso_entity];
        rec.wreck = Some(wreck);
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    for _ in 0..250 {
        app.update();
    }
    assert_eq!(
        app.world().get::<Rider>(owner).unwrap().wasted,
        Some(rr_core::race::WasteCause::RecoveryBlocked)
    );
    assert_eq!(app.world().resource::<Race>().phase, Phase::Finished);
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), wreck_pose);
    assert!(app.world().get::<Recovery>(owner).unwrap().runner.is_none());
    assert_eq!(
        app.world()
            .get::<Transform>(torso_entity)
            .unwrap()
            .translation,
        torso
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyR);
    app.update();
    assert_eq!(app.world().get::<Rider>(owner).unwrap().wasted, None);
    assert_eq!(
        app.world().get::<Recovery>(owner).unwrap().stage,
        RecoveryStage::Riding
    );
    assert!(app.world().get_entity(wreck).is_err());
    assert!(app.world().get_entity(torso_entity).is_err());
}

#[test]
fn imported_hills_envelope_uses_local_terrain_roof_and_only_resident_ids() {
    let track = Track::hills().unwrap();
    let source = Track::hills_city_source_track();
    let origin = Track::hills_city_source_origin();
    let building = source
        .metropolis
        .as_ref()
        .unwrap()
        .buildings
        .iter()
        .min_by(|a, b| {
            let distance = |b: &rr_content::metropolis::Building| {
                b.shape
                    .vertices()
                    .map(|p| Vec2::from_array(p).distance(origin.xz()))
                    .fold(f32::INFINITY, f32::min)
            };
            distance(a).total_cmp(&distance(b))
        })
        .unwrap();
    let vertices: Vec<_> = building
        .shape
        .vertices()
        .map(|p| Vec2::from_array(p) - origin.xz())
        .collect();
    let xz = vertices.iter().sum::<Vec2>() / vertices.len() as f32;
    let roof = vertices
        .iter()
        .map(|p| track.terrain_height(p.x, p.y))
        .fold(f32::NEG_INFINITY, f32::max)
        + 0.12
        + building.height;
    let floor = track.terrain_height(xz.x, xz.y);
    let center = Vec3::new(xz.x, floor + 0.98, xz.y);
    let mut slice = crate::world_gen::hills::city_slice::CitySlice::default();
    assert!(
        !enclosed(&track, center, Some(&slice)),
        "a nonresident source building must not create a phantom blocker"
    );
    slice.source_building_ids.push(building.id.clone());
    assert!(enclosed(&track, center, Some(&slice)));
    assert!(
        !enclosed(&track, center.with_y(roof + 0.98), Some(&slice)),
        "real local roof remains a legal support"
    );
}

#[test]
fn settled_low_torso_can_reach_a_clear_nearby_standing_volume() {
    let mut app = scene(Track::default());
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(0.2, 1.1, 3.),
        Transform::from_xyz(20.4, 1.8, 0.),
    ));
    sync(&mut app);
    // The accepted torso has a16cm half-depth when prone. The conservative
    // query capsule must clear its verified floor contact before moving sideways.
    let torso = Vec3::new(20., 0.16, 0.);
    let chosen =
        placement(&mut app, torso).expect("floor contact must not reject every local route");
    assert!(chosen.x < torso.x - 0.3 && chosen.xz().distance(torso.xz()) <= 3.0001);
}

#[test]
fn low_torso_sweep_keeps_shared_support_and_wall_geometry_solid() {
    let mut app = scene(Track::default());
    let ground: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(app.world())
        .collect();
    for entity in ground {
        app.world_mut().despawn(entity);
    }
    // The same compound collider provides both floor support and the wall.
    // Excluding the support entity wholesale would incorrectly allow escape.
    app.world_mut().spawn((
        RigidBody::Fixed,
        world::Ground,
        Collider::compound(vec![
            (
                Vec3::new(0., -0.5, 0.),
                Quat::IDENTITY,
                Collider::cuboid(4., 0.5, 4.),
            ),
            (
                Vec3::new(0.4, 1., 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.2, 1., 3.),
            ),
        ]),
        Transform::from_xyz(20., 0., 0.),
    ));
    sync(&mut app);
    assert!(
        placement(&mut app, Vec3::new(20., 0.16, 0.)).is_none(),
        "initial wall overlap must remain blocked"
    );
}

fn actual_owned_placement(app: &mut App, torso: Vec3) -> Option<Vec3> {
    let owner = owner(app);
    let current_wreck = app.world().get::<Recovery>(owner).unwrap().wreck;
    app.world_mut()
        .run_system_once(
            move |ctx: ReadRapierContext, track: Res<Track>, owned: Query<(Entity, &OwnedBody)>| {
                let own_wreck = current_wreck.filter(|entity| {
                    owned
                        .get(*entity)
                        .is_ok_and(|(_, body)| body.owner == owner && body.kind == BodyKind::Wreck)
                });
                place(
                    &ctx.single().unwrap(),
                    &track,
                    torso,
                    Quat::IDENTITY,
                    owner,
                    None,
                    |entity| {
                        owned.get(entity).is_ok_and(|(_, body)| {
                            body.owner == owner && body.kind == BodyKind::Ragdoll
                        })
                    },
                    own_wreck,
                )
            },
        )
        .unwrap()
}
fn actual_prone_body(app: &mut App, torso: Vec3) -> Entity {
    let owner = owner(app);
    app.world_mut()
        .spawn((
            RigidBody::KinematicPositionBased,
            Collider::cuboid(0.25, 0.16, 0.6),
            Transform::from_translation(torso),
            OwnedBody {
                owner,
                kind: BodyKind::Ragdoll,
            },
        ))
        .id()
}
#[test]
fn actual_prone_shape_exits_below_wreck_before_rising_without_moving_it() {
    let mut app = scene(Track::default());
    let torso = Vec3::new(20., 0.169, 0.);
    let body = actual_prone_body(&mut app, torso);
    let wreck = app
        .world_mut()
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.45, 0.08, 1.),
            Transform::from_xyz(20., 0.48, 0.),
        ))
        .id();
    sync(&mut app);
    let before_body = *app.world().get::<Transform>(body).unwrap();
    let before_wreck = *app.world().get::<Transform>(wreck).unwrap();
    let chosen = actual_owned_placement(&mut app, torso)
        .expect("actual flat shape has a clear lateral egress below the phantom capsule overlap");
    assert!(chosen.xz().distance(torso.xz()) <= 3.0001);
    assert!(chosen.xz().distance(torso.xz()) > 0.6);
    assert_eq!(*app.world().get::<Transform>(body).unwrap(), before_body);
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), before_wreck);
}
#[test]
fn actual_prone_group_cannot_cross_shared_floor_walls_or_low_ceiling() {
    let mut app = scene(Track::default());
    let grounds: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(app.world())
        .collect();
    for ground in grounds {
        app.world_mut().despawn(ground);
    }
    let torso = Vec3::new(20., 0.16, 0.);
    actual_prone_body(&mut app, torso);
    app.world_mut().spawn((
        RigidBody::Fixed,
        world::Ground,
        Transform::from_xyz(20., 0., 0.),
        Collider::compound(vec![
            (
                Vec3::new(0., -0.5, 0.),
                Quat::IDENTITY,
                Collider::cuboid(4., 0.5, 4.),
            ),
            (
                Vec3::new(-0.5, 0.5, 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.1, 0.5, 1.1),
            ),
            (
                Vec3::new(0.5, 0.5, 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.1, 0.5, 1.1),
            ),
            (
                Vec3::new(0., 0.5, -1.),
                Quat::IDENTITY,
                Collider::cuboid(0.6, 0.5, 0.1),
            ),
            (
                Vec3::new(0., 0.5, 1.),
                Quat::IDENTITY,
                Collider::cuboid(0.6, 0.5, 0.1),
            ),
            (
                Vec3::new(0., 0.55, 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.6, 0.1, 1.1),
            ),
        ]),
    ));
    sync(&mut app);
    assert!(
        actual_owned_placement(&mut app, torso).is_none(),
        "the floor collider must not grant passage through its walls or ceiling"
    );
}

#[test]
fn actual_prone_group_cannot_escape_deep_initial_wall_penetration() {
    let mut app = scene(Track::default());
    let torso = Vec3::new(20., 0.169, 0.);
    actual_prone_body(&mut app, torso);
    // Centre/ray remain outside the wall; the actual25cm half-width overlaps
    // it15cm. A separating route must not erase this deep invalid placement.
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(0.2, 1., 3.),
        Transform::from_xyz(20.3, 1., 0.),
    ));
    sync(&mut app);
    assert!(actual_owned_placement(&mut app, torso).is_none());
}

#[test]
fn measured_rotated_foot_tangent_to_large_floor_has_a_valid_group_route() {
    let mut app = scene(Track::default());
    let owner = owner(&mut app);
    let half = crate::biomechanics::specs()[14].size * 0.5;
    // Captured from the real headless failure: GJK reported TOI0 with a noisy
    // upward normal despite a validated horizontal support-plane contact.
    app.world_mut().spawn((
        RigidBody::KinematicPositionBased,
        Collider::cuboid(half.x, half.y, half.z),
        Transform::from_xyz(317.92252, 0.15364353, 4.8078012).with_rotation(Quat::from_xyzw(
            0.9227441,
            -0.040046725,
            0.10036415,
            0.3699551,
        )),
        OwnedBody {
            owner,
            kind: BodyKind::Ragdoll,
        },
    ));
    // The same real failure also contained this wrist: intersection_test
    // reported floor contact while contact(prediction=.03) returned None.
    app.world_mut().spawn((
        RigidBody::KinematicPositionBased,
        crate::biomechanics::shape(crate::biomechanics::specs()[13]),
        Transform::from_xyz(318.1353, 0.053837176, 6.6856923).with_rotation(Quat::from_xyzw(
            -0.67944366,
            -0.34228066,
            0.20326093,
            0.6163483,
        )),
        OwnedBody {
            owner,
            kind: BodyKind::Ragdoll,
        },
    ));
    sync(&mut app);
    app.world_mut()
        .run_system_once(
            move |context: ReadRapierContext, owned: Query<&OwnedBody>| {
                let torso = Vec3::new(317.45743, 0.16945515, 6.2579384);
                let center = torso + Vec3::new(0.6000061, 0.81054485, 0.001262188);
                let own = |entity| {
                    owned
                        .get(entity)
                        .is_ok_and(|body| body.owner == owner && body.kind == BodyKind::Ragdoll)
                };
                let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    entity != owner && !own(entity)
                };
                assert!(actual_prone_escape(
                    &context.single().unwrap(),
                    torso,
                    center,
                    (torso.with_y(0.), Vec3::Y),
                    (center.with_y(0.), Vec3::Y),
                    &own,
                    None,
                    QueryFilter::default()
                        .exclude_sensors()
                        .predicate(&predicate)
                ));
            },
        )
        .unwrap();
}

#[test]
fn far_coordinate_precision_cannot_certify_a_shared_above_plane_wall() {
    let mut app = scene(Track::default());
    let grounds: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(app.world())
        .collect();
    for ground in grounds {
        app.world_mut().despawn(ground);
    }
    let torso = Vec3::new(1_000_000., 0.159, 0.);
    let owner = owner(&mut app);
    actual_prone_body(&mut app, torso);
    app.world_mut().spawn((
        RigidBody::Fixed,
        world::Ground,
        Transform::from_xyz(torso.x, 0., 0.),
        Collider::compound(vec![
            (
                Vec3::new(0., -0.5, 0.),
                Quat::IDENTITY,
                Collider::cuboid(4., 0.5, 4.),
            ),
            (
                Vec3::new(1., 0.05, 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.2, 0.05, 2.),
            ),
        ]),
    ));
    sync(&mut app);
    app.world_mut()
        .run_system_once(
            move |context: ReadRapierContext, owned: Query<&OwnedBody>| {
                let center = torso + Vec3::new(2., 0.821, 0.);
                let own = |entity| {
                    owned
                        .get(entity)
                        .is_ok_and(|body| body.owner == owner && body.kind == BodyKind::Ragdoll)
                };
                let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    entity != owner && !own(entity)
                };
                assert!(
                    !actual_prone_escape(
                        &context.single().unwrap(),
                        torso,
                        center,
                        (torso.with_y(0.), Vec3::Y),
                        (center.with_y(0.), Vec3::Y),
                        &own,
                        None,
                        QueryFilter::default()
                            .exclude_sensors()
                            .predicate(&predicate)
                    ),
                    "large position-dependent tolerance must not erase a real wall above support"
                );
            },
        )
        .unwrap();
}

fn separating_wreck_fixture(
    app: &mut App,
    metadata_owner: Entity,
    kind: BodyKind,
    obstruction: bool,
) -> Entity {
    let mut parts = vec![(
        Vec3::new(0., 0.433, 0.),
        Quat::from_rotation_z(0.25),
        Collider::cuboid(0.45, 0.08, 1.),
    )];
    if obstruction {
        parts.push((
            Vec3::new(0.8, 1., 0.),
            Quat::IDENTITY,
            Collider::cuboid(0.1, 1., 4.),
        ));
    }
    app.world_mut()
        .spawn((
            RigidBody::Dynamic,
            GravityScale(0.),
            LockedAxes::all(),
            Velocity::zero(),
            Collider::compound(parts),
            Transform::from_xyz(20., 0., 0.),
            OwnedBody {
                owner: metadata_owner,
                kind,
            },
        ))
        .id()
}
#[test]
fn verified_current_own_wreck_allows_only_separating_initial_overlap_exit() {
    let mut app = scene(Track::default());
    let torso = Vec3::new(20., 0.169, 0.);
    let owner = owner(&mut app);
    let body = actual_prone_body(&mut app, torso);
    let wreck = separating_wreck_fixture(&mut app, owner, BodyKind::Wreck, false);
    app.world_mut().get_mut::<Recovery>(owner).unwrap().wreck = Some(wreck);
    sync(&mut app);
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            let ctx = ctx.single().unwrap();
            let raw = |entity| {
                ctx.colliders
                    .entity2collider()
                    .get(&entity)
                    .and_then(|handle| ctx.colliders.colliders.get(*handle))
                    .unwrap()
            };
            let body = raw(body);
            let wreck = raw(wreck);
            let contact = bevy_rapier3d::parry::query::contact(
                body.position(),
                body.shape(),
                wreck.position(),
                wreck.shape(),
                0.03,
            )
            .unwrap()
            .unwrap();
            assert!(
                contact.dist < -0.04 && contact.dist > -0.05,
                "fixture must reproduce the real4.1cm overlap: {contact:?}"
            );
        })
        .unwrap();
    let before = *app.world().get::<Transform>(wreck).unwrap();
    let chosen = actual_owned_placement(&mut app, torso)
        .expect("outward route must clear own wreck before rising");
    assert!(chosen.x > torso.x + 0.6 && chosen.xz().distance(torso.xz()) <= 3.0001);
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), before);
}
#[test]
fn deep_overlap_exception_rejects_foreign_wrong_kind_and_stale_wreck_identity() {
    for case in 0..3 {
        let mut app = scene(Track::default());
        let torso = Vec3::new(20., 0.169, 0.);
        let owner = owner(&mut app);
        actual_prone_body(&mut app, torso);
        let metadata_owner = if case == 0 {
            app.world_mut().spawn_empty().id()
        } else {
            owner
        };
        let kind = if case == 1 {
            BodyKind::Runner
        } else {
            BodyKind::Wreck
        };
        let wreck = separating_wreck_fixture(&mut app, metadata_owner, kind, false);
        if case != 2 {
            app.world_mut().get_mut::<Recovery>(owner).unwrap().wreck = Some(wreck);
        }
        sync(&mut app);
        assert!(
            actual_owned_placement(&mut app, torso).is_none(),
            "wrong or stale wreck identity must keep the ordinary depth bound: {case}"
        );
    }
}
#[test]
fn own_wreck_egress_still_tests_later_features_of_the_same_collider() {
    let mut app = scene(Track::default());
    let torso = Vec3::new(20., 0.169, 0.);
    let owner = owner(&mut app);
    actual_prone_body(&mut app, torso);
    let wreck = separating_wreck_fixture(&mut app, owner, BodyKind::Wreck, true);
    app.world_mut().get_mut::<Recovery>(owner).unwrap().wreck = Some(wreck);
    sync(&mut app);
    assert!(
        actual_owned_placement(&mut app, torso).is_none(),
        "initial separating contact must not hide later wreck features"
    );
}

#[test]
fn failure_capture_is_bounded_and_success_removes_the_rejected_snapshot() {
    let mut world = World::new();
    let owner = world.spawn_empty().id();
    FAILURE_TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
    let oversized = "é".repeat(3000);
    for _ in 0..250 {
        trace_line(format_args!("{oversized}"));
    }
    // Capture buffers rather than emitting during any candidate check.
    FAILURE_TRACE.with(|trace| {
        let trace = trace.borrow();
        let lines = trace.as_ref().unwrap();
        assert_eq!(lines.len(), 192);
        assert!(lines.iter().all(|line| line.len() <= 4096));
    });
    finish_capture(owner, true);
    assert_eq!(REJECTED_TRACES.lock().unwrap()[&owner].len(), 192);
    FAILURE_TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
    finish_capture(owner, false);
    assert!(!REJECTED_TRACES.lock().unwrap().contains_key(&owner));
    assert!(FAILURE_TRACE.with(|trace| trace.borrow().is_none()));
}

/// Exact final rejected native Valley poses from seed25/Low case1. The road is
/// regenerated by its unchanged production ribbon, not replaced by a flat pad.
#[test]
fn captured_interlocked_valley_rig_is_blocked_without_teleport_or_rescue() {
    let snapshot: serde_json::Value =
        serde_json::from_str(include_str!("valley_snapshot.json")).unwrap();
    let vector = |value: &serde_json::Value| {
        Vec3::from_array(serde_json::from_value(value.clone()).unwrap())
    };
    let quaternion = |value: &serde_json::Value| {
        Quat::from_array(serde_json::from_value(value.clone()).unwrap())
    };
    let track = Track::from_json(include_str!("../../../content/tracks/valley.json")).unwrap();
    let station = snapshot["station"].as_f64().unwrap() as f32;
    let chunks = (track.length / 80.).ceil() as usize;
    let chunk = (station / track.length * chunks as f32).floor() as usize;
    let start = chunk as f32 * track.length / chunks as f32;
    let end = (chunk + 1) as f32 * track.length / chunks as f32;
    let (vertices, indices) = crate::environment::ribbon(&track, start, end, 2.5, 0., 0.02);
    let mut app = scene(track);
    let owner = owner(&mut app);
    app.world_mut().spawn((
        world::Ground,
        RigidBody::Fixed,
        Collider::trimesh(vertices, indices).unwrap(),
        Transform::IDENTITY,
    ));
    let mut parts = Vec::new();
    for part in snapshot["parts"].as_array().unwrap() {
        let shape = if part["kind"] == "cuboid" {
            let half = vector(&part["half_extents"]);
            Collider::cuboid(half.x, half.y, half.z)
        } else {
            Collider::capsule_y(
                part["half_segment"].as_f64().unwrap() as f32,
                part["radius"].as_f64().unwrap() as f32,
            )
        };
        parts.push(
            app.world_mut()
                .spawn((
                    RigidBody::Fixed,
                    Velocity::zero(),
                    Debris(f32::INFINITY),
                    shape,
                    Transform::from_translation(vector(&part["position"]))
                        .with_rotation(quaternion(&part["rotation"])),
                    OwnedBody {
                        owner,
                        kind: BodyKind::Ragdoll,
                    },
                ))
                .id(),
        );
    }
    let wreck_pose = Transform::from_translation(vector(&snapshot["wreck"]["position"]))
        .with_rotation(quaternion(&snapshot["wreck"]["rotation"]));
    let wreck = app
        .world_mut()
        .spawn((
            RigidBody::Dynamic,
            GravityScale(0.),
            LockedAxes::all(),
            Collider::compound(vec![(
                Vec3::Y * 0.85,
                Quat::IDENTITY,
                Collider::cuboid(0.22, 0.65, 1.12),
            )]),
            wreck_pose,
            OwnedBody {
                owner,
                kind: BodyKind::Wreck,
            },
        ))
        .id();
    sync(&mut app);
    let wreck_before = *app.world().get::<Transform>(wreck).unwrap();
    let torso = vector(&snapshot["torso"]);
    let rotation = quaternion(&snapshot["rotation"]);
    let query_parts = parts.clone();
    let placed = app
        .world_mut()
        .run_system_once(move |ctx: ReadRapierContext, track: Res<Track>| {
            place(
                &ctx.single().unwrap(),
                &track,
                torso,
                rotation,
                owner,
                None,
                |entity| query_parts.contains(&entity),
                Some(wreck),
            )
        })
        .unwrap();
    // The original positive expectation was disproven by the preserved exact
    // contact probe: different parts deeply overlap opposite wreck faces, so
    // strict whole-group separation must reject this interlocked snapshot.
    assert!(placed.is_none());
    app.world_mut().entity_mut(owner).insert(ColliderDisabled);
    {
        let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
        rider.progress = station;
        rider.immunity = 1000.;
        rider.crashed = 1.;
        let mut recovery = app.world_mut().get_mut::<Recovery>(owner).unwrap();
        recovery.stage = RecoveryStage::Falling;
        recovery.elapsed = 1.8;
        recovery.torso = Some(parts[5]);
        recovery.parts = parts.clone();
        recovery.wreck = Some(wreck);
    }
    for _ in 0..170 {
        app.update();
    }
    assert!(
        app.world().get::<Rider>(owner).unwrap().wasted.is_none(),
        "the existing3s grace must not fire early"
    );
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(
        app.world().get::<Rider>(owner).unwrap().wasted,
        Some(rr_core::race::WasteCause::RecoveryBlocked)
    );
    let recovery = app.world().get::<Recovery>(owner).unwrap();
    assert_eq!(recovery.rescues, 0);
    assert!(recovery.runner.is_none());
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), wreck_before);
    for (entity, part) in parts.iter().zip(snapshot["parts"].as_array().unwrap()) {
        assert_eq!(
            app.world().get::<Transform>(*entity).unwrap().translation,
            vector(&part["position"])
        );
    }
}

// Preserve the archived five-control source byte-for-byte as review evidence.
#[rustfmt::skip]
mod support_order_tests;

/// Query the real backend boxes against an actual inclined solid. The tall
/// torso and grounded foot deliberately differ from a standing-capsule centre.
fn support_relative_fixture(slope: f32) -> (App, Vec3, Entity, Vec<Entity>) {
    let mut app = scene(Track::default());
    let owner = owner(&mut app);
    let rotation = Quat::from_rotation_z(slope.atan());
    let surface = Vec3::new(20., 20., 0.);
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(8., 0.5, 8.),
        Transform::from_translation(surface - rotation * Vec3::Y * 0.5).with_rotation(rotation),
    ));
    let torso = surface + Vec3::Y * 1.3;
    let parts = [
        (
            surface + rotation * Vec3::Y * 0.09,
            Vec3::new(0.1, 0.06, 0.16),
        ),
        (torso, Vec3::new(0.25, 0.29, 0.16)),
    ]
    .into_iter()
    .map(|(position, half)| {
        app.world_mut()
            .spawn((
                RigidBody::KinematicPositionBased,
                Collider::cuboid(half.x, half.y, half.z),
                Transform::from_translation(position).with_rotation(rotation),
                OwnedBody {
                    owner,
                    kind: BodyKind::Ragdoll,
                },
            ))
            .id()
    })
    .collect();
    (app, torso, owner, parts)
}

fn support_relative_route_query(app: &mut App, torso: Vec3, owner: Entity, slope: f32) -> bool {
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext, owned: Query<&OwnedBody>| {
            let own = |entity| {
                owned
                    .get(entity)
                    .is_ok_and(|body| body.owner == owner && body.kind == BodyKind::Ragdoll)
            };
            let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                entity != owner && !own(entity)
            };
            let destination = Vec3::new(22., 20. + 2. * slope, 0.);
            let normal = Vec3::new(-slope, 1., 0.).normalize();
            actual_prone_escape(
                &ctx.single().unwrap(),
                torso,
                destination + Vec3::Y * 0.98,
                (Vec3::new(20., 20., 0.), normal),
                (destination, normal),
                &own,
                None,
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&predicate),
            )
        })
        .unwrap()
}

#[test]
fn actual_support_relative_route_preserves_tall_pose_on_real_up_and_down_slopes() {
    for slope in [-0.1, 0., 0.1] {
        let (mut app, torso, owner, parts) = support_relative_fixture(slope);
        sync(&mut app);
        let before: Vec<_> = parts
            .iter()
            .map(|entity| *app.world().get::<Transform>(*entity).unwrap())
            .collect();
        assert!(
            support_relative_route_query(&mut app, torso, owner, slope),
            "support-relative travel must keep the grounded foot above the solid incline"
        );
        for (entity, pose) in parts.iter().zip(before) {
            assert_eq!(
                *app.world().get::<Transform>(*entity).unwrap(),
                pose,
                "route admission must not move an authoritative body"
            );
        }
    }
}

#[test]
fn actual_support_relative_route_keeps_solid_wall_and_final_standing_volume_checks() {
    for slope in [-0.1, 0., 0.1] {
        let (mut app, torso, owner, _) = support_relative_fixture(slope);
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.1, 2., 2.),
            Transform::from_xyz(21., 21., 0.),
        ));
        sync(&mut app);
        assert!(
            !support_relative_route_query(&mut app, torso, owner, slope),
            "terrain-relative travel must still sweep the original shapes into the wall"
        );
    }
    let (mut app, torso, owner, _) = support_relative_fixture(0.);
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(4., 0.1, 4.),
        Transform::from_xyz(20., 21.8, 0.),
    ));
    sync(&mut app);
    assert!(
        support_relative_route_query(&mut app, torso, owner, 0.),
        "the captured tall pose fits under the ceiling without being lowered"
    );
    assert!(
        actual_owned_placement(&mut app, torso).is_none(),
        "a clear articulated route cannot bypass the independently blocked standing capsule"
    );
}

fn clearance_route_query(
    app: &mut App,
    torso: Vec3,
    owner: Entity,
    slope: f32,
    clearance: f32,
) -> bool {
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext, owned: Query<&OwnedBody>| {
            let own = |entity| {
                owned
                    .get(entity)
                    .is_ok_and(|body| body.owner == owner && body.kind == BodyKind::Ragdoll)
            };
            let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                entity != owner && !own(entity)
            };
            let destination = Vec3::new(22., 20. + 2. * slope, 0.);
            let normal = Vec3::new(-slope, 1., 0.).normalize();
            actual_prone_escape_clearance(
                &ctx.single().unwrap(),
                torso,
                destination + Vec3::Y * 0.98,
                (Vec3::new(20., 20., 0.), normal),
                (destination, normal),
                &own,
                None,
                clearance,
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&predicate),
            )
        })
        .unwrap()
}

#[test]
fn clearance_query_checks_real_planes_walls_and_low_ceiling_without_moving_parts() {
    for slope in [-0.1, 0., 0.1] {
        let (mut app, torso, owner, parts) = support_relative_fixture(slope);
        sync(&mut app);
        let before: Vec<_> = parts
            .iter()
            .map(|e| *app.world().get::<Transform>(*e).unwrap())
            .collect();
        assert!(clearance_route_query(&mut app, torso, owner, slope, 0.05));
        for (entity, pose) in parts.iter().zip(before) {
            assert_eq!(*app.world().get::<Transform>(*entity).unwrap(), pose);
        }
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.1, 2., 2.),
            Transform::from_xyz(21., 21., 0.),
        ));
        sync(&mut app);
        assert!(!clearance_route_query(&mut app, torso, owner, slope, 0.05));
    }
    let (mut app, torso, owner, _) = support_relative_fixture(0.);
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(4., 0.1, 4.),
        Transform::from_xyz(20., 21.71, 0.),
    ));
    sync(&mut app);
    assert!(support_relative_route_query(&mut app, torso, owner, 0.));
    assert!(!clearance_route_query(&mut app, torso, owner, 0., 0.05));
    assert!(
        support_relative_route_query(&mut app, torso, owner, 0.),
        "failed alternative must not change the original query path or bodies"
    );
}

mod temporary_npc_tests;
