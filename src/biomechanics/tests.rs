use super::*;
#[test]
fn support_classification_uses_the_contact_colliders_backend_body() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    let standalone = app
        .world_mut()
        .spawn((
            Collider::cuboid(1.0, 0.5, 1.0),
            Transform::from_xyz(20.0, 0.0, 0.0),
        ))
        .id();
    let sensor = app
        .world_mut()
        .spawn((
            Collider::ball(0.5),
            Sensor,
            Transform::from_xyz(25.0, 0.0, 0.0),
        ))
        .id();
    let mut cases = vec![(standalone, true), (sensor, false)];
    for (index, body) in [
        RigidBody::Fixed,
        RigidBody::Dynamic,
        RigidBody::KinematicPositionBased,
        RigidBody::KinematicVelocityBased,
    ]
    .into_iter()
    .enumerate()
    {
        let parent = app
            .world_mut()
            .spawn((
                body,
                Transform::from_xyz(30.0 + index as f32 * 4.0, 0.0, 0.0),
            ))
            .id();
        let child = app
            .world_mut()
            .spawn((
                Collider::cuboid(1.0, 0.5, 1.0),
                Transform::IDENTITY,
                ChildOf(parent),
            ))
            .id();
        cases.push((child, body == RigidBody::Fixed));
    }
    let not_a_collider = app.world_mut().spawn_empty().id();
    cases.push((not_a_collider, false));
    for _ in 0..3 {
        app.update();
    }
    app.world_mut()
        .run_system_once(move |context: ReadRapierContext| {
            let context = context.single().unwrap();
            for &(entity, expected) in &cases {
                assert_eq!(fixed_support(&context, entity), expected, "{entity:?}");
            }
        })
        .unwrap();
}

#[test]
fn comparison_launch_needs_no_keyboard_toggle_and_keeps_explicit_baseline() {
    let args = |values: &[&str]| values.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>();
    assert!(Settings::launch_mode(&[], None).unwrap());
    assert!(Settings::launch_mode(&[], Some("biomechanical")).unwrap());
    assert!(!Settings::launch_mode(&[], Some("baseline")).unwrap());
    assert!(!Settings::launch_mode(&args(&["--ragdoll-baseline"]), None).unwrap());
    assert!(!Settings::launch_mode(&args(&["--ragdoll-baseline"]), Some("biomechanical")).unwrap());
    assert!(Settings::launch_mode(&args(&["--ragdoll-biomechanical"]), Some("baseline")).unwrap());
    assert!(
        Settings::launch_mode(
            &args(&["--ragdoll-baseline", "--ragdoll-biomechanical"]),
            None
        )
        .is_err()
    );
    assert!(
        !Settings::default().enabled,
        "physics control fixtures keep their baseline"
    );
}
#[test]
fn every_joint_keeps_limits_and_passive_motors_at_zero_activation() {
    let config = Settings::default().config;
    for i in 1..16 {
        let j = joint(&config, i);
        assert!(!j.contacts_enabled());
        for (axis, range) in AXES.into_iter().zip(config.joints[i].limits) {
            if range == [0.0, 0.0] {
                continue;
            }
            let limit = j.limits(axis).unwrap();
            assert_eq!([limit.min, limit.max], range);
            let motor = j.motor(axis).unwrap();
            assert!(motor.stiffness > 0.0 && motor.damping > 0.0 && motor.max_force > 0.0);
        }
    }
}
#[test]
fn quaternion_chart_is_hemisphere_invariant() {
    let q = Quat::from_rotation_x(1.3);
    assert!(coordinates(q).distance(coordinates(-q)) < 1e-5);
    assert!((coordinates(q).x - 1.3).abs() < 1e-5);
}
#[test]
fn ejection_seed_preserves_com_momentum_and_existing_angular_velocity() {
    let mut app = lab::fixture(true, lab::Scenario::Tumble);
    let world = app.world_mut();
    let records: Vec<_> = world
        .query::<(&Velocity, &Segment, &ColliderMassProperties)>()
        .iter(world)
        .map(|(v, s, m)| (*v, s.part, *m))
        .collect();
    assert_eq!(records.len(), 16);
    let mut momentum = Vec3::ZERO;
    for (v, _, m) in records {
        let ColliderMassProperties::Mass(m) = m else {
            panic!("explicit mass")
        };
        momentum += v.linear * m;
        assert_eq!(v.angular, Vec3::X * 2.0);
    }
    assert!(momentum.distance(Vec3::Z * 18.0 * 70.0) < 0.001);
}
#[test]
fn native_drop_settles_and_hinges_resist_torque_without_exploding() {
    let drop = lab::measure(true, lab::Scenario::Drop, 900);
    println!("BIOMECH_DROP {drop:?}");
    assert!(drop.finite);
    assert_eq!(drop.sleeping_bodies, 16);
    assert_eq!(drop.resting_ragdolls, 1);
    assert!(drop.max_anchor_error_m < 0.04);
    assert!(drop.final_max_speed_mps < 0.1);
    let force = lab::measure(true, lab::Scenario::HingeStress, 600);
    println!("BIOMECH_HINGE {force:?}");
    assert!(force.finite);
    assert!(force.peak_angular_radps > 0.5);
    assert!(force.max_limit_excess_rad < 0.08);
    assert!(force.max_anchor_error_m < 0.04);
}
#[test]
fn wall_impact_and_high_speed_ejection_remain_bounded() {
    for s in [lab::Scenario::Wall, lab::Scenario::EjectionHigh] {
        let r = lab::measure(true, s, 900);
        println!("BIOMECH_IMPACT {r:?}");
        assert!(r.finite);
        assert!(r.max_anchor_error_m < 0.05);
        assert!(r.max_limit_excess_rad < 0.10);
        assert!(r.peak_mechanical_energy_j < r.initial_mechanical_energy_j * 1.02);
        assert_eq!(r.sleeping_bodies, 16);
    }
}
#[test]
fn fifteen_crashes_have_bounded_entities_and_can_sleep() {
    for multithreaded in [true, false] {
        let (at_900, at_1800, first_sleep) = lab::pileup_settling(multithreaded);
        println!("BIOMECH_PILEUP_900 {at_900:?}");
        println!("BIOMECH_PILEUP_1800 {at_1800:?} first_all_sleep_update={first_sleep:?}");
        // Both platforms must already be stable/resting at the original checkpoint.
        // Natural backend sleep is a separate deadline: Ubuntu's unchanged control
        // has two quiet rigs still awake at 15s, all asleep by 30s (ADR140).
        assert!(at_900.finite);
        assert_eq!(at_900.bodies, 240);
        assert_eq!(at_900.resting_ragdolls, 15);
        assert!(at_900.max_anchor_error_m < 0.05);
        assert!(at_900.final_max_speed_mps < 0.1);
        assert!(at_900.final_max_angular_radps < 0.5);
        assert!(at_1800.finite);
        assert_eq!(at_1800.bodies, 240);
        assert_eq!(at_1800.sleeping_bodies, 240);
        assert_eq!(at_1800.resting_ragdolls, 15);
        assert!(at_1800.max_anchor_error_m < 0.05);
        assert_eq!(at_1800.final_max_speed_mps, 0.0);
        assert_eq!(at_1800.final_max_angular_radps, 0.0);
        assert!(first_sleep.is_some_and(|tick| tick <= 1800));
    }
}
#[test]
fn pose_motor_holds_a_configurable_elbow_target_and_yields_to_external_torque() {
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    {
        let mut s = app.world_mut().resource_mut::<Settings>();
        s.config.joints[4].rest = [-0.8, 0.0, 0.0];
        s.config.joints[4].brace = [-0.8, 0.0, 0.0];
        s.config.joints[4].passive_k = 80.0;
        s.config.joints[4].passive_d = 4.0;
        s.config.joints[4].passive_torque = 80.0;
    }
    let root = app
        .world_mut()
        .query::<(Entity, &Segment)>()
        .iter(app.world())
        .find(|(_, s)| s.part == 0)
        .unwrap()
        .0;
    app.world_mut().entity_mut(root).insert(RigidBody::Fixed);
    for _ in 0..180 {
        app.update();
    }
    let e = app
        .world_mut()
        .query::<(Entity, &Segment)>()
        .iter(app.world())
        .find(|(_, s)| s.part == 4)
        .unwrap()
        .0;
    let j = app.world().get::<ImpulseJoint>(e).unwrap();
    let p = app.world().get::<Transform>(j.parent).unwrap();
    let t = app.world().get::<Transform>(e).unwrap();
    let angle = coordinates(p.rotation.inverse() * t.rotation).x;
    assert!((angle + 0.8).abs() < 0.12, "pose error {angle}");
    app.world_mut().entity_mut(e).insert(ExternalImpulse {
        impulse: Vec3::ZERO,
        torque_impulse: Vec3::X * 0.8,
    });
    app.update();
    let velocity = app.world().get::<Velocity>(e).unwrap();
    assert!(
        velocity.angular.length() > 0.05,
        "joint must remain physical"
    );
}
#[test]
fn animation_bind_axes_are_removed_before_physical_pose_following() {
    let bindings = rr_content::riding_model::Bindings::from_json(include_str!(
        "../../assets/models/rider-bindings.json"
    ))
    .unwrap();
    let frames = bindings
        .standing
        .map(|m| Transform::from_matrix(Mat4::from_cols_array_2d(&m)));
    for q in animation_targets(frames) {
        assert!(
            q.dot(Quat::IDENTITY).abs() > 0.99999,
            "standing skin axes must not become physical flexion"
        );
    }
    let lib = crate::animation::Library::default();
    let t = animation_targets(lib.frames(lib.key(2020)));
    for q in t {
        assert!(q.is_finite() && (q.length() - 1.0).abs() < 0.0001);
    }
    assert!(coordinates(t[4]).x < 0.1);
    assert!(coordinates(t[8]).x > 0.0);
}
#[test]
fn real_ejection_keeps_preimpact_spin_even_after_the_hidden_chassis_is_stopped() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = crate::game::tests::simulation();
    app.world_mut().resource_mut::<Settings>().enabled = true;
    let library = crate::animation::Library::default();
    let pose = library.key(2030);
    app.insert_resource(library);
    {
        let w = app.world_mut();
        let mut query = w.query::<&mut crate::animation::Animator>();
        for mut a in query.iter_mut(w) {
            a.ready = true;
            a.current = pose;
        }
    }
    app.world_mut()
        .run_system_once(
            |mut commands: Commands,
             art: Res<crate::world::Art>,
             context: ReadRapierContext,
             mut riders: Query<(Entity, &mut crate::game::Rider, &mut Recovery)>| {
                let (e, mut rider, mut recovery) = riders.single_mut().unwrap();
                rider.motion_velocity = Vec3::Z * 12.0;
                rider.motion_angular_velocity = Vec3::Y * 0.8;
                crate::recovery::crash(
                    &mut commands,
                    &art,
                    e,
                    &mut rider,
                    &mut recovery,
                    Vec3::Y * 2.0,
                    Quat::IDENTITY,
                    Vec3::ZERO,
                    &context,
                );
            },
        )
        .unwrap();
    initialize(app.world_mut());
    let w = app.world_mut();
    let joints: Vec<_> = w
        .query::<(Entity, &ImpulseJoint)>()
        .iter(w)
        .map(|(e, j)| (e, j.parent))
        .collect();
    for (e, parent) in joints {
        let j = w.get::<ImpulseJoint>(e).unwrap();
        let raw: &GenericJoint = j.data.as_ref();
        let p = w.get::<Transform>(parent).unwrap();
        let c = w.get::<Transform>(e).unwrap();
        assert!(
            p.transform_point(raw.local_anchor1())
                .distance(c.transform_point(raw.local_anchor2()))
                < 0.00001
        );
    }
    let records: Vec<_> = w
        .query::<(&OwnedBody, &Velocity)>()
        .iter(w)
        .map(|(o, v)| (o.kind, *v))
        .collect();
    assert_eq!(
        records.iter().filter(|r| r.0 == BodyKind::Ragdoll).count(),
        16
    );
    for (_, v) in records {
        assert!(v.angular.distance(Vec3::Y * 0.8) < 0.00001);
    }
}
#[test]
fn repeat_on_foot_knockdown_does_not_reuse_bike_anchor_space_animation() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = lab::fixture(false, lab::Scenario::Drop);
    app.world_mut().resource_mut::<Settings>().enabled = true;
    let library = crate::animation::Library::default();
    let mut pose = library.key(2020);
    pose.root.x += 30.0;
    app.insert_resource(library);
    app.world_mut()
        .run_system_once(move |mut commands: Commands, art: Res<crate::world::Art>| {
            let owner = commands
                .spawn((
                    crate::game::Rider::new(0),
                    EjectionAngular(Vec3::ZERO, false),
                ))
                .id();
            commands.queue(move |world: &mut World| {
                let mut a = world.get_mut::<crate::animation::Animator>(owner).unwrap();
                a.ready = true;
                a.current = pose;
            });
            let parts = crate::recovery::humanoid(
                &mut commands,
                &art,
                owner,
                4,
                Vec3::Y * 2.0,
                Quat::IDENTITY,
                Vec3::ZERO,
            );
            // Register the exact baseline identities before anatomy initialization.
            commands.queue(move |world: &mut World| {
                world
                    .get_mut::<crate::recovery::Recovery>(owner)
                    .expect("Rider requires Recovery")
                    .parts = parts;
            });
        })
        .unwrap();
    initialize(app.world_mut());
    let w = app.world_mut();
    for (t, _, _) in w.query::<(&Transform, &OwnedBody, &Segment)>().iter(w) {
        assert!(
            t.translation.x.abs() < 2.0,
            "a bike-space visual pose must not teleport the on-foot crash"
        );
    }
}

#[test]
fn upgrading_a_ragdoll_preserves_original_crash_direction_policy() {
    for reverse in [false, true] {
        let mut app = lab::fixture(false, lab::Scenario::EjectionLow);
        let w = app.world_mut();
        let bodies: Vec<_> = w
            .query::<(Entity, &crate::recovery::CrashEnvelope)>()
            .iter(w)
            .map(|(e, c)| (e, c.with_original_direction(reverse)))
            .collect();
        assert_eq!(bodies.len(), 11);
        for (e, c) in bodies {
            w.entity_mut(e).insert(c);
        }
        w.resource_mut::<Settings>().enabled = true;
        initialize(w);
        let envelopes: Vec<_> = w
            .query_filtered::<&crate::recovery::CrashEnvelope, With<Segment>>()
            .iter(w)
            .collect();
        assert_eq!(envelopes.len(), 16);
        assert!(envelopes.iter().all(|c| c.allows_reverse() == reverse));
    }
}

#[test]
fn passive_knee_resistance_reduces_deflection_under_the_same_load() {
    fn deflection(legacy: bool) -> f32 {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(TimestepMode::Fixed {
            dt: 1.0 / 60.0,
            substeps: 4,
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ));
        let mut config = Settings::default().config;
        if legacy {
            let k = &mut config.joints[8];
            k.passive_k = 5.0;
            k.passive_d = 2.0;
            k.passive_torque = 12.0;
        }
        let mut knee = joint(&config, 8);
        knee.set_local_anchor1(Vec3::ZERO);
        knee.set_local_anchor2(Vec3::Y * 0.22);
        let parent = app
            .world_mut()
            .spawn((RigidBody::Fixed, Transform::IDENTITY))
            .id();
        let shin = app
            .world_mut()
            .spawn((
                RigidBody::Dynamic,
                GravityScale(0.0),
                Collider::capsule_y(0.13, 0.09),
                ColliderMassProperties::Mass(3.2),
                Transform::from_xyz(0.0, -0.22, 0.0),
                Velocity::zero(),
                ExternalForce {
                    torque: Vec3::X * 3.0,
                    ..default()
                },
                ImpulseJoint::new(parent, TypedJoint::GenericJoint(knee)),
            ))
            .id();
        for _ in 0..180 {
            app.update();
        }
        (coordinates(app.world().get::<Transform>(shin).unwrap().rotation).x
            - config.joints[8].rest[0])
            .abs()
    }
    let old = deflection(true);
    let new = deflection(false);
    println!("KNEE_PASSIVE_LOAD old={old} new={new}");
    assert!(
        old > 0.3 && new < old * 0.5 && new > 0.03,
        "must resist more while still yielding"
    );
}
#[test]
fn inward_hip_loading_keeps_knees_on_their_own_sides() {
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    let w = app.world_mut();
    let parts: std::collections::HashMap<_, _> = w
        .query::<(Entity, &Segment)>()
        .iter(w)
        .map(|(e, s)| (s.part, e))
        .collect();
    for (part, direction) in [(7, 1.0), (9, -1.0)] {
        w.entity_mut(parts[&part]).insert(ExternalForce {
            torque: Vec3::Z * direction * 20.0,
            ..default()
        });
    }
    let mut minimum = f32::INFINITY;
    for _ in 0..240 {
        app.update();
        let w = app.world();
        let pelvis = w.get::<Transform>(parts[&2]).unwrap();
        let knee = |part: usize| {
            let t = w.get::<Transform>(parts[&part]).unwrap();
            let anchor = t.transform_point(specs()[part].anchor - specs()[part].position);
            (pelvis.rotation.inverse() * (anchor - pelvis.translation)).x
        };
        minimum = minimum.min(knee(10) - knee(8));
    }
    println!("KNEE_SEPARATION minimum={minimum}");
    assert!(
        minimum > 0.12,
        "knees crossed or collapsed inward under paired load: {minimum}"
    );
}

#[test]
fn player_bracing_is_supported_bounded_and_released_without_changing_limits() {
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    let owner = app
        .world_mut()
        .query::<&OwnedBody>()
        .iter(app.world())
        .next()
        .unwrap()
        .owner;
    app.world_mut()
        .entity_mut(owner)
        .insert(crate::game::Rider::new(0));
    app.init_resource::<crate::controls::Controls>()
        .init_resource::<crate::recovery::RecoveryTuning>();
    for _ in 0..900 {
        app.update();
    }
    if app
        .world_mut()
        .query::<&Brain>()
        .iter(app.world())
        .any(|b| !b.supported)
    {
        use bevy::ecs::system::RunSystemOnce;
        let records: Vec<_> = app
            .world_mut()
            .query::<(Entity, &Segment, &Transform, &Velocity)>()
            .iter(app.world())
            .map(|(e, s, t, v)| (e, s.part, *t, *v))
            .collect();
        for (_, part, t, v) in &records {
            eprintln!(
                "BRACING_SUPPORT part={part} position={:?} rotation={:?} linear={} angular={}",
                t.translation,
                t.rotation,
                v.linear.length(),
                v.angular.length()
            );
        }
        app.world_mut()
            .run_system_once(move |context: ReadRapierContext| {
                let context = context.single().unwrap();
                for &(entity, part, _, _) in &records {
                    for pair in context.contact_pairs_with(entity) {
                        let first = pair.collider1() == Some(entity);
                        for manifold in pair.manifolds() {
                            eprintln!(
                                "BRACING_CONTACT part={part} active={} solvers={} normal={:?}",
                                pair.has_any_active_contact(),
                                manifold.num_solver_contacts(),
                                if first {
                                    -manifold.normal()
                                } else {
                                    manifold.normal()
                                }
                            );
                        }
                    }
                }
            })
            .unwrap();
    }
    assert!(
        app.world_mut()
            .query::<&Brain>()
            .iter(app.world())
            .all(|b| b.supported)
    );
    app.world_mut()
        .resource_mut::<crate::controls::Controls>()
        .foot = Vec2::X;
    app.update();
    let limit = app
        .world()
        .resource::<crate::recovery::RecoveryTuning>()
        .0
        .brace_activation;
    for m in app.world_mut().query::<&Muscle>().iter(app.world()) {
        assert!((m.activation - limit).abs() < 1e-5);
    }
    for (s, j) in app
        .world_mut()
        .query::<(&Segment, &ImpulseJoint)>()
        .iter(app.world())
    {
        let c = &app.world().resource::<Settings>().config.joints[s.part];
        for (axis, range) in AXES.into_iter().zip(c.limits) {
            if range != [0.0, 0.0] {
                let l = j.data.as_ref().limits(axis).unwrap();
                assert_eq!([l.min, l.max], range);
            }
        }
    }
    app.world_mut()
        .resource_mut::<crate::controls::Controls>()
        .foot = Vec2::ZERO;
    app.update();
    for m in app.world_mut().query::<&Muscle>().iter(app.world()) {
        assert!(m.activation < limit);
    }
}

#[test]
fn grounded_roll_converts_existing_energy_once_in_forward_and_side_directions() {
    use bevy::ecs::system::RunSystemOnce;
    for direction in [Vec3::Z, Vec3::X] {
        let mut app = lab::fixture(true, lab::Scenario::Drop);
        for _ in 0..5 {
            app.update();
        }
        let owner = app
            .world_mut()
            .query::<&OwnedBody>()
            .iter(app.world())
            .next()
            .unwrap()
            .owner;
        app.world_mut()
            .entity_mut(owner)
            .insert(crate::game::Rider::new(0));
        for mut v in app
            .world_mut()
            .query_filtered::<&mut Velocity, With<Segment>>()
            .iter_mut(app.world_mut())
        {
            *v = Velocity::linear(direction * 8.0);
        }
        for mut b in app
            .world_mut()
            .query::<&mut Brain>()
            .iter_mut(app.world_mut())
        {
            b.supported = true;
            b.control.age = 1.0;
        }
        fn measure(app: &mut App) -> (f32, Vec3, Vec3) {
            let mut energy = 0.0;
            let mut momentum = Vec3::ZERO;
            let mut angular = Vec3::ZERO;
            for (t, m, v) in app
                .world_mut()
                .query_filtered::<(&Transform, &ReadMassProperties, &Velocity), With<Segment>>()
                .iter(app.world())
            {
                let w = (t.rotation * m.principal_inertia_local_frame).inverse() * v.angular;
                energy += 0.5
                    * (m.mass * v.linear.length_squared()
                        + (m.principal_inertia * w * w).element_sum());
                momentum += m.mass * v.linear;
                angular += v.angular;
            }
            (energy, momentum, angular)
        }
        let before = measure(&mut app);
        app.world_mut().run_system_once(reactions::roll).unwrap();
        let after = measure(&mut app);
        assert!(after.0 <= before.0 + 0.02, "energy {before:?} -> {after:?}");
        assert!(
            after.1.dot(direction) > before.1.dot(direction) * 0.95,
            "direction={direction:?} before={before:?} after={after:?}"
        );
        assert!(after.2.dot(Vec3::Y.cross(direction)) > 0.5);
        app.world_mut().run_system_once(reactions::roll).unwrap();
        let twice = measure(&mut app);
        assert!((twice.0 - after.0).abs() < 1e-5 && twice.1.distance(after.1) < 1e-5);
    }
}
#[test]
fn roll_assistance_needs_support_and_does_not_change_the_baseline() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    app.update();
    let owner = app
        .world_mut()
        .query::<&OwnedBody>()
        .iter(app.world())
        .next()
        .unwrap()
        .owner;
    app.world_mut()
        .entity_mut(owner)
        .insert(crate::game::Rider::new(0));
    for mut b in app
        .world_mut()
        .query::<&mut Brain>()
        .iter_mut(app.world_mut())
    {
        b.supported = false;
        b.control.age = 1.0;
    }
    app.world_mut().run_system_once(reactions::roll).unwrap();
    assert!(
        app.world_mut()
            .query::<&Brain>()
            .iter(app.world())
            .all(|b| !b.roll_assisted)
    );
    app.world_mut().resource_mut::<Settings>().enabled = false;
    for mut b in app
        .world_mut()
        .query::<&mut Brain>()
        .iter_mut(app.world_mut())
    {
        b.supported = true;
    }
    for mut v in app
        .world_mut()
        .query::<&mut Velocity>()
        .iter_mut(app.world_mut())
    {
        *v = Velocity::linear(Vec3::Z * 8.0);
    }
    app.world_mut().run_system_once(reactions::roll).unwrap();
    for v in app.world_mut().query::<&Velocity>().iter(app.world()) {
        assert_eq!(v.linear, Vec3::Z * 8.0);
        assert_eq!(v.angular, Vec3::ZERO);
    }
}

#[test]
fn frontal_leg_release_uses_limited_motors_without_a_velocity_impulse() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = lab::fixture(true, lab::Scenario::Drop);
    app.update();
    for mut b in app
        .world_mut()
        .query::<&mut Brain>()
        .iter_mut(app.world_mut())
    {
        b.frontal_release = true;
        b.control.age = 0.1;
    }
    let before: Vec<_> = app
        .world_mut()
        .query::<(Entity, &Velocity)>()
        .iter(app.world())
        .map(|(e, v)| (e, *v))
        .collect();
    app.world_mut().run_system_once(muscles::update).unwrap();
    for (e, v) in before {
        let now = app.world().get::<Velocity>(e).unwrap();
        assert_eq!(v.linear, now.linear);
        assert_eq!(v.angular, now.angular);
    }
    for (s, m) in app
        .world_mut()
        .query::<(&Segment, &Muscle)>()
        .iter(app.world())
    {
        if matches!(s.part, 7 | 9) {
            assert!(coordinates(m.target).x > 0.02 && coordinates(m.target).x <= 0.4);
        }
        if matches!(s.part, 8 | 10) {
            assert!(coordinates(m.target).x > 0.2 && coordinates(m.target).x <= 1.0);
        }
    }
}

#[test]
fn queued_human_presentation_preserves_factory_handles_and_physical_motion() {
    type FactorySnapshot = (
        usize,
        Transform,
        Velocity,
        u32,
        Option<u32>,
        u32,
        GlobalTransform,
        Entity,
        String,
    );
    for enabled in [true, false] {
        let mut immediate = lab::fixture(enabled, lab::Scenario::HingeStress);
        let mut queued = lab::physical_fixture(enabled, lab::Scenario::HingeStress);
        assert!(!queued.world().contains_resource::<crate::world::Art>());
        assert_eq!(
            queued
                .world()
                .resource::<crate::actors::PendingHumans>()
                .0
                .len(),
            1
        );
        assert!(
            !immediate
                .world()
                .contains_resource::<crate::actors::PendingHumans>()
        );
        // The first rendered update may contain zero fixed ticks. Initialize
        // actual backend handles before comparing fixed-step trajectories.
        for _ in 0..3 {
            immediate.update();
            queued.update();
        }
        for tick in 0..240 {
            immediate.update();
            queued.update();
            let snapshot = |app: &mut App| {
                let w = app.world_mut();
                let mut rows: Vec<_> = w
                    .query::<(
                        Entity,
                        &OwnedBody,
                        &Transform,
                        &Velocity,
                        Option<&Segment>,
                        Option<&Candidate>,
                        &RapierRigidBodyHandle,
                        Option<&RapierImpulseJointHandle>,
                        &RapierColliderHandle,
                        &GlobalTransform,
                        Option<&ExternalImpulse>,
                    )>()
                    .iter(w)
                    .map(
                        |(entity, _, t, v, s, c, body, joint, collider, global, impulse)| {
                            (
                                s.map_or_else(|| c.unwrap().0, |s| s.part),
                                *t,
                                *v,
                                body.0.into_raw_parts().0,
                                joint.map(|j| j.0.into_raw_parts().0),
                                collider.0.into_raw_parts().0,
                                *global,
                                entity,
                                format!("{impulse:?}"),
                            )
                        },
                    )
                    .collect();
                rows.sort_by_key(|row| row.0);
                rows
            };
            let a = snapshot(&mut immediate);
            let b = snapshot(&mut queued);

            assert_eq!(a.len(), if enabled { 16 } else { 11 });
            assert_eq!(a.len(), b.len());
            let handle_rows = |rows: &[FactorySnapshot]| {
                rows.iter()
                    .map(|r| (r.0, r.3, r.4, r.5))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                handle_rows(&a),
                handle_rows(&b),
                "factory all body/joint/collider mappings enabled={enabled} tick={tick}"
            );
            for (a, b) in a.iter().zip(&b) {
                assert_eq!(
                    (a.0, a.3, a.4),
                    (b.0, b.3, b.4),
                    "factory backend order at{tick}"
                );
                assert!(
                    a.1.translation.distance(b.1.translation) < 1e-6,
                    "factory position enabled={enabled} tick={tick}: immediate={a:?} queued={b:?}"
                );
                assert!(
                    (a.1.rotation - b.1.rotation)
                        .length()
                        .min((a.1.rotation + b.1.rotation).length())
                        < 1e-6
                );
                assert!(
                    a.2.linear.distance(b.2.linear) < 1e-6
                        && a.2.angular.distance(b.2.angular) < 1e-6
                );
            }
        }
    }
}

#[test]
fn captured_windows_resting_support_survives_both_production_publications() {
    use bevy::ecs::system::RunSystemOnce;
    // Measured source83 Windows CI: freeze its actual16-body snapshot while
    // CollisionOnly regenerates real backend contacts without integrating it.
    let captured = [
        (
            Vec3::new(-1.4362859, 0.49961087, 0.17446078),
            Quat::from_xyzw(0.23615584, 0.14885953, 0.56292313, 0.7779389),
        ),
        (
            Vec3::new(-1.8185674, 0.48383358, 0.5128033),
            Quat::from_xyzw(0.66313803, 0.013914394, 0.52126855, 0.5369669),
        ),
        (
            Vec3::new(-1.0825716, 0.37730065, -0.07438982),
            Quat::from_xyzw(0.106155604, 0.31782156, 0.568319, 0.75148785),
        ),
        (
            Vec3::new(-1.535263, 0.116570435, 0.12588476),
            Quat::from_xyzw(0.2930436, 0.20596947, 0.6816993, 0.63795626),
        ),
        (
            Vec3::new(-1.1834539, 0.09422979, 0.031660497),
            Quat::from_xyzw(-0.03843591, -0.13575064, 0.69905025, 0.70101583),
        ),
        (
            Vec3::new(-1.2465138, 0.8102254, 0.29725066),
            Quat::from_xyzw(0.14553826, -0.1483982, 0.36110187, 0.90906656),
        ),
        (
            Vec3::new(-0.9502918, 0.53238916, 0.30918577),
            Quat::from_xyzw(-0.0072079096, -0.20621997, 0.3314849, 0.9206189),
        ),
        (
            Vec3::new(-0.7785539, 0.16238275, -0.019654434),
            Quat::from_xyzw(-0.16913979, -0.03453792, 0.6675872, 0.7242418),
        ),
        (
            Vec3::new(-0.31419867, 0.11803495, 0.014000715),
            Quat::from_xyzw(-0.0017669919, 0.11659945, 0.6582562, 0.7437072),
        ),
        (
            Vec3::new(-0.7740742, 0.39329997, -0.32736695),
            Quat::from_xyzw(0.12944905, 0.2994364, 0.52754444, 0.78439635),
        ),
        (
            Vec3::new(-0.4417513, 0.19336502, -0.60713553),
            Quat::from_xyzw(0.19668949, 0.343864, 0.49972293, 0.7702908),
        ),
        (
            Vec3::new(-1.238521, 0.436781, 0.035261896),
            Quat::from_xyzw(0.20435801, 0.24412014, 0.5788878, 0.7506877),
        ),
        (
            Vec3::new(-0.9347615, 0.06597041, 0.0942678),
            Quat::from_xyzw(-0.03337449, -0.15238355, 0.6004335, 0.78431183),
        ),
        (
            Vec3::new(-0.80229604, 0.32252413, 0.34615722),
            Quat::from_xyzw(-0.007923311, -0.21153165, 0.26610404, 0.9404149),
        ),
        (
            Vec3::new(-0.11672742, 0.09941425, 0.062041),
            Quat::from_xyzw(0.07066833, 0.07402121, 0.7013095, 0.70547277),
        ),
        (
            Vec3::new(-0.27443802, 0.11544305, -0.65386957),
            Quat::from_xyzw(0.15618603, 0.24481526, 0.51660365, 0.80547637),
        ),
    ];
    for floor_support in [true, false] {
        let mut app = lab::fixture(true, lab::Scenario::Drop);
        for _ in 0..5 {
            app.update();
        }
        for mut configuration in app
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(app.world_mut())
        {
            configuration.simulation_mode = SimulationMode::CollisionOnly;
        }
        let rotation = if floor_support {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
        };
        for (segment, mut pose, mut velocity) in app
            .world_mut()
            .query::<(&Segment, &mut Transform, &mut Velocity)>()
            .iter_mut(app.world_mut())
        {
            let (position, orientation) = captured[segment.part];
            *pose = Transform::from_translation(rotation * position)
                .with_rotation(rotation * orientation);
            *velocity = Velocity::zero();
        }
        for (body, mut pose) in app
            .world_mut()
            .query_filtered::<(&RigidBody, &mut Transform), Without<Segment>>()
            .iter_mut(app.world_mut())
        {
            if *body == RigidBody::Fixed {
                pose.translation = rotation * Vec3::new(0., -0.5, 0.);
                pose.rotation = rotation;
            }
        }
        app.update();
        let bodies: Vec<_> = app
            .world_mut()
            .query::<(Entity, &Segment, &Transform)>()
            .iter(app.world())
            .map(|(e, s, t)| (e, s.part, *t))
            .collect();
        app.world_mut()
            .run_system_once(move |context: ReadRapierContext| {
                let context = context.single().unwrap();
                let threshold = velocity::Tuning::default().0.support_normal_y;
                let mut fixed_contacts = 0;
                let mut upward_contacts = 0;
                for &(entity, part, pose) in &bodies {
                    for pair in context.contact_pairs_with(entity) {
                        let first = pair.collider1() == Some(entity);
                        let other = if first {
                            pair.collider2()
                        } else {
                            pair.collider1()
                        };
                        if !pair.has_any_active_contact()
                            || !other.is_some_and(|e| fixed_support(&context, e))
                        {
                            continue;
                        }
                        for manifold in pair.manifolds() {
                            if manifold.num_solver_contacts() == 0 {
                                continue;
                            }
                            fixed_contacts += 1;
                            let normal = if first {
                                -manifold.normal()
                            } else {
                                manifold.normal()
                            };
                            if normal.y >= threshold {
                                upward_contacts += 1;
                                assert!(
                                    !matches!(part, 0 | 2 | 11),
                                    "captured core must lack direct fixed support"
                                );
                            }
                        }
                    }
                    if matches!(part, 0 | 2 | 11) {
                        let half = specs()[part].size * 0.5;
                        let extent = (pose.rotation * Vec3::X).y.abs() * half.x
                            + (pose.rotation * Vec3::Y).y.abs() * half.y
                            + (pose.rotation * Vec3::Z).y.abs() * half.z;
                        let old_probe = context
                            .cast_ray_and_get_normal(
                                pose.translation,
                                Vec3::NEG_Y,
                                extent + 0.08,
                                true,
                                QueryFilter::only_fixed().exclude_sensors(),
                            )
                            .is_some_and(|(_, hit)| hit.normal.y >= threshold);
                        assert!(
                            !old_probe,
                            "captured core{part} must miss the old support probe"
                        );
                    }
                }
                assert!(
                    fixed_contacts > 0,
                    "fixture requires actual fixed-surface solver contacts"
                );
                assert_eq!(upward_contacts > 0, floor_support);
            })
            .unwrap();
        for mut velocity in app
            .world_mut()
            .query::<&mut Velocity>()
            .iter_mut(app.world_mut())
        {
            *velocity = Velocity::zero();
        }
        for (mut brain, mut pilot) in app
            .world_mut()
            .query::<(&mut Brain, &mut velocity::Pilot)>()
            .iter_mut(app.world_mut())
        {
            brain.supported = false;
            pilot.supported = false;
        }
        app.world_mut().run_system_once(muscles::update).unwrap();
        assert!(
            app.world_mut()
                .query::<&Brain>()
                .iter(app.world())
                .all(|brain| brain.supported == floor_support)
        );
        app.world_mut().run_system_once(velocity::update).unwrap();
        for (brain, pilot) in app
            .world_mut()
            .query::<(&Brain, &velocity::Pilot)>()
            .iter(app.world())
        {
            assert!(brain.control.activation.is_finite());
            assert!(brain.targets.iter().all(|target| target.is_finite()));
            assert!(pilot.supine.is_finite());
        }
        for (pose, velocity) in app
            .world_mut()
            .query::<(&Transform, &Velocity)>()
            .iter(app.world())
        {
            assert!(pose.translation.is_finite() && pose.rotation.is_finite());
            assert!(velocity.linear.is_finite() && velocity.angular.is_finite());
        }
        assert!(
            app.world_mut()
                .query::<(&Brain, &velocity::Pilot)>()
                .iter(app.world())
                .all(|(brain, pilot)| brain.supported == floor_support
                    && pilot.supported == floor_support)
        );
    }
}

#[test]
fn private_soft_field_selector_preserves_before_first_fixed_physical_inputs() {
    fn snapshot(app: &mut App) -> Vec<(usize, serde_json::Value)> {
        let world = app.world_mut();
        assert_eq!(
            world.resource::<Time<Fixed>>().elapsed(),
            std::time::Duration::ZERO
        );
        let mut query = world.query::<(Entity, &OwnedBody, &Transform, &Velocity)>();
        let mut rows: Vec<_> = query.iter(world).filter_map(|(e, owned, pose, velocity)| {
            if owned.kind != crate::recovery::BodyKind::Ragdoll { return None; }
            let part = world.get::<Segment>(e).map(|s|s.part).or_else(||world.get::<Candidate>(e).map(|c|c.0)).unwrap();
            assert!(pose.translation.is_finite() && pose.rotation.is_finite() && pose.scale.is_finite());
            assert!(velocity.linear.is_finite() && velocity.angular.is_finite());
            assert!(world.get::<RapierRigidBodyHandle>(e).is_none());
            assert!(world.get::<RapierImpulseJointHandle>(e).is_none());
            let joint = world.get::<ImpulseJoint>(e).map(|j| {
                let parent_part=world.get::<Segment>(j.parent).map(|s|s.part).or_else(||world.get::<Candidate>(j.parent).map(|c|c.0)).unwrap();
                serde_json::json!({"parent_part":parent_part,"description":format!("{:?}",j.data.as_ref())})
            });
            let state=serde_json::json!({
                "translation":pose.translation.to_array(),"rotation":pose.rotation.to_array(),"scale":pose.scale.to_array(),
                "translation_bits":pose.translation.to_array().map(f32::to_bits),"rotation_bits":pose.rotation.to_array().map(f32::to_bits),"scale_bits":pose.scale.to_array().map(f32::to_bits),
                "global_matrix":world.get::<GlobalTransform>(e).map(|g|g.to_matrix().to_cols_array()),
                "global_matrix_bits":world.get::<GlobalTransform>(e).map(|g|g.to_matrix().to_cols_array().map(f32::to_bits)),
                "linear":velocity.linear.to_array(),"angular":velocity.angular.to_array(),
                "linear_bits":velocity.linear.to_array().map(f32::to_bits),"angular_bits":velocity.angular.to_array().map(f32::to_bits),
                "shape":world.get::<Collider>(e).map(|c|format!("{:?}",c.raw.as_typed_shape())),
                "mass":format!("{:?}",world.get::<ColliderMassProperties>(e)),
                "read_mass":format!("{:?}",world.get::<ReadMassProperties>(e)),
                "rigid_body":format!("{:?}",world.get::<RigidBody>(e)),
                "damping":format!("{:?}",world.get::<Damping>(e)),"sleep":format!("{:?}",world.get::<Sleeping>(e)),
                "friction":format!("{:?}",world.get::<Friction>(e)),"restitution":format!("{:?}",world.get::<Restitution>(e)),
                "hard_ccd":format!("{:?}",world.get::<Ccd>(e)),"soft_ccd":format!("{:?}",world.get::<SoftCcd>(e)),
                "extra_solver":format!("{:?}",world.get::<AdditionalSolverIterations>(e)),
                "extra_pgs":format!("{:?}",world.get::<AdditionalPgsIterations>(e)),
                "muscle":world.get::<Muscle>(e).map(|m|(m.activation,m.target.to_array())),
                "brain":world.get::<Brain>(e).map(|b|serde_json::json!({"control":format!("{:?}",b.control),"targets":b.targets.map(|q|q.to_array()),"supported":b.supported,"roll_assisted":b.roll_assisted,"frontal_release":b.frontal_release})),
                "pilot":world.get::<velocity::Pilot>(e).map(|p|serde_json::json!({"state":format!("{:?}",p.state),"impulses":p.impulses,"supported":p.supported,"supine":p.supine,"guide_impulses":p.guide_impulses,"guide_blocked":p.guide_blocked})),
                "external_force":format!("{:?}",world.get::<ExternalForce>(e)),"external_impulse":format!("{:?}",world.get::<ExternalImpulse>(e)),
                "gravity":format!("{:?}",world.get::<GravityScale>(e)),"locked_axes":format!("{:?}",world.get::<LockedAxes>(e)),
                "collision_groups":format!("{:?}",world.get::<CollisionGroups>(e)),"solver_groups":format!("{:?}",world.get::<SolverGroups>(e)),
                "joint":joint,
                "backend_body_absent":world.get::<RapierRigidBodyHandle>(e).is_none(),
                "backend_joint_absent":world.get::<RapierImpulseJointHandle>(e).is_none()
            });
            Some((part,state))
        }).collect();
        rows.sort_by_key(|row| row.0);
        rows
    }
    for enabled in [true, false] {
        let mut immediate = lab::fixture(enabled, lab::Scenario::HingeStress);
        let mut queued = lab::physical_fixture(enabled, lab::Scenario::HingeStress);
        let a = snapshot(&mut immediate);
        let b = snapshot(&mut queued);
        assert_eq!(a.len(), if enabled { 16 } else { 11 });
        assert_eq!(
            a, b,
            "before-first-Fixed physical inputs must match; no body IDs or presentation components are compared"
        );
        eprintln!(
            "RAGDOLL_PRE_FIXED_INPUTS anatomy={enabled} parts={} exact=true fixed_elapsed_ns=0",
            a.len()
        );
    }
}

#[test]
fn private_band_policy_marks_actual16_and_certifies_buffer_hits() {
    const CHILD_FLAG: &str = "ROADDASH_TEST_BUFFER_POLICY_CHILD";
    if !std::env::var_os(CHILD_FLAG).is_some_and(|v| v == "1") {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(
                "biomechanics::tests::private_band_policy_marks_actual16_and_certifies_buffer_hits",
            )
            .args(["--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD_FLAG, "1")
            .output()
            .expect("spawn isolated buffer-policy regression");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "isolated buffer-policy child failed: {stdout}\n{stderr}"
        );
        assert!(
            stdout.contains("running 1 test") && stdout.contains("1 passed;"),
            "expected exactly one successful child test: {stdout}\n{stderr}"
        );
        eprintln!("{stdout}{stderr}");
        return;
    }

    use bevy::ecs::system::RunSystemOnce;
    for enabled in [false, true] {
        let before = bevy_rapier3d::rapier::dynamics::private_buffer_certificate_coverage();
        let mut app = lab::fixture(enabled, lab::Scenario::EjectionHigh);
        for _ in 0..180 {
            app.update();
        }
        let expected = if enabled { 16 } else { 11 };
        app.world_mut().run_system_once(move |context:ReadRapierContext, parts:Query<(Entity,&OwnedBody,Option<&Ccd>,Option<&SoftCcd>)>| {
            let context=context.single().unwrap();
            let rows:Vec<_>=parts.iter().filter(|(_,owned,..)|owned.kind==crate::recovery::BodyKind::Ragdoll).collect();
            assert_eq!(rows.len(),expected);
            let mut marked=0;
            for (entity,_,hard,soft) in rows {
                let handle=context.rigidbody_set.entity2body()[&entity];
                let body=&context.rigidbody_set.bodies[handle];
                if enabled {
                    assert!(hard.is_none());
                    assert_eq!(soft.unwrap().prediction,0.35);
                    assert_eq!(soft.unwrap().compatibility,CcdCompatibility::CertifiedBufferSeparation);
                    assert!(!body.is_ccd_enabled());
                    assert_eq!(body.soft_ccd_prediction(),0.35);
                    assert_eq!(body.ccd_compatibility(),bevy_rapier3d::rapier::dynamics::CcdCompatibility::CertifiedBufferSeparation);
                    marked+=1;
                } else {
                    assert!(hard.is_some_and(|flag|flag.enabled));
                    assert!(soft.is_none());
                    assert!(body.is_ccd_enabled());
                    assert_eq!(body.ccd_compatibility(),bevy_rapier3d::rapier::dynamics::CcdCompatibility::Modern);
                }
            }
            let after=bevy_rapier3d::rapier::dynamics::private_buffer_certificate_coverage();
            let delta=std::array::from_fn::<_,6,_>(|j|after[j]-before[j]);
            assert_eq!(marked,if enabled {16} else {0});
            if enabled {assert!(delta[1]>0 && delta[5]>0,"actual eligible and certified witness required: {delta:?}");} else {assert_eq!(delta,[0;6]);}
            eprintln!("RAGDOLL_BUFFER_POLICY_WITNESS anatomy={enabled} bodies={expected} marked={marked} buffer_coverage={delta:?}");
        }).unwrap();
    }
}

#[test]
fn gjk_tetrahedron_face_reduction_preserves_all_previous_vertices() {
    use bevy_rapier3d::rapier::{
        math::Vector,
        parry::query::gjk::{CsoPoint, VoronoiSimplex},
    };
    let a = Vector::new(-1., -1., 1.);
    let b = Vector::new(1., -1., 1.);
    let c = Vector::new(0., 1., 1.);
    for (d, expected_active) in [
        (Vector::new(0., 2., 0.2), [a, b, Vector::new(0., 2., 0.2)]),
        (Vector::new(2., -1., 0.2), [a, Vector::new(2., -1., 0.2), c]),
        (
            Vector::new(-2., -1., 0.2),
            [Vector::new(-2., -1., 0.2), b, c],
        ),
    ] {
        let mut simplex = VoronoiSimplex::new();
        simplex.reset(CsoPoint::single_point(a));
        simplex.project_origin_and_reduce();
        assert!(simplex.add_point(CsoPoint::single_point(b)));
        simplex.project_origin_and_reduce();
        assert!(simplex.add_point(CsoPoint::single_point(c)));
        simplex.project_origin_and_reduce();
        assert_eq!(simplex.dimension(), 2);
        let previous = std::array::from_fn::<_, 3, _>(|i| *simplex.point(i));
        let weights = std::array::from_fn::<_, 3, _>(|i| simplex.proj_coord(i));
        assert!(simplex.add_point(CsoPoint::single_point(d)));
        assert!(simplex.project_origin_and_reduce().is_finite());
        assert_eq!(simplex.dimension(), 2);
        assert_eq!(simplex.prev_dimension(), 2);
        for i in 0..3 {
            assert_eq!(*simplex.prev_point(i), previous[i]);
            assert_eq!(simplex.prev_proj_coord(i), weights[i]);
            assert_eq!(simplex.point(i).point, expected_active[i]);
        }
    }
}

#[test]
fn separated_rotated_cuboid_contact_agrees_with_distance_and_intersection() {
    use bevy_rapier3d::rapier::{
        math::{Pose, Rotation, Vector},
        parry::{query, shape::Cuboid},
    };
    // Exact saved first-excess sample; all eight corners lie below the ceiling.
    // Prior witness reconstruction mixed old barycentric weights with overwritten vertices.
    let moving_pose = Pose::from_parts(
        Vector::new(
            f32::from_bits(0x3e6462ba),
            f32::from_bits(0x3ffa762b),
            f32::from_bits(0xc159cce6),
        ),
        Rotation::from_xyzw(
            f32::from_bits(0x3e06000f),
            f32::from_bits(0xbf44de7e),
            f32::from_bits(0x3e1d06b1),
            f32::from_bits(0x3f1b4a6e),
        ),
    );
    let target_pose = Pose::from_parts(
        Vector::new(
            f32::from_bits(0x00000000),
            f32::from_bits(0x400e6666),
            f32::from_bits(0x00000000),
        ),
        Rotation::IDENTITY,
    );
    let moving = Cuboid::new(Vector::new(0.45, 0.18, 0.18));
    let target = Cuboid::new(Vector::new(20., 0.025, 20.));
    assert!(moving_pose.rotation.is_normalized());
    let mut maximum_y = f32::NEG_INFINITY;
    for mask in 0..8 {
        let h = moving.half_extents;
        let corner = Vector::new(
            if mask & 1 == 0 { -h.x } else { h.x },
            if mask & 2 == 0 { -h.y } else { h.y },
            if mask & 4 == 0 { -h.z } else { h.z },
        );
        let world = moving_pose.transform_point(corner);
        assert!(world.is_finite());
        maximum_y = maximum_y.max(world.y);
    }
    assert!(maximum_y < target_pose.translation.y - target.half_extents.y);
    assert!(
        !query::intersection_test(&moving_pose, &moving, &target_pose, &target)
            .unwrap()
            .intersecting
    );
    assert!(
        query::distance(&moving_pose, &moving, &target_pose, &target)
            .unwrap()
            .distance
            > 0.0
    );
    let contact = query::contact(&moving_pose, &moving, &target_pose, &target, 0.0).unwrap();
    assert!(contact.is_none_or(|c| c.dist >= 0.0));
}
