//! Production fixed-step regressions for RFU-AI, with normal solid bike bodies.
use super::tests::simulation;
use super::*;

#[test]
fn close_rider_pairs_and_chains_make_bounded_progress_without_mutual_stopping() {
    for count in [2, 4] {
        let mut app = simulation();
        let mut definition = app.world().resource::<Track>().definition.clone();
        for point in &mut definition.control_points {
            point.half_width = 6.5;
        }
        app.insert_resource(Track::from_definition(definition).unwrap());
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
        let mut owners = vec![];
        for index in 0..count {
            let mut rider = Rider::new(index + 1);
            rider.progress = 30. + index as f32 * 8.;
            rider.lane = 2.;
            // Isolate driving feedback, retaining solid bodies and real forces.
            rider.attack = 1000.;
            let (p, q) = app
                .world()
                .resource::<Track>()
                .sample(rider.progress, rider.lane);
            owners.push(
                app.world_mut()
                    .spawn((
                        rider,
                        Transform::from_translation(p).with_rotation(q),
                        Visibility::Visible,
                        recovery::bike_body(),
                    ))
                    .id(),
            );
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().resource_mut::<Race>().elapsed = 10.;
        let mut stopped = vec![0_u32; count];
        let mut max_stopped = vec![0_u32; count];
        for _ in 0..900 {
            app.update();
            for (i, owner) in owners.iter().enumerate() {
                let r = app.world().get::<Rider>(*owner).unwrap();
                stopped[i] = if r.speed < 0.5 { stopped[i] + 1 } else { 0 };
                max_stopped[i] = max_stopped[i].max(stopped[i]);
                assert_eq!(
                    app.world().get::<Recovery>(*owner).unwrap().stage,
                    RecoveryStage::Riding
                );
                assert_eq!(r.health, 100.);
            }
        }
        for (i, owner) in owners.iter().enumerate() {
            let r = app.world().get::<Rider>(*owner).unwrap();
            println!(
                "RFU-AI count={count} id={} station={} speed={} decision={:?} target={:?} stopped_ticks={}",
                r.id,
                r.progress,
                r.speed,
                r.combat_mind.decision,
                r.combat_mind.target_id(),
                max_stopped[i]
            );
            assert!(r.progress > 130. && r.speed > 5. && max_stopped[i] < 300);
        }
    }
}

#[test]
fn sidewalk_flee_goal_rejects_solid_outer_wall_before_physical_contact() {
    let mut app = simulation();
    let mut definition = app.world().resource::<Track>().definition.clone();
    for point in &mut definition.control_points {
        point.half_width = 6.5;
    }
    app.insert_resource(Track::from_definition(definition).unwrap());
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    let mut rider = Rider::new(1);
    rider.progress = 0.;
    rider.lane = 2.;
    rider.speed = 20.;
    rider.attack = 1000.;
    // The nearby attacker requests the blocked right-side sidewalk line.
    while rider.combat_mind.struck_by(0) != rr_core::rival_ai::Response::Flee {}
    let (p, q) = app.world().resource::<Track>().sample(0., 2.);
    rider.motion_velocity = q * Vec3::Z * rider.speed;
    let owner = app
        .world_mut()
        .spawn((
            rider,
            Transform::from_translation(p).with_rotation(q),
            Visibility::Visible,
            recovery::bike_body(),
        ))
        .id();
    // Place the existing player attacker inside the ten-metre response
    // radius. Without a nearby target Flee requests the current lane, so the
    // test would never exercise the blocked sidewalk goal.
    let (attacker_position, attacker_rotation) = app.world().resource::<Track>().sample(0., -2.);
    let mut player_query = app.world_mut().query::<(Entity, &Rider)>();
    let attacker_entity = player_query
        .iter(app.world())
        .find(|(_, r)| r.id == 0)
        .unwrap()
        .0;
    let mut attacker = app.world_mut().get_mut::<Rider>(attacker_entity).unwrap();
    attacker.progress = 0.;
    attacker.lane = -2.;
    attacker.attack = 1000.;
    *app.world_mut()
        .get_mut::<Transform>(attacker_entity)
        .unwrap() = Transform::from_translation(attacker_position).with_rotation(attacker_rotation);
    let (p, q) = app.world().resource::<Track>().sample(40., 5.);
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(2.0, 1.0, 3.0),
        Transform::from_translation(p + Vec3::Y).with_rotation(q),
    ));
    // Rapier must import the resident fixed wall before the first racing plan.
    for _ in 0..4 {
        app.update();
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.world_mut().resource_mut::<Race>().elapsed = 10.;
    for _ in 0..3 {
        app.update();
    }
    let first_plan = app.world().get::<Rider>(owner).unwrap().ai_plan.unwrap();
    let first_rider = app.world().get::<Rider>(owner).unwrap();
    assert_eq!(
        first_rider.combat_mind.decision,
        rr_core::rival_ai::Decision::Flee
    );
    assert!(
        first_rider.ai_static_guard_until > app.world().resource::<Race>().elapsed,
        "blocked flee goal had no resident-static rejection: {first_plan:?}"
    );
    assert!(
        first_plan.lane < 3.5,
        "solid sidewalk goal was accepted: {first_plan:?}"
    );
    let mut passed = false;
    for _ in 0..600 {
        app.update();
        let r = app.world().get::<Rider>(owner).unwrap();
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding
        );
        assert_eq!(r.health, 100.);
        if r.progress > 50. {
            passed = true;
        }
    }
    let final_rider = app.world().get::<Rider>(owner).unwrap();
    assert!(
        passed,
        "the rider did not clear the solid-walled sidewalk: station={} lane={} speed={} plan={:?}",
        final_rider.progress, final_rider.lane, final_rider.speed, final_rider.ai_plan
    );
}

#[test]
fn rider_physically_passes_in_opposite_lane_and_returns() {
    let mut app = simulation();
    let mut definition = app.world().resource::<Track>().definition.clone();
    for point in &mut definition.control_points {
        point.half_width = 3.;
    }
    app.insert_resource(Track::from_definition(definition).unwrap());
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    let mut rider = Rider::new(1);
    rider.progress = 20.;
    rider.lane = 2.;
    rider.speed = 20.;
    rider.attack = 1000.;
    let (p, q) = app
        .world()
        .resource::<Track>()
        .sample(rider.progress, rider.lane);
    rider.motion_velocity = q * Vec3::Z * rider.speed;
    let owner = app
        .world_mut()
        .spawn((
            rider,
            Transform::from_translation(p).with_rotation(q),
            Visibility::Visible,
            recovery::bike_body(),
        ))
        .id();
    let (p, q) = app.world().resource::<Track>().sample(100., 2.);
    let car = app
        .world_mut()
        .spawn((
            Traffic {
                route: 0,
                progress: 100.,
                lane: 2.,
                speed: 10.,
            },
            Transform::from_translation(p).with_rotation(q),
            RigidBody::KinematicPositionBased,
            Collider::compound(vec![(
                Vec3::Y * 0.95,
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]),
        ))
        .id();
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.world_mut().resource_mut::<Race>().elapsed = 10.;
    let mut borrowed = false;
    let mut returned = false;
    let mut minimum = f32::MAX;
    for _ in 0..1200 {
        app.update();
        let r = app.world().get::<Rider>(owner).unwrap();
        let c = app.world().get::<Traffic>(car).unwrap();
        borrowed |= r.lane < -1.;
        returned |= borrowed && r.progress > c.progress + 15. && r.lane > 0.65;
        let a = app.world().get::<Transform>(owner).unwrap().translation;
        let b = app.world().get::<Transform>(car).unwrap().translation;
        minimum = minimum.min(a.xz().distance(b.xz()));
        assert_eq!(r.health, 100.);
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding
        );
        if returned {
            break;
        }
    }
    let r = app.world().get::<Rider>(owner).unwrap();
    println!(
        "RFU-AI opposite pass borrowed={borrowed} returned={returned} minimum={minimum} progress={} lane={} speed={} plan={:?}",
        r.progress, r.lane, r.speed, r.ai_plan
    );
    assert!(borrowed && returned && minimum > 2.);
}

#[test]
fn role_free_rider_chain_physically_passes_a_stationary_human_player() {
    for (count, width, compressed) in [
        (1, 6.5, false),
        (1, 6.5, true),
        (3, 6.5, false),
        (3, 3.0, false),
        (3, 3.0, true),
    ] {
        let mut app = simulation();
        let mut definition = app.world().resource::<Track>().definition.clone();
        for point in &mut definition.control_points {
            point.half_width = width;
        }
        app.insert_resource(Track::from_definition(definition).unwrap());
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
        let player = app
            .world_mut()
            .query::<(Entity, &Rider)>()
            .iter(app.world())
            .find(|(_, r)| r.id == 0)
            .unwrap()
            .0;
        // On the narrow road neither outbound edge clears the parked bike.
        let lane = if width < 4. { 1. } else { 2. };
        let (p, q) = app.world().resource::<Track>().sample(100., lane);
        let mut human = Rider::new(0);
        human.progress = 100.;
        human.lane = lane;
        app.world_mut().entity_mut(player).insert((
            human,
            Transform::from_translation(p).with_rotation(q),
            Velocity::zero(),
            crate::vehicle::BikeState {
                position: p,
                yaw: q.to_euler(EulerRot::YXZ).0,
                ..default()
            },
        ));
        let close_pair = count == 1 && compressed;
        let mut followers = Vec::new();
        for id in 1..=count {
            let mut r = Rider::new(id);
            r.progress = if close_pair {
                97.26
            } else if compressed {
                100. - id as f32 * 4.7
            } else {
                65. - id as f32 * 15.
            };
            r.lane = if close_pair { lane - 0.55 } else { lane };
            r.speed = if compressed { 0. } else { 20. };
            r.attack = 1000.; // Driving fixture; keep all physical bodies and contacts.
            let (p, q) = app.world().resource::<Track>().sample(r.progress, r.lane);
            r.motion_velocity = q * Vec3::Z * r.speed;
            followers.push(
                app.world_mut()
                    .spawn((
                        r,
                        Transform::from_translation(p).with_rotation(q),
                        Visibility::Visible,
                        recovery::bike_body(),
                    ))
                    .id(),
            );
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().resource_mut::<Race>().elapsed = 10.;
        let mut stops = vec![0; count];
        let mut longest = vec![0; count];
        let mut reverse_pulses = vec![0; count];
        let mut was_reversing = vec![false; count];
        let mut minimum = f32::MAX;
        let mut borrowed = false;
        let mut elapsed_ticks = 0;
        for tick in 0..if compressed { 1800 } else { 1200 } {
            app.update();
            elapsed_ticks = tick + 1;
            let parked = app.world().get::<Rider>(player).unwrap();
            assert!(parked.human_controlled() && parked.speed.abs() < 0.5);
            assert_eq!(parked.health, 100.);
            assert_eq!(
                app.world().get::<Recovery>(player).unwrap().stage,
                RecoveryStage::Riding
            );
            let human_position = app.world().get::<Transform>(player).unwrap().translation;
            for (index, entity) in followers.iter().enumerate() {
                let r = app.world().get::<Rider>(*entity).unwrap();
                let p = app.world().get::<Transform>(*entity).unwrap().translation;
                minimum = minimum.min(p.xz().distance(human_position.xz()));
                stops[index] = if r.speed < 0.5 { stops[index] + 1 } else { 0 };
                longest[index] = longest[index].max(stops[index]);
                let reversing = r.ai_drive.reversing();
                reverse_pulses[index] += usize::from(reversing && !was_reversing[index]);
                was_reversing[index] = reversing;
                borrowed |= r.lane < -0.65;
                if width < 4. && tick % 120 == 0 {
                    println!(
                        "NARROW compressed={compressed} tick={tick} id={} station={} lane={} speed={} target={:?} decision={:?} plan={:?} committed={:?} home={:?} escape={} throttle={} brake={}",
                        r.id,
                        r.progress,
                        r.lane,
                        r.speed,
                        r.combat_mind.target_id(),
                        r.combat_mind.decision,
                        r.ai_plan,
                        r.ai_pass.committed_lane(),
                        r.ai_pass.home_lane(),
                        r.ai_escape.active(),
                        r.drive_intent.throttle_strength(),
                        r.drive_intent.brake_strength()
                    );
                }
                let bounds = ai_free_bounds(app.world().resource::<Track>(), r.route, r.progress);
                assert!(
                    r.lane > bounds.0 - 0.5 && r.lane < bounds.1 + 0.5,
                    "compressed={compressed} id={} left usable corridor at {} {bounds:?}",
                    r.id,
                    r.lane
                );
                assert_eq!(r.health, 100.);
                assert_eq!(
                    app.world().get::<Recovery>(*entity).unwrap().stage,
                    RecoveryStage::Riding
                );
            }
            if followers.iter().all(|entity| {
                let r = app.world().get::<Rider>(*entity).unwrap();
                r.progress > parked.progress + 30. && r.speed > 5.
            }) {
                break;
            }
        }
        let parked = app.world().get::<Rider>(player).unwrap();
        let progress: Vec<_> = followers
            .iter()
            .map(|e| app.world().get::<Rider>(*e).unwrap().progress)
            .collect();
        println!(
            "RFU-AI stationary human count={count} width={width} compressed={compressed} player={} progress={progress:?} longest_stop_ticks={longest:?} reverse_pulses={reverse_pulses:?} elapsed_ticks={elapsed_ticks} minimum={minimum} borrowed={borrowed}",
            parked.progress
        );
        assert!(progress.iter().all(|p| *p > parked.progress + 30.));
        assert!(longest.iter().all(|ticks| *ticks < 300));
        if close_pair {
            assert!(longest[0] <= 45, "stopped for {} ticks", longest[0]);
            assert!(
                elapsed_ticks <= 480,
                "close pass took {elapsed_ticks} ticks"
            );
        }
        if compressed {
            assert!(reverse_pulses.iter().all(|count| *count > 0 && *count <= 2));
        } else {
            assert!(reverse_pulses.iter().all(|count| *count == 0));
        }
        // Match the existing solid-bike fixture's clearance; cars need a wider envelope.
        assert!(minimum > 1.2);
        if width < 4. {
            assert!(borrowed);
        }
    }
}

#[test]
fn racer_avoids_actual_incoming_civilian_lane_change() {
    let mut app = simulation();
    app.insert_resource(Track::metropolis().unwrap());
    // Real sampler surface, with enough road before/after the encounter. The
    // legacy simulation track intentionally has no civilian passing policy.
    let mut vertices = vec![];
    let mut indices = vec![];
    for i in 0..=180_u32 {
        let station = 1000. + i as f32 * 5.;
        for lane in [-9., 9.] {
            vertices.push(
                app.world()
                    .resource::<Track>()
                    .street_sample(0, station, lane)
                    .0,
            );
        }
        if i > 0 {
            let k = i * 2;
            indices.extend([[k - 2, k - 1, k], [k - 1, k + 1, k]]);
        }
    }
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::trimesh(vertices, indices).unwrap(),
        world::Ground,
        Transform::default(),
    ));
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    let existing: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .iter(app.world())
        .collect();
    for entity in existing {
        app.world_mut().despawn(entity);
    }
    let mut rider = Rider::new(1);
    rider.progress = 1150.;
    rider.lane = -3.1;
    rider.speed = 25.;
    rider.attack = 1000.;
    let (p, q) = app
        .world()
        .resource::<Track>()
        .sample(rider.progress, rider.lane);
    rider.motion_velocity = q * Vec3::Z * rider.speed;
    let owner = app
        .world_mut()
        .spawn((
            rider,
            Transform::from_translation(p).with_rotation(q),
            Visibility::Visible,
            recovery::bike_body(),
        ))
        .id();
    let mut cars = vec![];
    for (progress, speed) in [(1400., -18.), (1370., -6.)] {
        let track = app.world().resource::<Track>();
        let (home, _, _) = civilian_lanes(track, 0, progress, -1., 0, 0.);
        let (p, q) = track.street_sample(0, progress, home);
        cars.push(
            app.world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        progress,
                        lane: home,
                        speed,
                    },
                    TrafficYield {
                        cruise: Some(speed),
                        ..default()
                    },
                    Transform::from_translation(p)
                        .with_rotation(q * Quat::from_rotation_y(std::f32::consts::PI)),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                ))
                .id(),
        );
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.world_mut().resource_mut::<Race>().elapsed = 10.;
    let mut max_blend = 0_f32;
    let mut measured_motion = false;
    let mut avoiding = false;
    let mut minimum = f32::MAX;
    for _ in 0..900 {
        app.update();
        let r = app.world().get::<Rider>(owner).unwrap();
        assert_eq!(r.health, 100.);
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding
        );
        assert!(r.lane.abs() < 9.);
        avoiding |= r.ai_plan.is_some_and(|plan| plan.avoiding);
        let rider_position = app.world().get::<Transform>(owner).unwrap().translation;
        for car in &cars {
            let pose = app.world().get::<Transform>(*car).unwrap();
            minimum = minimum.min(rider_position.xz().distance(pose.translation.xz()));
            assert!(app.world().get::<Collider>(*car).is_some());
        }
        let y = app.world().get::<TrafficYield>(cars[0]).unwrap();
        max_blend = max_blend.max(y.passing.blend);
        measured_motion |= y.lateral_speed.abs() > 0.25 && y.lateral_goal.is_some();
        if r.progress > 1650. {
            break;
        }
    }
    let r = app.world().get::<Rider>(owner).unwrap();
    println!(
        "RFU-AI civilian interaction blend={max_blend} measured_motion={measured_motion} avoiding={avoiding} minimum={minimum} station={} speed={}",
        r.progress, r.speed
    );
    assert!(max_blend > 0.5 && measured_motion && avoiding);
    assert!(minimum > 2.);
    assert!(r.progress > 1500. && r.speed > 5.);
}

/// A long, unobstructed physical straight isolates engine drive from curves,
/// player mistakes and civilian planner safety braking.
fn straight_simulation() -> App {
    let mut app = simulation();
    let mut definition = app.world().resource::<Track>().definition.clone();
    definition.closed = false;
    definition.control_points.truncate(4);
    for (i, p) in definition.control_points.iter_mut().enumerate() {
        p.position = [0., 0.1, i as f32 * 2000.];
        p.bank_degrees = 0.;
        p.half_width = 8.;
    }
    definition.checkpoints.last_mut().unwrap().fraction = 1.;
    app.insert_resource(Track::from_definition(definition).unwrap());
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    let world = app.world_mut();
    let riders: Vec<_> = world
        .query_filtered::<Entity, With<Rider>>()
        .iter(world)
        .collect();
    for entity in riders {
        world.despawn(entity);
    }
    let floors: Vec<_> = world
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(world)
        .collect();
    for entity in floors {
        world
            .entity_mut(entity)
            .insert(Collider::cuboid(10000., 0.5, 10000.));
    }
    world.resource_mut::<Race>().phase = Phase::Racing;
    world.resource_mut::<Race>().elapsed = 10.;
    app
}

fn straight_rider(app: &mut App, id: usize, station: f32, lane: f32) -> Entity {
    let mut rider = Rider::new(id);
    rider.progress = station;
    rider.lane = lane;
    let (p, q) = app.world().resource::<Track>().sample(station, lane);
    app.world_mut()
        .spawn((
            rider,
            Transform::from_translation(p).with_rotation(q),
            Visibility::Visible,
            recovery::bike_body(),
        ))
        .id()
}

#[test]
fn medium_pace_recovers_more_ground_after_one_early_crash() {
    use rr_core::pursuit::RivalDifficulty::{Hard, Medium};
    let mut gaps = Vec::new();
    for difficulty in [Hard, Medium] {
        let mut app = straight_simulation();
        app.world_mut().resource_mut::<Race>().rival_difficulty = difficulty;
        let player = straight_rider(&mut app, 0, 200., -4.);
        let rival = straight_rider(&mut app, 3, 220., 4.);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        let gap = |app: &App| {
            app.world().get::<Rider>(rival).unwrap().progress
                - app.world().get::<Rider>(player).unwrap().progress
        };
        for _ in 0..600 {
            app.update();
        }
        let before = gap(&app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyW);
        app.world_mut().get_mut::<Rider>(player).unwrap().health = 0.;
        let mut saw_crash = false;
        let mut remount = None;
        for tick in 0..2400 {
            app.update();
            let stage = app.world().get::<Recovery>(player).unwrap().stage;
            saw_crash |= stage == RecoveryStage::Falling;
            if saw_crash && stage == RecoveryStage::Riding {
                remount = Some((tick, gap(&app)));
                break;
            }
        }
        let recovery = app.world().get::<Recovery>(player).unwrap();
        assert!(
            remount.is_some(),
            "{difficulty:?} failed to remount: saw crash {saw_crash}, stage {:?}",
            recovery.stage,
        );
        let (tick, on_remount) = remount.unwrap();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        for _ in 0..1800 {
            app.update();
        }
        let after = gap(&app);
        for _ in 0..1800 {
            app.update();
        }
        let later = gap(&app);
        let player_state = app.world().get::<Rider>(player).unwrap();
        let rival_state = app.world().get::<Rider>(rival).unwrap();
        println!(
            "RIVAL-PACE {difficulty:?}: before {before:.1}m, remount {:.2}s gap {on_remount:.1}m, +30s {after:.1}m, +60s {later:.1}m; player at {:.1}m lane {:.1}m speed {:.1}m/s, rival speed {:.1}m/s",
            tick as f32 / 60.,
            player_state.progress,
            player_state.lane,
            player_state.speed,
            rival_state.speed,
        );
        gaps.push((on_remount, after, later));
    }
    assert!(gaps[1].0 - gaps[1].1 > gaps[0].0 - gaps[0].1);
    assert!(gaps[1].2 < gaps[1].1);
}

#[test]
fn physical_rival_reaches_competitive_unboosted_pace_at_all_render_rates() {
    let mut rival_speeds = vec![];
    for fps in [30, 60, 120] {
        let mut speeds = vec![];
        for id in [0, 3] {
            let mut app = straight_simulation();
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / fps as f64),
            ));
            let owner = straight_rider(&mut app, id, 200., 2.);
            if id == 0 {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::KeyW);
            }
            for _ in 0..fps * 20 {
                app.update();
            }
            let r = app.world().get::<Rider>(owner).unwrap();
            println!(
                "AI-PACE fps={fps} id={id} speed={} progress={} throttle={}",
                r.speed,
                r.progress,
                r.drive_intent.throttle_strength()
            );
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Riding
            );
            assert!(r.progress > 650. && r.speed > 40. && r.speed <= 55.);
            speeds.push(r.speed);
        }
        let cap = rr_core::pursuit::HARD_RIVAL_TOP_MPS;
        assert!(
            speeds[1] <= cap + 0.25 && speeds[1] >= cap * 0.88,
            "rival/player {speeds:?}"
        );
        rival_speeds.push(speeds[1]);
    }
    assert!(
        rival_speeds
            .iter()
            .all(|speed| (speed - rival_speeds[0]).abs() < 0.5)
    );
}

#[test]
fn physical_rivals_start_and_land_authored_strikes_without_injected_attack_events() {
    for (id, target_id, target_station, target_lane, weapon, initial_serial) in [
        (1, 2, 200.4, 3.8, Some(rr_core::weapons::Weapon::Chain), 0),
        (1, 2, 200.4, 3.8, None, 0),
        // Punch contact coverage starts inside the authored hand range with
        // real roster headroom. The former faster 1/2 catch-up scene is kept
        // below as a strict unreachable/no-false-attempt control.
        (10, 14, 200., 3.2, None, 1),
        (3, 2, 200.4, 3.8, Some(rr_core::weapons::Weapon::Chain), 0),
    ] {
        let mut app = straight_simulation();
        let owner = straight_rider(&mut app, id, 200., 2.);
        let victim = straight_rider(&mut app, target_id, target_station, target_lane);
        // Let the ordinary adapter attach both solid chassis before seeding a moving
        // encounter. No attack/contact messages or hit counters are injected.
        app.update();
        for entity in [owner, victim] {
            let q = app.world().get::<Transform>(entity).unwrap().rotation;
            let velocity = q * Vec3::Z * 38.;
            let mut r = app.world_mut().get_mut::<Rider>(entity).unwrap();
            r.speed = 38.;
            r.motion_velocity = velocity;
            r.immunity = 0.;
            if entity == owner {
                r.weapon = weapon;
                // Select both real unarmed action phases without injecting intents.
                r.attack_serial = initial_serial;
            }
            let mut state = app
                .world_mut()
                .get_mut::<crate::vehicle::BikeState>(entity)
                .unwrap();
            state.velocity = velocity;
            state.impact_velocity = velocity;
            state.was_riding = true;
            app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
        }
        let mut attempts = 0;
        let mut confirmed = false;
        for tick in 0..240 {
            app.update();
            let r = app.world().get::<Rider>(owner).unwrap();
            attempts = attempts.max(r.attack_serial.saturating_sub(initial_serial));
            let v = app.world().get::<Rider>(victim).unwrap();
            if weapon.is_none() && initial_serial == 1 && tick % 20 == 0 {
                println!(
                    "AI-PUNCH-ALIGN tick={tick} gap={} lane={} speeds={}/{} selected={:?} plans={:?}/{:?} throttle={} brake={} lean={}/{}",
                    v.progress - r.progress,
                    v.lane - r.lane,
                    r.speed,
                    v.speed,
                    r.combat_mind.target_id(),
                    r.ai_plan,
                    v.ai_plan,
                    r.drive_intent.throttle_strength(),
                    r.drive_intent.brake_strength(),
                    r.lean,
                    v.lean
                );
            }
            if weapon.is_none()
                && initial_serial == 0
                && id == 1
                && let Some(clock) = r.strike.filter(|c| c.age <= c.contact + 0.12)
            {
                let ap = app
                    .world()
                    .get::<crate::runtime::PoseHistory>(owner)
                    .unwrap()
                    .previous;
                let tp = app
                    .world()
                    .get::<crate::runtime::PoseHistory>(victim)
                    .unwrap()
                    .previous;
                let av = app.world().get::<Velocity>(owner).unwrap();
                let tv = app.world().get::<Velocity>(victim).unwrap();
                println!(
                    "AI-CLOSE-CONTACT age={} side={} roots={:?}/{:?} headings={:?}/{:?} angular={:?}/{:?} lean={}/{} velocities={:?}/{:?} gap={} lane={}",
                    clock.age,
                    clock.side,
                    ap.translation,
                    tp.translation,
                    ap.rotation * Vec3::Z,
                    tp.rotation * Vec3::Z,
                    av.angular,
                    tv.angular,
                    r.lean,
                    v.lean,
                    r.motion_velocity,
                    v.motion_velocity,
                    v.progress - r.progress,
                    v.lane - r.lane
                );
            }
            confirmed |= v.combat_mind.incident_count() > 0;
            if confirmed {
                break;
            }
        }
        let r = app.world().get::<Rider>(owner).unwrap();
        let v = app.world().get::<Rider>(victim).unwrap();
        println!(
            "AI-ENGAGE id={id} weapon={weapon:?} initial_serial={initial_serial} attempts={attempts} confirmed={confirmed} gap={} lane={} speeds={}/{} decisions={:?}/{:?}",
            v.progress - r.progress,
            v.lane - r.lane,
            r.speed,
            v.speed,
            r.combat_mind.decision,
            v.combat_mind.decision
        );
        assert!(attempts > 0 && confirmed);
        assert!(r.progress > 200. && v.progress > 200. && r.speed > 20. && v.speed > 20.);
        assert!(v.combat_mind.incident_count() > 0);
        if weapon.is_none()
            && let Some(reaction) = v.hit_reaction
        {
            assert_eq!(reaction.kicking, initial_serial == 0);
            assert_eq!(v.hits.count > 0, initial_serial != 0);
        }
    }
}

#[test]
fn faster_target_escapes_before_punch_alignment_without_a_false_attack() {
    // Original 1/2 punch scene, unchanged: both start at 38 m/s, 0.4 m
    // longitudinal and 1.8 m lateral separation. With real traffic safety the
    // faster victim holds its own safe line; hands cannot reach before it pulls
    // ahead. Keep this measured negative instead of forcing a hit/extra torque.
    let mut app = straight_simulation();
    let owner = straight_rider(&mut app, 1, 200., 2.);
    let victim = straight_rider(&mut app, 2, 200.4, 3.8);
    app.update();
    for entity in [owner, victim] {
        let rotation = app.world().get::<Transform>(entity).unwrap().rotation;
        let velocity = rotation * Vec3::Z * 38.;
        let mut rider = app.world_mut().get_mut::<Rider>(entity).unwrap();
        rider.speed = 38.;
        rider.motion_velocity = velocity;
        rider.immunity = 0.;
        if entity == owner {
            rider.weapon = None;
            rider.attack_serial = 1;
        }
        let mut state = app
            .world_mut()
            .get_mut::<crate::vehicle::BikeState>(entity)
            .unwrap();
        state.velocity = velocity;
        state.impact_velocity = velocity;
        state.was_riding = true;
        app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
    }
    for _ in 0..240 {
        app.update();
        assert_eq!(app.world().get::<Rider>(owner).unwrap().attack_serial, 1);
        assert_eq!(
            app.world()
                .get::<Rider>(victim)
                .unwrap()
                .combat_mind
                .incident_count(),
            0
        );
        for entity in [owner, victim] {
            assert_eq!(
                app.world().get::<Recovery>(entity).unwrap().stage,
                RecoveryStage::Riding
            );
            assert_eq!(app.world().get::<Rider>(entity).unwrap().health, 100.);
        }
    }
    let attacker = app.world().get::<Rider>(owner).unwrap();
    let target = app.world().get::<Rider>(victim).unwrap();
    println!(
        "AI-UNREACHABLE punch1/2 attempts={} gap={} lane={} speeds={}/{}",
        attacker.attack_serial - 1,
        target.progress - attacker.progress,
        target.lane - attacker.lane,
        attacker.speed,
        target.speed
    );
    assert!(
        attacker.progress > 300.
            && target.progress > 300.
            && attacker.speed > 20.
            && target.speed > 20.
    );
    assert!(target.progress - attacker.progress > 1.3);
}

#[test]
fn launch_grid_holds_its_line_and_accelerates_without_police() {
    // Use the real alternating authoring grids, not a synthetic single-file
    // compression that legitimately needs avoidance as acceleration differs.
    for source in [Track::metropolis().unwrap(), Track::hills().unwrap()] {
        let spawns = source.definition.spawns;
        let mut app = straight_simulation();
        app.world_mut().resource_mut::<Race>().elapsed = 0.;
        let mut owners = vec![];
        for (id, spawn) in spawns.iter().enumerate().skip(1) {
            owners.push(straight_rider(
                &mut app,
                id,
                600. + spawn.distance,
                spawn.lane,
            ));
        }
        let mut max_displacement = 0_f32;
        let mut max_steer = 0_f32;
        let mut rollout_drift = 0_f32;
        let mut rollout_steer = 0_f32;
        for _ in 0..180 {
            app.update();
            for owner in &owners {
                let r = app.world().get::<Rider>(*owner).unwrap();
                max_displacement = max_displacement.max((r.lane - spawns[r.id].lane).abs());
                if max_steer <= 0.15 && r.drive_intent.steer.abs() > 0.15 {
                    println!(
                        "AI-LAUNCH first-steer id={} elapsed={} speed={} lane={} plan={:?}",
                        r.id,
                        app.world().resource::<Race>().elapsed,
                        r.speed,
                        r.lane,
                        r.ai_plan
                    );
                }
                max_steer = max_steer.max(r.drive_intent.steer.abs());
                if app.world().resource::<Race>().elapsed <= 1.5 {
                    rollout_drift = rollout_drift.max((r.lane - spawns[r.id].lane).abs());
                    rollout_steer = rollout_steer.max(r.drive_intent.steer.abs());
                }
                assert_eq!(r.health, 100.);
                assert_eq!(
                    app.world().get::<Recovery>(*owner).unwrap().stage,
                    RecoveryStage::Riding
                );
            }
        }
        println!("AI-LAUNCH maximum_lane_drift={max_displacement} maximum_steer={max_steer}");
        // Initial rollout stays calm; a real closing-speed hazard may request
        // a gradual pass once moving. Never force zero steering through it.
        assert!(rollout_drift < 0.4 && rollout_steer < 0.15);
        assert!(max_displacement < 1.0 && max_steer < 0.35);
        for owner in owners {
            let r = app.world().get::<Rider>(owner).unwrap();
            assert!(
                r.speed > 20.,
                "id={} speed={} plan={:?}",
                r.id,
                r.speed,
                r.ai_plan
            );
        }
    }
}

#[test]
fn disabled_police_setup_and_retry_leave_no_officer_or_patrol_hud() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = simulation();
    app.world_mut()
        .resource_mut::<crate::police::Police>()
        .deployment_enabled = false;
    app.world_mut()
        .run_system_once(crate::police::setup)
        .unwrap();
    for _ in 0..5 {
        app.update();
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyR);
    for _ in 0..5 {
        app.update();
    }
    let world = app.world_mut();
    assert!(world.query::<&Rider>().iter(world).all(|r| !r.police));
    assert!(world.resource::<crate::police::Police>().hud().is_empty());
    assert!(
        !world
            .resource::<crate::police::Police>()
            .mind
            .state
            .wanted()
    );
}

#[test]
fn physical_fighter_closes_twenty_metres_and_lands_a_hit_with_normal_engine_force() {
    for (gap, lane_a, lane_b, speed) in [(20., 2., 3.8, 40.), (4., -3., 2., 25.)] {
        let mut app = straight_simulation();
        let owner = straight_rider(&mut app, 10, 200., lane_a);
        let victim = straight_rider(&mut app, 14, 200. + gap, lane_b);
        app.update();
        for entity in [owner, victim] {
            let q = app.world().get::<Transform>(entity).unwrap().rotation;
            let velocity = q * Vec3::Z * speed;
            let mut r = app.world_mut().get_mut::<Rider>(entity).unwrap();
            r.speed = speed;
            r.motion_velocity = velocity;
            r.immunity = 0.;
            if entity == owner {
                r.weapon = Some(rr_core::weapons::Weapon::Chain);
            }
            let mut state = app
                .world_mut()
                .get_mut::<crate::vehicle::BikeState>(entity)
                .unwrap();
            state.velocity = velocity;
            state.impact_velocity = velocity;
            state.was_riding = true;
            app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
        }
        let mut confirmed = false;
        for _ in 0..1200 {
            app.update();
            let v = app.world().get::<Rider>(victim).unwrap();
            confirmed |= v.combat_mind.incident_count() > 0;
            if confirmed {
                break;
            }
        }
        let r = app.world().get::<Rider>(owner).unwrap();
        let v = app.world().get::<Rider>(victim).unwrap();
        println!(
            "AI-CATCHUP attack_serial={} confirmed={confirmed} gap={} speeds={}/{}",
            r.attack_serial,
            v.progress - r.progress,
            r.speed,
            v.speed
        );
        assert!(confirmed && r.attack_serial > 0);
        assert!(r.speed > 12. && v.speed > 12. && r.speed <= 55.);
    }
}

#[test]
fn opted_in_officer_remains_solid_traffic_without_becoming_a_rival_combat_target() {
    let mut app = straight_simulation();
    let fighter = straight_rider(&mut app, 10, 200., 2.);
    let officer = straight_rider(&mut app, crate::police::OFFICER_ID, 202., 3.8);
    let rival = straight_rider(&mut app, 14, 218., -2.);
    app.update();
    for entity in [fighter, officer, rival] {
        let q = app.world().get::<Transform>(entity).unwrap().rotation;
        let velocity = q * Vec3::Z * 25.;
        let mut r = app.world_mut().get_mut::<Rider>(entity).unwrap();
        r.speed = 25.;
        r.motion_velocity = velocity;
        let mut state = app
            .world_mut()
            .get_mut::<crate::vehicle::BikeState>(entity)
            .unwrap();
        state.velocity = velocity;
        state.was_riding = true;
        app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
    }
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(
        app.world()
            .get::<Rider>(fighter)
            .unwrap()
            .combat_mind
            .target_id(),
        Some(14)
    );
    assert!(app.world().get::<Collider>(officer).is_some());
    assert!(app.world().get::<RigidBody>(officer).is_some());
}

#[test]
fn launch_checks_a_stationary_rider_before_using_the_clear_road_fast_path() {
    let mut app = straight_simulation();
    app.world_mut().resource_mut::<Race>().elapsed = 0.;
    let owner = straight_rider(&mut app, 10, 200., 2.);
    let blocker = straight_rider(&mut app, 0, 204., 2.);
    for _ in 0..5 {
        app.update();
        let r = app.world().get::<Rider>(owner).unwrap();
        assert!(r.ai_plan.is_some_and(|p| p.avoiding));
        assert!(!r.drive_intent.throttle);
        assert_eq!(r.health, 100.);
    }
    assert!(app.world().get::<Collider>(blocker).is_some());
    assert!(app.world().get::<Rider>(owner).unwrap().speed < 0.5);
}

#[test]
fn hills_two_close_rivals_pass_a_stationary_player_without_contact() {
    let start = 1100.;
    let mut app = straight_simulation();
    install_course_support(&mut app, Track::hills().unwrap(), start);
    let player = straight_rider(&mut app, 0, start, 2.);
    let followers = [
        straight_rider(&mut app, 1, start - 2.74, 1.45),
        straight_rider(&mut app, 2, start - 7.44, 1.45),
    ];
    for owner in followers {
        app.world_mut().get_mut::<Rider>(owner).unwrap().attack = 1000.;
    }
    let mut passed = None;
    let mut retained = false;
    let mut minimum = f32::MAX;
    for tick in 0..720 {
        app.update();
        let human = app.world().get::<Rider>(player).unwrap();
        assert!(human.speed.abs() < 0.5);
        assert_eq!(human.health, 100.);
        assert_eq!(
            app.world().get::<Recovery>(player).unwrap().stage,
            RecoveryStage::Riding
        );
        let player_position = app.world().get::<Transform>(player).unwrap().translation;
        for owner in followers {
            let position = app.world().get::<Transform>(owner).unwrap().translation;
            minimum = minimum.min(position.xz().distance(player_position.xz()));
            let rider = app.world().get::<Rider>(owner).unwrap();
            assert_eq!(rider.health, 100.);
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Riding
            );
            retained |= rider.ai_held_plan.is_some_and(|plan| {
                plan.tick + 1
                    < app
                        .world()
                        .resource::<crate::runtime::SimulationClock>()
                        .ticks
            });
        }
        if followers.into_iter().all(|owner| {
            let rider = app.world().get::<Rider>(owner).unwrap();
            rider.progress > human.progress + 30. && rider.speed > 5.
        }) {
            passed = Some(tick);
            break;
        }
    }
    println!("Hills stopped-player pass ticks: {passed:?}");
    assert!(passed.is_some());
    assert!(minimum > 1.2, "rival passed within {minimum} m");
    assert_eq!(
        retained,
        std::env::var("ROADDASH_AI_REPLAN_HZ").as_deref() != Ok("60")
    );
}

#[test]
fn hills_rival_physically_clears_two_solid_oncoming_cars() {
    physical_oncoming_pair(Track::hills().unwrap(), -100.);
}

#[test]
fn metropolis_rival_physically_clears_two_solid_oncoming_cars() {
    // City entry approaching the split, and the dense city shared with Hills.
    for start in [3250., 10000.] {
        physical_oncoming_pair(Track::metropolis().unwrap(), start);
    }
}

fn install_course_support(app: &mut App, track: Track, start: f32) {
    let mut vertices = vec![];
    for station in ((start as i32 - 200)..=(start as i32 + 1100)).step_by(5) {
        for lane in [-10., 10.] {
            vertices.push(track.sample(station as f32, lane).0);
        }
    }
    let mut triangles = vec![];
    for i in 0..vertices.len() / 2 - 1 {
        let a = (i * 2) as u32;
        triangles.extend([[a, a + 2, a + 1], [a + 1, a + 2, a + 3]]);
    }
    app.insert_resource(track);
    let world = app.world_mut();
    let floors: Vec<_> = world
        .query_filtered::<Entity, With<world::Ground>>()
        .iter(world)
        .collect();
    for floor in floors {
        world.entity_mut(floor).insert((
            Collider::trimesh(vertices.clone(), triangles.clone()).unwrap(),
            Transform::IDENTITY,
        ));
    }
}

fn physical_oncoming_pair(track: Track, start: f32) {
    #[derive(Component)]
    struct Counterflow {
        station: f32,
        lane: f32,
    }
    fn move_cars(
        track: Res<Track>,
        mut cars: Query<(&mut Counterflow, &mut Transform, &mut Velocity)>,
    ) {
        for (mut car, mut pose, mut velocity) in &mut cars {
            car.station -= 13. / 60.;
            let (p, q) = track.sample(car.station, car.lane);
            *pose = Transform::from_translation(p)
                .with_rotation(q * Quat::from_rotation_y(std::f32::consts::PI));
            velocity.linear = q * Vec3::Z * -13.;
        }
    }
    let mut app = straight_simulation();
    let main_traffic = track.metropolis.is_some();
    install_course_support(&mut app, track, start);
    // Start the Metropolis bike in the occupied incoming lane so this is a
    // real avoidance encounter, rather than simply cruising the empty side.
    let rider_lane = if main_traffic { 1.8 } else { -1.8 };
    let owner = straight_rider(&mut app, 3, start, rider_lane);
    let mut cars = vec![];
    for (slot, (station, fallback_lane)) in [(start + 260., -1.8), (start + 280., 1.8)]
        .into_iter()
        .enumerate()
    {
        let track = app.world().resource::<Track>();
        let lane = if let Some(m) = &track.metropolis {
            rr_core::streets::lane_center(&m.street_life.lane_sections, 0, station, false, slot)
        } else {
            fallback_lane
        };
        let (p, q) = if main_traffic {
            track.street_sample(0, station, lane)
        } else {
            track.sample(station, lane)
        };
        cars.push(
            app.world_mut()
                .spawn((
                    Counterflow { station, lane },
                    crate::environment::CrossTraffic,
                    Transform::from_translation(p)
                        .with_rotation(q * Quat::from_rotation_y(std::f32::consts::PI)),
                    Velocity::linear(q * Vec3::Z * -13.),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                    ActiveEvents::COLLISION_EVENTS,
                ))
                .id(),
        );
        if main_traffic {
            // Metropolis main cars follow the real street reservation, not a
            // fixed world-axis CrossTraffic path through the curved race line.
            app.world_mut()
                .entity_mut(*cars.last().unwrap())
                .remove::<(Counterflow, crate::environment::CrossTraffic)>()
                .insert((
                    Traffic {
                        route: 0,
                        progress: station,
                        lane,
                        speed: -13.,
                    },
                    TrafficYield {
                        lane_slot: slot,
                        ..default()
                    },
                ));
        }
    }
    app.add_systems(FixedUpdate, move_cars.before(DriveSet::Clock));
    app.update();
    let (_, q) = app.world().resource::<Track>().sample(start, rider_lane);
    let velocity = q * Vec3::Z * 35.;
    {
        let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
        rider.speed = 35.;
        rider.motion_velocity = velocity;
        rider.attack = 1000.;
        rider.ai_trace_next = Some(0.);
    }
    {
        let mut state = app
            .world_mut()
            .get_mut::<crate::vehicle::BikeState>(owner)
            .unwrap();
        state.velocity = velocity;
        state.impact_velocity = velocity;
        state.was_riding = true;
    }
    app.world_mut().get_mut::<Velocity>(owner).unwrap().linear = velocity;
    let mut passed = false;
    let mut max_bank = 0_f32;
    for _ in 0..600 {
        app.update();
        let r = app.world().get::<Rider>(owner).unwrap();
        max_bank = max_bank.max(r.drive_intent.steer.abs());
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding,
            "start={start} station={} speed={} lane={} health={} plan={:?} cars={:?}",
            r.progress,
            r.speed,
            r.lane,
            r.health,
            r.ai_plan,
            cars.iter()
                .map(|e| app.world().get::<Transform>(*e).unwrap().translation)
                .collect::<Vec<_>>()
        );
        assert_eq!(r.health, 100.);
        passed = cars.iter().all(|car| {
            r.progress
                > if main_traffic {
                    app.world().get::<Traffic>(*car).unwrap().progress
                } else {
                    app.world().get::<Counterflow>(*car).unwrap().station
                } + 15.
        });
        if passed {
            break;
        }
    }
    let r = app.world().get::<Rider>(owner).unwrap();
    println!(
        "ONCOMING-PAIR start={start} passed={passed} progress={} speed={} lane={} max_bank={max_bank}",
        r.progress, r.speed, r.lane
    );
    assert!(passed && r.speed > 25. && max_bank > 0.01);
}

#[test]
fn hills_rivals_get_out_from_behind_a_stopped_semitrailer() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = straight_simulation();
    let start = 4360.;
    let car_station = start + 15.;
    install_course_support(&mut app, Track::hills().unwrap(), start);
    let truck = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands, art: Res<Art>, track: Res<Track>| {
                let (position, rotation) = track.sample(car_station, -2.8);
                let truck = commands
                    .spawn((
                        Traffic {
                            route: 0,
                            progress: car_station,
                            lane: -2.8,
                            speed: 0.,
                        },
                        TrafficYield {
                            cruise: Some(0.),
                            ..default()
                        },
                        Transform::from_translation(position).with_rotation(rotation),
                        Visibility::Visible,
                        RigidBody::KinematicPositionBased,
                    ))
                    .id();
                crate::heavy_traffic::spawn(
                    &mut commands,
                    &art,
                    truck,
                    crate::heavy_traffic::Kind::Semi,
                    27,
                );
                truck
            },
        )
        .unwrap();
    let riders = [
        straight_rider(&mut app, 7, start, -2.8),
        straight_rider(&mut app, 14, start - 5., -2.8),
    ];
    let mut maneuvered = false;
    for _ in 0..1200 {
        app.update();
        maneuvered |= riders.iter().any(|&entity| {
            let rider = app.world().get::<Rider>(entity).unwrap();
            rider.ai_drive.reversing() || rider.ai_escape.active()
        });
        if riders
            .iter()
            .all(|&entity| app.world().get::<Rider>(entity).unwrap().progress > car_station + 10.)
        {
            break;
        }
    }
    let end = riders.map(|e| {
        let rider = app.world().get::<Rider>(e).unwrap();
        (
            rider.progress,
            rider.speed,
            rider.lane,
            rider.ai_plan,
            rider.health,
        )
    });
    assert!(maneuvered, "no room made behind truck: {end:?}");
    assert!(
        end.iter().all(|r| r.0 > car_station + 10. && r.4 == 100.),
        "queue stayed blocked: {end:?}"
    );
    assert!(app.world().get::<Traffic>(truck).unwrap().speed.abs() < 0.1);
}

#[test]
fn physical_unarmed_fighter_aligns_across_lanes_and_confirms_an_ordinary_hit() {
    let mut app = straight_simulation();
    let owner = straight_rider(&mut app, 10, 200., -1.5);
    let victim = straight_rider(&mut app, 14, 220., 2.);
    app.update();
    for entity in [owner, victim] {
        let rotation = app.world().get::<Transform>(entity).unwrap().rotation;
        let velocity = rotation * Vec3::Z * 38.;
        let mut rider = app.world_mut().get_mut::<Rider>(entity).unwrap();
        rider.speed = 38.;
        rider.motion_velocity = velocity;
        rider.weapon = None;
        rider.immunity = 0.;
        let mut state = app
            .world_mut()
            .get_mut::<crate::vehicle::BikeState>(entity)
            .unwrap();
        state.velocity = velocity;
        state.impact_velocity = velocity;
        state.was_riding = true;
        app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
    }
    app.add_systems(
        FixedUpdate,
        (move |context: ReadRapierContext, bodies: Query<(&Transform, &Collider)>| {
            let context = context.single().unwrap();
            assert!(
                !context
                    .contact_pair(owner, victim)
                    .is_some_and(|pair| pair.has_any_active_contact()),
                "moving melee created a real bike-body solver contact"
            );
            let (a, ac) = bodies.get(owner).unwrap();
            let (b, bc) = bodies.get(victim).unwrap();
            let iso = |t: &Transform| {
                let q = t.rotation;
                bevy_rapier3d::rapier::math::Pose3::from_parts(
                    t.translation.to_array().into(),
                    bevy_rapier3d::rapier::math::Rot3::from_xyzw(q.x, q.y, q.z, q.w),
                )
            };
            assert!(
                !bevy_rapier3d::parry::query::intersection_test(
                    &iso(a),
                    ac.raw.as_ref(),
                    &iso(b),
                    bc.raw.as_ref()
                )
                .unwrap()
                .intersecting,
                "moving melee/handoff overlapped actual bike shapes"
            );
        })
        .after(PhysicsSet::Writeback),
    );
    let mut confirmed = false;
    let mut contact_progress = None;
    let mut contact_tick = None;
    let mut released_to_pace = false;
    let mut minimum_lateral = f32::INFINITY;
    for tick in 0..1800 {
        app.update();
        let attacker = app.world().get::<Rider>(owner).unwrap();
        let target = app.world().get::<Rider>(victim).unwrap();
        if tick < 600 && tick % 30 == 0 {
            println!(
                "AI-INCOMING-TRACE tick={tick} gap={} lanes={}/{} speeds={}/{} selected={:?}/{:?} plans={:?}/{:?}",
                target.progress - attacker.progress,
                attacker.lane,
                target.lane,
                attacker.speed,
                target.speed,
                attacker.combat_mind.target_id(),
                target.combat_mind.target_id(),
                attacker.ai_plan,
                target.ai_plan
            );
        }
        if (target.progress - attacker.progress).abs() < 2. {
            minimum_lateral = minimum_lateral.min((target.lane - attacker.lane).abs());
        }
        confirmed |= target.combat_mind.incident_count() > 0;
        if confirmed && contact_tick.is_none() {
            contact_tick = Some(tick);
            contact_progress = Some((attacker.progress, target.progress));
        }
        released_to_pace |= confirmed
            && attacker.combat_mind.target_id().is_none()
            && matches!(
                attacker.combat_mind.decision,
                rr_core::rival_ai::Decision::Race | rr_core::rival_ai::Decision::Flee
            )
            && attacker
                .strike
                .is_some_and(|clock| clock.age >= clock.contact_window().1 + 0.08);
        if contact_tick.is_some_and(|at| tick >= at + 240) {
            break;
        }
    }
    let attacker = app.world().get::<Rider>(owner).unwrap();
    let target = app.world().get::<Rider>(victim).unwrap();
    println!(
        "AI-ORDINARY unarmed attempts={} confirmed={confirmed} gap={} lane={} minimum_lateral={minimum_lateral} speeds={}/{} plans={:?}/{:?}",
        attacker.attack_serial,
        target.progress - attacker.progress,
        target.lane - attacker.lane,
        attacker.speed,
        target.speed,
        attacker.ai_plan,
        target.ai_plan
    );
    assert!(
        confirmed && attacker.attack_serial > 0,
        "moving across-lane encounter never reached authored contact"
    );
    assert!(attacker.speed > 12. && target.speed > 12.);
    assert!(
        released_to_pace,
        "completed encounter never resumed racing or fleeing at pace"
    );
    let (after_attack, after_target) = contact_progress.unwrap();
    assert!(
        attacker.progress > after_attack + 80. && target.progress > after_target + 80.,
        "encounter completion did not preserve forward racing progress"
    );
}

#[test]
fn native_roster_pair_seven_and_five_can_align_and_fight_with_both_ai_controllers() {
    for (attacker_lane, victim_lane) in [(0., -3.5), (-0.6, -6.7)] {
        let mut app = straight_simulation();
        let owner = straight_rider(&mut app, 7, 200., attacker_lane);
        let victim = straight_rider(&mut app, 5, 200.1, victim_lane);
        app.update();
        for entity in [owner, victim] {
            let rotation = app.world().get::<Transform>(entity).unwrap().rotation;
            let velocity = rotation * Vec3::Z * 32.;
            let mut rider = app.world_mut().get_mut::<Rider>(entity).unwrap();
            rider.speed = 32.;
            rider.motion_velocity = velocity;
            rider.weapon =
                rr_core::cast::character(rider.id).and_then(|character| character.weapon);
            rider.immunity = 0.;
            let mut state = app
                .world_mut()
                .get_mut::<crate::vehicle::BikeState>(entity)
                .unwrap();
            state.velocity = velocity;
            state.impact_velocity = velocity;
            state.was_riding = true;
            app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
        }
        let mut confirmed = false;
        let mut minimum_lateral = f32::INFINITY;
        for tick in 0..1500 {
            app.update();
            let attacker = app.world().get::<Rider>(owner).unwrap();
            let target = app.world().get::<Rider>(victim).unwrap();
            if tick < 600 && tick % 30 == 0 {
                println!(
                    "AI-INCOMING-PAIR tick={tick} gap={} lanes={}/{} speeds={}/{} selected={:?}/{:?} plans={:?}/{:?}",
                    target.progress - attacker.progress,
                    attacker.lane,
                    target.lane,
                    attacker.speed,
                    target.speed,
                    attacker.combat_mind.target_id(),
                    target.combat_mind.target_id(),
                    attacker.ai_plan,
                    target.ai_plan
                );
            }
            if (target.progress - attacker.progress).abs() < 2. {
                minimum_lateral = minimum_lateral.min((target.lane - attacker.lane).abs());
            }
            confirmed |= target.combat_mind.incident_count() > 0;
            if confirmed {
                break;
            }
        }
        let attacker = app.world().get::<Rider>(owner).unwrap();
        let target = app.world().get::<Rider>(victim).unwrap();
        println!(
            "AI-NATIVE-PAIR 7/5 start_lanes={attacker_lane}/{victim_lane} attempts={} confirmed={confirmed} gap={} lane={} minimum_lateral={minimum_lateral} speeds={}/{} plans={:?}/{:?}",
            attacker.attack_serial,
            target.progress - attacker.progress,
            target.lane - attacker.lane,
            attacker.speed,
            target.speed,
            attacker.ai_plan,
            target.ai_plan
        );
        assert!(
            confirmed && attacker.attack_serial > 0,
            "two ordinary AI controllers never generated a confirmed encounter"
        );
        assert!(attacker.speed > 12. && target.speed > 12.);
    }
}

#[test]
fn hills_trace_pair_reports_actual_authored_outcomes_without_forcing_contact() {
    // Replay the measured 62.98 s ordinary Hills sample: fighter13 has already
    // selected9, with nearly equal stations but5.5m lateral separation. Both
    // real AI controllers and roster loadouts remain live throughout the test.
    let mut app = straight_simulation();
    install_course_support(&mut app, Track::hills().unwrap(), 2290.);
    app.world_mut().resource_mut::<Race>().elapsed = 62.98254;
    let owner = straight_rider(&mut app, 13, 2289.975, 3.249882);
    let victim = straight_rider(&mut app, 9, 2290.0298, -2.2494135);
    app.update();
    for (entity, speed) in [(owner, 40.641907), (victim, 39.311825)] {
        let rotation = app.world().get::<Transform>(entity).unwrap().rotation;
        let velocity = rotation * Vec3::Z * speed;
        let mut rider = app.world_mut().get_mut::<Rider>(entity).unwrap();
        rider.route = 1;
        rider.speed = speed;
        rider.motion_velocity = velocity;
        rider.weapon = rr_core::cast::character(rider.id).and_then(|character| character.weapon);
        rider.immunity = 0.;
        let mut state = app
            .world_mut()
            .get_mut::<crate::vehicle::BikeState>(entity)
            .unwrap();
        state.velocity = velocity;
        state.impact_velocity = velocity;
        state.was_riding = true;
        app.world_mut().get_mut::<Velocity>(entity).unwrap().linear = velocity;
    }
    let me = rr_core::pursuit::Target {
        id: 13,
        progress: 2289.975,
        lane: 3.249882,
        speed: 40.641907,
        downed: false,
    };
    let selected = rr_core::pursuit::Target {
        id: 9,
        progress: 2290.0298,
        lane: -2.2494135,
        speed: 39.311825,
        downed: false,
    };
    // The retained target is part of the captured initial state, not an attack
    // injection or an ongoing target/velocity override.
    app.world_mut()
        .get_mut::<Rider>(owner)
        .unwrap()
        .combat_mind
        .drive_with_spacing(me, Some(selected), 39.592655, 1.05);
    let mut confirmed = false;
    let mut nearest_lateral = f32::INFINITY;
    for tick in 0..1200 {
        app.update();
        let attacker = app.world().get::<Rider>(owner).unwrap();
        let target = app.world().get::<Rider>(victim).unwrap();
        if (target.progress - attacker.progress).abs() < 2. {
            nearest_lateral = nearest_lateral.min((target.lane - attacker.lane).abs());
        }
        if tick % 30 == 0 && tick < 720 {
            println!(
                "AI-TRACE-STEP tick={tick} gap={} lanes={}/{} speeds={}/{} plans={:?}/{:?} desired={} attack_serial={} strike={:?}",
                target.progress - attacker.progress,
                attacker.lane,
                target.lane,
                attacker.speed,
                target.speed,
                attacker.ai_plan,
                target.ai_plan,
                attacker.combat_mind.desired_speed,
                attacker.attack_serial,
                attacker
                    .strike
                    .map(|s| (s.age, s.contact, s.side, s.action))
            );
        }
        if let Some(clock) = attacker.strike {
            let (start, end) = clock.contact_window();
            if (start..=end).contains(&clock.age) {
                let library = app.world().resource::<crate::animation::Library>();
                let frames = library.strike_frames(clock, clock.age, attacker.lean);
                let first = if clock.side > 0. { 17 } else { 14 };
                let pose = *app.world().get::<Transform>(owner).unwrap();
                let target_pose = *app.world().get::<Transform>(victim).unwrap();
                let points: [Vec3; 3] =
                    std::array::from_fn(|i| pose.transform_point(frames[first + i].translation));
                println!(
                    "AI-TRACE-CONTACT tick={tick} clock={:?} age={} side={} foot={points:?} roots={:?}/{:?} headings={:?}/{:?} victim_immunity={}",
                    clock.action,
                    clock.age,
                    clock.side,
                    pose.translation,
                    target_pose.translation,
                    pose.rotation * Vec3::Z,
                    target_pose.rotation * Vec3::Z,
                    target.immunity
                );
            }
        }
        confirmed |= target.combat_mind.incident_count() > 0;
        if confirmed && attacker.progress > 2500. && target.progress > 2500. {
            break;
        }
    }
    let attacker = app.world().get::<Rider>(owner).unwrap();
    let target = app.world().get::<Rider>(victim).unwrap();
    println!(
        "AI-HILLS-TRACE 13/9 attempts={} confirmed={confirmed} gap={} lane={} nearest_lateral={nearest_lateral} speeds={}/{} plans={:?}/{:?}",
        attacker.attack_serial,
        target.progress - attacker.progress,
        target.lane - attacker.lane,
        attacker.speed,
        target.speed,
        attacker.ai_plan,
        target.ai_plan
    );
    let outcomes: Vec<_> = app
        .world()
        .resource::<crate::authority::Authority>()
        .journal
        .events()
        .filter_map(|event| match event {
            rr_core::events::Event::AttackResolved(result)
                if result.attack.racer == rr_core::events::RacerId::new(13).unwrap() =>
            {
                Some(*result)
            }
            _ => None,
        })
        .collect();
    println!("AI-HILLS-TRACE resolved outcomes: {outcomes:?}");
    // This captured marginal kick can legitimately miss. The fixture records
    // real resolution rather than demanding a hit by widening contact geometry.
    assert!(attacker.attack_serial > 0 && !outcomes.is_empty());
    assert!(outcomes.iter().all(|result| matches!(
        result.outcome,
        rr_core::events::AttackOutcome::Miss | rr_core::events::AttackOutcome::Hit { .. }
    )));
    assert!(attacker.speed > 12. && target.speed > 12.);
    assert!(attacker.progress > 2500. && target.progress > 2500.);
}

#[test]
fn all_maps_reuse_plans_but_reject_a_new_resident_wall_between_search_ticks() {
    let courses = [
        Track::hills().unwrap(),
        Track::metropolis().unwrap(),
        Track::from_json(include_str!("../content/tracks/valley.json")).unwrap(),
        Track::from_json(include_str!("../content/tracks/city5300.json")).unwrap(),
    ];
    for track in courses {
        let mut app = straight_simulation();
        install_course_support(&mut app, track, 1000.);
        let owner = straight_rider(&mut app, 2, 1000., 2.);
        app.update();
        let rotation = app.world().get::<Transform>(owner).unwrap().rotation;
        let velocity = rotation * Vec3::Z * 20.;
        {
            let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
            rider.speed = 20.;
            rider.motion_velocity = velocity;
        }
        {
            let mut state = app
                .world_mut()
                .get_mut::<crate::vehicle::BikeState>(owner)
                .unwrap();
            state.velocity = velocity;
            state.impact_velocity = velocity;
            state.was_riding = true;
        }
        app.world_mut().get_mut::<Velocity>(owner).unwrap().linear = velocity;
        let mut reused = false;
        for _ in 0..30 {
            app.update();
            let tick = app
                .world()
                .resource::<crate::runtime::SimulationClock>()
                .ticks;
            let rider = app.world().get::<Rider>(owner).unwrap();
            reused |= rider.ai_held_plan.is_some_and(|held| held.tick < tick);
        }
        if std::env::var("ROADDASH_AI_REPLAN_HZ").as_deref() == Ok("60") {
            assert!(!reused);
            continue;
        }
        assert!(reused, "map did not reuse a safe held plan");
        for _ in 0..6 {
            let tick = app
                .world()
                .resource::<crate::runtime::SimulationClock>()
                .ticks;
            if app
                .world()
                .resource::<crate::ai_work::Cadence>()
                .due(tick, 2)
            {
                break;
            }
            app.update();
        }
        let before = app
            .world()
            .resource::<crate::runtime::SimulationClock>()
            .ticks;
        let station = app.world().get::<Rider>(owner).unwrap().progress;
        let (position, rotation) = app.world().resource::<Track>().sample(station + 25., 0.);
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(20., 1.2, 2.),
            Transform::from_translation(position + Vec3::Y).with_rotation(rotation),
        ));
        // First update imports the resident wall into Rapier's query pipeline;
        // the next fixed controller observation must reject the old line even
        // though neither tick is a scheduled broad search.
        app.update();
        app.update();
        let rider = app.world().get::<Rider>(owner).unwrap();
        let held = rider.ai_held_plan.unwrap();
        assert!(held.tick > before, "new wall left the old plan untouched");
        assert!(
            !app.world()
                .resource::<crate::ai_work::Cadence>()
                .due(held.tick, 2)
        );
        assert!(
            held.plan.avoiding && held.plan.speed < rider.speed,
            "{held:?}"
        );
        assert_eq!(rider.health, 100.);
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding
        );
    }
}

#[test]
fn live_stop_plan_holds_the_real_hills_grade_clear_of_a_semitrailer_then_resumes() {
    use bevy::ecs::system::RunSystemOnce;
    #[derive(Resource, Default)]
    struct Proof {
        contacts: usize,
        overlaps: usize,
        stop_plan_ticks: usize,
    }
    let mut app = straight_simulation();
    let start = 4360.;
    let track = Track::hills().unwrap();
    assert!(
        track.sample(start, -1.5).0.y - track.sample(start + 15., -1.5).0.y > 2.,
        "regression must retain the authored downhill grade"
    );
    install_course_support(&mut app, track, start);
    app.world_mut().resource_mut::<Race>().rival_difficulty =
        rr_core::pursuit::RivalDifficulty::Medium;
    let trucks = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands, art: Res<Art>, track: Res<Track>| {
                for station in (4330..=4490).step_by(5) {
                    for lane in [-3.8, 3.8] {
                        let (point, rotation) = track.sample_route(0, station as f32, lane);
                        commands.spawn((
                            world::Obstacle,
                            RigidBody::Fixed,
                            Collider::cuboid(0.2, 1.8, 2.7),
                            Transform::from_translation(point + Vec3::Y * 1.5)
                                .with_rotation(rotation),
                        ));
                    }
                }
                [-1.5, 1.5]
                    .into_iter()
                    .enumerate()
                    .map(|(index, lane)| {
                        let station = start + 15.;
                        let (point, rotation) = track.sample_route(0, station, lane);
                        let entity = commands
                            .spawn((
                                Traffic {
                                    route: 0,
                                    progress: station,
                                    lane,
                                    speed: 0.,
                                },
                                TrafficYield {
                                    cruise: Some(0.),
                                    lane_ratio: Some(lane / track.half_width(station)),
                                    start_progress: Some(station),
                                    ..default()
                                },
                                Transform::from_translation(point).with_rotation(rotation),
                                Visibility::Visible,
                                RigidBody::KinematicPositionBased,
                            ))
                            .id();
                        crate::heavy_traffic::spawn(
                            &mut commands,
                            &art,
                            entity,
                            crate::heavy_traffic::Kind::Semi,
                            27 + index,
                        );
                        entity
                    })
                    .collect::<Vec<_>>()
            },
        )
        .unwrap();
    let owners = [
        straight_rider(&mut app, 7, start, -1.5),
        straight_rider(&mut app, 14, start - 5., -1.5),
    ];
    for owner in owners {
        let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
        rider.attack = 1000.;
        rider.combat_mind.defer_combat(1000.);
    }
    let observed_trucks = trucks.clone();
    app.init_resource::<Proof>().add_systems(
        FixedUpdate,
        (move |context: ReadRapierContext,
               bodies: Query<(&Transform, &Collider)>,
               riders: Query<&Rider>,
               mut proof: ResMut<Proof>| {
            let context = context.single().unwrap();
            let iso = |pose: &Transform| {
                let q = pose.rotation;
                bevy_rapier3d::rapier::math::Pose3::from_parts(
                    pose.translation.to_array().into(),
                    bevy_rapier3d::rapier::math::Rot3::from_xyzw(q.x, q.y, q.z, q.w),
                )
            };
            for owner in owners {
                let rider = riders.get(owner).unwrap();
                proof.stop_plan_ticks += usize::from(
                    rider
                        .ai_plan
                        .is_some_and(|plan| plan.avoiding && plan.speed == 0.),
                );
                for other in observed_trucks
                    .iter()
                    .copied()
                    .chain(owners.into_iter().filter(|other| *other != owner))
                {
                    proof.contacts += usize::from(
                        context
                            .contact_pair(owner, other)
                            .is_some_and(|pair| pair.has_any_active_contact()),
                    );
                    let (a, ac) = bodies.get(owner).unwrap();
                    let (b, bc) = bodies.get(other).unwrap();
                    proof.overlaps += usize::from(
                        bevy_rapier3d::parry::query::intersection_test(
                            &iso(a),
                            ac.raw.as_ref(),
                            &iso(b),
                            bc.raw.as_ref(),
                        )
                        .unwrap()
                        .intersecting,
                    );
                }
            }
        })
        .after(PhysicsSet::Writeback),
    );
    for _ in 0..480 {
        app.update();
    }
    let proof = app.world().resource::<Proof>();
    println!(
        "GRADE_STOP contacts={} overlaps={} stopped_plan_ticks={}",
        proof.contacts, proof.overlaps, proof.stop_plan_ticks
    );
    assert!(
        proof.stop_plan_ticks > 400,
        "fixture did not request a real blocked stop"
    );
    assert_eq!(
        proof.contacts, 0,
        "a stopped AI must hold the real grade without reaching the trailer"
    );
    assert_eq!(
        proof.overlaps, 0,
        "stopped bikes cannot overlap actual truck/bike geometry"
    );
    for truck in &trucks {
        app.world_mut()
            .get_mut::<TrafficYield>(*truck)
            .unwrap()
            .cruise = Some(18.);
    }
    let mut progressed = false;
    for _ in 0..1200 {
        app.update();
        for owner in owners {
            let rider = app.world().get::<Rider>(owner).unwrap();
            assert_eq!(rider.health, 100.);
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Riding
            );
        }
        if owners.iter().all(|owner| {
            let rider = app.world().get::<Rider>(*owner).unwrap();
            rider.progress > 4440. && rider.speed > 5.
        }) {
            progressed = true;
            break;
        }
    }
    assert!(
        progressed,
        "both ordinary controllers must resume after real traffic clears"
    );
    assert!(
        trucks
            .iter()
            .all(|truck| app.world().get::<Traffic>(*truck).unwrap().progress > 4405.)
    );
    let proof = app.world().resource::<Proof>();
    assert_eq!(proof.contacts, 0);
    assert_eq!(proof.overlaps, 0);
}

#[test]
fn captured_hills_fence_rejects_outside_and_unwinding_paths_with_full_shared_query_parity() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = straight_simulation();
    app.insert_resource(Track::hills().unwrap());
    app.world_mut()
        .run_system_once(|mut commands: Commands, track: Res<Track>| {
            for station in (4330..=4490).step_by(5) {
                for lane in [-3.8, 3.8] {
                    let (point, rotation) = track.sample_route(0, station as f32, lane);
                    commands.spawn((
                        world::Obstacle,
                        RigidBody::Fixed,
                        Collider::cuboid(0.2, 1.8, 2.7),
                        Transform::from_translation(point + Vec3::Y * 1.5).with_rotation(rotation),
                    ));
                }
            }
        })
        .unwrap();
    for _ in 0..4 {
        app.update();
    }
    app.world_mut().run_system_once(|context:ReadRapierContext,track:Res<Track>,ground:Query<(),With<world::Ground>>,work:Local<crate::ai_work::Work>| {
        let context=context.single().unwrap();
        let relevant=|entity,_:&bevy_rapier3d::rapier::geometry::Collider|!ground.contains(entity);
        let filter=QueryFilter{flags:QueryFilterFlags::EXCLUDE_DYNAMIC|QueryFilterFlags::EXCLUDE_KINEMATIC,..default()}.exclude_sensors().predicate(&relevant);
        let progress=4450.679;
        let bounds=bevy::shape::Aabb3d::new(track.sample(progress+100.,0.).0,Vec3::splat(500.));
        let clear=|lane:f32,goal:f32,speed:f32,lateral_speed:f32,pace:f32,shared:bool,nominal_only:bool| {
            work.begin_tick();work.begin_rider();
            if shared {work.prepare_shared(||Some(bounds),|bounds,scene|context.with_query_pipeline(filter,|pipeline|scene.refresh(bounds,pipeline.intersect_aabb_conservative(bounds))));}
            let origin=track.sample_route(0,progress,lane).0+Vec3::Y*0.85;
            let shape=bevy_rapier3d::parry::shape::Ball::new(0.65);
            context.with_query_pipeline(filter,|pipeline| {
                let mut previous=[origin;2];
                for step in 1..=24 {
                    let t=step as f32*0.5;
                    let station=progress+pace.min(speed.max(4.))*t;
                    let paths=if nominal_only {let lane=rr_core::traffic_avoidance::lane_at(lane,goal,speed,t);[lane,lane]} else {super::driving::static_lanes(lane,goal,speed,lateral_speed,t)};
                    let same=paths[0]==paths[1]&&previous[0]==previous[1];
                    for(path,lane)in paths.into_iter().enumerate() {
                        let next=track.sample_route(0,station,lane).0+Vec3::Y*0.85;
                        if path==1&&same {previous[path]=next;continue;}
                        if !shared||!work.shared_clear(previous[path],next) {
                            let delta=next-previous[path];
                            if pipeline.cast_shape(previous[path],Quat::IDENTITY,delta.normalize_or_zero(),&shape,ShapeCastOptions{max_time_of_impact:delta.length(),..default()}).is_some(){return false;}
                        }
                        previous[path]=next;
                    }
                }
                true
            })
        };
        // Actual native1080 capture: old0.6m/s path crosses the side fence only
        // after its4490m end, although the real controller hits it near4464m.
        for (name,lane,goal,speed,side,pace,expected) in [
            ("captured outside goal",-1.055,-7.35,19.715,0.,19.740,false),
            ("already drifting during brake",-2.56,-2.51,17.81,-3.,0.,false),
            ("clear road-center alternative",-1.055,0.,19.715,0.,19.740,true),
        ] {
            if name=="already drifting during brake" {assert!(clear(lane,goal,speed,side,pace,false,true),"nominal-only delay incorrectly appears to account for current drift");}
            let full=clear(lane,goal,speed,side,pace,false,false);let shared=clear(lane,goal,speed,side,pace,true,false);
            println!("STATIC_FENCE {name} full={full} shared={shared}");
            assert_eq!(full,shared,"shared discovery cannot erase the real fence");
            assert_eq!(full,expected,"actual static admission disagrees with the captured controller trajectory: {name}");
        }
    }).unwrap();
}

#[test]
fn captured_trap_requires_a_clear_endpoint_before_the_existing_swept_search() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = simulation();
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    let (origin, rotation) = app.world().resource::<Track>().sample(-8., -2.);
    for (offset, size) in [
        (Vec3::new(0., 1.5, 9.), Vec3::new(16., 3., 2.)),
        (Vec3::new(-7., 1.5, -1.), Vec3::new(2., 3., 22.)),
        (Vec3::new(7., 1.5, -1.), Vec3::new(2., 3., 22.)),
    ] {
        app.world_mut().spawn((
            world::Obstacle,
            RigidBody::Fixed,
            Collider::cuboid(size.x / 2., size.y / 2., size.z / 2.),
            Transform::from_translation(origin + rotation * offset).with_rotation(rotation),
        ));
    }
    for _ in 0..4 {
        app.update();
    }
    app.world_mut().run_system_once(move|context:ReadRapierContext,track:Res<Track>,ground:Query<(),With<world::Ground>>,work:Local<crate::ai_work::Work>|{
        let context=context.single().unwrap();
        let captured=origin+rotation*Vec3::new(-8.464977,-0.10000216,-13.704858);
        let(progress,lane,_)=track.project_route(0,captured,-21.981934);
        let bounds=ai_free_bounds(&track,0,progress+22.);
        let preferred=rival_escape_goal(&track,0,progress,lane,lane);
        let alternative=rival_escape_goal(&track,0,progress,lane,bounds.1);
        let relevant=|e,_:&bevy_rapier3d::rapier::geometry::Collider|!ground.contains(e);
        let filter=QueryFilter{flags:QueryFilterFlags::EXCLUDE_DYNAMIC|QueryFilterFlags::EXCLUDE_KINEMATIC,..default()}.exclude_sensors().predicate(&relevant);
        let at_height=|p:Vec2|Vec3::new(p.x,track.terrain_height(p.x,p.y)+0.85,p.y);
        let occupied=|p:Vec2|{let mut blocked=false;context.intersect_shape(at_height(p),Quat::IDENTITY,&Collider::ball(1.1),filter,|_,_|{blocked=true;false});blocked};
        context.with_query_pipeline(filter,|pipeline|{
            assert!(pipeline.cast_shape(origin+rotation*Vec3::new(0.,1.,4.),Quat::IDENTITY,rotation*Vec3::Z,
                &bevy_rapier3d::parry::shape::Ball::new(0.65),ShapeCastOptions{max_time_of_impact:8.,..default()}).is_some(),"actual front-wall witness missing");
        });
        let sweep=|a:[f32;2],b:[f32;2]|{let a=at_height(Vec2::from_array(a));let b=at_height(Vec2::from_array(b));let d=b-a;
            context.cast_shape(a,Quat::IDENTITY,d.normalize_or_zero(),&Collider::ball(1.1),ShapeCastOptions{max_time_of_impact:d.length(),stop_at_penetration:false,..default()},filter).is_none()};
        let blocked=occupied(preferred.xz());let free=!occupied(alternative.xz());
        let route=rr_core::escape::route(captured.xz().to_array(),alternative.xz().to_array(),sweep);
        println!("TRAP_ENDPOINT progress={progress} lane={lane} preferred={preferred:?} occupied={blocked} alternative={alternative:?} free={free} route_points={:?}",route.as_ref().map(Vec::len));
        assert!(blocked,"preferred endpoint must reproduce the actual inflated-wall obstruction");
        assert!(free&&route.is_some(),"existing corridor alternative must retain a fully swept route");
        // Compare the actual pre-a2 linear forecast, not a second exponential.
        let aabb=bevy::shape::Aabb3d::new(captured,Vec3::splat(100.));
        for shared in[false,true]{
            work.begin_tick();work.begin_rider();
            if shared{work.prepare_shared(||Some(aabb),|b,scene|context.with_query_pipeline(filter,|p|scene.refresh(b,p.intersect_aabb_conservative(b))));}
            let clear=|linear:bool|context.with_query_pipeline(filter,|pipeline|{
                let mut previous=captured+Vec3::Y*0.85;let shape=bevy_rapier3d::parry::shape::Ball::new(0.65);
                for step in 1..=24{let t=step as f32*0.5;let predicted=if linear{lane+(bounds.1-lane).clamp(-0.6*(t-0.4).max(0.),0.6*(t-0.4).max(0.))}
                    else{rr_core::traffic_avoidance::static_lanes(lane,bounds.1,0.,0.,t)[0]};
                    let next=track.sample_route(0,progress+t,predicted).0+Vec3::Y*0.85;
                    if !shared||!work.shared_clear(previous,next){let d=next-previous;if pipeline.cast_shape(previous,Quat::IDENTITY,d.normalize_or_zero(),&shape,ShapeCastOptions{max_time_of_impact:d.length(),..default()}).is_some(){return false;}}
                    previous=next;
                }true
            });
            let legacy=clear(true);let current=clear(false);
            println!("TRAP_CURVE_CONTROL shared={shared} legacy_linear={legacy} current={current}");
            assert!(legacy&&!current,"record the actual legacy-vs-current corner admission difference");
        }
    }).unwrap();
}

#[test]
fn reverse_escape_hands_back_to_a_reopened_lane_before_a_real_rear_semitrailer() {
    use bevy::ecs::system::RunSystemOnce;
    #[derive(Resource, Default)]
    struct Proof {
        contacts: usize,
        overlaps: usize,
        stop_plan_ticks: usize,
    }
    let mut app = straight_simulation();
    let start = 4360.;
    let track = Track::hills().unwrap();
    assert!(
        track.sample(start, -1.5).0.y - track.sample(start + 15., -1.5).0.y > 2.,
        "regression must retain the authored downhill grade"
    );
    install_course_support(&mut app, track, start);
    app.world_mut().resource_mut::<Race>().rival_difficulty =
        rr_core::pursuit::RivalDifficulty::Medium;
    let trucks = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands, art: Res<Art>, track: Res<Track>| {
                for station in (4330..=4490).step_by(5) {
                    for lane in [-3.8, 3.8] {
                        let (point, rotation) = track.sample_route(0, station as f32, lane);
                        commands.spawn((
                            world::Obstacle,
                            RigidBody::Fixed,
                            Collider::cuboid(0.2, 1.8, 2.7),
                            Transform::from_translation(point + Vec3::Y * 1.5)
                                .with_rotation(rotation),
                        ));
                    }
                }
                [-1.5, 1.5]
                    .into_iter()
                    .enumerate()
                    .map(|(index, lane)| {
                        let station = start + 15.;
                        let (point, rotation) = track.sample_route(0, station, lane);
                        let entity = commands
                            .spawn((
                                Traffic {
                                    route: 0,
                                    progress: station,
                                    lane,
                                    speed: 0.,
                                },
                                TrafficYield {
                                    cruise: Some(0.),
                                    lane_ratio: Some(lane / track.half_width(station)),
                                    start_progress: Some(station),
                                    ..default()
                                },
                                Transform::from_translation(point).with_rotation(rotation),
                                Visibility::Visible,
                                RigidBody::KinematicPositionBased,
                            ))
                            .id();
                        crate::heavy_traffic::spawn(
                            &mut commands,
                            &art,
                            entity,
                            crate::heavy_traffic::Kind::Semi,
                            27 + index,
                        );
                        entity
                    })
                    .collect::<Vec<_>>()
            },
        )
        .unwrap();
    // Actual native Traffic27: ordinary12m/s route1 traffic does not yield to
    // upright racers. Keep its real compound/traffic drive, not a moving proxy.
    let rear = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands, art: Res<Art>, track: Res<Track>| {
                let station = start - 160.;
                let lane = 3.1;
                let (point, rotation) = track.street_sample(1, station, lane);
                let entity = commands
                    .spawn((
                        crate::online::TrafficId(27),
                        Traffic {
                            route: 1,
                            progress: station,
                            lane,
                            speed: 12.,
                        },
                        TrafficYield {
                            cruise: Some(12.),
                            lane_ratio: Some(lane / track.half_width(station)),
                            start_progress: Some(station),
                            ..default()
                        },
                        Transform::from_translation(point).with_rotation(rotation),
                        Visibility::Visible,
                        RigidBody::KinematicPositionBased,
                    ))
                    .id();
                crate::heavy_traffic::spawn(
                    &mut commands,
                    &art,
                    entity,
                    crate::heavy_traffic::Kind::Semi,
                    27,
                );
                entity
            },
        )
        .unwrap();
    let owners = [
        straight_rider(&mut app, 7, start, -1.5),
        straight_rider(&mut app, 14, start - 5., -1.5),
    ];
    for owner in owners {
        let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
        rider.attack = 1000.;
        rider.combat_mind.defer_combat(1000.);
    }
    let mut observed_trucks = trucks.clone();
    observed_trucks.push(rear);
    app.init_resource::<Proof>().add_systems(
        FixedUpdate,
        (move |context: ReadRapierContext,
               bodies: Query<(&Transform, &Collider)>,
               riders: Query<&Rider>,
               mut proof: ResMut<Proof>| {
            let context = context.single().unwrap();
            let iso = |pose: &Transform| {
                let q = pose.rotation;
                bevy_rapier3d::rapier::math::Pose3::from_parts(
                    pose.translation.to_array().into(),
                    bevy_rapier3d::rapier::math::Rot3::from_xyzw(q.x, q.y, q.z, q.w),
                )
            };
            for owner in owners {
                let rider = riders.get(owner).unwrap();
                proof.stop_plan_ticks += usize::from(
                    rider
                        .ai_plan
                        .is_some_and(|plan| plan.avoiding && plan.speed == 0.),
                );
                for other in observed_trucks
                    .iter()
                    .copied()
                    .chain(owners.into_iter().filter(|other| *other != owner))
                {
                    proof.contacts += usize::from(
                        context
                            .contact_pair(owner, other)
                            .is_some_and(|pair| pair.has_any_active_contact()),
                    );
                    let Ok((a, ac)) = bodies.get(owner) else {
                        continue;
                    };
                    let (b, bc) = bodies.get(other).unwrap();
                    proof.overlaps += usize::from(
                        bevy_rapier3d::parry::query::intersection_test(
                            &iso(a),
                            ac.raw.as_ref(),
                            &iso(b),
                            bc.raw.as_ref(),
                        )
                        .unwrap()
                        .intersecting,
                    );
                }
            }
        })
        .after(PhysicsSet::Writeback),
    );
    let mut reverse_escape_seen = false;
    for _ in 0..480 {
        app.update();
        reverse_escape_seen |= owners
            .iter()
            .any(|owner| app.world().get::<Rider>(*owner).unwrap().ai_escape.reverse);
    }
    println!("REAR_ESCAPE initial_real_reverse={reverse_escape_seen}");
    assert!(
        reverse_escape_seen,
        "scene must exercise a real reverse escape before reopening"
    );
    let proof = app.world().resource::<Proof>();
    println!(
        "GRADE_STOP contacts={} overlaps={} stopped_plan_ticks={}",
        proof.contacts, proof.overlaps, proof.stop_plan_ticks
    );
    assert!(
        proof.stop_plan_ticks > 400,
        "fixture did not request a real blocked stop"
    );
    assert_eq!(
        proof.contacts, 0,
        "a stopped AI must hold the real grade without reaching the trailer"
    );
    assert_eq!(
        proof.overlaps, 0,
        "stopped bikes cannot overlap actual truck/bike geometry"
    );
    for truck in &trucks {
        app.world_mut()
            .get_mut::<TrafficYield>(*truck)
            .unwrap()
            .cruise = Some(18.);
    }
    let mut progressed = false;
    let mut stale_reverse_ticks = 0;
    for _ in 0..1200 {
        app.update();
        for owner in owners {
            let rider = app.world().get::<Rider>(owner).unwrap();
            stale_reverse_ticks +=
                usize::from(rider.ai_escape.reverse && rider.ai_plan.is_some_and(|p| p.speed > 4.));
            if rider.health != 100.
                || app.world().get::<Recovery>(owner).unwrap().stage != RecoveryStage::Riding
            {
                println!(
                    "REAR_ESCAPE failed owner={} station={} escape={} reverse={} plan={:?} contacts={} overlaps={} stale_reverse_ticks={stale_reverse_ticks}",
                    rider.id,
                    rider.progress,
                    rider.ai_escape.active(),
                    rider.ai_escape.reverse,
                    rider.ai_plan,
                    app.world().resource::<Proof>().contacts,
                    app.world().resource::<Proof>().overlaps
                );
            }
            assert_eq!(rider.health, 100.);
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Riding
            );
        }
        if owners.iter().all(|owner| {
            let rider = app.world().get::<Rider>(*owner).unwrap();
            rider.progress > 4440. && rider.speed > 5.
        }) {
            progressed = true;
            break;
        }
    }
    println!(
        "REAR_ESCAPE progressed={progressed} stale_reverse_ticks={stale_reverse_ticks} rear_progress={}",
        app.world().get::<Traffic>(rear).unwrap().progress
    );
    assert!(
        progressed,
        "both ordinary controllers must resume after real traffic clears"
    );
    assert!(
        trucks
            .iter()
            .all(|truck| app.world().get::<Traffic>(*truck).unwrap().progress > 4405.)
    );
    let proof = app.world().resource::<Proof>();
    assert_eq!(proof.contacts, 0);
    assert_eq!(proof.overlaps, 0);
}
