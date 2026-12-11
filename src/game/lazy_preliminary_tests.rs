use super::*;

fn fixture(eager: bool, wall: bool) -> App {
    let mut app = crate::game::tests::simulation();
    app.insert_resource(EagerPreliminary(eager));
    app.init_resource::<crate::diagnostics::Metrics>();
    let mut definition = app.world().resource::<Track>().definition.clone();
    definition.closed = false;
    definition.control_points.truncate(4);
    for (i, point) in definition.control_points.iter_mut().enumerate() {
        point.position = [0., 0.1, i as f32 * 2000.];
        point.bank_degrees = 0.;
        point.half_width = 8.;
    }
    definition.checkpoints.last_mut().unwrap().fraction = 1.;
    app.insert_resource(Track::from_definition(definition).unwrap());
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.world_mut().resource_mut::<Race>().elapsed = 10.;
    for (id, progress, lane) in [(1, 30., 2.), (4, 42., -2.), (9, 54., 2.)] {
        let mut rider = Rider::new(id);
        rider.progress = progress;
        rider.lane = lane;
        rider.attack = 1000.;
        let (position, rotation) = app.world().resource::<Track>().sample(progress, lane);
        app.world_mut().spawn((
            rider,
            Transform::from_translation(position).with_rotation(rotation),
            Visibility::Visible,
            recovery::bike_body(),
        ));
    }
    let (position, rotation) = app.world().resource::<Track>().sample(85., 2.);
    app.world_mut().spawn((
        Traffic {
            route: 0,
            progress: 85.,
            lane: 2.,
            speed: 3.,
        },
        TrafficYield {
            cruise: Some(3.),
            ..default()
        },
        Transform::from_translation(position).with_rotation(rotation),
        RigidBody::KinematicPositionBased,
        Collider::compound(vec![(
            Vec3::Y * 0.8,
            Quat::IDENTITY,
            Collider::cuboid(0.9, 0.7, 2.2),
        )]),
    ));
    if wall {
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(12., 2., 0.3),
            Transform::from_xyz(0., 1.5, 125.),
        ));
    }
    app
}

fn trace(app: &mut App) -> Vec<(usize, Vec<u32>, String)> {
    let world = app.world_mut();
    let mut query = world.query::<(
        &Rider,
        &Transform,
        Option<&Velocity>,
        &Recovery,
        Option<&crate::vehicle::BikeState>,
    )>();
    let mut rows = Vec::new();
    for (rider, pose, velocity, recovery, bike) in query.iter(world) {
        let mut words = [
            rider.progress,
            rider.lane,
            rider.speed,
            rider.health,
            rider.nitro,
            rider.lean,
            rider.raw_steer,
            rider.ai_static_guard_until,
            rider.hop_height,
            rider.hop_velocity,
            rider.drive_intent.throttle_amount,
            rider.drive_intent.brake_amount,
            rider.drive_intent.steer,
        ]
        .map(f32::to_bits)
        .to_vec();
        words.extend(pose.translation.to_array().map(f32::to_bits));
        words.extend(pose.rotation.to_array().map(f32::to_bits));
        words.extend(rider.motion_velocity.to_array().map(f32::to_bits));
        if let Some(velocity) = velocity {
            words.extend(velocity.linear.to_array().map(f32::to_bits));
            words.extend(velocity.angular.to_array().map(f32::to_bits));
        }
        if let Some(bike) = bike {
            words.extend(bike.position.to_array().map(f32::to_bits));
            words.extend(bike.velocity.to_array().map(f32::to_bits));
            words.extend(
                [
                    bike.yaw,
                    bike.lean,
                    bike.slip,
                    bike.slip_angle,
                    bike.yaw_rate,
                    bike.rpm,
                    bike.damage,
                ]
                .map(f32::to_bits),
            );
            words.extend(bike.grounded.map(u32::from));
        }
        rows.push((
            rider.id,
            words,
            format!(
                "{:?}/{:?}/{:?}/{:?}/{:?}/{:?}",
                rider.drive_intent,
                rider.ai_plan,
                rider.ai_held_plan,
                rider.ai_pass,
                rider.ai_escape,
                recovery.stage
            ),
        ));
    }
    rows.sort_by_key(|row| row.0);
    rows
}

#[test]
fn deferred_preliminary_keeps_fixed_controller_decisions_and_physics_exact() {
    for wall in [false, true] {
        let mut eager = fixture(true, wall);
        let mut lazy = fixture(false, wall);
        let mut moving = false;
        let mut avoiding = false;
        for tick in 0..600 {
            eager.update();
            lazy.update();
            assert_eq!(
                trace(&mut eager),
                trace(&mut lazy),
                "wall={wall} fixed tick={tick}"
            );
            let world = lazy.world_mut();
            for rider in world
                .query::<&Rider>()
                .iter(world)
                .filter(|rider| !rider.human_controlled())
            {
                moving |= rider.speed > 5.;
                avoiding |= rider.ai_plan.is_some_and(|plan| plan.avoiding);
            }
        }
        let old = eager
            .world()
            .resource::<crate::diagnostics::Metrics>()
            .ai_work;
        let new = lazy
            .world()
            .resource::<crate::diagnostics::Metrics>()
            .ai_work;
        assert!(
            moving && avoiding,
            "fixture must cover motion and real obstacle decisions"
        );
        assert!(new.plan_reuses > 0);
        assert_eq!(old.plan_reuses, new.plan_reuses);
        assert_eq!(old.plan_searches, new.plan_searches);
        assert_eq!(old.static_casts, new.static_casts);
        assert_eq!(old.static_requests, new.static_requests);
        assert_eq!(
            old.preliminary_searches - new.preliminary_searches,
            new.plan_reuses
        );
        println!(
            "LAZY_PRELIMINARY wall={wall} eager={} lazy={} reused={} actual_casts={}",
            old.preliminary_searches, new.preliminary_searches, new.plan_reuses, new.static_casts
        );
    }
}
