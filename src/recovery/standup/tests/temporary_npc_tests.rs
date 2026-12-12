//! Synthetic frozen geometry/lifetime controls. Real factory bodies, backend
//! queries and NPC retirement are used; CollisionOnly deliberately isolates
//! navigation from integration, and does not claim native settling or remount.
use super::*;

fn collision_only(mut configurations: Query<&mut RapierConfiguration>) {
    for mut configuration in &mut configurations {
        configuration.simulation_mode = SimulationMode::CollisionOnly;
    }
}

fn temporary_blocker_scene(bounded_npc: bool) -> (App, Entity, Entity, Vec<Entity>, Entity) {
    let mut app = scene(Track::default());
    app.add_systems(
        FixedUpdate,
        collision_only
            .after(PhysicsSet::SyncBackend)
            .before(PhysicsSet::StepSimulation),
    );
    let owner = owner(&mut app);
    let torso = app
        .world_mut()
        .spawn((
            Transform::from_xyz(0., 0.9, 0.),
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
    let wreck = app
        .world_mut()
        .spawn((
            Transform::from_xyz(30., 0.5, 0.),
            RigidBody::Fixed,
            Collider::cuboid(0.3, 0.4, 1.),
            Debris(f32::INFINITY),
            OwnedBody {
                owner,
                kind: BodyKind::Wreck,
            },
        ))
        .id();
    let blocker_owner = app
        .world_mut()
        .spawn((Transform::IDENTITY, Visibility::Hidden))
        .id();
    let parts = app
        .world_mut()
        .run_system_once(move |mut commands: Commands| {
            crate::npc::cow_ragdoll_physical(
                &mut commands,
                blocker_owner,
                &Transform::IDENTITY,
                Vec3::ZERO,
                None,
            )
        })
        .unwrap();
    assert_eq!(parts.len(), 10, "use the real unchanged Cow factory");
    if bounded_npc {
        let mut npc = crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY);
        npc.parts = parts.clone();
        app.world_mut().entity_mut(blocker_owner).insert(npc);
    }
    app.world_mut().entity_mut(owner).insert(ColliderDisabled);
    {
        let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
        rider.crashed = 1.;
        rider.immunity = 1000.;
    }
    {
        let mut recovery = app.world_mut().get_mut::<Recovery>(owner).unwrap();
        recovery.stage = RecoveryStage::Falling;
        recovery.elapsed = 7.;
        recovery.torso = Some(torso);
        recovery.parts = vec![torso];
        recovery.wreck = Some(wreck);
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    (app, owner, blocker_owner, parts, wreck)
}

fn observation_and_witness(app: &mut App, owner: Entity) -> (bool, usize, Option<(Entity, f32)>) {
    app.world_mut()
        .run_system_once(
            move |context: ReadRapierContext,
                  track: Res<Track>,
                  recoveries: Query<&Recovery>,
                  owned: Query<&OwnedBody>,
                  npcs: Query<&crate::npc::Npc>| {
                let recovery = recoveries.get(owner).unwrap();
                let context = context.single().unwrap();
                let result = place_observed(
                    &context,
                    &track,
                    Vec3::new(0., 0.9, 0.),
                    Quat::IDENTITY,
                    owner,
                    None,
                    |entity| {
                        recovery.parts.contains(&entity)
                            && owned.get(entity).is_ok_and(|part| {
                                part.owner == owner && part.kind == BodyKind::Ragdoll
                            })
                    },
                    recovery.wreck,
                );
                assert!(
                    result.center.is_none(),
                    "precondition: real blocked placement"
                );
                let witness =
                    crate::recovery::temporary_standup_witness(&context, &result, &owned, &npcs);
                (result.reliable, result.rejected.len(), witness)
            },
        )
        .unwrap()
}

#[test]
fn real_temporary_cow_parts_wait_past_three_seconds_then_retire_before_same_admission() {
    let (mut app, owner, npc, parts, wreck) = temporary_blocker_scene(true);
    let wreck_pose = *app.world().get::<Transform>(wreck).unwrap();
    for _ in 0..30 {
        app.update();
    }
    let (reliable, rejected, witness) = observation_and_witness(&mut app, owner);
    assert!(reliable && rejected > 0);
    assert_eq!(witness.unwrap().0, npc);
    let deadline = app
        .world()
        .get::<Recovery>(owner)
        .unwrap()
        .temporary_standup
        .deadline()
        .unwrap();
    for _ in 0..210 {
        app.update();
    }
    let recovery = app.world().get::<Recovery>(owner).unwrap();
    assert_eq!(recovery.stage, RecoveryStage::Falling);
    assert_eq!(recovery.temporary_standup_npc, Some(npc));
    assert_eq!(recovery.temporary_standup.deadline(), Some(deadline));
    assert!(app.world().get::<Rider>(owner).unwrap().wasted.is_none());
    assert!(
        parts
            .iter()
            .all(|part| app.world().get_entity(*part).is_ok())
    );
    // Pause the SAME real systems; neither corpse lifetime nor recovery clock
    // may age, nor may the fixed one-shot deadline refresh.
    let elapsed = recovery.elapsed;
    let npc_elapsed = app.world().get::<crate::npc::Npc>(npc).unwrap().elapsed;
    app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(app.world().get::<Recovery>(owner).unwrap().elapsed, elapsed);
    assert_eq!(
        app.world().get::<crate::npc::Npc>(npc).unwrap().elapsed,
        npc_elapsed
    );
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    let mut admitted = false;
    for _ in 0..1000 {
        app.update();
        let recovery = app.world().get::<Recovery>(owner).unwrap();
        if recovery.stage == RecoveryStage::GettingUp {
            assert!(
                parts
                    .iter()
                    .all(|part| app.world().get_entity(*part).is_err()),
                "no admission before actual retirement"
            );
            assert!(
                app.world()
                    .get::<crate::npc::Npc>(npc)
                    .unwrap()
                    .retired_awaiting_clear
            );
            assert!(recovery.temporary_standup.deadline().is_none());
            admitted = true;
            break;
        }
        assert!(app.world().get::<Rider>(owner).unwrap().wasted.is_none());
    }
    assert!(
        admitted,
        "same full standing/route queries must admit after expiry"
    );
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), wreck_pose);
}

#[test]
fn identical_real_foreign_ragdoll_without_current_npc_membership_keeps_three_second_terminal() {
    let (mut app, owner, _, _, wreck) = temporary_blocker_scene(false);
    let wreck_pose = *app.world().get::<Transform>(wreck).unwrap();
    for _ in 0..30 {
        app.update();
    }
    let (reliable, rejected, witness) = observation_and_witness(&mut app, owner);
    assert!(reliable && rejected > 0);
    assert!(witness.is_none());
    for _ in 0..220 {
        app.update();
    }
    let recovery = app.world().get::<Recovery>(owner).unwrap();
    assert!(recovery.temporary_standup.deadline().is_none());
    assert!(recovery.runner.is_none());
    assert_eq!(
        app.world().get::<Rider>(owner).unwrap().wasted,
        Some(rr_core::race::WasteCause::RecoveryBlocked)
    );
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), wreck_pose);
}

#[test]
fn stale_npc_membership_or_failed_collector_cannot_certify_a_live_shape() {
    let (mut app, owner, npc, parts, _) = temporary_blocker_scene(true);
    for _ in 0..30 {
        app.update();
    }
    let wrong_owner = app.world_mut().spawn_empty().id();
    for part in &parts {
        app.world_mut().get_mut::<OwnedBody>(*part).unwrap().owner = wrong_owner;
    }
    let (_, rejected, witness) = observation_and_witness(&mut app, owner);
    assert!(
        rejected > 0 && witness.is_none(),
        "current owner must match the current Npc, not just its list"
    );
    for part in &parts {
        app.world_mut().get_mut::<OwnedBody>(*part).unwrap().owner = npc;
    }
    // Keep the real colliders and current NPC, but sever exact part membership.
    // This is a read-only witness test, not an admission/expiry simulation.
    app.world_mut()
        .get_mut::<crate::npc::Npc>(npc)
        .unwrap()
        .parts
        .clear();
    let (_, rejected, witness) = observation_and_witness(&mut app, owner);
    assert!(rejected > 0 && witness.is_none());
    app.world_mut()
        .get_mut::<crate::npc::Npc>(npc)
        .unwrap()
        .parts = parts.clone();
    app.world_mut()
        .run_system_once(
            move |context: ReadRapierContext,
                  owned: Query<&OwnedBody>,
                  npcs: Query<&crate::npc::Npc>| {
                let mut collector = RejectionCollector {
                    enabled: true,
                    ..default()
                };
                collector.record(parts[0], RejectedShapeKind::ActualContact);
                collector.unsupported();
                let result = PlacementObservation {
                    center: None,
                    rejected: collector.queries,
                    reliable: !collector.failed,
                };
                assert!(
                    crate::recovery::temporary_standup_witness(
                        &context.single().unwrap(),
                        &result,
                        &owned,
                        &npcs
                    )
                    .is_none()
                );
            },
        )
        .unwrap();
}

#[test]
fn per_call_collector_overflow_and_world_reset_fail_closed() {
    let mut app = App::new();
    let mut collector = RejectionCollector {
        enabled: true,
        ..default()
    };
    for _ in 0..129 {
        let entity = app.world_mut().spawn_empty().id();
        collector.record(entity, RejectedShapeKind::ActualSweep);
    }
    assert!(collector.failed);
    assert_eq!(collector.queries.len(), 128);
    let fresh = RejectionCollector {
        enabled: true,
        ..default()
    };
    assert!(!fresh.failed && fresh.queries.is_empty());
}

#[test]
fn temporary_witness_does_not_hide_a_persistent_wall_at_the_fixed_final_query() {
    let (mut app, owner, npc, parts, wreck) = temporary_blocker_scene(true);
    for _ in 0..30 {
        app.update();
    }
    let deadline = app
        .world()
        .get::<Recovery>(owner)
        .unwrap()
        .temporary_standup
        .deadline()
        .unwrap();
    // A later world obstacle cannot refresh the one-shot wait or be bypassed by
    // expiry. This synthetic insertion deliberately makes the final query fail.
    let wall = app
        .world_mut()
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(5., 3., 5.),
            Transform::from_xyz(0., 1., 0.),
        ))
        .id();
    let wall_pose = *app.world().get::<Transform>(wall).unwrap();
    let wreck_pose = *app.world().get::<Transform>(wreck).unwrap();
    let mut terminal = false;
    for _ in 0..1150 {
        app.update();
        let recovery = app.world().get::<Recovery>(owner).unwrap();
        assert_eq!(recovery.temporary_standup.deadline(), Some(deadline));
        if app.world().get::<Rider>(owner).unwrap().wasted.is_some() {
            assert!(recovery.elapsed >= deadline);
            assert!(recovery.elapsed < deadline + 1. / 30.);
            assert!(recovery.runner.is_none());
            assert!(
                parts
                    .iter()
                    .all(|part| app.world().get_entity(*part).is_err())
            );
            assert!(
                app.world()
                    .get::<crate::npc::Npc>(npc)
                    .unwrap()
                    .retired_awaiting_clear
            );
            terminal = true;
            break;
        }
    }
    assert!(terminal);
    assert_eq!(
        app.world().get::<Rider>(owner).unwrap().wasted,
        Some(rr_core::race::WasteCause::RecoveryBlocked)
    );
    assert_eq!(*app.world().get::<Transform>(wall).unwrap(), wall_pose);
    assert_eq!(*app.world().get::<Transform>(wreck).unwrap(), wreck_pose);
}

#[test]
fn first_actual_rejection_report_waits_for_longest_already_witnessed_npc_owner() {
    let (mut app, owner, short_owner, _, _) = temporary_blocker_scene(true);
    let other_pose = Transform::from_xyz(2., 0., 0.);
    let long_owner = app.world_mut().spawn((other_pose, Visibility::Hidden)).id();
    let other_parts = app
        .world_mut()
        .run_system_once(move |mut commands: Commands| {
            crate::npc::cow_ragdoll_physical(
                &mut commands,
                long_owner,
                &other_pose,
                Vec3::ZERO,
                None,
            )
        })
        .unwrap();
    let mut npc = crate::npc::Npc::new(crate::npc::NpcKind::Cow, other_pose);
    npc.parts = other_parts;
    app.world_mut().entity_mut(long_owner).insert(npc);
    for _ in 0..3 {
        app.update();
    }
    // Set the lifetime premises after synchronization, then perform only the
    // real read-only placement query. Neither owner is retired or simulated.
    app.world_mut()
        .get_mut::<crate::npc::Npc>(short_owner)
        .unwrap()
        .elapsed = 17.9;
    app.world_mut()
        .get_mut::<crate::npc::Npc>(long_owner)
        .unwrap()
        .elapsed = 2.;
    app.world_mut()
        .run_system_once(
            move |context: ReadRapierContext,
                  track: Res<Track>,
                  recoveries: Query<&Recovery>,
                  owned: Query<&OwnedBody>,
                  npcs: Query<&crate::npc::Npc>| {
                let recovery = recoveries.get(owner).unwrap();
                let context = context.single().unwrap();
                let result = place_observed(
                    &context,
                    &track,
                    Vec3::new(0., 0.9, 0.),
                    Quat::IDENTITY,
                    owner,
                    None,
                    |entity| {
                        recovery.parts.contains(&entity)
                            && owned.get(entity).is_ok_and(|part| {
                                part.owner == owner && part.kind == BodyKind::Ragdoll
                            })
                    },
                    recovery.wreck,
                );
                assert!(result.center.is_none() && result.reliable);
                for expected_owner in [short_owner, long_owner] {
                    assert!(
                        result.rejected.iter().any(|rejected| {
                            owned.get(rejected.entity).is_ok_and(|part| {
                                part.owner == expected_owner
                                    && part.kind == BodyKind::Ragdoll
                                    && npcs
                                        .get(expected_owner)
                                        .unwrap()
                                        .parts
                                        .contains(&rejected.entity)
                            })
                        }),
                        "premise: BOTH owners must be named by actual rejected shape queries"
                    );
                }
                let (selected, remaining) =
                    crate::recovery::temporary_standup_witness(&context, &result, &owned, &npcs)
                        .unwrap();
                assert_eq!(selected, long_owner);
                assert_eq!(remaining, 16.);
                let mut grace = rr_core::recovery::TemporaryStandUpGrace::default();
                assert!(grace.witness(7., remaining));
                assert_eq!(grace.deadline(), Some(23.25));
                assert!(
                    !grace.witness(8., 18.),
                    "later reports cannot refresh the fixed deadline"
                );
                assert_eq!(grace.deadline(), Some(23.25));
            },
        )
        .unwrap();
}
