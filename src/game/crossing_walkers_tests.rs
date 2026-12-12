use super::*;
use bevy::ecs::system::RunSystemOnce;

fn shape() -> Collider {
    // Exact production patrol compound, including its root-to-shape offset.
    Collider::compound(vec![(
        Vec3::Y * 1.15,
        Quat::IDENTITY,
        Collider::capsule_y(0.82, 0.40),
    )])
}
fn sample(history: &mut History, tick: u64, pose: &Transform, walker: &CrossingWalker) -> Snapshot {
    let collider = shape();
    let velocity = Velocity::zero();
    history
        .snapshot(
            tick,
            1. / 60.,
            tick as f32 / 60.,
            true,
            std::iter::once((
                Entity::from_bits(1),
                pose,
                &collider,
                Some(&velocity),
                walker,
            )),
        )
        .pop()
        .unwrap()
}
#[test]
fn adjacent_actual_displacement_forecasts_despite_zero_writeback_velocity() {
    let mut history = History::default();
    let mut walker = CrossingWalker::new(Vec3::X * 8., Vec3::NEG_X * 8., 0);
    walker.active = true;
    walker.started = 1;
    let first = Transform::from_xyz(8., 1., 0.);
    assert_eq!(
        sample(&mut history, 10, &first, &walker).motion,
        Motion::Uncertain
    );
    let next = Transform::from_translation(
        first.translation - Vec3::X * (rr_core::pedestrian_crossing::WALK_SPEED / 60.),
    );
    let observed = sample(&mut history, 11, &next, &walker);
    let Motion::Observed(v) = observed.motion else {
        panic!("actual adjacent controller displacement omitted")
    };
    assert!(v.abs_diff_eq(
        Vec3::NEG_X * rr_core::pedestrian_crossing::WALK_SPEED,
        0.0001
    ));
    let proxy = observed
        .forecast(
            Entity::from_bits(2),
            Vec3::new(0., 1., -45.),
            0.,
            Vec3::Z,
            Vec3::X,
        )
        .unwrap();
    assert!(proxy.lateral_speed < -1.34 && proxy.speed.abs() < 0.0001);
    assert!((proxy.half_width - 0.4).abs() < 0.0001 && (proxy.half_length - 0.4).abs() < 0.0001);
}
#[test]
fn stale_zero_teleported_and_new_trip_motion_remain_conservative() {
    let mut history = History::default();
    let mut walker = CrossingWalker::new(Vec3::X * 8., Vec3::NEG_X * 8., 0);
    walker.active = true;
    let mut pose = Transform::from_xyz(8., 0., 0.);
    sample(&mut history, 1, &pose, &walker);
    assert_eq!(
        sample(&mut history, 2, &pose, &walker).motion,
        Motion::Uncertain
    );
    pose.translation.x -= 0.02;
    assert_eq!(
        sample(&mut history, 4, &pose, &walker).motion,
        Motion::Uncertain
    );
    pose.translation.x -= 1.;
    assert_eq!(
        sample(&mut history, 5, &pose, &walker).motion,
        Motion::Uncertain
    );
    walker.started += 1;
    pose.translation.x -= 0.02;
    let snapshot = sample(&mut history, 6, &pose, &walker);
    assert_eq!(snapshot.motion, Motion::Uncertain);
    let car = snapshot
        .forecast(
            Entity::from_bits(2),
            Vec3::NEG_Z * 45.,
            0.,
            Vec3::Z,
            Vec3::X,
        )
        .unwrap();
    assert!(car.half_width > 8. && car.lateral_speed == 0.);
    assert!(rr_core::traffic_avoidance::plan(0., 45., 0., 45., (-6.5, 6.5), &[car]).avoiding);
}
#[test]
fn inactive_and_race_reset_prune_history_without_reusing_old_motion() {
    let mut history = History::default();
    let mut walker = CrossingWalker::new(Vec3::X * 8., Vec3::NEG_X * 8., 0);
    let pose = Transform::from_xyz(8., 0., 0.);
    assert_eq!(
        sample(&mut history, 1, &pose, &walker).motion,
        Motion::Stationary
    );
    walker.active = true;
    assert_eq!(
        sample(&mut history, 2, &pose, &walker).motion,
        Motion::Uncertain
    );
    history.snapshot(3, 1. / 60., 0., false, std::iter::empty());
    assert!(history.previous.is_empty() && history.next.is_empty());
    assert_eq!(
        sample(&mut history, 4, &pose, &walker).motion,
        Motion::Uncertain
    );
    history.snapshot(5, 1. / 60., 1., true, std::iter::empty());
    assert!(history.previous.is_empty());
}
#[test]
fn projected_bounds_use_actual_offset_compound_and_rotated_shape() {
    let collider = Collider::compound(vec![(
        Vec3::new(2., 1., 3.),
        Quat::IDENTITY,
        Collider::cuboid(0.4, 0.8, 0.7),
    )]);
    let (center, half) = axis_bounds(
        &collider,
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        Vec3::Z,
    );
    assert!((center + 2.).abs() < 0.0001 && (half - 0.4).abs() < 0.0001);
}

#[test]
fn one_world_snapshot_is_reusable_for_multiple_riders_and_full_owner_generations() {
    let mut history = History::default();
    let first_owner = Entity::from_bits(1);
    let next_generation = Entity::from_bits(first_owner.to_bits() + (1u64 << 32));
    assert_eq!(first_owner.index(), next_generation.index());
    let mut walker = CrossingWalker::new(Vec3::X * 8., Vec3::NEG_X * 8., 0);
    walker.active = true;
    let pose = Transform::from_xyz(8., 0., 0.);
    let shape = shape();
    let velocity = Velocity::zero();
    history.snapshot(
        1,
        1. / 60.,
        1.,
        true,
        std::iter::once((first_owner, &pose, &shape, Some(&velocity), &walker)),
    );
    let next = Transform::from_xyz(7.98, 0., 0.);
    let snapshots = history.snapshot(
        2,
        1. / 60.,
        2.,
        true,
        [
            (next_generation, &next, &shape, Some(&velocity), &walker),
            (first_owner, &next, &shape, Some(&velocity), &walker),
        ]
        .into_iter(),
    );
    assert_eq!(snapshots[0].owner, first_owner);
    assert!(matches!(snapshots[0].motion, Motion::Observed(_)));
    assert_eq!(snapshots[1].owner, next_generation);
    assert_eq!(snapshots[1].motion, Motion::Uncertain);
    for rider in [Entity::from_bits(2), Entity::from_bits(3)] {
        let a = snapshots[0]
            .forecast(rider, Vec3::NEG_Z * 45., 0., Vec3::Z, Vec3::X)
            .unwrap();
        assert!(a.lateral_speed < -1. && a.gap == 45.);
    }
    assert_eq!(history.previous[&first_owner].tick, 2);
    // A genuinely new call with missing component cannot reuse old velocity.
    let missing = history.snapshot(
        3,
        1. / 60.,
        3.,
        true,
        std::iter::once((next_generation, &next, &shape, None, &walker)),
    );
    assert_eq!(missing[0].motion, Motion::Uncertain);
    assert_eq!(history.previous.len(), 1);
    assert!(!history.previous.contains_key(&first_owner));
    // Same tick/rollback never turns an old observation into a new certificate.
    let duplicate = history.snapshot(
        3,
        1. / 60.,
        0.,
        true,
        std::iter::once((next_generation, &next, &shape, Some(&velocity), &walker)),
    );
    assert_eq!(duplicate[0].motion, Motion::Uncertain);
}

#[derive(Resource, Default)]
struct Observations {
    history: History,
    measured: usize,
    zero_reported: usize,
    moving_reported: usize,
    path_unknown: usize,
    backend_shapes: usize,
}
fn observe_actual_drive_phase(
    mut observations: ResMut<Observations>,
    clock: Res<crate::runtime::SimulationClock>,
    time: Res<Time<Fixed>>,
    race: Res<Race>,
    read: ReadRapierContext,
    walkers: Query<(Entity, &Transform, &Collider, &Velocity, &CrossingWalker)>,
) {
    let snapshots = observations.history.snapshot(
        clock.ticks,
        time.delta_secs(),
        race.elapsed,
        race.phase == Phase::Racing,
        walkers.iter().map(|(e, p, c, v, w)| (e, p, c, Some(v), w)),
    );
    let ctx = read.single().unwrap();
    for snapshot in snapshots {
        let (_, pose, collider, reported, walker) = walkers.get(snapshot.owner).unwrap();
        let handle = ctx
            .colliders
            .entity2collider()
            .get(&snapshot.owner)
            .unwrap();
        let actual = ctx.colliders.colliders.get(*handle).unwrap();
        assert_eq!(actual.shape().shape_type(), collider.raw.shape_type());
        assert!(actual.translation().distance(pose.translation) < 0.001);
        observations.backend_shapes += 1;
        if let Motion::Observed(v) = snapshot.motion {
            observations.measured += 1;
            assert!(walker.active && v.is_finite());
            assert!((v.xz().length() - rr_core::pedestrian_crossing::WALK_SPEED).abs() < 0.01);
            if reported.linear.xz().length() == 0. {
                observations.zero_reported += 1;
            } else {
                observations.moving_reported += 1;
            }
        } else if walker.active {
            observations.path_unknown += 1;
        }
    }
}
#[test]
fn actual_hills_factory_crossing_controller_is_observed_at_production_drive_phase() {
    let mut app = crate::game::tests::simulation();
    let initial: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, Or<(With<Rider>, With<Collider>)>>()
        .iter(app.world())
        .collect();
    for entity in initial {
        app.world_mut().despawn(entity);
    }
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(crate::track::Track::hills().unwrap());
    app.world_mut().resource_mut::<Art>().props = Some(crate::props::PropArt {
        catalog: rr_content::props::Catalog::from_json(crate::props::JSON).unwrap(),
        server: None,
    });
    app.world_mut()
        .run_system_once(
            |mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>,
             track: Res<Track>,
             art: Res<Art>| {
                crate::world_gen::hills::spawn(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &art,
                    &track,
                    None,
                );
                crate::world_gen::hills::city_slice::spawn(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    None,
                    None,
                    None,
                    None,
                    &art,
                    &track,
                );
            },
        )
        .unwrap();
    let start = app.world().resource::<Track>().sample_route(0, 1260., 0.).0;
    app.world_mut().spawn((
        Camera3d::default(),
        Transform::from_translation(start + Vec3::Y * 10.),
    ));
    crate::verification::query_warmup::install(&mut app);
    assert!(!crate::verification::query_warmup::ready(app.world_mut()).unwrap());
    app.update();
    assert!(crate::verification::query_warmup::ready(app.world_mut()).unwrap());
    let mut walker_query = app.world_mut().query::<(Entity, &CrossingWalker)>();
    let owners: Vec<_> = walker_query.iter(app.world()).map(|(e, _)| e).collect();
    // The full Hills factory contributes nine roadside crossings; the imported
    // city factory contributes its three retained crossings as a second cohort.
    assert_eq!(owners.len(), 12);
    assert_eq!(
        owners
            .iter()
            .filter(|&&entity| {
                app.world().get::<Name>(entity).unwrap().as_str() == "Roadside crossing pedestrian"
            })
            .count(),
        9
    );
    assert_eq!(
        owners
            .iter()
            .filter(|&&entity| {
                app.world()
                    .get::<Name>(entity)
                    .unwrap()
                    .as_str()
                    .starts_with("Hills city ")
            })
            .count(),
        3
    );
    for owner in owners {
        assert!(
            app.world()
                .get::<crate::environment::CrossTraffic>(owner)
                .is_none()
        );
        assert_eq!(
            *app.world().get::<RigidBody>(owner).unwrap(),
            RigidBody::KinematicPositionBased
        );
    }
    app.init_resource::<Observations>().add_systems(
        FixedUpdate,
        observe_actual_drive_phase
            .before(crate::game::drive)
            .in_set(crate::game::DriveSet::Racers),
    );
    {
        let mut race = app.world_mut().resource_mut::<Race>();
        race.phase = Phase::Racing;
        race.elapsed = 0.;
    }
    // Fixed declared workload: original8s release plus8s ordinary motion. No actor/state writes after setup.
    for _ in 0..960 {
        app.update();
    }
    let observations = app.world().resource::<Observations>();
    println!(
        "WALKER_REAL_DRIVE measured={} reported_zero={} reported_moving={} unknown={} backend={}",
        observations.measured,
        observations.zero_reported,
        observations.moving_reported,
        observations.path_unknown,
        observations.backend_shapes
    );
    assert!(
        observations.backend_shapes > 0
            && observations.measured > 100
            && observations.path_unknown > 0
    );
}
