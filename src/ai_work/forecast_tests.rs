use super::*;
use bevy::{ecs::system::RunSystemOnce, prelude::*};
use bevy_rapier3d::prelude::*;

#[test]
fn forecast_coordinates_expire_at_rider_tick_route_and_capacity_boundaries() {
    let mut configuration = Configuration::parse(Some("1"), None, None, None, None);
    configuration.forecast_cache = true;
    let work = Work::with_configuration(configuration);
    assert_eq!(work.forecast_position(0, 1., 0., || Vec3::X), Vec3::X);
    assert_eq!(
        work.forecast_position(0, 1., 0., || panic!("duplicate immutable sample")),
        Vec3::X
    );
    assert_eq!(work.forecast_position(1, 1., 0., || Vec3::Y), Vec3::Y);
    assert_eq!(work.forecast_position(0, 1., -0., || Vec3::Z), Vec3::Z);
    work.begin_rider();
    assert_eq!(work.forecast_position(0, 1., 0., || Vec3::Y), Vec3::Y);
    work.begin_tick();
    assert_eq!(work.forecast_position(0, 1., 0., || Vec3::Z), Vec3::Z);
    for station in 0..600 {
        work.forecast_position(0, station as f32, 1., || Vec3::X);
    }
    assert_eq!(work.positions.borrow().len(), 512);
    assert_eq!(work.forecast_position(0, 1000., 1., || Vec3::Y), Vec3::Y);
    assert_eq!(work.forecast_position(0, 1000., 1., || Vec3::Z), Vec3::Z);
}

#[test]
fn forecast_coordinate_reuse_keeps_actual_hills_fence_sweeps_bit_exact() {
    let mut app = crate::game::tests::simulation();
    app.insert_resource(crate::track::Track::hills().unwrap());
    app.world_mut().resource_mut::<crate::game::Race>().phase = crate::game::Phase::Racing;
    app.world_mut()
        .run_system_once(|mut commands: Commands, track: Res<crate::track::Track>| {
            for station in (4330..=4490).step_by(5) {
                for lane in [-3.8, 3.8] {
                    let (point, rotation) = track.sample_route(0, station as f32, lane);
                    commands.spawn((
                        RigidBody::Fixed,
                        bevy_rapier3d::prelude::Collider::cuboid(0.2, 1.8, 2.7),
                        Transform::from_translation(point + Vec3::Y * 1.5).with_rotation(rotation),
                    ));
                }
            }
        })
        .unwrap();
    for _ in 0..4 {
        app.update();
    }
    app.world_mut().run_system_once(|context: ReadRapierContext, track: Res<crate::track::Track>, ground: Query<(), With<crate::world::Ground>>| {
        let context = context.single().unwrap();
        assert!(!context.bvh().is_empty());
        let relevant = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| !ground.contains(entity);
        let filter = QueryFilter { flags: QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_KINEMATIC, ..default() }
            .exclude_sensors().predicate(&relevant);
        let shape = bevy_rapier3d::parry::shape::Ball::new(0.65);
        let run = |optimized: bool| {
            let mut configuration = Configuration::parse(
                Some(if optimized { "1" } else { "0" }), None, None, None, None);
            configuration.forecast_cache = optimized;
            let work = Work::with_configuration(configuration);
            work.begin_tick(); work.begin_rider();
            let mut outcomes = Vec::new();
            let mut queries = Vec::new();
            context.with_query_pipeline(filter, |pipeline| {
                for (lane, goal, speed, side, pace, expected) in [
                    (-1.055_f32, -7.35_f32, 19.715_f32, 0.0_f32, 19.740_f32, false),
                    (-2.56, -2.51, 17.81, -3., 0., false),
                    (-1.055, 0., 19.715, 0., 19.740, true),
                    (0., 0., 0., 0., 0., true),
                ] {
                    let mut previous = [track.sample_route(0, 4450.679, lane).0 + Vec3::Y * 0.85; 2];
                    let mut clear = true;
                    'forecast: for step in 1..=24 {
                        let t = step as f32 * 0.5;
                        let station = (4450.679_f32 + pace.min(speed.max(4.)) * t).min(track.length);
                        let paths = rr_core::traffic_avoidance::static_lanes(lane, goal, speed, side, t);
                        let same = paths[0] == paths[1] && previous[0] == previous[1];
                        for (path, lane) in paths.into_iter().enumerate() {
                            if optimized && path == 1 && same && paths[0].to_bits() == paths[1].to_bits() {
                                previous[path] = previous[0]; continue;
                            }
                            let lateral = lane + track.street_offset(0, station);
                            let next = work.forecast_position(0, station, lateral,
                                || track.sample_route(0, station, lateral).0) + Vec3::Y * 0.85;
                            if path == 1 && same { previous[path] = next; continue; }
                            let delta = next - previous[path];
                            let hit = pipeline.cast_shape(previous[path], Quat::IDENTITY,
                                delta.normalize_or_zero(), &shape,
                                ShapeCastOptions { max_time_of_impact: delta.length(), ..default() });
                            queries.push((previous[path].to_array().map(f32::to_bits), next.to_array().map(f32::to_bits),
                                hit.map(|(entity, hit)| (entity, hit.time_of_impact.to_bits()))));
                            if hit.is_some() { clear = false; break 'forecast; }
                            previous[path] = next;
                        }
                    }
                    assert_eq!(clear, expected);
                    outcomes.push(clear);
                }
            });
            let counters = *work.counters.borrow();
            (outcomes, queries, counters)
        };
        let (old_outcomes, old_queries, old_work) = run(false);
        let (new_outcomes, new_queries, new_work) = run(true);
        assert_eq!(old_outcomes, new_outcomes);
        assert_eq!(old_queries, new_queries, "every actual cast endpoint, order, hit identity and TOI must remain exact");
        assert!(new_work.forecast_samples < old_work.forecast_samples);
        assert!(new_work.forecast_cache_hits > 0);
        println!("FORECAST_SAMPLE_PARITY actual_queries={} old_samples={} new_samples={} cache_hits={}",
            old_queries.len(), old_work.forecast_samples, new_work.forecast_samples, new_work.forecast_cache_hits);
    }).unwrap();
}
