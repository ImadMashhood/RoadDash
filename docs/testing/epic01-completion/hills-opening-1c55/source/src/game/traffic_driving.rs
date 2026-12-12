//! Civilian traffic control consumes the same pre-racer observation as before.
//! Collision, movement and passing remain fixed-step authority, independent of Art.
use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn drive(
    time: Res<Time<Fixed>>,
    track: Res<Track>,
    race: Res<Race>,
    frame: Res<super::racing::DriveFrame>,
    mut traffic: Query<
        (
            Entity,
            &mut Traffic,
            &mut Transform,
            &mut TrafficYield,
            Option<&ColliderDisabled>,
        ),
        Without<Rider>,
    >,
    mut commands: Commands,
    mut civilian_scratch: Local<(
        Vec<rr_core::civilian::Vehicle>,
        Vec<rr_core::civilian::Vehicle>,
    )>,
    mut civilian_timings: Option<ResMut<civilian_survey::PlanningTimings>>,
    mut audio: MessageWriter<AudioCue>,
    context: ReadRapierContext,
    ground: Query<(), With<world::Ground>>,
    shapes: Query<&Collider>,
) {
    if !frame.eligible {
        return;
    }
    let dt = time.delta_secs();
    let active = frame.active;
    let traffic_started = civilian_timings.as_ref().map(|_| std::time::Instant::now());
    let mut planner_elapsed = std::time::Duration::ZERO;
    let mut cars: Vec<_> = traffic
        .iter()
        .map(|(entity, c, _, y, _)| {
            let default_bounds = (Vec3::splat(-1.95), Vec3::splat(1.95));
            let (lo, hi) = shapes.get(entity).map_or(default_bounds, |shape| {
                recovery::collider_bounds(&Transform::IDENTITY, shape)
            });
            (
                c.route,
                c.progress,
                c.lane,
                c.speed,
                y.cruise.unwrap_or(c.speed).signum(),
                y.lane_slot,
                entity,
                hi.z.max(0.),
                (-lo.z).max(0.),
                hi.x.abs().max(lo.x.abs()),
            )
        })
        .collect();
    let interest: Vec<_> = if track.metropolis.is_some() {
        frame
            .traffic_targets
            .iter()
            .map(|t| {
                track
                    .sample_route(
                        frame.routes.get(&t.id).copied().unwrap_or(0),
                        t.progress,
                        t.lane,
                    )
                    .0
                    .xz()
            })
            .collect()
    } else {
        vec![]
    };
    let planner_started = civilian_timings.as_ref().map(|_| std::time::Instant::now());
    cars.sort_by_key(|c| c.6);
    let (fleet, peers) = &mut *civilian_scratch;
    fleet.clear();
    fleet.extend(cars.iter().filter_map(|c| {
        let Ok((_, car, _, y, _)) = traffic.get(c.6) else {
            return None;
        };
        let ratio = y
            .lane_ratio
            .unwrap_or(car.lane / track.half_width(car.progress));
        let (home, opposite, divider) = civilian_lanes(&track, c.0, c.1, c.4, c.5, ratio);
        Some(rr_core::civilian::Vehicle {
            id: c.6.to_bits(),
            station: c.1,
            lane: home + (opposite - home) * y.passing.blend - divider,
            home: home - divider,
            speed: c.3,
            cruise: y.cruise.unwrap_or(car.speed),
            front: c.7,
            rear: c.8,
            half_width: c.9,
            reserved: y.passing.reserved(),
        })
    }));
    if cars.len() != fleet.len() {
        cars.retain(|c| fleet.iter().any(|v| v.id == c.6.to_bits()));
    }
    if let Some(started) = planner_started {
        planner_elapsed += started.elapsed();
    }
    for index in 0..cars.len() {
        let Ok((entity, mut car, mut transform, mut yielding, disabled)) =
            traffic.get_mut(cars[index].6)
        else {
            continue;
        };
        let old_position = transform.translation;
        let cruise = *yielding.cruise.get_or_insert(car.speed);
        if race.elapsed < yielding.last_elapsed {
            if track.metropolis.is_some() || track.is_hills() {
                car.progress = yielding.start_progress.unwrap_or(car.progress);
            }
            car.speed = cruise;
            yielding.honk_remaining = 0.0;
            yielding.passing = default();
            yielding.pass_geometry_remaining = 0.;
            yielding.pass_geometry_clear = false;
            yielding.merge_geometry_clear = false;
        }
        yielding.last_elapsed = race.elapsed;
        if active {
            let direction = cruise.signum();
            let (front, rear) = cars
                .iter()
                .find(|c| c.6 == entity)
                .map_or((1.95, 1.95), |c| (c.7, c.8));
            let gap = frame
                .traffic_targets
                .iter()
                .filter(|t| {
                    track.same_corridor(
                        car.route,
                        car.progress,
                        frame.routes.get(&t.id).copied().unwrap_or(0),
                        t.progress,
                    )
                })
                .filter(|t| {
                    if !t.downed {
                        return false;
                    }
                    if !yielding.passing.reserved() {
                        return (t.lane - car.lane).abs() < 1.8;
                    }
                    // A returning pass must yield to a downed person in the
                    // home lane too, before its moving envelope reaches them.
                    let ratio = yielding
                        .lane_ratio
                        .unwrap_or(car.lane / track.half_width(car.progress));
                    let (home, opposite, _) = civilian_lanes(
                        &track,
                        car.route,
                        t.progress,
                        direction,
                        yielding.lane_slot,
                        ratio,
                    );
                    let lane = t.lane - track.street_offset(car.route, t.progress);
                    lane >= home.min(opposite) - 1.8 && lane <= home.max(opposite) + 1.8
                })
                .filter_map(|t| {
                    let gap = (t.progress - car.progress) * direction;
                    if track.is_hills() || yielding.passing.reserved() {
                        rr_core::traffic::occupied_gap(gap, front, rear)
                    } else {
                        (0.0..80.0).contains(&gap).then_some(gap)
                    }
                })
                .min_by(f32::total_cmp);
            let mut desired = rr_core::traffic::yielding_speed(cruise, gap);
            if track.is_hills() {
                let now = track.sample_route(car.route, car.progress, car.lane).1;
                let ahead = track
                    .sample_route(car.route, car.progress + direction * 12., car.lane)
                    .1;
                desired = desired.min(rr_core::traffic::curve_speed(
                    cruise,
                    now.angle_between(ahead),
                    12.,
                ));
            }
            if track.metropolis.is_some() || track.is_hills() {
                let planner_started = civilian_timings.as_ref().map(|_| std::time::Instant::now());
                peers.clear();
                peers.extend(
                    fleet
                        .iter()
                        .enumerate()
                        .filter(|(other, _)| {
                            *other != index
                                && track.same_corridor(
                                    car.route,
                                    car.progress,
                                    cars[*other].0,
                                    cars[*other].1,
                                )
                        })
                        .map(|(_, v)| *v),
                );
                let ratio = *yielding
                    .lane_ratio
                    .get_or_insert(car.lane / track.half_width(car.progress));
                let (home, opposite, divider) = civilian_lanes(
                    &track,
                    car.route,
                    car.progress,
                    direction,
                    yielding.lane_slot,
                    ratio,
                );
                let future = civilian_lanes(
                    &track,
                    car.route,
                    car.progress + direction * 300.,
                    direction,
                    yielding.lane_slot,
                    ratio,
                );
                yielding.pass_geometry_remaining = (yielding.pass_geometry_remaining - dt).max(0.);
                if yielding.passing.needs_clearance() && yielding.pass_geometry_remaining == 0. {
                    yielding.pass_geometry_remaining = 0.2;
                    let swept_clear = |returning: bool| {
                        let Ok(ctx) = context.single() else {
                            return false;
                        };
                        let Ok(shape) = shapes.get(entity) else {
                            return false;
                        };
                        let predicate =
                            |e, _: &bevy_rapier3d::rapier::geometry::Collider| !ground.contains(e);
                        let mut previous = transform.translation;
                        for step in 1..=12 {
                            let t = step as f32 * 0.5;
                            let station =
                                car.progress + direction * desired.max(car.speed.abs()) * t;
                            let (h, o, _) = civilian_lanes(
                                &track,
                                car.route,
                                station,
                                direction,
                                yielding.lane_slot,
                                ratio,
                            );
                            let blend = if returning {
                                (yielding.passing.blend - t / 3.).max(0.)
                            } else {
                                (yielding.passing.blend + t / 3.).min(1.)
                            };
                            let lane = h + (o - h) * blend;
                            let width = track.metropolis.as_ref().map_or_else(
                                || track.half_width(station),
                                |m| {
                                    rr_core::streets::markings(
                                        &m.street_life.lane_sections,
                                        car.route,
                                        station,
                                    )
                                    .2
                                },
                            );
                            if lane.abs() + fleet[index].half_width + 0.3 > width {
                                return false;
                            }
                            let (next, q) = track.street_sample(car.route, station, lane);
                            let delta = next - previous;
                            let filter = QueryFilter {
                                flags: QueryFilterFlags::EXCLUDE_DYNAMIC
                                    | QueryFilterFlags::EXCLUDE_KINEMATIC,
                                ..default()
                            }
                            .exclude_sensors()
                            .predicate(&predicate);
                            let rotation = q * if direction < 0. {
                                Quat::from_rotation_y(std::f32::consts::PI)
                            } else {
                                Quat::IDENTITY
                            };
                            if ctx
                                .cast_shape(
                                    previous,
                                    rotation,
                                    delta.normalize_or_zero(),
                                    shape.raw.as_ref(),
                                    ShapeCastOptions {
                                        max_time_of_impact: delta.length(),
                                        ..default()
                                    },
                                    filter,
                                )
                                .is_some()
                            {
                                return false;
                            }
                            previous = next;
                        }
                        true
                    };
                    let depart = swept_clear(false);
                    let merge = swept_clear(true);
                    yielding.pass_geometry_clear = depart;
                    yielding.merge_geometry_clear = merge;
                }
                let permitted = gap.is_none()
                    && yielding.pass_geometry_clear
                    && (future.0 - future.2 - home + divider).abs() < 0.5;
                let clearance = rr_core::civilian::Clearance {
                    depart: permitted,
                    merge: yielding.merge_geometry_clear && gap.is_none_or(|g| g >= 5.),
                    forward_distance: if track.definition.closed {
                        f32::INFINITY
                    } else if direction > 0. {
                        track.length - car.progress
                    } else {
                        car.progress
                    },
                };
                let plan = yielding.passing.step(
                    fleet[index],
                    peers,
                    opposite - divider,
                    clearance,
                    desired,
                    dt,
                );
                desired = desired.min(plan.speed);
                fleet[index].reserved = yielding.passing.reserved();
                if let Some(started) = planner_started {
                    planner_elapsed += started.elapsed();
                }
            }
            if let Some(m) = &track.metropolis
                && !yielding.passing.reserved()
            {
                let lead = cars
                    .iter()
                    .filter(|c| {
                        c.4 == direction
                            && track.same_corridor(car.route, car.progress, c.0, c.1)
                            && c.6 != entity
                            && rr_core::streets::shares_lane_ahead(
                                &m.street_life.lane_sections,
                                car.route,
                                car.progress,
                                direction > 0.,
                                yielding.lane_slot,
                                c.5,
                            )
                    })
                    .filter_map(|c| {
                        let gap = (c.1 - car.progress) * direction;
                        // Strict progress order with exact-station identity ties keeps
                        // compressed/merging queues free of circular waits.
                        rr_core::streets::leader_gap(gap, c.6 < entity).map(|gap| (gap, c.3))
                    })
                    .filter(|c| c.0 < 100.)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                desired = desired.min(rr_core::streets::following_speed(cruise, lead));
            }
            if track.is_hills() {
                for lead in cars.iter().filter(|c| {
                    !yielding.passing.reserved()
                        && c.6 != entity
                        && c.4 == direction
                        && track.same_corridor(car.route, car.progress, c.0, c.1)
                        && (c.2 - car.lane).abs() < 2.5
                }) {
                    let ahead = (lead.1 - car.progress) * direction;
                    if ahead > 0. && ahead < 100. {
                        desired = desired.min(rr_core::traffic::following_speed(
                            cruise, ahead, front, lead.8, lead.3,
                        ));
                    }
                }
            }
            let speed = car.speed.abs();
            car.speed = direction
                * if desired < speed {
                    (speed - 6.0 * dt).max(desired)
                } else {
                    (speed + 2.0 * dt).min(desired)
                };
            yielding.honk_remaining = (yielding.honk_remaining - dt).max(0.0);
            if gap.is_some_and(|gap| gap < 30.0) && yielding.honk_remaining <= 0.0 {
                audio.write(AudioCue::new(Cue::Honk, transform.translation));
                yielding.honk_remaining = 3.0;
            }
            car.progress += car.speed * dt;
            if !track.definition.closed {
                if car.progress > track.length + 80.0 {
                    car.progress = if yielding.city_only { 3250. } else { -80. };
                    yielding.passing = default();
                }
                if car.progress < if yielding.city_only { 3250. } else { -80. } {
                    car.progress = track.length + 80.0;
                    yielding.passing = default();
                }
            }
        }
        let ratio = *yielding
            .lane_ratio
            .get_or_insert(car.lane / track.half_width(car.progress));
        let (home, opposite, _) = civilian_lanes(
            &track,
            car.route,
            car.progress,
            cruise.signum(),
            yielding.lane_slot,
            ratio,
        );
        car.lane = home + (opposite - home) * yielding.passing.blend;
        let (p, q) = track.street_sample(car.route, car.progress, car.lane);
        let offset = track.street_offset(car.route, car.progress);
        let placed_lane = track.lane_at(car.route, car.progress, p) - offset;
        yielding.lateral_speed = yielding.lateral_sample.map_or(0., |(station, lane)| {
            if (car.progress - station).abs() < 5. && dt > 0. {
                (placed_lane - lane) / dt
            } else {
                0.
            }
        });
        yielding.lateral_sample = Some((car.progress, placed_lane));
        let destination = match yielding.passing.phase {
            rr_core::civilian::Phase::Pass => opposite,
            rr_core::civilian::Phase::Merge => home,
            rr_core::civilian::Phase::Follow | rr_core::civilian::Phase::Abort => car.lane,
        };
        let (goal, _) = track.street_sample(car.route, car.progress, destination);
        yielding.lateral_goal = Some(track.lane_at(car.route, car.progress, goal) - offset);
        if track.metropolis.is_some() {
            car.lane = track.lane_at(car.route, car.progress, p);
        }
        if track.metropolis.is_some() {
            let nearest = interest
                .iter()
                .map(|r| r.distance_squared(p.xz()))
                .fold(f32::INFINITY, f32::min)
                .sqrt();
            let enabled = rr_core::streets::collision_active(nearest, disabled.is_none());
            if enabled && disabled.is_some() {
                commands.entity(entity).remove::<ColliderDisabled>();
            } else if !enabled && disabled.is_none() {
                commands.entity(entity).insert(ColliderDisabled);
            }
        }
        transform.translation = p;
        transform.rotation = q * if cruise < 0.0 {
            Quat::from_rotation_y(std::f32::consts::PI)
        } else {
            Quat::IDENTITY
        };
        if old_position.distance(p) > 5. {
            crate::environment::teleport_kinematic(&mut commands, entity, *transform);
        }
    }
    if active && let (Some(started), Some(timings)) = (traffic_started, civilian_timings.as_mut()) {
        timings.record(
            planner_elapsed.as_secs_f64() * 1000.,
            started.elapsed().as_secs_f64() * 1000.,
        );
    }
}
