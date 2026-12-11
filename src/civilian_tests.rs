use super::*;

#[test]
fn hills_opening_cars_have_clear_spawns_and_slow_leader_encounters() {
    assert_eq!(HILLS_HEAVY_END + HILLS_OPENING_CARS, 44);
    assert_eq!(hills_car_start(0), Some(350.));
    assert_eq!(hills_car_start(3), Some(2650.));
    assert_eq!(crate::heavy_traffic::selection(24).unwrap().1, 450.);
    assert_eq!(crate::heavy_traffic::selection(33).unwrap().1, 2750.);
    let starts: Vec<_> = (HILLS_HEAVY_END..HILLS_HEAVY_END + HILLS_OPENING_CARS)
        .map(|i| hills_car_start(i).unwrap())
        .collect();
    assert_eq!(starts, [880., 80., 920., 960., 150., 1000.]);
    // Real fleet/grid collider checks below replace synthetic station+70.
    assert!(crate::heavy_traffic::selection(33).unwrap().1 - hills_car_start(3).unwrap() > 20.);
}

#[test]
fn hills_oncoming_motor_car_vetoes_a_physical_semi_pass_until_clear() {
    let mut app = tests::simulation();
    app.insert_resource(Track::hills().unwrap());
    let riders: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .iter(app.world())
        .collect();
    for rider in riders {
        app.world_mut().despawn(rider);
    }
    let mut ids = Vec::new();
    for (progress, speed, rear) in [
        (5900_f32, 18_f32, 1.95_f32),
        (5935., 12., 13.4),
        (6030., -18., 1.95),
    ] {
        let track = app.world().resource::<Track>();
        let direction = speed.signum();
        let ratio = direction * 3.1 / track.half_width(progress);
        let (lane, _, _) = civilian_lanes(track, 0, progress, direction, 0, ratio);
        let (p, q) = track.street_sample(0, progress, lane);
        ids.push(
            app.world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        progress,
                        lane,
                        speed,
                    },
                    TrafficYield {
                        cruise: Some(speed),
                        lane_ratio: Some(ratio),
                        ..default()
                    },
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::new(0., 0.95, (1.95 - rear) * 0.5),
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, (1.95 + rear) * 0.5),
                    )]),
                ))
                .id(),
        );
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    for _ in 0..90 {
        app.update();
        assert_eq!(
            app.world()
                .get::<TrafficYield>(ids[0])
                .unwrap()
                .passing
                .phase,
            rr_core::civilian::Phase::Follow,
            "car claimed the oncoming lane before opposing traffic cleared"
        );
    }
    // The opposing car moves naturally through the encounter; after it has
    // passed, the same solid car/semi pair may claim the oncoming lane.
    let mut passed = false;
    for _ in 0..1500 {
        app.update();
        let passing = &app.world().get::<TrafficYield>(ids[0]).unwrap().passing;
        passed |= passing.blend > 0.9;
        if passed {
            break;
        }
    }
    assert!(passed, "car did not resume the physical semi pass");
    for id in ids {
        assert!(app.world().get::<Collider>(id).is_some());
    }
}

#[test]
fn civilian_passes_slow_vehicle_in_both_course_directions_with_ground_support() {
    for hills in [false, true] {
        for direction in [-1., 1.] {
            for (heavy_speed, rear) in [(6., 3.), (12., 13.4)] {
                let mut app = tests::simulation();
                app.insert_resource(if hills {
                    Track::hills().unwrap()
                } else {
                    Track::metropolis().unwrap()
                });
                let riders: Vec<_> = app
                    .world_mut()
                    .query_filtered::<Entity, With<Rider>>()
                    .iter(app.world())
                    .collect();
                for e in riders {
                    app.world_mut().despawn(e);
                }
                let station = if hills { 5900. } else { 1400. };
                let ids: Vec<_> = [
                    (station, 18., 1.95),
                    (station + direction * 30., heavy_speed, rear),
                ]
                .into_iter()
                .map(|(progress, speed, rear)| {
                    let track = app.world().resource::<Track>();
                    let ratio = 3.1 * direction / track.half_width(progress);
                    let (home, _, _) = civilian_lanes(track, 0, progress, direction, 0, ratio);
                    let (p, q) = track.street_sample(0, progress, home);
                    app.world_mut()
                        .spawn((
                            Traffic {
                                route: 0,
                                progress,
                                lane: home,
                                speed: speed * direction,
                            },
                            TrafficYield {
                                cruise: Some(speed * direction),
                                lane_ratio: Some(ratio),
                                start_progress: Some(progress),
                                ..default()
                            },
                            Transform::from_translation(p).with_rotation(q),
                            RigidBody::KinematicPositionBased,
                            Collider::compound(vec![(
                                Vec3::new(0., 0.95, (1.95 - rear) * 0.5),
                                Quat::IDENTITY,
                                Collider::cuboid(0.95, 0.9, (1.95 + rear) * 0.5),
                            )]),
                        ))
                        .id()
                })
                .collect();
                app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
                let mut passed = false;
                let mut max_blend = 0_f32;
                for _ in 0..3000 {
                    app.update();
                    let car = app.world().get::<Traffic>(ids[0]).unwrap();
                    let leader = app.world().get::<Traffic>(ids[1]).unwrap();
                    let memory = &app.world().get::<TrafficYield>(ids[0]).unwrap().passing;
                    max_blend = max_blend.max(memory.blend);
                    passed |= (car.progress - leader.progress) * direction > 15.;
                    let track = app.world().resource::<Track>();
                    let ratio = app
                        .world()
                        .get::<TrafficYield>(ids[0])
                        .unwrap()
                        .lane_ratio
                        .unwrap();
                    let (home, opposite, _) =
                        civilian_lanes(track, 0, car.progress, direction, 0, ratio);
                    let expected = track
                        .street_sample(0, car.progress, home + (opposite - home) * memory.blend)
                        .0;
                    let actual = app.world().get::<Transform>(ids[0]).unwrap().translation;
                    assert!(
                        actual.distance(expected) < 0.02,
                        "traffic lost authored support"
                    );
                    let (_, q) = track.sample_route(0, car.progress, 0.);
                    let separation =
                        app.world().get::<Transform>(ids[1]).unwrap().translation - actual;
                    assert!(
                        separation.dot(q * Vec3::X).abs() > 1.9
                            || (leader.progress - car.progress).abs() > rear + 1.95,
                        "traffic overlap hills={hills} direction={direction}"
                    );
                }
                assert!(
                    passed && max_blend > 0.95,
                    "never overtook hills={hills} direction={direction} heavy={heavy_speed} blend={max_blend}"
                );
                assert!(app.world().get::<Collider>(ids[0]).is_some());
                app.world_mut().resource_mut::<Race>().elapsed = 0.;
                app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
                app.update();
                assert_eq!(
                    app.world()
                        .get::<TrafficYield>(ids[0])
                        .unwrap()
                        .passing
                        .phase,
                    rr_core::civilian::Phase::Follow
                );
            }
        }
    }
}

#[test]
fn upright_oncoming_biker_does_not_veto_civilian_pass_or_remove_collision() {
    let run = |with_biker| {
        let mut app = tests::simulation();
        app.insert_resource(Track::metropolis().unwrap());
        let biker = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        if with_biker {
            let track = app.world().resource::<Track>();
            let (lane, _, _) = civilian_lanes(track, 0, 1600., -1., 0, 0.);
            let (p, q) = track.street_sample(0, 1600., lane);
            let mut r = app.world_mut().get_mut::<Rider>(biker).unwrap();
            r.progress = 1600.;
            r.lane = lane;
            r.speed = 18.;
            r.motion_velocity = q * Vec3::NEG_Z * 18.;
            r.finished = Some(0.);
            *app.world_mut().get_mut::<Transform>(biker).unwrap() = Transform::from_translation(p)
                .with_rotation(q * Quat::from_rotation_y(std::f32::consts::PI));
        } else {
            app.world_mut().despawn(biker);
        }
        let mut ids = vec![];
        for (progress, speed) in [(1400., 18.), (1430., 6.)] {
            let track = app.world().resource::<Track>();
            let (home, _, _) = civilian_lanes(track, 0, progress, 1., 0, 0.);
            let (p, q) = track.street_sample(0, progress, home);
            ids.push(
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
                        Transform::from_translation(p).with_rotation(q),
                        RigidBody::KinematicPositionBased,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    ))
                    .id(),
            );
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        for _ in 0..180 {
            app.update();
        }
        assert!(app.world().get::<Collider>(ids[0]).is_some());
        if with_biker {
            assert!(app.world().get::<Collider>(biker).is_some());
        }
        let y = app.world().get::<TrafficYield>(ids[0]).unwrap();
        assert_eq!(y.passing.phase, rr_core::civilian::Phase::Pass);
        (
            y.passing.blend,
            app.world().get::<Traffic>(ids[0]).unwrap().progress,
        )
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn civilian_refuses_static_departure_obstruction_then_resumes_after_clearance() {
    let mut app = tests::simulation();
    app.insert_resource(Track::metropolis().unwrap());
    let riders: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .iter(app.world())
        .collect();
    for e in riders {
        app.world_mut().despawn(e);
    }
    let mut ids = vec![];
    for (progress, speed) in [(1400., 18.), (1430., 6.)] {
        let track = app.world().resource::<Track>();
        let (home, _, _) = civilian_lanes(track, 0, progress, 1., 0, 0.);
        let (p, q) = track.street_sample(0, progress, home);
        ids.push(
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
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::cuboid(0.95, 0.9, 1.95),
                ))
                .id(),
        );
    }
    let track = app.world().resource::<Track>();
    let (_, opposite, _) = civilian_lanes(track, 0, 1450., 1., 0, 0.);
    let (p, q) = track.street_sample(0, 1450., opposite);
    let obstruction = app
        .world_mut()
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(1.2, 2., 80.),
            Transform::from_translation(p + Vec3::Y).with_rotation(q),
        ))
        .id();
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    for _ in 0..300 {
        app.update();
        assert_eq!(
            app.world()
                .get::<TrafficYield>(ids[0])
                .unwrap()
                .passing
                .blend,
            0.
        );
    }
    app.world_mut().despawn(obstruction);
    let mut started = false;
    for _ in 0..240 {
        app.update();
        started |= app
            .world()
            .get::<TrafficYield>(ids[0])
            .unwrap()
            .passing
            .blend
            > 0.5;
    }
    assert!(started, "cleared static obstruction must release the pass");
}

#[test]
fn asymmetric_metropolis_pavement_is_centered_on_sampler_not_lane_divider() {
    let track = Track::metropolis().unwrap();
    let sections = &track.metropolis.as_ref().unwrap().street_life.lane_sections;
    let station = 4000.;
    let (home, opposite, divider) = civilian_lanes(&track, 0, station, 1., 1, 0.);
    let width = rr_core::streets::markings(sections, 0, station).2;
    assert!(divider.abs() > 1.);
    assert!(home.abs() + 0.95 < width && opposite.abs() + 0.95 < width);
    // Subtracting the asymmetric divider from a physical pavement bound would
    // falsely reject the perfectly valid outer outbound lane.
    assert!((home - divider).abs() + 0.95 > width);
    let (center, q) = track.street_sample(0, station, 0.);
    let (point, _) = track.street_sample(0, station, home);
    assert!(((point - center).dot(q * Vec3::NEG_X) - home).abs() < 0.02);
}

#[test]
fn civilian_lane_transition_stays_on_hills_bridge_deck() {
    let track = Track::hills().unwrap();
    let bridge = crate::world_gen::hills::bridge::CENTER;
    for direction in [-1., 1.] {
        for step in 0..=60 {
            let station = bridge - 90. + step as f32 * 3.;
            let (home, opposite, _) = civilian_lanes(
                &track,
                0,
                station,
                direction,
                0,
                3.1 * direction / track.half_width(station),
            );
            let blend = step as f32 / 60.;
            let lane = home + (opposite - home) * blend;
            let (actual, _) = track.street_sample(0, station, lane);
            let (deck, _) = crate::world_gen::hills::bridge::deck_sample(&track, station, lane);
            assert!(
                actual.distance(deck) < 0.01,
                "lane transition must retain actual deck elevation"
            );
            assert!(
                lane.abs() + 1.5 < crate::world_gen::hills::bridge::HALF_DECK,
                "full vehicle width leaves bridge support"
            );
        }
    }
}

#[test]
fn civilian_eventually_passes_a_persistently_disabled_same_class_car() {
    let mut app = tests::simulation();
    app.insert_resource(Track::metropolis().unwrap());
    let riders: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .iter(app.world())
        .collect();
    for e in riders {
        app.world_mut().despawn(e);
    }
    let mut ids = vec![];
    for progress in [1400., 1435.] {
        let track = app.world().resource::<Track>();
        let (home, _, _) = civilian_lanes(track, 0, progress, 1., 0, 0.);
        let (p, q) = track.street_sample(0, progress, home);
        ids.push(
            app.world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        progress,
                        lane: home,
                        speed: 0.,
                    },
                    TrafficYield {
                        cruise: Some(18.),
                        ..default()
                    },
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::cuboid(0.95, 0.9, 1.95),
                ))
                .id(),
        );
    }
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    let mut max_blend = 0_f32;
    for _ in 0..2400 {
        // Model an actual disabled motor without changing its authored speed
        // class or removing its collider. This fixture alone holds the leader.
        let mut leader = app.world_mut().get_mut::<Traffic>(ids[1]).unwrap();
        leader.speed = 0.;
        leader.progress = 1435.;
        app.update();
        let follower = app.world().get::<Traffic>(ids[0]).unwrap();
        let leader = app.world().get::<Traffic>(ids[1]).unwrap();
        let y = app.world().get::<TrafficYield>(ids[0]).unwrap();
        max_blend = max_blend.max(y.passing.blend);
        let track = app.world().resource::<Track>();
        let lateral = (follower.lane - track.street_offset(0, follower.progress))
            - (leader.lane - track.street_offset(0, leader.progress));
        assert!(
            lateral.abs() >= 1.9 || (follower.progress - leader.progress).abs() > 3.9,
            "disabled car was overlapped"
        );
    }
    assert!(max_blend > 0.95 && app.world().get::<Traffic>(ids[0]).unwrap().progress > 1455.);
    let y = app.world().get::<TrafficYield>(ids[0]).unwrap();
    assert_eq!(y.passing.phase, rr_core::civilian::Phase::Follow);
    assert_eq!(y.passing.blend, 0.);
    assert!(app.world().get::<Collider>(ids[1]).is_some());
}

#[test]
fn civilian_does_not_begin_pass_into_open_route_endpoint() {
    for direction in [1., -1.] {
        let mut app = tests::simulation();
        app.world_mut()
            .insert_resource(Track::metropolis().unwrap());
        let station = if direction > 0. { 11860. } else { 140. };
        let mut follower = None;
        for (progress, speed) in [(station, 18.), (station + direction * 30., 15.)] {
            let track = app.world().resource::<Track>();
            let ratio = 3.1 * direction / track.half_width(progress);
            let (home, _, _) = civilian_lanes(track, 0, progress, direction, 0, ratio);
            let (p, q) = track.street_sample(0, progress, home);
            let id = app
                .world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        progress,
                        lane: home,
                        speed: speed * direction,
                    },
                    TrafficYield {
                        cruise: Some(speed * direction),
                        lane_ratio: Some(ratio),
                        start_progress: Some(progress),
                        ..default()
                    },
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::cuboid(0.95, 0.9, 1.95),
                ))
                .id();
            follower.get_or_insert(id);
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        for _ in 0..300 {
            app.update();
            let state = app.world().get::<TrafficYield>(follower.unwrap()).unwrap();
            assert!(
                !state.passing.reserved(),
                "new pass borrowed road beyond authored endpoint"
            );
        }
    }
}

#[derive(Clone)]
struct InitialFleetCar {
    entity: Entity,
    id: u32,
    route: usize,
    progress: f32,
    lane: f32,
    cruise: f32,
    pose: Transform,
    shape: Collider,
    model_index: usize,
    model_id: Option<String>,
    heavy: Option<crate::heavy_traffic::Kind>,
}

fn fleet_shape_signature(shape: &dyn bevy_rapier3d::parry::shape::Shape) -> String {
    match shape.as_typed_shape() {
        bevy_rapier3d::parry::shape::TypedShape::Compound(compound) => {
            let children: Vec<_> = compound
                .shapes()
                .iter()
                .map(|(pose, child)| {
                    (
                        pose.translation.to_array(),
                        pose.rotation.to_array(),
                        fleet_shape_signature(child.as_ref()),
                    )
                })
                .collect();
            format!("compound:{children:?}")
        }
        primitive => format!("{primitive:?}"),
    }
}

fn initial_hills_fleet_scene() -> App {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
    // Collision-only freezes authored actors while retaining real generated
    // resident-road/terrain/bridge query geometry. No surrogate ground plane.
    for mut config in app
        .world_mut()
        .query::<&mut RapierConfiguration>()
        .iter_mut(app.world_mut())
    {
        config.simulation_mode = SimulationMode::CollisionOnly;
    }
    app.init_resource::<GameContent>()
        .init_resource::<racing::DriveFrame>()
        .insert_resource(Race {
            phase: Phase::Countdown,
            ..default()
        })
        .insert_resource(Persistence(false))
        .add_message::<AudioCue>();
    app.world_mut().run_system_once(setup_race).unwrap();
    // Emit the genuine authored heavy tires, without GLB loading or a renderer.
    // Their transforms supply physical rolling locations; compound AABB corners
    // mix unrelated chassis/trailer heights and are not wheel contacts.
    app.world_mut()
        .run_system_once(
            |mut commands: Commands, cars: Query<(Entity, &crate::actors::PendingTraffic)>| {
                let art = crate::world::Art {
                    props: None,
                    models: None,
                    cube: Handle::default(),
                    sphere: Handle::default(),
                    wheel: Handle::default(),
                    dark: Handle::default(),
                    metal: Handle::default(),
                    white: Handle::default(),
                    colors: vec![Handle::default(); 15],
                    helmets: vec![],
                    bike_colors: vec![],
                };
                for (owner, pending) in &cars {
                    if let Some(kind) = pending.heavy {
                        crate::heavy_traffic::attach(
                            &mut commands,
                            &art,
                            owner,
                            kind,
                            pending.index,
                        );
                    }
                }
            },
        )
        .unwrap();
    for _ in 0..2 {
        app.update();
    }
    {
        let mut frame = app.world_mut().resource_mut::<racing::DriveFrame>();
        frame.eligible = true;
        frame.active = false;
    }
    // Ordinary countdown invocation establishes the actual controller's
    // stored cruise/lane ratio; it does not advance any car's station.
    app.world_mut()
        .run_system_once(traffic_driving::drive)
        .unwrap();
    // Production updates the trailer's visible pose AND owning compound before
    // SyncBackend. A still-straight -7.5m placeholder is not the initial fleet.
    app.world_mut()
        .run_system_once(crate::heavy_traffic::update)
        .unwrap();
    app.update();
    app
}

fn actual_initial_fleet(app: &mut App) -> Vec<InitialFleetCar> {
    let mut cars: Vec<_> = app
        .world_mut()
        .query::<(
            Entity,
            &crate::online::TrafficId,
            &Traffic,
            &TrafficYield,
            &Transform,
            &Collider,
            &crate::actors::PendingTraffic,
        )>()
        .iter(app.world())
        .map(|(entity, id, car, state, pose, shape, presentation)| {
            assert_eq!(presentation.index, id.0 as usize);
            assert!(state.start_progress.is_some());
            InitialFleetCar {
                entity,
                id: id.0,
                route: car.route,
                progress: car.progress,
                lane: car.lane,
                cruise: state
                    .cruise
                    .expect("real countdown captures authored cruise"),
                pose: *pose,
                shape: shape.clone(),
                model_index: presentation.index,
                model_id: presentation.heavy.is_none().then(|| {
                    crate::vehicle_profiles::traffic_model_id(presentation.index).to_owned()
                }),
                heavy: presentation.heavy,
            }
        })
        .collect();
    cars.sort_by_key(|car| car.id);
    assert_eq!(
        cars.iter().map(|car| car.id).collect::<Vec<_>>(),
        (0..44).collect::<Vec<_>>()
    );
    cars
}

#[test]
fn actual_hills_fleet_initial_envelopes_clear_every_neighbor_and_rider_grid() {
    use bevy_rapier3d::rapier::{math::Pose, parry::query::distance};
    let mut app = initial_hills_fleet_scene();
    let cars = actual_initial_fleet(&mut app);
    let riders: Vec<_> = app
        .world_mut()
        .query::<(&Rider, &Transform, &Collider)>()
        .iter(app.world())
        .map(|(r, t, c)| (r.id, *t, c.clone()))
        .collect();
    assert_eq!(riders.len(), 15);
    let mut grid_ids = riders.iter().map(|r| r.0).collect::<Vec<_>>();
    grid_ids.sort_unstable();
    assert_eq!(grid_ids, (0..15).collect::<Vec<_>>());
    let mut violations = Vec::new();
    for (index, car) in cars.iter().enumerate() {
        let pose = Pose::from_parts(car.pose.translation, car.pose.rotation);
        for other in cars.iter().skip(index + 1) {
            let separation = distance(
                &pose,
                car.shape.raw.as_ref(),
                &Pose::from_parts(other.pose.translation, other.pose.rotation),
                other.shape.raw.as_ref(),
            )
            .expect("actual authored fleet shape pair must support exact distance");
            if !separation.distance.is_finite() || separation.distance <= 0. {
                violations.push(format!(
                    "traffic{} @{} route{} vs traffic{} @{} route{} distance{}",
                    car.id,
                    car.progress,
                    car.route,
                    other.id,
                    other.progress,
                    other.route,
                    separation.distance
                ));
            }
        }
        for (id, other, shape) in &riders {
            let separation = distance(
                &pose,
                car.shape.raw.as_ref(),
                &Pose::from_parts(other.translation, other.rotation),
                shape.raw.as_ref(),
            )
            .expect("actual vehicle/grid shape pair must support exact distance");
            if !separation.distance.is_finite() || separation.distance <= 0. {
                violations.push(format!(
                    "traffic{} @{} vs grid{} distance{}",
                    car.id, car.progress, id, separation.distance
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "actual initial authored envelope conflicts: {violations:?}"
    );
}

#[derive(Clone)]
struct InitialRollingPoint {
    label: String,
    datum: Vec3,
    physical_bottom: Vec3,
}

fn initial_rolling_points(
    app: &mut App,
    cars: &[InitialFleetCar],
) -> std::collections::HashMap<Entity, Vec<InitialRollingPoint>> {
    use std::collections::HashMap;
    let mut points: HashMap<Entity, Vec<InitialRollingPoint>> = HashMap::new();
    let tires: Vec<_> = app
        .world_mut()
        .query_filtered::<(Entity, &GlobalTransform), With<crate::heavy_traffic::HeavyTire>>()
        .iter(app.world())
        .map(|(entity, global)| (entity, *global))
        .collect();
    for (tire, global) in tires {
        let mut owner = tire;
        while !cars.iter().any(|car| car.entity == owner) {
            owner = app
                .world()
                .get::<ChildOf>(owner)
                .expect("every authored heavy tire descends from its Traffic root")
                .parent();
        }
        // world.rs creates Cylinder::new(0.40, 0.20). heavy_traffic::wheel
        // scales its actual radius/width and rotates its axle onto local X.
        // All heavy wheel centres have local Y == radius: these are genuine
        // rolling-datum points, not the full compound AABB's invented bottom.
        for axle in [-0.10, 0., 0.10] {
            let datum = global.affine().transform_point3(Vec3::new(-0.40, axle, 0.));
            points.entry(owner).or_default().push(InitialRollingPoint {
                label: format!("tire{tire:?}/axle{axle}"),
                datum,
                physical_bottom: datum,
            });
        }
    }
    for car in cars {
        if let Some(kind) = car.heavy {
            let tires = if kind == crate::heavy_traffic::Kind::Semi {
                18
            } else {
                4
            };
            assert_eq!(
                points.get(&car.entity).map_or(0, Vec::len),
                tires * 3,
                "traffic{} must use every actual heavy tire",
                car.id
            );
            continue;
        }
        // The shipped ordinary-traffic control is one real raised cuboid.
        // Sample its actual bottom face, then subtract its authored local
        // clearance to obtain the street-sampler datum. This must not silently
        // stand in for an opt-in hull with unknown rolling/contact metadata.
        let compound = car.shape.raw.as_compound().expect("stock traffic compound");
        assert_eq!(
            compound.shapes().len(),
            1,
            "this stock-fleet fixture does not claim authored-hull wheel support"
        );
        let (part_pose, part) = &compound.shapes()[0];
        let half = part
            .as_cuboid()
            .expect("stock physical cuboid")
            .half_extents;
        for x in [-half.x, 0., half.x] {
            for z in [-half.z, 0., half.z] {
                let bottom = part_pose.transform_point(Vec3::new(x, -half.y, z));
                assert!(
                    bottom.y > 0.,
                    "stock body retains authored ground clearance"
                );
                points
                    .entry(car.entity)
                    .or_default()
                    .push(InitialRollingPoint {
                        label: format!("stock-bottom({x},{z})"),
                        datum: car.pose.transform_point(bottom.with_y(0.)),
                        physical_bottom: car.pose.transform_point(bottom),
                    });
            }
        }
    }
    points
}

#[test]
fn actual_hills_fleet_footprints_have_paved_ground_support_including_import_seam() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = initial_hills_fleet_scene();
    let cars = actual_initial_fleet(&mut app);
    let points = initial_rolling_points(&mut app, &cars);
    let imported = app
        .world()
        .resource::<crate::world_gen::hills::city_slice::CitySlice>();
    assert!(
        imported.surfaces > 0 && imported.buildings > 0,
        "the fixture must include the actual imported city, not a replacement road plane"
    );
    assert_eq!(
        (imported.source_start, imported.source_finish),
        (10500., 11500.)
    );
    let pavement: std::collections::HashSet<_> = app
        .world_mut()
        .query_filtered::<Entity, (
            With<crate::world::Ground>,
            Or<(
                With<crate::environment::RoadChunk>,
                With<crate::world_gen::hills::bridge::BridgeDeck>,
            )>,
        )>()
        .iter(app.world())
        .collect();
    assert!(!pavement.is_empty());
    app.world_mut().run_system_once(move |context: ReadRapierContext| {
        let context = context.single().unwrap();
        // This is the unchanged rolling-relief authoring bound already tested
        // by heavy_traffic::tests::full_truck_and_tractor_geometry_stays_in_the_
        // carriageway_on_both_routes (wheel_error < 0.2). Solver allowed_linear_
        // error is not a contact requirement for prescribed kinematic roots.
        // Hills ribbons are deliberately +0.025 above their sampler datum;
        // imported street_sample already includes its road offset.
        const MAX_ROLLING_RELIEF: f32 = 0.2;
        let mut violations = Vec::new();
        let mut probes = 0;
        for car in &cars {
            let bounds = car.shape.raw.compute_local_aabb();
            let height = bounds.maxs.y - bounds.mins.y;
            assert!(height.is_finite() && height > 0.);
            let footprints = &points[&car.entity];
            assert!(!footprints.is_empty());
            for point in footprints {
                probes += 1;
                let origin = point.datum + Vec3::Y * height;
                let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    pavement.contains(&entity)
                };
                let hit = context.cast_ray_and_get_normal(
                    origin, Vec3::NEG_Y, height + MAX_ROLLING_RELIEF, true,
                    QueryFilter::only_fixed().exclude_sensors().predicate(&predicate),
                );
                match hit {
                    Some((_, hit)) if hit.normal.y > 0. => {
                        let gap = point.datum.y - hit.point.y;
                        println!("HILLS_INITIAL_SUPPORT id={} station={} route={} point={} rolling_gap_m={} physical_gap_m={} normal={:?}",
                            car.id, car.progress, car.route, point.label, gap,
                            point.physical_bottom.y - hit.point.y, hit.normal);
                        if !gap.is_finite() || gap.abs() >= MAX_ROLLING_RELIEF {
                            violations.push(format!("traffic{} @{} {} rolling gap{gap}",
                                car.id, car.progress, point.label));
                        }
                    }
                    _ => violations.push(format!("traffic{} @{} {} lacks actual paved support",
                        car.id, car.progress, point.label)),
                }
            }
        }
        assert_eq!(probes, (44 - 8 - 6) * 9 + (8 * 18 + 6 * 4) * 3);
        assert!(violations.is_empty(),
            "all-fleet actual rolling/physical-footprint support conflicts: {violations:?}");
    }).unwrap();
}

#[test]
fn real_hills_traffic_reset_preserves_all44_entities_models_routes_cruises_and_shapes() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = initial_hills_fleet_scene();
    let before = actual_initial_fleet(&mut app);
    let entity_count = app.world().entities().count_spawned();
    for original in &before {
        let mut car = app.world_mut().get_mut::<Traffic>(original.entity).unwrap();
        car.progress += 217.;
        car.lane = -original.lane;
        car.speed = -original.cruise * 0.5;
        let mut state = app
            .world_mut()
            .get_mut::<TrafficYield>(original.entity)
            .unwrap();
        state.last_elapsed = 12.;
        state.honk_remaining = 3.;
        state.passing.phase = rr_core::civilian::Phase::Pass;
        state.passing.blend = 1.;
    }
    // Synthetic prior-state corruption exercises the real existing countdown
    // clock-rewind reset branch. It is not a native motion/performance receipt.
    app.world_mut().resource_mut::<Race>().elapsed = 0.;
    app.world_mut()
        .run_system_once(traffic_driving::drive)
        .unwrap();
    // Compare the same complete production phase as the initial snapshot:
    // trailer geometry update followed by backend transform normalization.
    app.world_mut()
        .run_system_once(crate::heavy_traffic::update)
        .unwrap();
    app.update();
    let after = actual_initial_fleet(&mut app);
    assert_eq!(app.world().entities().count_spawned(), entity_count);
    for (original, restored) in before.iter().zip(&after) {
        assert_eq!(restored.entity, original.entity);
        assert_eq!(
            (
                restored.id,
                restored.route,
                restored.progress,
                restored.lane,
                restored.cruise
            ),
            (
                original.id,
                original.route,
                original.progress,
                original.lane,
                original.cruise
            )
        );
        assert_eq!(
            (restored.model_index, &restored.model_id, restored.heavy),
            (original.model_index, &original.model_id, original.heavy)
        );
        // Articulated traffic rebuilds its compound during its ordinary update;
        // compare geometry rather than requiring the same allocation.
        assert_eq!(
            fleet_shape_signature(restored.shape.raw.as_ref()),
            fleet_shape_signature(original.shape.raw.as_ref()),
            "reset changed authored collider geometry for traffic{}",
            original.id
        );
        assert_eq!(restored.pose, original.pose);
        let car = app.world().get::<Traffic>(restored.entity).unwrap();
        assert_eq!(car.speed, original.cruise);
        let state = app.world().get::<TrafficYield>(restored.entity).unwrap();
        assert_eq!(state.passing.phase, rr_core::civilian::Phase::Follow);
        assert_eq!(state.passing.blend, 0.);
        assert_eq!(state.honk_remaining, 0.);
        assert_eq!(state.start_progress, Some(original.progress));
        assert!(
            app.world()
                .get::<ColliderDisabled>(restored.entity)
                .is_none()
        );
    }
}

#[test]
fn actual_opening_cohort_retains_the_six_original_identity_route_model_and_cruise_contracts() {
    let mut app = initial_hills_fleet_scene();
    let cars = actual_initial_fleet(&mut app);
    for (id, route, cruise, model) in [
        (38, 0, -13., "PROP-CAF780D9A6D0"),
        (39, 1, 18., "PROP-924E1D8366D6"),
        (40, 0, -13., "PROP-DDEC0485A258"),
        (41, 1, -13., "PROP-54B144E9C32A"),
        (42, 0, 18., "PROP-1BE4037C3DC3"),
        (43, 1, -13., "PROP-CB7672FE1584"),
    ] {
        let actual = &cars[id as usize];
        assert_eq!(
            (actual.id, actual.route, actual.cruise),
            (id, route, cruise)
        );
        assert_eq!(actual.model_id.as_deref(), Some(model));
        assert_eq!(actual.heavy, None);
        assert_eq!(actual.progress, hills_car_start(id as usize).unwrap());
    }
}
