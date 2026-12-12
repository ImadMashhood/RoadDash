use super::*;
use bevy::ecs::system::RunSystemOnce;

fn physical_support(enabled: bool, support_down: f32) -> (App, Entity, Entity) {
    let mut app = crate::game::tests::simulation();
    let grounds: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(app.world())
        .collect();
    for ground in grounds {
        app.world_mut().despawn(ground);
    }
    let settings = crate::biomechanics::Settings {
        enabled,
        ..default()
    };
    let substeps = if enabled {
        settings.config.physics_substeps
    } else {
        3
    };
    app.insert_resource(settings)
        .insert_resource(TimestepMode::Fixed {
            dt: 1. / 60.,
            substeps,
        });
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    let ground = app
        .world_mut()
        .spawn((
            if support_down == 0. {
                RigidBody::Fixed
            } else {
                RigidBody::KinematicVelocityBased
            },
            Collider::cuboid(4., 0.5, 4.),
            Transform::from_xyz(20., -0.5, 0.),
            Velocity::linear(Vec3::NEG_Y * support_down),
            world::Ground,
        ))
        .id();
    let probe = app
        .world_mut()
        .spawn((
            RigidBody::Dynamic,
            Collider::ball(0.5),
            Transform::from_xyz(20., 0.45, 0.),
            Velocity::linear(Vec3::NEG_Y * support_down),
            GravityScale(0.),
            Sleeping::disabled(),
            ActiveEvents::COLLISION_EVENTS,
        ))
        .id();
    for _ in 0..3 {
        app.update();
    }
    app.world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            assert!(
                ctx.single()
                    .unwrap()
                    .contact_pair(probe, ground)
                    .is_some_and(|pair| pair.has_any_active_contact()),
                "fixture must use a real active solver pair"
            );
        })
        .unwrap();
    (app, probe, ground)
}
fn admit(app: &mut App, probe: Entity, ground: Entity, incoming: Vec3, enabled: bool) {
    admit_motion(app, probe, ground, incoming, enabled, true, 0.);
}
#[allow(clippy::too_many_arguments)]
fn admit_motion(
    app: &mut App,
    probe: Entity,
    ground: Entity,
    incoming: Vec3,
    enabled: bool,
    physical_cache: bool,
    hop_velocity: f32,
) {
    app.world_mut()
        .resource_mut::<CrashThresholds>()
        .policy
        .bad_landing_enabled = enabled;
    let mut rider = Rider::new(1);
    rider.motion_velocity = incoming;
    rider.immunity = 0.;
    rider.hop_velocity = hop_velocity;
    app.world_mut().entity_mut(probe).insert((
        rider,
        Visibility::Visible,
        crate::vehicle::BikeState {
            impact_velocity: incoming,
            ..default()
        },
    ));
    if !physical_cache {
        app.world_mut()
            .entity_mut(probe)
            .remove::<crate::vehicle::BikeState>();
    }
    crate::authority::begin_race(app.world_mut());
    for _ in 0..2 {
        app.world_mut().write_message(CollisionEvent::Started(
            probe,
            ground,
            bevy_rapier3d::rapier::geometry::CollisionEventFlags::empty(),
        ));
    }
    app.world_mut().run_system_once(impacts).unwrap();
    // This is the actual scheduled post-contact rig upgrade, before stepping
    // physics; default-mode ragdolls become16bodies andbaselinekeeps11.
    crate::biomechanics::initialize(app.world_mut());
}
#[test]
fn actual_upward_support_uses_preimpact_normal_velocity_once_for_both_rigs() {
    for enabled in [false, true] {
        for (down, expect_crash) in [(0., false), (11., false), (20., true)] {
            let (mut app, probe, ground) = physical_support(enabled, 0.);
            // The contact has already settled; admission must use the preserved
            // pre-impact sample rather than the post-solver near-zero velocity.
            assert!(app.world().get::<Velocity>(probe).unwrap().linear.y.abs() < 1.);
            admit(&mut app, probe, ground, Vec3::new(65., -down, 0.), true);
            let recovery = app.world().get::<Recovery>(probe).unwrap();
            assert_eq!(
                recovery.stage == RecoveryStage::Falling,
                expect_crash,
                "rig={enabled} down={down}"
            );
            if expect_crash {
                assert_eq!(recovery.parts.len(), if enabled { 16 } else { 11 });
            }
            let count = app
                .world()
                .resource::<crate::authority::Authority>()
                .journal
                .events()
                .filter(|event| matches!(event, rr_core::events::Event::CrashStarted(_)))
                .count();
            assert_eq!(count, usize::from(expect_crash));
            if expect_crash {
                app.world_mut().run_system_once(impacts).unwrap();
                assert_eq!(
                    app.world()
                        .resource::<crate::authority::Authority>()
                        .journal
                        .events()
                        .filter(|event| matches!(event, rr_core::events::Event::CrashStarted(_)))
                        .count(),
                    1
                );
            }
            let observations: Vec<_> = app
                .world()
                .resource::<CrashThresholds>()
                .observations()
                .collect();
            if down >= 0.5 {
                assert!(observations.iter().any(|o| o.racer == 1
                    && o.normal_closing_mps == down
                    && o.crash == expect_crash));
            }
        }
    }
}
#[test]
fn moving_support_and_authored_optout_do_not_create_a_false_landing() {
    for enabled in [false, true] {
        let (mut app, probe, ground) = physical_support(enabled, 20.);
        admit(&mut app, probe, ground, Vec3::NEG_Y * 20., true);
        assert_eq!(
            app.world().get::<Recovery>(probe).unwrap().stage,
            RecoveryStage::Riding
        );
        let (mut app, probe, ground) = physical_support(enabled, 0.);
        admit(&mut app, probe, ground, Vec3::NEG_Y * 20., false);
        assert_eq!(
            app.world().get::<Recovery>(probe).unwrap().stage,
            RecoveryStage::Riding
        );
        assert!(
            app.world()
                .resource::<CrashThresholds>()
                .observations()
                .any(|o| o.racer == 1 && o.normal_closing_mps == 20. && !o.crash)
        );
    }
}
#[test]
fn confirmed_police_and_normal_contacts_keep_separate_validated_limits() {
    for (police, required) in [(false, 3u8), (true, 3), (true, 2)] {
        let mut app = crate::game::tests::simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut()
            .resource_mut::<CrashThresholds>()
            .policy
            .police_direct_hits = required;
        let victim = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        {
            let mut target = app.world_mut().get_mut::<Rider>(victim).unwrap();
            target.id = if police { 0 } else { 1 };
            target.immunity = 0.;
        }
        let mut attacker = Rider::new(if police { 2 } else { 0 });
        attacker.police = police;
        let attacker = app
            .world_mut()
            .spawn((
                attacker,
                Transform::from_xyz(1.1, 0., 0.),
                Visibility::Visible,
            ))
            .id();
        for hit in 1..=required {
            app.world_mut().resource_mut::<Race>().elapsed = hit as f32;
            app.world_mut()
                .resource_mut::<Messages<crate::combat::AttackAttempt>>()
                .clear();
            let copies = if hit == 1 { 2 } else { 1 };
            for _ in 0..copies {
                app.world_mut().write_message(crate::combat::AttackAttempt(
                    attacker,
                    rr_core::AttackSide::Right,
                ));
            }
            app.world_mut()
                .run_system_once(crate::combat::melee)
                .unwrap();
            let rider = app.world().get::<Rider>(victim).unwrap();
            assert_eq!(
                rider.hits.count, hit,
                "duplicate direct contact advanced the chain"
            );
            assert_eq!(
                app.world().get::<Recovery>(victim).unwrap().stage == RecoveryStage::Falling,
                hit == required
            );
            if hit < required {
                assert!(rider.health > 0.);
            } else {
                assert_eq!(rider.health, 0.);
            }
        }
    }
}
#[test]
fn condition_contract_and_retry_defaults_keep_all_four_values_independent() {
    let mut rider = Rider::new(0);
    let initial = rider.conditions();
    rider.health = 40.;
    assert_eq!(
        rider.conditions(),
        rr_core::crash_thresholds::Conditions {
            balance: 40.,
            ..initial
        }
    );
    rider.race_health.damage(7., 9.);
    assert_eq!(
        rider.conditions(),
        rr_core::crash_thresholds::Conditions {
            balance: 40.,
            bike_durability: 93.,
            rider_condition: 91.,
            ..initial
        }
    );
    rider.fight_stamina -= 10.;
    assert_eq!(rider.conditions().balance, 40.);
    assert_eq!(rider.conditions().bike_durability, 93.);
    assert_eq!(
        rider.conditions().fight_stamina,
        initial.fight_stamina - 10.
    );
    assert_eq!(Rider::new(0).conditions(), initial);
}

#[test]
fn assisted_controller_projection_requires_actual_ballistic_fall_evidence() {
    for (hop_velocity, expect_crash) in [(0., false), (-11., false), (-20., true)] {
        let (mut app, probe, ground) = physical_support(false, 0.);
        admit_motion(
            &mut app,
            probe,
            ground,
            Vec3::new(60., -21., 0.),
            true,
            false,
            hop_velocity,
        );
        assert_eq!(
            app.world().get::<Recovery>(probe).unwrap().stage == RecoveryStage::Falling,
            expect_crash
        );
        let observation = app
            .world()
            .resource::<CrashThresholds>()
            .observations()
            .find(|o| o.racer == 1)
            .unwrap();
        assert_eq!(observation.physical_or_ballistic, expect_crash);
        assert_eq!(observation.crash, expect_crash);
    }
}
