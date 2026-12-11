//! Actual-backend geometry controls; CollisionOnly freezes known test premises.
//! Existing integrating fast-hit, both-rig and HILLS03 controls remain required.
use super::*;
use crate::recovery::{BodyKind, OwnedBody};
use bevy::ecs::system::RunSystemOnce;

fn art() -> Art {
    Art {
        props: None,
        models: None,
        cube: default(),
        sphere: default(),
        wheel: default(),
        dark: default(),
        metal: default(),
        white: default(),
        colors: vec![default(); 15],
        helmets: vec![default(); 15],
        bike_colors: vec![default(); 15],
    }
}
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
    ))
    .insert_resource(Time::<Fixed>::from_hz(60.))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / 60.),
    ))
    .insert_resource(TimestepMode::Fixed {
        dt: 1. / 60.,
        substeps: 3,
    })
    .insert_resource(Track::default())
    .insert_resource(crate::game::Race::default())
    .insert_resource(art())
    .add_systems(
        FixedUpdate,
        (|mut c: Query<&mut RapierConfiguration>| {
            for mut c in &mut c {
                c.simulation_mode = SimulationMode::CollisionOnly;
            }
        })
        .after(PhysicsSet::SyncBackend)
        .before(PhysicsSet::StepSimulation),
    );
    app.update();
    app
}
fn cow(app: &mut App) -> Entity {
    app.world_mut()
        .run_system_once(|mut commands: Commands, art: Res<Art>| {
            let entity = spawn_cow(&mut commands, &art, Vec3::ZERO, Quat::IDENTITY);
            commands.entity(entity).insert((
                RigidBody::KinematicPositionBased,
                ActiveCollisionTypes::all(),
                crate::world_gen::hills::wildlife::CrossingCow,
            ));
            entity
        })
        .unwrap()
}
fn sync(app: &mut App) {
    for _ in 0..3 {
        app.update();
    }
}
fn check(app: &mut App, cow: Entity, next: Transform) -> Result<bool, &'static str> {
    app.world_mut()
        .run_system_once(move |q: Queries| {
            let ctx = q.context.single().map_err(|_| "context absent")?;
            q.allowed(
                &ctx,
                cow,
                &next,
                &BTreeMap::from([(cow, next)]),
                &q.candidates()?,
                1. / 60.,
            )
        })
        .unwrap()
}
fn corpse(app: &mut App, position: Vec3) -> (Entity, Entity) {
    let owner = app
        .world_mut()
        .spawn((
            crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id();
    let part = app
        .world_mut()
        .spawn((
            RigidBody::Dynamic,
            Collider::cuboid(0.1, 0.1, 0.1),
            Transform::from_translation(position),
            Velocity::zero(),
            OwnedBody {
                owner,
                kind: BodyKind::Ragdoll,
            },
        ))
        .id();
    app.world_mut()
        .get_mut::<crate::npc::Npc>(owner)
        .unwrap()
        .parts = vec![part];
    (owner, part)
}

#[test]
fn actual_prediction_band_stops_cow_before_sweeping_into_current_owned_corpse() {
    let mut app = app();
    let cow = cow(&mut app);
    let (_, part) = corpse(&mut app, Vec3::new(1.24, 0.9, 0.));
    sync(&mut app);
    // Original gap .04; next full volume gap .01, within actual default .02
    // prediction even without overlap. No invented query distance is used.
    assert_eq!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
        Ok(false)
    );
    assert!(app.world().get::<ColliderDisabled>(cow).is_none());
    assert!(app.world().get::<RigidBodyDisabled>(cow).is_none());
    app.world_mut().entity_mut(part).insert(ColliderDisabled);
    sync(&mut app);
    assert_eq!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
        Ok(true)
    );
}

#[test]
fn original_total_source_speed_boundary_keeps_fast_solid_bikes_crashable() {
    for (velocity, expected) in [
        (Vec3::new(3., 4., 0.), true),
        (Vec3::X * 5., true),
        (Vec3::ZERO, false),
    ] {
        let mut app = app();
        let cow = cow(&mut app);
        let mut rider = crate::game::Rider::new(0);
        rider.motion_velocity = velocity;
        app.world_mut()
            .spawn((
                rider,
                crate::recovery::bike_body(),
                Transform::from_xyz(0., 0.7, 0.),
                Velocity::zero(),
            ))
            .insert(RigidBody::Dynamic);
        sync(&mut app);
        assert_eq!(
            check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
            Ok(expected)
        );
    }
    let mut rider = crate::game::Rider::new(0);
    rider.motion_velocity = Vec3::X * 20.;
    let bike = crate::vehicle::BikeState::default();
    assert_eq!(
        crate::npc::rider_impact_velocity(Some(&rider), Some(&bike)),
        Some(Vec3::ZERO),
        "measured BikeState priority unchanged; do not swap to relative normal or Rider display speed"
    );
}

#[test]
fn current_full_rotation_sees_an_intermediate_corner_missed_by_both_endpoints() {
    let mut app = app();
    let cow = cow(&mut app);
    corpse(&mut app, Vec3::new(0.75, 0.9, -0.75));
    sync(&mut app);
    let next = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
    app.world_mut()
        .run_system_once(move |q: Queries| {
            let ctx = q.context.single().unwrap();
            let c = collider(&ctx, cow).unwrap();
            for pose in [*c.position(), Pose::from_parts(Vec3::ZERO, next.rotation)] {
                let owner = q.owned.iter().next().unwrap().0;
                let other = collider(&ctx, owner).unwrap();
                assert!(
                    !bevy_rapier3d::parry::query::intersection_test(
                        &pose,
                        c.shape(),
                        other.position(),
                        other.shape()
                    )
                    .unwrap()
                    .intersecting
                );
            }
        })
        .unwrap();
    assert_eq!(check(&mut app, cow, next), Ok(false));
}

#[test]
fn unexpected_shape_or_current_backend_absence_fail_closed_and_unknown_owner_cannot_be_admitted() {
    let mut app = app();
    let cow = cow(&mut app);
    assert!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)).is_err(),
        "no startup clearance before actual backend sync"
    );
    let (owner, part) = corpse(&mut app, Vec3::new(1.24, 0.9, 0.));
    sync(&mut app);
    app.world_mut()
        .get_mut::<crate::npc::Npc>(owner)
        .unwrap()
        .parts
        .clear();
    assert!(check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)).is_err());
    app.world_mut().entity_mut(part).insert(ColliderDisabled);
    app.world_mut().entity_mut(cow).insert(Collider::ball(0.5));
    sync(&mut app);
    assert!(check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)).is_err());
}

#[test]
fn held_patrol_phase_resumes_from_the_same_authored_step_without_backlog() {
    let path = Patrol {
        center: Vec3::ZERO,
        axis: Vec3::X,
        extent: 24.,
        speed: 0.88,
        phase: 0.74,
        one_way: false,
    };
    let track = Track::default();
    let initial = cow_target(&path, &track, None, 3.);
    let mut held = path;
    let mut elapsed = 3.;
    for _ in 0..600 {
        elapsed += 1. / 60.;
        held.phase = held_phase(&held, 1. / 60.).unwrap();
    }
    let same = cow_target(&held, &track, None, elapsed);
    assert!(
        same.translation.distance(initial.translation) < 0.001,
        "f32 accumulation only; no ten-second catch-up displacement"
    );
    let resumed = cow_target(&held, &track, None, elapsed + 1. / 60.);
    assert!(
        (resumed.translation - same.translation)
            .dot(held.axis)
            .abs()
            < 0.02
    );
    assert!(held_phase(&held, f32::NAN).is_none());
    let old = held.phase;
    assert_eq!(held_phase(&held, 0.), Some(old));
}

#[test]
fn unobstructed_real_crossing_factory_keeps_all_forty_roots_and_old_support_pose_bits() {
    let mut app = app();
    app.insert_resource(Track::hills().unwrap());
    app.world_mut()
        .run_system_once(|mut commands: Commands, art: Res<Art>, track: Res<Track>| {
            crate::world_gen::hills::wildlife::spawn_crossing_cattle(&mut commands, &art, &track);
        })
        .unwrap();
    app.world_mut()
        .run_system_once(
            |track: Res<Track>,
             roots: Query<
                (&Patrol, &crate::world_gen::hills::wildlife::CrossingGround),
                With<crate::world_gen::hills::wildlife::CrossingCow>,
            >| {
                assert_eq!(roots.iter().count(), 40);
                for (path, ground) in &roots {
                    for elapsed in [0., 3., 10., 18., 40.] {
                        // Frozen original update expression is the independent bit control.
                        let phase =
                            (elapsed * path.speed / path.extent + path.phase).rem_euclid(4.0);
                        let f = if path.one_way {
                            phase.rem_euclid(2.0) - 1.0
                        } else if phase < 2.0 {
                            phase - 1.0
                        } else {
                            3.0 - phase
                        };
                        let p = path.center + path.axis * f * path.extent;
                        let expected = Transform::from_translation(p.with_y(ground.at(f) + 0.015))
                            .with_rotation(crate::world_gen::hills::wildlife::cattle_heading(
                                path.axis
                                    * if path.one_way || phase < 2.0 {
                                        1.0
                                    } else {
                                        -1.0
                                    },
                            ));
                        assert_eq!(cow_target(path, &track, Some(ground), elapsed), expected);
                    }
                }
            },
        )
        .unwrap();
}

#[test]
fn actual_patrol_holds_its_clock_then_resumes_one_step_after_physical_obstacle_removal() {
    let mut app = app();
    let cow = cow(&mut app);
    let path = Patrol {
        center: Vec3::ZERO,
        axis: Vec3::X,
        extent: 24.,
        speed: 0.88,
        phase: 1.,
        one_way: false,
    };
    let initial = cow_target(&path, app.world().resource::<Track>(), None, 0.);
    app.world_mut().entity_mut(cow).insert((path, initial));
    let (npc, part) = corpse(&mut app, initial.translation + Vec3::new(1.24, 0.9, 0.));
    app.world_mut().resource_mut::<crate::game::Race>().phase = crate::game::Phase::Racing;
    app.add_systems(
        FixedUpdate,
        (
            (|time: Res<Time<Fixed>>, mut race: ResMut<crate::game::Race>| {
                if race.phase == crate::game::Phase::Racing {
                    race.elapsed += time.delta_secs();
                }
            }),
            patrol,
        )
            .chain()
            .before(PhysicsSet::SyncBackend),
    );
    for _ in 0..180 {
        app.update();
    }
    let held = *app.world().get::<Transform>(cow).unwrap();
    assert!(
        held.translation.x >= 0. && held.translation.x < 0.06,
        "actual controller must stop before contact, not jump through the body"
    );
    let elapsed = app.world().resource::<crate::game::Race>().elapsed;
    let phase = app.world().get::<Patrol>(cow).unwrap().phase;
    app.world_mut().resource_mut::<crate::game::Race>().phase = crate::game::Phase::Paused;
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(app.world().resource::<crate::game::Race>().elapsed, elapsed);
    assert_eq!(app.world().get::<Patrol>(cow).unwrap().phase, phase);
    assert_eq!(*app.world().get::<Transform>(cow).unwrap(), held);
    // Test obstacle removal is explicit. It is not a claim of NPC expiry;
    // existing grace/lifecycle controls separately execute production retirement.
    app.world_mut().despawn(part);
    app.world_mut().despawn(npc);
    app.world_mut().resource_mut::<crate::game::Race>().phase = crate::game::Phase::Racing;
    for _ in 0..30 {
        app.update();
    }
    let moved = app.world().get::<Transform>(cow).unwrap().translation.x - held.translation.x;
    assert!(
        moved > 0.2 && moved < 0.6,
        "half-second resumption, never three-second catch-up"
    );
}

#[test]
fn real_peer_kinematic_future_is_checked_even_when_its_current_velocity_is_zero() {
    let mut app = app();
    let a = cow(&mut app);
    let b = cow(&mut app);
    app.world_mut()
        .entity_mut(b)
        .insert(Transform::from_xyz(2.28, 0., 0.));
    sync(&mut app);
    app.world_mut()
        .run_system_once(move |q: Queries| {
            let ctx = q.context.single().unwrap();
            let body = collider(&ctx, b)
                .unwrap()
                .parent()
                .and_then(|h| ctx.rigidbody_set.bodies.get(h))
                .unwrap();
            assert_eq!(body.linvel(), Vec3::ZERO);
            let next = Transform::from_xyz(0.03, 0., 0.);
            let stationary = BTreeMap::from([(a, next), (b, Transform::from_xyz(2.28, 0., 0.))]);
            assert_eq!(
                q.allowed(
                    &ctx,
                    a,
                    &next,
                    &stationary,
                    &q.candidates().unwrap(),
                    1. / 60.
                ),
                Ok(true)
            );
            let moving = BTreeMap::from([(a, next), (b, Transform::from_xyz(2.24, 0., 0.))]);
            assert_eq!(
                q.allowed(&ctx, a, &next, &moving, &q.candidates().unwrap(), 1. / 60.),
                Ok(false)
            );
        })
        .unwrap();
}

#[test]
fn sdk_negative_w_half_turns_and_offset_com_velocities_match_bit_for_bit() {
    for (start, end) in [
        (170_f32.to_radians(), -170_f32.to_radians()),
        (0., std::f32::consts::PI),
        (0., -std::f32::consts::PI),
        (0., std::f32::consts::PI.next_down()),
        (0., std::f32::consts::PI.next_up()),
    ] {
        let mut app = app();
        // Deliberately nonzero XYZ COM and actual collider-parent offset. This
        // synthetic SDK math fixture changes no production factory definition.
        let body = app
            .world_mut()
            .spawn((
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::new(0.4, 0.9, -0.2),
                    Quat::IDENTITY,
                    Collider::cuboid(0.3, 0.2, 0.5),
                )]),
                Transform::from_xyz(12., 3., -7.).with_rotation(Quat::from_rotation_y(start)),
            ))
            .id();
        sync(&mut app);
        app.world_mut().run_system_once(move |q: Queries| {
            let ctx=q.context.single().unwrap();let c=collider(&ctx,body).unwrap();let b=c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).unwrap();
            assert_ne!(b.local_center_of_mass(),Vec3::ZERO);
            let target_rotation = if start == 170_f32.to_radians() {
                // Select a definite negative-w SDK error from the actual
                // synchronized root representation, not an assumed sign after
                // GlobalTransform decomposition.
                Quat::from_rotation_y(-340_f32.to_radians()) * b.position().rotation
            } else { Quat::from_rotation_y(end) };
            let next=Pose::from_parts(Vec3::new(12.03,3.01,-6.98),target_rotation);
            if start == 170_f32.to_radians() { assert!((next.rotation*b.position().rotation.inverse()).w < 0.); }
            for n in [3,4] {
                let dt=(1./60.)/n as f32;
                let actual=target_motion(c,b,next,dt).unwrap();
                let expected=RigidBodyPosition{position:*b.position(),next_position:next}.interpolate_velocity(1./dt,b.local_center_of_mass());
                assert_eq!(actual.linvel.to_array().map(f32::to_bits),expected.linvel.to_array().map(f32::to_bits));
                assert_eq!(actual.angvel.to_array().map(f32::to_bits),expected.angvel.to_array().map(f32::to_bits));
                let exact=next * *c.position_wrt_parent().unwrap();
                assert_eq!(stationary_at(target_collider_pose(c,next).unwrap()).unwrap().start,exact);
                if start==170_f32.to_radians() {assert!(expected.angvel.length()*dt>std::f32::consts::PI,"control must exercise SDK's negative-w long arc, not silently shortest-slerp");}
            }
        }).unwrap();
    }
}

#[test]
fn actual_three_and_four_substep_timing_sees_relative_contact_that_smoothed_full_tick_misses() {
    for n in [3, 4] {
        let mut app = app();
        app.insert_resource(TimestepMode::Fixed {
            dt: 1. / 60.,
            substeps: n,
        });
        let cow = cow(&mut app);
        let (_, part) = corpse(&mut app, Vec3::new(1.268, 0.9, 0.57));
        app.world_mut()
            .entity_mut(part)
            .insert(Velocity::linear(Vec3::new(-10., 0., 10.)));
        sync(&mut app);
        app.world_mut()
            .run_system_once(move |q: Queries| {
                let ctx = q.context.single().unwrap();
                let a = collider(&ctx, cow).unwrap();
                let b = collider(&ctx, part).unwrap();
                let ba = a
                    .parent()
                    .and_then(|h| ctx.rigidbody_set.bodies.get(h))
                    .unwrap();
                let bb = b
                    .parent()
                    .and_then(|h| ctx.rigidbody_set.bodies.get(h))
                    .unwrap();
                assert_eq!(bb.linvel(), Vec3::new(-10., 0., 10.));
                let next = Transform::from_xyz(0.88 / 60., 0., 0.);
                let root = Pose::from_parts(next.translation, next.rotation);
                let band = ctx.simulation.integration_parameters.prediction_distance()
                    + a.contact_skin()
                    + b.contact_skin();
                let envelope = prediction_envelope(a.shape(), band).unwrap();
                // Retain the previous guard's two alternatives as a RED control:
                // same actual shapes/motion, but uniformly smoothed over full dt.
                let old = target_motion(a, ba, root, 1. / 60.).unwrap();
                assert!(
                    !segment_blocked(
                        &old,
                        envelope.as_ref(),
                        &stationary(b).unwrap(),
                        b.shape(),
                        1. / 60.
                    )
                    .unwrap()
                );
                assert!(
                    !segment_blocked(
                        &old,
                        envelope.as_ref(),
                        &twist_motion(b, bb).unwrap(),
                        b.shape(),
                        1. / 60.
                    )
                    .unwrap()
                );
                assert_eq!(
                    q.allowed(
                        &ctx,
                        cow,
                        &next,
                        &BTreeMap::from([(cow, next)]),
                        &q.candidates().unwrap(),
                        1. / 60.
                    ),
                    Ok(false)
                );
            })
            .unwrap();
    }
}

#[test]
fn actual_non_solving_solid_pair_still_generates_contacts_and_blocks_crossing_motion() {
    let mut app = app();
    let cow = cow(&mut app);
    let (_, part) = corpse(&mut app, Vec3::new(1.15, 0.9, 0.));
    app.world_mut()
        .entity_mut(part)
        .insert(SolverGroups::new(Group::GROUP_1, Group::empty()));
    let mut cursor = bevy::ecs::message::MessageCursor::<CollisionEvent>::default();
    let mut started = false;
    for _ in 0..3 {
        app.update();
        started|=cursor.read(app.world().resource::<Messages<CollisionEvent>>()).any(|e| matches!(e,CollisionEvent::Started(a,b,_) if (*a==cow&&*b==part)||(*a==part&&*b==cow)));
    }
    assert!(
        started,
        "actual SDK solid pair must emit contact start despite non-solving groups"
    );
    app.world_mut()
        .run_system_once(move |q: Queries| {
            let ctx = q.context.single().unwrap();
            let a = collider(&ctx, cow).unwrap();
            let b = collider(&ctx, part).unwrap();
            assert!(!a.solver_groups().test(b.solver_groups()));
            let pair = ctx.contact_pair(cow, part).unwrap();
            assert!(pair.has_any_active_contact());
            assert!(
                pair.manifolds().all(|m| !m.solver_flags().contains(
                    bevy_rapier3d::rapier::geometry::SolverFlags::COMPUTE_RIGID_IMPULSES
                ))
            );
        })
        .unwrap();
    assert_eq!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
        Ok(false)
    );
}

#[test]
fn unsupported_soft_prediction_is_not_called_clear_even_for_disjoint_current_bounds() {
    let mut app = app();
    let cow = cow(&mut app);
    let (_, part) = corpse(&mut app, Vec3::new(1000., 0.9, 1000.));
    app.world_mut().entity_mut(part).insert(SoftCcd {
        prediction: 0.2,
        ..default()
    });
    sync(&mut app);
    assert_eq!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
        Err("unsupported soft prediction/deformable pair")
    );
}

#[test]
fn legacy_non_cow_patrol_needs_no_clock_resource_and_missing_cow_clock_stays_held() {
    let mut world = World::new();
    world.insert_resource(
        Track::from_json(include_str!("../../../content/tracks/city5300.json")).unwrap(),
    );
    world.insert_resource(crate::game::Race {
        phase: crate::game::Phase::Racing,
        elapsed: 0.25,
        ..default()
    });
    let p = Patrol {
        center: Vec3::ZERO,
        axis: Vec3::X,
        extent: 12.,
        speed: 1.2,
        phase: 1.,
        one_way: false,
    };
    let walker = world.spawn((p, Transform::from_xyz(0., 5., 0.))).id();
    world.run_system_once(patrol).unwrap();
    let actual = world.get::<Transform>(walker).unwrap();
    let track = world.resource::<Track>();
    assert_eq!(
        actual.translation.y,
        track.terrain_height(actual.translation.x, actual.translation.z)
            + if track.earthworks.is_some() {
                0.04
            } else {
                0.2
            }
    );
    assert!(
        !world.contains_resource::<Time<Fixed>>() && !world.contains_resource::<TimestepMode>()
    );
    let initial = Transform::from_xyz(3., 4., 5.);
    let cow = world
        .spawn((
            crate::world_gen::hills::wildlife::CrossingCow,
            Patrol {
                center: Vec3::ZERO,
                axis: Vec3::X,
                extent: 24.,
                speed: 0.88,
                phase: 1.,
                one_way: false,
            },
            initial,
        ))
        .id();
    world.run_system_once(patrol).unwrap();
    assert_eq!(*world.get::<Transform>(cow).unwrap(), initial);
    assert_eq!(world.get::<Patrol>(cow).unwrap().phase, 1.);
    assert!(FrameClock::from_mode(None, 1. / 60.).is_err());
    assert!(
        FrameClock::from_mode(
            Some(&TimestepMode::Fixed {
                dt: 1. / 60.,
                substeps: 0
            }),
            1. / 60.
        )
        .is_err()
    );
    assert!(
        FrameClock::from_mode(
            Some(&TimestepMode::Fixed {
                dt: 1. / 60.,
                substeps: 4
            }),
            1. / 30.
        )
        .is_err()
    );
}

#[test]
fn enabled_peer_must_keep_its_exact_root_and_position_based_kinematic_policy() {
    let mut app = app();
    let a = cow(&mut app);
    let b = cow(&mut app);
    app.world_mut()
        .entity_mut(b)
        .insert((RigidBody::Dynamic, Transform::from_xyz(2.28, 0., 0.)));
    sync(&mut app);
    app.world_mut()
        .run_system_once(move |q: Queries| {
            let ctx = q.context.single().unwrap();
            let next = Transform::from_xyz(0.03, 0., 0.);
            assert_eq!(
                q.allowed(
                    &ctx,
                    a,
                    &next,
                    &BTreeMap::from([(a, next), (b, Transform::from_xyz(2.24, 0., 0.))]),
                    &q.candidates().unwrap(),
                    1. / 60.
                ),
                Err("peer cow full root/kinematic policy mismatch")
            );
        })
        .unwrap();
}

#[test]
fn target_input_matches_actual_sync_backend_quaternion_representation_at_half_turns() {
    for angle in [
        std::f32::consts::PI,
        -std::f32::consts::PI,
        std::f32::consts::PI.next_down(),
        std::f32::consts::PI.next_up(),
    ] {
        let mut app = app();
        let cow = cow(&mut app);
        sync(&mut app);
        let target =
            Transform::from_xyz(0.03, 0.01, 0.02).with_rotation(Quat::from_rotation_y(angle));
        // One genuine ECS kinematic target update through installed SyncBackend,
        // not a direct write to any raw body/velocity/contact state.
        app.world_mut().entity_mut(cow).insert(target);
        app.update();
        app.world_mut()
            .run_system_once(move |q: Queries| {
                let ctx = q.context.single().unwrap();
                let c = collider(&ctx, cow).unwrap();
                let b = c
                    .parent()
                    .and_then(|h| ctx.rigidbody_set.bodies.get(h))
                    .unwrap();
                let expected = adapter_root_target(&target).unwrap();
                assert_eq!(
                    b.next_position().translation.to_array().map(f32::to_bits),
                    expected.translation.to_array().map(f32::to_bits)
                );
                assert_eq!(
                    b.next_position().rotation.to_array().map(f32::to_bits),
                    expected.rotation.to_array().map(f32::to_bits)
                );
            })
            .unwrap();
    }
}

#[test]
fn unsupported_parented_crossing_root_is_not_forecast_as_if_local_pose_were_world_pose() {
    let mut app = app();
    let cow = cow(&mut app);
    let parent = app.world_mut().spawn(Transform::from_xyz(5., 0., 0.)).id();
    app.world_mut().entity_mut(parent).add_child(cow);
    sync(&mut app);
    assert_eq!(
        check(&mut app, cow, Transform::from_xyz(0.03, 0., 0.)),
        Err("parented crossing root requires unsupported hierarchy forecast")
    );
}
