//! Shared fixed-step player and racer control adapter.
//! Pure planning policies live in rr_core; this module consumes authoritative
//! physics observations and produces the existing vehicle/combat intentions.
use super::*;

// The real-query regression and adapter consume the same pure prediction rule.
pub(super) use rr_core::traffic_avoidance::{preliminary_forecast, static_lanes};

// The reference schedule computes this before trying a held plan. Keep that
// order selectable only in tests for full-controller trajectory comparison.
#[cfg(test)]
#[derive(Resource)]
pub struct EagerPreliminary(pub bool);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn drive(
    time: Res<Time<Fixed>>,
    mut frame: ResMut<super::racing::DriveFrame>,
    mut controls: ResMut<Controls>,
    track: Res<Track>,
    mut race: ResMut<Race>,
    mut riders: Query<
        (
            Entity,
            &mut Rider,
            &mut Recovery,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Traffic>,
    >,
    traffic: Query<
        (
            Entity,
            &Traffic,
            &Transform,
            &TrafficYield,
            Option<&ColliderDisabled>,
        ),
        Without<Rider>,
    >,
    mut commands: Commands,
    (
        content,
        adapter,
        handling,
        weapons,
        network_inputs,
        strike_timings,
        motion_library,
        work,
        mut hills_corridors,
        mut walker_history,
        clock,
        mut metrics,
    ): (
        Res<GameContent>,
        Res<crate::vehicle::VehiclePhysicsAdapter>,
        Res<crate::vehicle::Tuning>,
        Res<crate::weapons::WeaponRules>,
        Option<Res<crate::online::AuthorityInputs>>,
        Res<crate::combat::StrikeTimings>,
        Res<crate::animation::Library>,
        Local<crate::ai_work::Work>,
        Local<Option<crate::ai_work::HillsCorridors>>,
        Local<super::crossing_walkers::History>,
        Res<crate::runtime::SimulationClock>,
        Option<ResMut<crate::diagnostics::Metrics>>,
    ),
    police: Res<crate::police::Police>,
    mut audio: MessageWriter<AudioCue>,
    context: ReadRapierContext,
    #[cfg(test)] eager_preliminary: Option<Res<EagerPreliminary>>,
    (
        ground,
        owned,
        poses,
        shapes,
        crossing_cars,
        crossing_walkers,
        names,
        soft_targets,
        fixed_poses,
        bike_states,
        rider_parents,
        shape_versions,
    ): (
        Query<(), With<world::Ground>>,
        Query<&recovery::OwnedBody>,
        Query<&GlobalTransform>,
        Query<&Collider>,
        Query<
            (
                &Transform,
                Option<&crate::environment::Patrol>,
                Option<&Velocity>,
                Option<&crate::world_gen::metropolis::Crossing>,
                Option<&ColliderDisabled>,
                Has<crate::world_gen::hills::wildlife::CrossingCow>,
            ),
            (
                Or<(
                    With<crate::environment::CrossTraffic>,
                    With<crate::world_gen::hills::wildlife::CrossingCow>,
                )>,
                Without<Traffic>,
                Without<Rider>,
                Without<crate::world_gen::metropolis::pedestrians::CrossingWalker>,
            ),
        >,
        Query<
            (
                Entity,
                &Transform,
                &Collider,
                Option<&Velocity>,
                &crate::world_gen::metropolis::pedestrians::CrossingWalker,
            ),
            (
                Without<Traffic>,
                Without<Rider>,
                Without<ColliderDisabled>,
                Without<RigidBodyDisabled>,
                Without<Sensor>,
            ),
        >,
        Query<&Name>,
        recovery::RideOverTargets,
        Query<&crate::animation::Animator>,
        Query<&crate::vehicle::BikeState>,
        Query<&ChildOf>,
        Query<(Ref<Collider>, &RapierContextEntityLink)>,
    ),
    (mut swept, mut attacks): (
        MessageWriter<recovery::SweptContact>,
        MessageWriter<crate::combat::AttackIntent>,
    ),
) {
    if !frame.eligible {
        return;
    }
    let drive_started = std::time::Instant::now();
    work.begin_tick();
    let dt = time.delta_secs();
    let dynamic = *adapter == crate::vehicle::VehiclePhysicsAdapter::Dynamic;
    let player_intent = controls.buffer.held;
    let player_attack = controls.buffer.take_attack();
    let tuning = &content.0.bikes[0];
    let active = frame.active;
    if track.is_hills() && (hills_corridors.is_none() || track.is_changed()) {
        *hills_corridors = Some(crate::ai_work::HillsCorridors::bake(&track));
    }
    let scan_bounds = active
        .then(|| {
            riders.iter().fold(
                None,
                |bounds: Option<(Vec3, Vec3)>, (_, rider, recovery, pose, _)| {
                    if rider.human_controlled()
                        || !rider.racing()
                        || recovery.stage != RecoveryStage::Riding
                    {
                        return bounds;
                    }
                    let reach = Vec3::new(1., 0.5, 1.) * (rider.speed.max(4.) * 12. + 26.);
                    let min = pose.translation - reach;
                    let max = pose.translation + reach;
                    Some(bounds.map_or((min, max), |(lo, hi)| (lo.min(min), hi.max(max))))
                },
            )
        })
        .flatten()
        .map(|(min, max)| bevy::shape::Aabb3d {
            min: min.into(),
            max: max.into(),
        });
    let snapshots: Vec<(Entity, usize, f32, f32, f32, bool, bool)> = riders
        .iter()
        .map(|(e, r, _, _, _)| {
            (
                e,
                r.id,
                r.progress,
                r.lane,
                r.speed,
                r.crashed > 0.0 || r.wasted.is_some(),
                r.finished.is_some(),
            )
        })
        .collect();
    let rider_frames: std::collections::BTreeMap<_, _> = riders
        .iter()
        .map(|(entity, r, _, pose, _)| {
            let (_, road) = track.sample_route(r.route, r.progress, r.lane);
            let forward_speed = r.motion_velocity.dot(road * Vec3::Z);
            // Contact-solver drift on an otherwise parked bike is not oncoming
            // traffic. Preserve the sign of meaningful reverse motion.
            let forward_speed = rr_core::traffic_avoidance::rider_forward_speed(forward_speed);
            (
                r.id,
                (
                    r.route,
                    r.motion_velocity.dot(road * Vec3::NEG_X),
                    forward_speed,
                    r.finished.is_some(),
                    r.ai_plan.map(|plan| plan.lane),
                    r.combat_mind.selected_target_id(),
                    r.motion_velocity,
                    *pose,
                    r.lean,
                    fixed_poses
                        .get(entity)
                        .ok()
                        .filter(|a| a.ready)
                        .map(|a| a.current),
                ),
            )
        })
        .collect();
    let targets: Vec<_> = riders
        .iter()
        .filter(|(_, r, state, _, _)| {
            r.racing() || (r.finished.is_some() && state.stage == RecoveryStage::Riding)
        })
        .map(|(_, r, state, t, _)| {
            let downed = state.stage != RecoveryStage::Riding;
            let (progress, lane, _) = if downed {
                track.project_route(
                    r.route,
                    state
                        .runner
                        .or(state.torso)
                        .and_then(|e| poses.get(e).ok())
                        .map_or(t.translation, GlobalTransform::translation),
                    r.progress,
                )
            } else {
                (r.progress, r.lane, 0.0)
            };
            rr_core::pursuit::Target {
                id: r.id,
                progress,
                lane,
                speed: r.speed,
                downed,
            }
        })
        .collect();
    let player_progress = snapshots.iter().find(|s| s.1 == 0).map_or(0.0, |s| s.2);

    // Resolve world geometry and route frames once for the whole rider field.
    let local_flow = ai_uses_local_flow(&track);
    let traffic_snapshot: Vec<_> = if active {
        traffic
            .iter()
            .map(|(entity, car, body, yielding, _)| {
                let default_bounds = (Vec3::ZERO, Vec3::new(0.95, 0.9, 1.95));
                let (center, half) = if local_flow {
                    shapes.get(entity).map_or(default_bounds, |shape| {
                        let (lo, hi) = recovery::collider_bounds(&Transform::IDENTITY, shape);
                        ((lo + hi) * 0.5, (hi - lo) * 0.5)
                    })
                } else {
                    default_bounds
                };
                let longitudinal_offset = if center.z.abs() > 0.001 {
                    let road_forward =
                        track.sample_route(car.route, car.progress, car.lane).1 * Vec3::Z;
                    center.z
                        * if (body.rotation * Vec3::Z).dot(road_forward) >= 0. {
                            1.
                        } else {
                            -1.
                        }
                } else {
                    0.
                };
                let proxy = rr_core::traffic_avoidance::Car {
                    gap: 0.,
                    lane: track.lane_at(car.route, car.progress, body.transform_point(center))
                        - track.street_offset(car.route, car.progress),
                    speed: car.speed,
                    lateral_speed: yielding.lateral_speed,
                    lateral_goal: yielding.lateral_goal,
                    half_width: half.x,
                    half_length: half.z,
                };
                (car.route, car.progress, longitudinal_offset, proxy)
            })
            .collect()
    } else {
        Vec::new()
    };
    let crossing_snapshot: Vec<_> = if active {
        crossing_cars
            .iter()
            .map(|(pose, path, velocity, crossing, disabled, cattle)| {
                let world_velocity = if crossing.is_some() {
                    // The city crossing mover reports its actual displacement during a yield.
                    velocity.map_or(Vec3::ZERO, |v| v.linear)
                } else if disabled.is_some() {
                    Vec3::ZERO
                } else if let Some(path) = path {
                    let phase =
                        (race.elapsed * path.speed / path.extent + path.phase).rem_euclid(4.);
                    path.axis * path.speed * if path.one_way || phase < 2. { 1. } else { -1. }
                } else {
                    velocity.map_or(Vec3::ZERO, |v| v.linear)
                };
                let half = if cattle {
                    Vec2::new(1.1, 0.5)
                } else {
                    Vec2::new(0.95, 1.95)
                };
                (*pose, world_velocity, half)
            })
            .collect()
    } else {
        Vec::new()
    };

    let walker_snapshot = walker_history.snapshot(
        clock.ticks,
        dt,
        race.elapsed,
        active,
        crossing_walkers.iter(),
    );

    let mut escape_budget = 1usize;
    let mut escape_parameters = super::oriented_escape::ContactParameters::default();
    let mut crossings = Vec::new();
    for (entity, mut r, mut recovery, mut transform, mut visibility) in &mut riders {
        // Taking only in Assisted drops stale metadata on every early exit.
        let previous_ground_anchor = if !dynamic {
            r.assisted_query_anchor.take()
        } else {
            None
        };
        if !r.racing() {
            if active && !dynamic && r.finished.is_some() && recovery.stage == RecoveryStage::Riding
            {
                let speed = r.speed;
                r.speed = (speed - crate::vehicle::FINISH_BRAKE_MPS2 * dt).max(0.);
                if speed > 0. {
                    let step = speed * dt;
                    let station = if track.definition.closed {
                        r.progress + step
                    } else {
                        (r.progress + step).min(track.length)
                    };
                    let (destination, heading) = track.sample_route(r.route, station, r.lane);
                    let delta = destination - transform.translation;
                    r.motion_velocity = heading * Vec3::Z * speed;
                    let contact = context.single().ok().and_then(|ctx| {
                        let relevant = |other, _: &bevy_rapier3d::rapier::geometry::Collider| {
                            !ground.contains(other)
                                && !soft_targets.contains(entity, other)
                                && !owned.get(other).is_ok_and(|body| body.owner == entity)
                        };
                        ctx.cast_shape(
                            transform.translation + Vec3::Y * 0.85,
                            transform.rotation,
                            delta,
                            &bevy_rapier3d::parry::shape::Cuboid::new(Vec3::new(0.38, 0.65, 1.12)),
                            ShapeCastOptions {
                                max_time_of_impact: 1.,
                                stop_at_penetration: false,
                                ..default()
                            },
                            QueryFilter::exclude_dynamic()
                                .exclude_rigid_body(entity)
                                .exclude_sensors()
                                .predicate(&relevant),
                        )
                    });
                    if let Some((other, hit)) = contact {
                        transform.translation += delta * hit.time_of_impact.clamp(0., 1.);
                        (r.progress, r.lane, _) =
                            track.project_route(r.route, transform.translation, r.progress);
                        r.speed = 0.;
                        swept.write(recovery::SweptContact(entity, other));
                    } else {
                        transform.translation = destination;
                        transform.rotation = heading;
                        r.progress = station;
                    }
                } else {
                    r.motion_velocity = Vec3::ZERO;
                }
            }
            continue;
        }
        if recovery.stage != RecoveryStage::Riding {
            r.ai_held_plan = None;
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Visible;
        let previous_progress = r.progress;
        let previous_position = transform.translation;
        let mut suspended_bridge_pose = None;
        if active {
            r.immunity = (r.immunity - dt).max(0.0);
            r.impact_cooldown = (r.impact_cooldown - dt).max(0.0);
            if r.hop_height > 0.0 || r.hop_velocity > 0.0 {
                r.hop_velocity -= 9.81 * dt;
                r.hop_height += r.hop_velocity * dt;
                if r.hop_height <= 0.0 {
                    r.hop_height = 0.0;
                    if r.hop_velocity < -2.0 {
                        r.hop_velocity *= -0.32;
                    } else {
                        r.hop_velocity = 0.0;
                    }
                    audio.write(AudioCue::new(Cue::Land, transform.translation));
                }
            }
            r.attack = (r.attack - dt).max(0.0);
            let is_player = r.human_controlled();
            let remote_input = network_inputs.as_ref().and_then(|n| n.get(r.id));
            let player_intent = remote_input.map_or(player_intent, |i| i.vehicle);
            let player_attack = remote_input.map_or(player_attack, |i| i.attack);
            let police_goal = r
                .police
                .then(|| police.drive_goal(&r, &track, tuning.top_speed_mps));
            let profile = r.ai_profile;
            r.combat_mind.tick(dt);
            let character = rr_core::cast::character(r.id);
            // Use the capped bike class before applying roster pace, preserving
            // the speed difference needed to earn an overtake or close a fight.
            let bike_top = if is_player || r.police {
                tuning.top_speed_mps
            } else {
                race.rival_difficulty.bike_ceiling(tuning.top_speed_mps)
            };
            let race_pace = profile.race_pace(bike_top) * character.map_or(1., |c| c.pace);
            rr_core::pursuit::calm(&mut r.relationships, profile, dt);
            r.fight_stamina = (r.fight_stamina + 120.0 * dt).min(profile.stamina);
            let me = rr_core::pursuit::Target {
                id: r.id,
                progress: r.progress,
                lane: r.lane,
                speed: r.speed,
                downed: false,
            };
            let mut eligible = [me; NAMES.len() + 1];
            let mut eligible_count = 0;
            for t in &targets {
                if track.same_corridor(
                    r.route,
                    r.progress,
                    rider_frames.get(&t.id).map_or(0, |frame| frame.0),
                    t.progress,
                ) && eligible_count < eligible.len()
                {
                    eligible[eligible_count] = *t;
                    eligible_count += 1;
                }
            }
            // Combat distances use one carriageway frame even through offset
            // city bends; traffic proxies below retain their original stations.
            let mut combat_targets = eligible;
            for t in &mut combat_targets[..eligible_count] {
                let route = rider_frames.get(&t.id).map_or(0, |frame| frame.0);
                t.lane += track.street_offset(r.route, r.progress)
                    - track.street_offset(route, t.progress);
                if track.definition.closed {
                    t.progress = r.progress + wrapped_gap(t.progress - r.progress, track.length);
                }
            }
            // Police stay physical traffic, but are not race opponents. A slow
            // patrol must not divert every nearby fighter into an endless duel.
            let mut fight_targets = combat_targets;
            let mut fight_count = 0;
            for t in &combat_targets[..eligible_count] {
                if t.id != crate::police::OFFICER_ID
                    && !rider_frames.get(&t.id).is_some_and(|frame| frame.3)
                {
                    fight_targets[fight_count] = *t;
                    fight_count += 1;
                }
            }
            let nearby_combat = !r.networked;
            let chase = if r.police {
                police
                    .target
                    .filter(|_| police.mind.state.wanted())
                    .map(|t| t.0)
            } else if is_player {
                None
            } else {
                r.combat_mind.choose_sampled(
                    race.elapsed,
                    me,
                    &fight_targets[..fight_count],
                    profile.reach,
                    nearby_combat,
                    false,
                )
            };
            let chase =
                if !is_player && !r.police && r.combat_mind.interrupt_exchange(me.speed, chase) {
                    r.strike = None;
                    r.attack = 0.;
                    None
                } else {
                    chase
                };
            // Snapshot only an actual incoming fighter's selected target.
            // This is observed fixed state, not a role/target assigned to the
            // recipient. Flee responses and all unrelated traffic stay ordinary.
            let incoming = if !is_player && !r.police && !r.networked && chase.is_none() {
                fight_targets[..fight_count]
                    .iter()
                    .copied()
                    .filter(|other| {
                        rr_core::rival_ai::incoming_encounter(
                            me,
                            *other,
                            rider_frames.get(&other.id).and_then(|frame| frame.5),
                            r.combat_mind.response() == Some(rr_core::rival_ai::Response::Flee),
                        )
                    })
                    .min_by(|a, b| {
                        (a.progress - me.progress)
                            .hypot(a.lane - me.lane)
                            .total_cmp(&(b.progress - me.progress).hypot(b.lane - me.lane))
                            .then(a.id.cmp(&b.id))
                    })
            } else {
                None
            };
            let encounter_partner = chase
                .filter(|target| !r.police && r.can_fight(target.id))
                .or(incoming);
            let chase_goal = if r.police {
                police_goal
            } else if is_player {
                None
            } else {
                let spacing = if r.weapon.is_some() { 1.75 } else { 1.05 };
                r.combat_mind
                    .drive_with_spacing(me, chase, race_pace, spacing)
            };
            if !is_player && !r.police && r.combat_mind.take_lane_handoff(me, chase) {
                // A completed pass can otherwise keep the fighter several lanes
                // away. Release only its memory; all real safety sweeps below
                // still validate the requested encounter line from scratch.
                r.ai_pass = default();
            }
            let mut throttle = if let Some((_, speed)) = police_goal {
                r.speed < speed - 0.05
            } else if is_player {
                player_intent.throttle
            } else {
                true
            };
            let mut brake = if let Some((_, speed)) = police_goal {
                r.speed > speed + 0.1
            } else if is_player {
                player_intent.brake
            } else {
                chase_goal.is_some_and(|(_, speed)| r.speed > speed + 3.0)
            };
            let boost = is_player
                && handling.player_nitro_enabled
                && player_intent.nitro
                && throttle
                && r.nitro > 0.5;
            let top = if is_player {
                if boost {
                    tuning.nitro_speed_mps
                } else {
                    tuning.top_speed_mps
                }
            } else {
                chase_goal.map_or(race_pace, |(_, speed)| speed)
            };
            let top = if !is_player && !r.police {
                race.rival_difficulty.adjust_pace(top)
            } else {
                top
            };
            let curve = [0., 0.6, 1.1, 1.6]
                .into_iter()
                .map(|seconds| {
                    track
                        .curvature_route(r.route, r.progress + r.speed.abs().max(12.) * seconds)
                        .abs()
                })
                .fold(0.0_f32, f32::max);
            let corner_limit = rr_core::pursuit::race_corner_speed(
                curve,
                race.rival_difficulty.corner_budget(
                    rr_core::pursuit::RACE_LOOKAHEAD_LATERAL_ACCEL_MPS2,
                    !r.networked && !r.police,
                ),
            )
            .max(12.);
            let surface = track.surface_route(r.route, r.progress, r.lane);
            let on_grass = (r.lane - track.street_offset(r.route, r.progress)).abs()
                > track.half_width(r.progress);
            let surface_limit =
                |pace: f32| surface.speed_limit(if on_grass { pace.min(32.) } else { pace });
            let mut target = surface_limit(if is_player {
                top
            } else {
                top.min(corner_limit)
            });
            let corner_braking = !is_player && r.speed > target + 1.5;
            let hard_limiter_braking = !is_player
                && !r.police
                && race.rival_difficulty == rr_core::pursuit::RivalDifficulty::Hard
                && r.speed > rr_core::pursuit::HARD_RIVAL_TOP_MPS + 0.10;
            if corner_braking || hard_limiter_braking {
                brake = true;
                throttle = false;
            }
            let trace_ai = r.ai_trace_next.is_some_and(|next| race.elapsed >= next);
            if trace_ai {
                r.ai_trace_next = Some(race.elapsed + 0.5);
                println!(
                    "RFU_AI_SPEED id={} elapsed={} station={} speed={} curve={} race_pace={} top={} target={} corner_braking={}",
                    r.id,
                    race.elapsed,
                    r.progress,
                    r.speed,
                    curve,
                    race_pace,
                    top,
                    target,
                    corner_braking
                );
            }
            let mut queue_launch_deficit = 0.0_f32;
            let mut queue_active_deficit = 0.0_f32;
            let mut quick_player_queue = false;
            let mut truck_escape_lane = None;
            let traffic_plan = (!is_player).then(|| {
                let offset = track.street_offset(r.route, r.progress);
                let width = track
                    .metropolis
                    .as_ref()
                    .map_or(track.half_width(r.progress), |m| {
                        let (_, _, width) = rr_core::streets::markings(
                            &m.street_life.lane_sections,
                            r.route,
                            r.progress,
                        );
                        width
                    });
                // Civilian traffic keeps its convention. Rivals may use the
                // whole physical corridor, including clear sidewalk space.
                let bounds = hills_corridors.as_ref().filter(|_| track.is_hills())
                    .and_then(|baked| baked.bounds(r.progress, offset))
                    .unwrap_or_else(|| ai_free_bounds(&track, r.route, r.progress));
                let roam = (width - 0.9).clamp(0.0, 3.4);
                // Spread default racing lines across the paved road without
                // changing the legacy first-racer's escape direction.
                let racing_lines = [-0.8, 0.7, -0.4, 0.0, 0.4];
                let launching = !r.police && race.elapsed < 5.;
                let planning_pace = if launching {
                    rr_core::rival_ai::planning_pace(race.elapsed, r.speed, target)
                } else if !r.police && chase_goal.is_none()
                    && race.rival_difficulty == rr_core::pursuit::RivalDifficulty::Hard
                {
                    // Keep the existing braking-leader preview. The motor and
                    // planner output are still capped by the actual drive target.
                    let nominal = profile.race_pace(tuning.top_speed_mps) * character.map_or(1., |c| c.pace);
                    surface_limit(nominal.min(corner_limit))
                } else {
                    target
                };
                let passing_line = if launching {
                    None
                } else {
                    rr_core::rival_ai::passing_lane(me, &combat_targets[..eligible_count])
                };
                let desired = if launching {
                    r.lane
                } else {
                    chase_goal.map(|(lane, _)| lane).or(passing_line)
                        .unwrap_or(offset + roam * racing_lines[r.id % racing_lines.len()])
                };
                // Explicit pass, combat and flee lines may use a clear sidewalk.
                // Clamp only to the full physical corridor; static sweeps reject
                // solid buildings or props inside it.
                let desired = desired.clamp(bounds.0, bounds.1);

                let mut cars: Vec<_> = traffic_snapshot
                    .iter()
                    .filter_map(|&(route, station, longitudinal_offset, proxy)| {
                        if !track.same_corridor(r.route, r.progress, route, station) {
                            return None;
                        }
                        let coarse_gap = station - r.progress;
                        let coarse = if track.definition.closed { wrapped_gap(coarse_gap, track.length) } else { coarse_gap };
                        if coarse.abs() > 1520. { return None; }
                        let gap = coarse_gap + longitudinal_offset;
                        let gap = if track.definition.closed { wrapped_gap(gap, track.length) } else { gap };
                        (gap.abs() < 1500.).then_some(rr_core::traffic_avoidance::Car { gap, ..proxy })
                    })
                    .collect();
                let main_proxy_count = cars.len();
                let truck_launch_deficit = if track.is_hills() {
                    cars.iter()
                        .filter(|car| car.half_length > 3. && (0. ..0.65).contains(&car.speed))
                        .map(|car| (rr_core::traffic_avoidance::queue_launch_deficit(r.lane - offset, *car), car))
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .map_or(0., |(deficit, truck)| {
                            if deficit > 0.5 {
                                let center = truck.lane + offset;
                                let clearance = truck.half_width + 2.;
                                truck_escape_lane = [center - clearance, center + clearance]
                                    .into_iter()
                                    .filter(|lane| (bounds.0..=bounds.1).contains(lane))
                                    .min_by(|a, b| (a - r.lane).abs().total_cmp(&(b - r.lane).abs()));
                            }
                            deficit
                        })
                } else {
                    0.
                };
                let (_, road) = track.sample_route(r.route, r.progress, r.lane);
                let forward = (road * Vec3::Z).with_y(0.0).normalize();
                let lateral = (road * Vec3::NEG_X).with_y(0.0).normalize();
                for (pose, world_velocity, half) in &crossing_snapshot {
                    let delta = pose.translation - transform.translation;
                    if delta.xz().length_squared() > 350.0_f32.powi(2) || delta.y.abs() > 4.0 {
                        continue;
                    }
                    let x = pose.rotation * Vec3::X;
                    let z = pose.rotation * Vec3::Z;
                    cars.push(rr_core::traffic_avoidance::Car {
                        gap: delta.dot(forward),
                        lane: r.lane - offset + delta.dot(lateral),
                        speed: world_velocity.dot(forward),
                        lateral_speed: world_velocity.dot(lateral),
                        lateral_goal: None,
                        half_width: x.dot(lateral).abs() * half.x + z.dot(lateral).abs() * half.y,
                        half_length: x.dot(forward).abs() * half.x + z.dot(forward).abs() * half.y,
                    });
                }
                for walker in &walker_snapshot {
                    if let Some(proxy) = walker.forecast(
                        entity,
                        transform.translation,
                        r.lane - offset,
                        forward,
                        lateral,
                    ) {
                        cars.push(proxy);
                    }
                }
                let crossing_proxy_count = cars.len() - main_proxy_count;
                // Rider-only queues must enter the same predictive planner as
                // cars. Previously this snapshot was added only *after* a car
                // hazard, so crawling racers never planned around one another.
                let mut encounter_proxy = None;
                let mut rider_proxy_count = 0;
                let riders: Vec<_> = eligible[..eligible_count]
                    .iter()
                    .filter_map(|other| {
                        let gap = if track.definition.closed {
                            wrapped_gap(other.progress - r.progress, track.length)
                        } else {
                            other.progress - r.progress
                        };
                        if other.id == r.id || other.downed || gap.abs() >= 200.0 {
                            return None;
                        }
                        let proxy = rr_core::traffic_avoidance::Car {
                                gap,
                                lane: other.lane
                                    - track.street_offset(
                                        rider_frames.get(&other.id).map_or(0, |f| f.0),
                                        other.progress,
                                    ),
                                // Display speed is unsigned. Reverse motion must
                                // not make the next follower accelerate into a backoff.
                                speed: rider_frames.get(&other.id).map_or(other.speed, |frame| frame.2),
                                lateral_speed: rider_frames
                                    .get(&other.id)
                                    .map_or(0.0, |frame| frame.1),
                                // Every observed AI endpoint bounds measured
                                // convergence, not only a selected opponent.
                                // Receding/new goals retain actual outward motion.
                                lateral_goal: rider_frames.get(&other.id).and_then(|frame| frame.4)
                                        .map(|goal| goal - track.street_offset(
                                            rider_frames.get(&other.id).map_or(0, |frame| frame.0),
                                            other.progress,
                                        )),
                                half_width: 0.36,
                                half_length: 1.05,
                        };
                        if other.id == 0 && width >= 4.5
                            && rr_core::traffic_avoidance::queue_launch_deficit(r.lane - offset, proxy) > 0.
                        {
                            quick_player_queue = true;
                        }
                        if encounter_partner.is_some_and(|target| target.id == other.id) {
                            encounter_proxy = Some(rider_proxy_count);
                        }
                        rider_proxy_count += 1;
                        Some(proxy)
                    })
                    .collect();
                let encounter_proxy = encounter_proxy.map(|index| main_proxy_count + crossing_proxy_count + index);
                // Keep persistent passing memory in street-centred coordinates,
                // so a bend cannot move a committed escape back into its leader.
                let lane = r.lane - offset;
                queue_launch_deficit = riders.iter().map(|other| {
                    rr_core::traffic_avoidance::queue_launch_deficit(lane, *other)
                }).fold(truck_launch_deficit, f32::max);
                queue_active_deficit = riders.iter().map(|other| {
                    rr_core::traffic_avoidance::queue_reposition_deficit(lane, *other)
                }).fold(truck_launch_deficit, f32::max);
                let desired = desired - offset;
                let bounds = (bounds.0 - offset, bounds.1 - offset);
                let in_race_frame = |mut plan: rr_core::traffic_avoidance::Plan| {
                    plan.lane += offset;
                    plan
                };
                // A calm grid must still see an actually occupied launch lane.
                // Include riders before the cheap clear-road path, without
                // pretending a stationary rider is already accelerating.
                if launching { cars.extend_from_slice(&riders); }
                let local_horizon = ai_uses_local_flow(&track).then(|| rr_core::traffic_avoidance::local_flow_horizon(r.speed));
                let input = rr_core::traffic_avoidance::Request {
                    lane,
                    speed: r.speed,
                    desired,
                    cruise: planning_pace,
                    bounds,
                };
                let staggered = !r.networked && !r.police && !trace_ai;
                let held = r.ai_held_plan.filter(|old| {
                    staggered && old.encounter == encounter_partner.map(|t| t.id) && work.allows_reuse(clock.ticks, r.id, old.tick)
                    && old.route == r.route && (r.progress - old.station).abs() < 12.
                    && (desired - old.requested).abs() < 0.75
                });
                let preliminary_car_count = cars.len();
                let rider_start = main_proxy_count + crossing_proxy_count;
                let queue_pace = if launching { planning_pace } else { race_pace };
                #[cfg(test)]
                let early_preliminary = eager_preliminary.as_ref().filter(|mode| mode.0).map(|_| {
                    work.record_preliminary();
                    preliminary_forecast(input, &cars, &riders, local_horizon, queue_pace, launching)
                });
                // Once passing, include every upright racer, including rear and
                // fast alongside traffic, not just the slow queue's leaders.
                if !launching { cars.extend(riders); }
                let trace_id = r.id;
                let progress = r.progress;
                let route = r.route;
                let speed = r.speed;
                let observed_lateral_speed = r.motion_velocity.dot(lateral);
                let committed = r.ai_pass.committed_lane();
                work.begin_rider();
                let drivable = |goal: f32, pace: f32| {
                    let forecast_speed = pace.min(speed.max(4.));
                    work.static_clear(goal, forecast_speed, |cast_count| {
                        let Ok(ctx) = context.single() else {
                            return false;
                        };
                        if !trace_ai {
                            work.prepare_shared(|| scan_bounds, |bounds, scene| {
                                let relevant = |e, _: &bevy_rapier3d::rapier::geometry::Collider| !ground.contains(e);
                                let filter = QueryFilter {
                                    flags: QueryFilterFlags::EXCLUDE_DYNAMIC
                                        | QueryFilterFlags::EXCLUDE_KINEMATIC,
                                    ..default()
                                }.exclude_sensors().predicate(&relevant);
                                ctx.with_query_pipeline(filter, |pipeline| {
                                    scene.refresh(bounds, pipeline.intersect_aabb_conservative(bounds))
                                })
                            });
                        }
                        let predicate =
                            |e, _: &bevy_rapier3d::rapier::geometry::Collider| !ground.contains(e)
                                && !soft_targets.contains(entity, e)
                                && owned.get(e).map_or(true, |o| o.owner != entity);
                        let filter = QueryFilter {
                            flags: QueryFilterFlags::EXCLUDE_DYNAMIC
                                | QueryFilterFlags::EXCLUDE_KINEMATIC,
                            ..default()
                        }
                        .exclude_rigid_body(entity)
                        .exclude_sensors()
                        .predicate(&predicate);
                        let origin = transform.translation + Vec3::Y * 0.85;
                        let radius = 0.65;
                        let probe = bevy_rapier3d::parry::shape::Ball::new(radius);
                        // A broad lane change or sidewalk excursion needs the full
                        // sweep even though both sides now lie inside free bounds.
                        let steps = if goal.abs() > width - 0.65 || (goal - lane).abs() > 2.5 {
                            24
                        } else {
                            12
                        };
                        // At a lower current speed the bike has more time to move
                        // laterally before reaching a fixed wall. Forecast that
                        // conservative approach instead of only the cruise request.
                        // Static geometry is checked along the actual curved road,
                        // not a straight chord through a sidewalk/building at a bend.
                        ctx.with_query_pipeline(filter, |pipeline| {
                            let mut previous = [origin; 2];
                            for step in 1..=steps {
                                let t = step as f32 * 0.5;
                                let station = (progress + forecast_speed * t).min(track.length);
                                // Keep the static sweep inside the bike's reachable lateral
                                // envelope while its existing steering and lean unwind.
                                let paths = static_lanes(lane, goal, speed, observed_lateral_speed, t);
                                let same = paths[0] == paths[1] && previous[0] == previous[1];
                                for (path, predicted_lane) in paths.into_iter().enumerate() {
                                // Exact duplicate paths have the same sampled point. Preserve
                                // signed-zero distinctions before omitting a coordinate sample.
                                if path == 1 && same && paths[0].to_bits() == paths[1].to_bits() {
                                    previous[path] = previous[0];
                                    continue;
                                }
                                let lateral = predicted_lane + track.street_offset(route, station);
                                let position = work.forecast_position(route, station, lateral, || {
                                    track.sample_route(route, station, lateral).0
                                });
                                let next = position + Vec3::Y * 0.85;
                                if path == 1 && same { previous[path] = next; continue; }
                                if !work.segment_clear(previous[path], next, trace_ai, || {
                                    if !trace_ai && work.shared_clear(previous[path], next) {
                                        return true;
                                    }
                                    let delta = next - previous[path];
                                    cast_count.set(cast_count.get() + 1);
                                    if let Some((hit_entity, hit)) = pipeline.cast_shape(
                                        previous[path],
                                        Quat::IDENTITY,
                                        delta.normalize_or_zero(),
                                        &probe,
                                        ShapeCastOptions {
                                            max_time_of_impact: delta.length(),
                                            ..default()
                                        },
                                    ) {
                                        if trace_ai {
                                            println!("RFU_AI_STATIC id={} station={} speed={} goal={} pace={} step={} hit={:?} name={:?} toi={} position={:?}", trace_id, progress, speed, goal, pace, step, hit_entity, names.get(hit_entity).ok().map(Name::as_str), hit.time_of_impact, poses.get(hit_entity).ok().map(GlobalTransform::translation));
                                        }
                                        return false;
                                    }
                                    true
                                }) {
                                    return false;
                                }
                                previous[path] = next;
                                }
                            }
                            true
                        })
                    })
                };
                // Perception/search is staggered on every map. Safety is not:
                // current body forecasts and actual resident static geometry
                // must accept the held line on every authoritative fixed tick.
                if let Some(old) = held {
                    let mut tracked = old.plan;
                    if encounter_proxy.is_some() && !tracked.avoiding {
                        // Hold search decisions, not an absolute stale target
                        // coordinate. Live pursuit follows the same approved
                        // offset before this tick's full safety validation.
                        tracked.lane += desired - old.requested;
                    }
                    let safe = if let Some(selected) = encounter_proxy {
                        rr_core::traffic_avoidance::retained_encounter_plan(input, tracked, &cars, selected, local_horizon)
                    } else {
                        rr_core::traffic_avoidance::retained_plan(input, tracked, &cars, local_horizon)
                    };
                    if let Some(plan) = safe.filter(|plan| drivable(plan.lane, plan.speed)) {
                        work.record_replan(true, false);
                        return in_race_frame(plan);
                    }
                }
                work.record_replan(false, held.is_some());
                // A safe retained plan returned above. These three pure forecasts
                // would have been discarded, so run them only for a real search.
                // Preserve the original pre-rider car slice (including riders at
                // launch) and the complete rider slice in their original order.
                let compute_preliminary = || {
                    work.record_preliminary();
                    preliminary_forecast(input, &cars[..preliminary_car_count], &cars[rider_start..], local_horizon, queue_pace, launching)
                };
                #[cfg(test)]
                let (preliminary, rider_queue, rider_line_clear) = early_preliminary.unwrap_or_else(compute_preliminary);
                #[cfg(not(test))]
                let (preliminary, rider_queue, rider_line_clear) = compute_preliminary();
                if !preliminary.avoiding
                    && rider_line_clear
                    && drivable(preliminary.lane, preliminary.speed)
                    && !r.ai_pass.active()
                    && !rider_queue
                    && chase_goal.is_none()
                    && encounter_proxy.is_none()
                    && passing_line.is_none()
                    && race.elapsed >= r.ai_static_guard_until
                    && (bounds.0..=bounds.1).contains(&desired)
                {
                    if trace_ai {
                        println!("RFU_AI_PLANNER id={} elapsed={} station={} lane={} speed={} preliminary={preliminary:?} proxies={cars:?}", r.id, race.elapsed, r.progress, lane, r.speed);
                    }
                    r.ai_held_plan = staggered.then_some(crate::ai_work::HeldPlan {
                        tick: clock.ticks, route: r.route, station: r.progress,
                        requested: desired, encounter: encounter_partner.map(|t| t.id), plan: preliminary,
                    });
                    return in_race_frame(preliminary);
                }
                let plan = if let Some(selected) = encounter_proxy {
                    if chase_goal.is_some() {
                        rr_core::traffic_avoidance::plan_encounter(input, &cars, selected, local_horizon, work.optimized(), drivable)
                    } else {
                        r.ai_pass.plan_incoming_encounter(input, &cars, selected, local_horizon, work.optimized(), drivable)
                    }
                } else {
                    r.ai_pass.plan_local_ordered(input, &cars, local_horizon, work.optimized(), drivable)
                };
                if ai_static_guard_blocked(lane, desired, committed, |goal| !drivable(goal, planning_pace)) {
                    // Continue checking the nearby fixed obstacle after a combat
                    // or passing request expires; clean cruising may resume once
                    // geometry is clear for two seconds of real plans.
                    r.ai_static_guard_until = race.elapsed + 2.;
                }
                if trace_ai {
                    println!("RFU_AI_PLANNER id={} elapsed={} station={} lane={} speed={} desired={} bounds={bounds:?} rider_queue={} launch_deficit={} preliminary={preliminary:?} final={plan:?} home={:?} main_proxies={} crossing_proxies={} proxies={cars:?}", r.id, race.elapsed, progress, lane, speed, desired, rider_queue, queue_launch_deficit, r.ai_pass.home_lane(), main_proxy_count, crossing_proxy_count);
                }
                r.ai_held_plan = staggered.then_some(crate::ai_work::HeldPlan {
                    tick: clock.ticks, route: r.route, station: r.progress,
                    requested: desired, encounter: encounter_partner.map(|t| t.id), plan,
                });
                in_race_frame(plan)
            });
            r.ai_plan = traffic_plan;
            let traffic_holding = rr_core::pursuit::hold_for_traffic(traffic_plan);
            let traffic_braking = traffic_holding
                || traffic_plan.is_some_and(|p| p.avoiding && r.speed > p.speed + 0.25);
            if let Some(plan) = traffic_plan.filter(|p| p.avoiding) {
                target = target.min(plan.speed);
                throttle &= !traffic_holding && r.speed < target - 0.05;
                brake |= traffic_braking;
            }
            let rear_clear = !is_player
                && (r.speed < 1. || r.ai_drive.reversing())
                && context.single().is_ok_and(|ctx| {
                    let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                        !ground.contains(e) && owned.get(e).map_or(true, |o| o.owner != entity)
                    };
                    ctx.cast_shape(
                        transform.translation + Vec3::Y * 0.8,
                        transform.rotation,
                        -(transform.rotation * Vec3::Z),
                        Collider::cuboid(0.48, 0.45, 1.05).raw.as_ref(),
                        ShapeCastOptions {
                            max_time_of_impact: 3.5,
                            ..default()
                        },
                        QueryFilter::default()
                            .exclude_rigid_body(entity)
                            .predicate(&predicate),
                    )
                    .is_none()
                });
            let stalled_speed = r.speed;
            let reposition_queue = queue_launch_deficit > 0.5
                && stalled_speed.abs() < 0.65
                && traffic_plan.is_some_and(|p| p.avoiding && p.speed < 0.1);
            // With a usable lane beside the truck, the swept escape can move
            // sideways even when a follower blocks a straight reverse.
            let truck_queue = truck_escape_lane.is_some()
                && stalled_speed.abs() < 2.
                && traffic_plan.is_some_and(|p| p.avoiding && p.speed < 4.);
            if reposition_queue && !truck_queue {
                // Re-anchor escape progress after deliberate backing; the old
                // pre-backoff station would otherwise look like another stall.
                r.ai_escape = default();
            }
            let escape_committed = r.ai_escape.active();
            let queue_needs_space = queue_active_deficit > 0.
                && (!quick_player_queue
                    || traffic_plan.is_none_or(|p| !p.avoiding || p.speed < 1.));
            let backing = !is_player
                && r.ai_drive.step_with_queue(
                    dt,
                    stalled_speed,
                    race.elapsed > 5. && target > 4. && throttle,
                    rear_clear,
                    (race.elapsed > 5. && reposition_queue && !truck_queue && !escape_committed)
                        .then_some(if quick_player_queue { 0.45 } else { 2.5 }),
                    queue_needs_space,
                );
            if backing {
                r.ai_escape = default();
                throttle = false;
                brake = true;
            }
            if !dynamic {
                if (is_player || backing)
                    && let Some(acceleration) = rr_core::reverse::acceleration(
                        r.speed,
                        throttle,
                        brake,
                        if backing {
                            1.
                        } else {
                            player_intent.brake_strength()
                        },
                        dt,
                    )
                {
                    r.speed += acceleration * dt;
                } else {
                    if throttle && r.speed < target {
                        let acceleration = if boost {
                            tuning.nitro_acceleration_mps2
                        } else {
                            tuning.acceleration_mps2
                        };
                        r.speed = (r.speed
                            + dt * acceleration
                                * player_intent.throttle_strength().max(if is_player {
                                    0.0
                                } else {
                                    1.0
                                })
                                * surface.traction()
                                * surface.drive_scale())
                        .min(target);
                    } else if r.speed > target || !throttle {
                        r.speed = r.speed.signum()
                            * (r.speed.abs() - dt * tuning.coast_drag_mps2).max(0.0);
                    }
                    if brake {
                        r.speed = (r.speed
                            - dt * tuning.brake_mps2
                                * if r.police || traffic_braking {
                                    1.0
                                } else {
                                    player_intent.brake_strength()
                                })
                        .max(0.0);
                    }
                }
            }
            if !dynamic {
                r.speed += surface.rolling_acceleration(r.speed, dt) * dt;
                if !is_player && !r.police {
                    r.speed = r.speed.min(race.rival_difficulty.adjust_pace(
                        rr_core::pursuit::rival_drive_ceiling(
                            profile,
                            character.map_or(1., |c| c.pace),
                            bike_top,
                            r.combat_mind.motor_request(bike_top),
                        ),
                    ));
                }
            }
            if boost {
                r.nitro = (r.nitro - dt * 25.0).max(0.0);
            } else {
                r.nitro = (r.nitro + dt * 8.0).min(100.0);
            }
            let mut steer;
            if is_player {
                r.raw_steer = player_intent.steer;
                let speed = r.speed.abs();
                let response = handling.presets[handling.selected].steering;
                steer = r.steering.step(player_intent.steer, speed, dt, response);
                // High speed on a tight curve pushes the rider toward the outside shoulder.
                if !dynamic {
                    r.lane +=
                        track.curvature_route(r.route, r.progress) * r.speed * r.speed * dt * 0.025;
                }
            } else {
                let plan = traffic_plan.expect("AI traffic plan");
                let aligning = r.combat_mind.aligning_nearby(me, chase);
                let desired = r.ai_drive.stable_lane(
                    plan.lane,
                    dt / character.map_or(1., |c| c.patience),
                    plan.avoiding || aligning,
                );
                steer = if race.elapsed < 3.0 && traffic_plan.is_none_or(|p| !p.avoiding) {
                    0.0
                } else {
                    let (_, road) = track.sample_route(r.route, r.progress, r.lane);
                    let lateral_speed = r.motion_velocity.dot(road * Vec3::NEG_X);
                    // Only mutual pursuit moves both requested alignment lines.
                    // A one-sided incoming encounter already retains the other
                    // rider's ordinary line and uses the proven live controller.
                    let mutual_pursuit = chase.is_some_and(|target| {
                        rider_frames
                            .get(&target.id)
                            .is_some_and(|frame| frame.5 == Some(r.id))
                    });
                    let desired = if aligning && !plan.avoiding && mutual_pursuit {
                        let other_lateral = chase
                            .and_then(|target| rider_frames.get(&target.id))
                            .map_or(lateral_speed, |frame| frame.6.dot(road * Vec3::NEG_X));
                        rr_core::pursuit::alignment_goal(
                            r.lane,
                            desired,
                            lateral_speed - other_lateral,
                        )
                    } else {
                        desired
                    };
                    let next = rr_core::pursuit::lane_steering(
                        desired - r.lane,
                        lateral_speed,
                        r.speed,
                        handling.presets[handling.selected].turn_response,
                        r.steering.force,
                        dt,
                    );
                    r.steering.force = next;
                    next
                };
            }
            r.drive_intent = rr_core::VehicleIntent {
                throttle,
                brake,
                steer: if backing { -steer } else { steer },
                nitro: boost,
                throttle_amount: if is_player {
                    player_intent.throttle_strength()
                } else {
                    {
                        let speed = if traffic_plan.is_some_and(|p| p.avoiding) {
                            target
                        } else {
                            chase_goal.map_or(target, |(_, speed)| speed)
                        };
                        if r.police {
                            ((speed - r.speed) * 0.25).clamp(0.0, 1.0)
                        } else {
                            rr_core::pursuit::rival_throttle_amount(race.elapsed, r.speed, speed)
                        }
                    }
                },
                brake_amount: if is_player {
                    player_intent.brake_strength()
                } else {
                    if brake {
                        if r.police
                            || traffic_braking
                            || corner_braking
                            || hard_limiter_braking
                            || backing
                        {
                            1.0
                        } else {
                            0.25
                        }
                    } else {
                        0.0
                    }
                },
            };
            if !is_player
                && dynamic
                && race.elapsed > 5.
                && (!reposition_queue || truck_queue)
                && !backing
                && let Ok(ctx) = context.single()
            {
                let (_, road) = track.sample_route(r.route, r.progress, r.lane);
                let road_heading = (road * Vec3::Z).xz().normalize_or_zero();
                let body_heading = (transform.rotation * Vec3::Z).xz().normalize_or_zero();
                let grounded = bike_states
                    .get(entity)
                    .is_ok_and(|state| state.grounded.iter().any(|supported| *supported));
                let progress = r.progress;
                let ordinary_intent = r.drive_intent;
                r.ai_escape.release_reverse_to_race(
                    progress,
                    traffic_plan,
                    ordinary_intent,
                    grounded,
                    body_heading.dot(road_heading),
                    truck_queue,
                );
                let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    !ground.contains(e) && owned.get(e).map_or(true, |o| o.owner != entity)
                };
                let clear = |a: Vec2, b: Vec2| {
                    let from = Vec3::new(a.x, track.terrain_height(a.x, a.y) + 0.85, a.y);
                    let to = Vec3::new(b.x, track.terrain_height(b.x, b.y) + 0.85, b.y);
                    let delta = to - from;
                    ctx.cast_shape(
                        from,
                        Quat::IDENTITY,
                        delta.normalize_or_zero(),
                        Collider::ball(1.1).raw.as_ref(),
                        ShapeCastOptions {
                            max_time_of_impact: delta.length(),
                            stop_at_penetration: false,
                            ..default()
                        },
                        QueryFilter::default()
                            .exclude_rigid_body(entity)
                            .predicate(&predicate),
                    )
                    .is_none()
                };
                let escape_lane = truck_escape_lane
                    .filter(|_| truck_queue)
                    .unwrap_or_else(|| traffic_plan.map_or(0., |plan| plan.lane));
                let goal = rival_escape_goal(&track, r.route, r.progress, r.lane, escape_lane);
                let position = transform.translation.xz();
                let route = r.route;
                let progress = r.progress;
                let goals = || {
                    let ahead = (progress + 22.).min(track.length);
                    let end_bounds = ai_free_bounds(&track, route, ahead);
                    [
                        goal,
                        track.sample_route(route, ahead, end_bounds.0).0,
                        track.sample_route(route, ahead, end_bounds.1).0,
                    ]
                    .map(|goal| {
                        (position + (goal.xz() - position).clamp_length_max(65.)).to_array()
                    })
                };
                let endpoint_clear = |point: [f32; 2]| {
                    let point = Vec3::new(
                        point[0],
                        track.terrain_height(point[0], point[1]) + 0.85,
                        point[1],
                    );
                    let mut free = true;
                    ctx.intersect_shape(
                        point,
                        Quat::IDENTITY,
                        &Collider::ball(1.1),
                        QueryFilter::default()
                            .exclude_rigid_body(entity)
                            .predicate(&predicate),
                        |_, _| {
                            free = false;
                            false
                        },
                    );
                    free
                };
                let wants = truck_queue || (target > 4.0 && r.drive_intent.throttle);
                if let Some(command) = r.ai_escape.command_with_goals(
                    entity.to_bits(),
                    dt,
                    position.to_array(),
                    progress,
                    (transform.rotation * Vec3::Z)
                        .xz()
                        .normalize_or_zero()
                        .to_array(),
                    goals,
                    wants,
                    &mut escape_budget,
                    endpoint_clear,
                    |a, b| clear(Vec2::from_array(a), Vec2::from_array(b)),
                ) {
                    let waypoint = r.ai_escape.current_waypoint();
                    let both_grounded = bike_states
                        .get(entity)
                        .is_ok_and(|state| state.grounded.iter().all(|supported| *supported));
                    let actual_solid = |other, _: &bevy_rapier3d::rapier::geometry::Collider| {
                        owned.get(other).map_or(true, |part| part.owner != entity)
                    };
                    let admission = super::oriented_escape::admit(
                        &ctx,
                        &mut escape_parameters,
                        &track,
                        entity,
                        route,
                        progress,
                        both_grounded,
                        body_heading.to_array(),
                        waypoint,
                        &mut r.ai_escape,
                        &command,
                        QueryFilter::default()
                            .exclude_rigid_body(entity)
                            .exclude_sensors()
                            .predicate(&actual_solid),
                        |other| ground.contains(other),
                    );
                    let go = admission.go;
                    let reverse = command.reverse;
                    r.ai_escape.record_action(command, admission.feedback);
                    r.ai_drive.cancel_reverse();
                    r.ai_escape.reverse = reverse && go;
                    r.drive_intent.throttle = go && !reverse;
                    r.drive_intent.brake = !go || reverse;
                    r.drive_intent.throttle_amount = if go && !reverse {
                        ((4. - r.speed) * 0.4).clamp(0., 1.)
                    } else {
                        0.
                    };
                    r.drive_intent.brake_amount = if !go || reverse || r.speed > 4.5 {
                        1.
                    } else {
                        0.
                    };
                    r.drive_intent.steer = 0.;
                    steer = 0.;
                    if r.speed > 4.5 {
                        r.drive_intent.throttle = false;
                        r.drive_intent.brake = true;
                    }
                } else {
                    r.ai_escape.oriented.clear();
                }
            }
            if trace_ai {
                println!(
                    "RFU_AI_CONTROL elapsed={} station={} effective_throttle={} effective_brake={} escape={} reverse={}",
                    race.elapsed,
                    r.progress,
                    r.drive_intent.throttle_strength(),
                    r.drive_intent.brake_strength(),
                    r.ai_escape.active(),
                    r.ai_escape.reverse
                );
            }
            if !dynamic {
                r.lane += r.side_velocity * dt;

                r.lane += steer
                    * handling.presets[handling.selected].turn_response
                    * (tuning.steering_rate_base + r.speed * tuning.steering_rate_speed)
                    * dt;
            }
            r.side_velocity *= (-dt * 2.5).exp();
            r.lean = if is_player {
                r.lean.lerp(
                    rr_core::steering::visual_bank(steer),
                    1.0 - (-dt * 16.0).exp(),
                )
            } else {
                rr_core::steering::step_rival_bank(
                    r.lean,
                    steer,
                    track.curvature_route(r.route, r.progress),
                    r.speed,
                    dt,
                )
            };
            if on_grass && !dynamic && surface != rr_core::surface::Surface::Sand {
                r.speed = r.speed.signum() * (r.speed.abs() - dt * 1.8).max(0.0);
            }
            if !dynamic {
                r.progress += r.speed * dt;
            }
            if !dynamic && !track.definition.closed {
                let unarmed = track.uses_timing_lines() && !r.gates.timing_armed(&track);
                let limit = if unarmed {
                    track.race_interval().finish
                } else {
                    track.length
                };
                if r.progress >= limit {
                    r.progress = limit;
                    if unarmed {
                        r.speed = 0.;
                    }
                }
            }
            if !dynamic
                && track.is_hills()
                && (crate::track::hills::BRIDGE_START..=crate::track::hills::BRIDGE_END)
                    .contains(&r.progress)
            {
                let (center, rotation) = track.sample_route(r.route, r.progress, 0.);
                if previous_position.y >= center.y - 2. {
                    // The assisted adapter must test the suspended deck before its
                    // generic off-road sampler can snap it onto the canyon floor.
                    suspended_bridge_pose = Some((center - rotation * Vec3::X * r.lane, rotation));
                }
            }
            let hazard =
                traffic_plan.is_some_and(|plan| plan.avoiding && plan.speed + 3. < me.speed);
            let chase = if !is_player && !r.police && hazard {
                if r.combat_mind.interrupt_exchange(me.speed, None) {
                    r.strike = None;
                    r.attack = 0.;
                }
                None
            } else {
                chase
            };
            // Human and AI share damage and cooldown rules. Attack only one side at once.
            let attack_side = if is_player {
                player_attack
            } else if race.elapsed > 8.0
                && r.speed > if r.police { 6. } else { 40. / 3.6 }
                && r.fight_stamina
                    >= if r.weapon.is_some() {
                        weapons
                            .get(r.weapon.unwrap_or(rr_core::weapons::Weapon::Club))
                            .stamina
                    } else {
                        250.0
                    }
            {
                chase
                    .filter(|t| {
                        r.can_fight(t.id) && !t.downed && {
                            let kick = r.weapon.is_none()
                                && r.attack_serial.is_multiple_of(
                                    if character.is_some_and(|c| c.kick) {
                                        2
                                    } else {
                                        profile.kick_roll
                                    },
                                );
                            let ability = r.weapon.map(|w| weapons.get(w));
                            let windup = strike_timings.contact_after(kick, ability);
                            let velocities = [
                                rider_frames
                                    .get(&r.id)
                                    .map_or([me.speed, 0.0], |f| [f.2, f.1]),
                                rider_frames
                                    .get(&t.id)
                                    .map_or([t.speed, 0.0], |f| [f.2, f.1]),
                            ];
                            rr_core::rival_ai::contact_frame(me, *t, velocities, windup)
                                .is_some_and(|(me, target)| {
                                    if let Some(ability) = ability {
                                        rr_core::rival_ai::strike_window(
                                            me,
                                            target,
                                            windup,
                                            ability.longitudinal_reach,
                                            ability.lateral_reach,
                                        )
                                    } else {
                                        // The shared direct envelope is broad
                                        // admission only. Exact authored limb
                                        // sweeps below decide possible reach.
                                        rr_core::rival_ai::direct_strike_window(me, target, windup)
                                            && (target.lane - me.lane).abs() >= 1.05
                                            && rider_frames.get(&t.id).is_some_and(|frame| {
                                                let right = (transform.rotation * Vec3::Z)
                                                    .cross(Vec3::Y)
                                                    .normalize_or_zero();
                                                let side = (frame.7.translation
                                                    - transform.translation)
                                                    .dot(right)
                                                    .signum();
                                                let body = frame.9.map_or_else(
                                                    || motion_library.seated_frames(frame.8),
                                                    |pose| motion_library.world_pose(pose),
                                                );
                                                crate::combat::predicted_contact(
                                                    &motion_library,
                                                    strike_timings.unarmed_clock(kick, side),
                                                    crate::combat::ForecastBody {
                                                        pose: *transform,
                                                        velocity: r.motion_velocity,
                                                        lean: r.lean,
                                                    },
                                                    crate::combat::ForecastBody {
                                                        pose: frame.7,
                                                        velocity: frame.6,
                                                        lean: frame.8,
                                                    },
                                                    &body,
                                                    dt,
                                                )
                                            })
                                    }
                                })
                        }
                    })
                    .map(|t| {
                        if r.weapon.is_none()
                            && r.attack_serial.is_multiple_of(
                                if character.is_some_and(|c| c.kick) {
                                    2
                                } else {
                                    profile.kick_roll
                                },
                            )
                        {
                            rr_core::AttackSide::Kick
                        } else if t.lane > r.lane {
                            rr_core::AttackSide::Right
                        } else {
                            rr_core::AttackSide::Left
                        }
                    })
            } else {
                None
            };
            if let Some(attack_side) = attack_side
                && r.attack <= 0.0
                && (r.weapon.is_none()
                    || matches!(attack_side, rr_core::AttackSide::Kick)
                    || weapons
                        .get(r.weapon.unwrap_or(rr_core::weapons::Weapon::Club))
                        .can_start(r.fight_stamina))
            {
                r.attack = if r.weapon.is_some() && attack_side != rr_core::AttackSide::Kick {
                    weapons
                        .get(r.weapon.unwrap_or(rr_core::weapons::Weapon::Club))
                        .cooldown
                } else if is_player {
                    0.65
                } else {
                    r.combat_mind.cooldown(profile.attack_cooldown())
                };
                r.attack_serial = r.attack_serial.wrapping_add(1);
                if !is_player && !r.police {
                    r.combat_mind.strike_started(me.speed);
                }
                if r.weapon.is_some() && attack_side != rr_core::AttackSide::Kick {
                    r.fight_stamina -= weapons
                        .get(r.weapon.unwrap_or(rr_core::weapons::Weapon::Club))
                        .stamina;
                } else if !is_player {
                    r.fight_stamina -= 250.0;
                }
                r.kicking = matches!(attack_side, rr_core::AttackSide::Kick);
                r.attack_side = attack_side.sign();
                attacks.write(crate::combat::AttackIntent(entity, attack_side));
            }
            if r.health <= 0.0 && recovery.stagger.is_none() {
                let (origin, rotation) = if dynamic {
                    (transform.translation, transform.rotation)
                } else {
                    suspended_bridge_pose
                        .unwrap_or_else(|| track.sample_route(r.route, r.progress, r.lane))
                };
                recovery::crash_physical(
                    &mut commands,
                    entity,
                    &mut r,
                    &mut recovery,
                    origin,
                    rotation,
                    Vec3::ZERO,
                    &context,
                );
                *visibility = Visibility::Hidden;
                if is_player {
                    race.shake = 1.0;
                    race.message = "WIPED OUT / GETTING BACK UP".into();
                    race.message_time = 3.5;
                }
            }
        }
        let (p, q) = suspended_bridge_pose
            .unwrap_or_else(|| track.sample_route(r.route, r.progress, r.lane));
        let mut destination = if dynamic && active {
            transform.translation
        } else {
            p + Vec3::Y * r.hop_height
        };
        // Actual shape support: observe prospective resident floor BEFORE the original
        // delta/foreign sweep. This is not an all-solid movement veto.
        let local_ground_plan = if !dynamic
            && active
            && suspended_bridge_pose.is_none()
            && recovery.stage == RecoveryStage::Riding
            && r.hop_height == 0.
            && r.hop_velocity == 0.
        {
            if let (Ok(ctx), Ok(shape)) = (context.single(), shapes.get(entity)) {
                let intended_ground_rotation =
                    q * Quat::from_rotation_y(rr_core::reverse::assisted_heading(
                        r.drive_intent.steer,
                        r.speed,
                    )) * Quat::from_rotation_z(r.lean.clamp(-0.6, 0.6))
                        * Quat::from_rotation_x(-r.hop_velocity * 0.025);
                let anchor_metadata =
                    shape_versions
                        .get(entity)
                        .ok()
                        .map(|(shape_version, link)| AssistedAnchorContext {
                            racer: r.id,
                            route: r.route,
                            tick: clock.ticks,
                            context: link.0.to_bits(),
                            collider_version: shape_version.last_changed().get(),
                            track_version: track.last_changed().get(),
                            adapter_version: adapter.last_changed().get(),
                        });
                let is_ground =
                    |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                let requested = Transform {
                    translation: destination,
                    rotation: intended_ground_rotation,
                    ..*transform
                };
                assisted_ground_plan(
                    &ctx,
                    entity,
                    *transform,
                    requested,
                    shape,
                    &is_ground,
                    rider_parents.contains(entity),
                    previous_ground_anchor,
                    anchor_metadata,
                )
            } else {
                None
            }
        } else {
            None
        };
        let resident_baseline =
            local_ground_plan.map_or(p.y, |plan| plan.next.unwrap_or(plan.current_plane));
        if let Some(plan) = local_ground_plan {
            // Missing next support remains pending Blocked after original hop/
            // contact ownership. Do not feed a buried analytic Y to its sweep.
            destination.y = plan.next.unwrap_or(plan.from.translation.y);
        }
        let delta = destination - transform.translation;
        if !dynamic {
            r.motion_velocity = if active && dt > 0.0 && delta.length() < 5.0 {
                delta / dt
            } else if active {
                q * Vec3::Z * r.speed + Vec3::Y * r.hop_velocity
            } else {
                Vec3::ZERO
            };
        }
        // Pose clipping must not erase the incoming velocity consumed by the
        // existing real SweptContact impact/knockdown pipeline.
        let mut legacy_swept_contact = None;
        if !dynamic
            && active
            && delta.length_squared() > 0.0000001
            && recovery.stage == RecoveryStage::Riding
            && let Ok(context) = context.single()
        {
            // Bound controller movement against real geometry, including very slow
            // lateral steering, rather than letting kinematic bikes pass through it.
            let predicate = |other, _: &bevy_rapier3d::rapier::geometry::Collider| {
                !ground.contains(other)
                    && !soft_targets.contains(entity, other)
                    && !owned.get(other).is_ok_and(|body| body.owner == entity)
            };
            // Dynamic debris is pushed by Rapier contacts; only immovable or
            // controller-driven geometry must bound this controller's sweep.
            let filter = QueryFilter::exclude_dynamic()
                .exclude_rigid_body(entity)
                .exclude_sensors()
                .predicate(&predicate);
            let shape = Collider::cuboid(0.38, 0.96, 1.12);
            let options = bevy_rapier3d::parry::query::ShapeCastOptions {
                max_time_of_impact: 1.0,
                target_distance: 0.01,
                stop_at_penetration: false,
                ..default()
            };
            if let Some((other, hit)) = context.cast_shape(
                transform.translation + transform.rotation * Vec3::Y,
                transform.rotation,
                delta,
                shape.raw.as_ref(),
                options,
                filter,
            ) {
                let low = shapes.get(other).ok().zip(poses.get(other).ok()).and_then(
                    |(shape, global)| {
                        let pose = global.compute_transform();
                        let (lo, hi) = recovery::collider_bounds(&pose, shape);
                        rr_core::contact::low_geometry(lo.y, hi.y, resident_baseline)
                            .then_some(hi.y)
                    },
                );
                if let Some(top) = low {
                    let rise = (top - resident_baseline + 0.08).max(0.0);
                    // Assisted mode follows the original's low-object height stack.
                    // Re-sweep at that height; a wall behind the low object stays solid.
                    let raised = transform.translation.with_y(resident_baseline + rise);
                    let clear = context
                        .cast_shape(
                            raised + transform.rotation * Vec3::Y,
                            transform.rotation,
                            delta.with_y(0.0),
                            shape.raw.as_ref(),
                            options,
                            filter,
                        )
                        .map_or(1.0, |(_, hit)| hit.time_of_impact.clamp(0.0, 1.0));
                    r.hop_height = r.hop_height.max(rise);
                    r.hop_velocity = r.hop_velocity.max(0.0);
                    destination = raised + delta.with_y(0.0) * clear;
                    let (progress, lane, _) = track.project_route(r.route, destination, r.progress);
                    r.progress = progress;
                    r.lane = lane;
                } else {
                    destination =
                        transform.translation + delta * hit.time_of_impact.clamp(0.0, 1.0);
                    let (progress, lane, _) = track.project_route(r.route, destination, r.progress);
                    r.progress = progress;
                    r.lane = lane;
                    r.hop_height = (destination.y - resident_baseline).max(0.0);
                }
                legacy_swept_contact = Some((other, hit.time_of_impact));
                swept.write(recovery::SweptContact(entity, other));
            }
        }
        let mut local_ground_handled = false;
        let mut local_ground_rotation = None;
        if r.hop_height == 0.
            && r.hop_velocity == 0.
            && let Some(plan) = local_ground_plan
            && let (Ok(ctx), Ok(shape)) = (context.single(), shapes.get(entity))
        {
            let is_ground = |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
            let legacy_soft = |e| soft_targets.contains(entity, e);
            let requested = Transform {
                translation: destination,
                rotation: plan.requested.rotation,
                ..*transform
            };
            local_ground_handled = true;
            match assisted_complete_ground_plan(
                &ctx,
                entity,
                plan,
                requested,
                shape,
                &is_ground,
                &legacy_soft,
            ) {
                LocalGroundStep::Existing => {
                    local_ground_handled = false;
                }
                LocalGroundStep::Supported(pose) => {
                    destination = pose.translation;
                    local_ground_rotation = Some(pose.rotation);
                    // Commit metadata only after all fresh actual pose/path guards.
                    let actual = GlobalTransform::from(pose).compute_transform();
                    r.assisted_query_anchor = plan
                        .anchor
                        .filter(|_| {
                            rr_core::contact::assisted_stationary_query_request(
                                plan.from.translation.to_array(),
                                plan.from.rotation.to_array(),
                                actual.translation.to_array(),
                                actual.rotation.to_array(),
                            )
                        })
                        .map(|mut anchor| {
                            anchor.expected_position =
                                actual.translation.to_array().map(f32::to_bits);
                            anchor.expected_q = actual.rotation.to_array().map(f32::to_bits);
                            anchor
                        });
                    if legacy_swept_contact.is_none() {
                        r.motion_velocity = (destination - transform.translation) / dt;
                    }
                }
                LocalGroundStep::Blocked => {
                    destination = transform.translation;
                    local_ground_rotation = Some(transform.rotation);
                    let (progress, lane, _) = track.project_route(r.route, destination, r.progress);
                    r.progress = progress;
                    r.lane = lane;
                    if legacy_swept_contact.is_none() {
                        r.motion_velocity = Vec3::ZERO;
                    }
                }
            }
        }
        #[cfg(test)]
        if let Some((other, toi)) = legacy_swept_contact
            && std::env::var("ROADDASH_ASSISTED_CONTACT_DIAGNOSTIC").is_ok_and(|v| v == "1")
        {
            eprintln!(
                "ASSISTED_ACTUAL_SWEPT_MOTION {}",
                serde_json::json!({
                    "owner":entity.to_bits(),"target":other.to_bits(),"toi":toi,
                    "published_incoming_motion":r.motion_velocity.to_array(),
                    "bounded_root_motion":((destination-transform.translation)/dt).to_array(),
                    "ground_handled":local_ground_handled,"hop_height":r.hop_height,
                    "source":"actual existing foreign cast emitted SweptContact; no added action cast/event"
                })
            );
        }
        if suspended_bridge_pose.is_some()
            && recovery.stage == RecoveryStage::Riding
            && let Ok(ctx) = context.single()
        {
            let is_ground =
                |other, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(other);
            // Sweep solids above first: a blocked move must not fall through a
            // hanger or wall. Query below the deck plane, independent of hops.
            let supported = ctx
                .cast_ray(
                    destination.with_y(p.y + 0.7),
                    Vec3::NEG_Y,
                    1.2,
                    true,
                    QueryFilter::default()
                        .exclude_rigid_body(entity)
                        .predicate(&is_ground),
                )
                .is_some();
            if !supported {
                // Crossing the asphalt/deck support-height offset is not an
                // upward launch impulse. Preserve road grade and an existing hop.
                r.motion_velocity.y = (q * Vec3::Z * r.speed).y + r.hop_velocity;
                // Existing crash construction carries the just-computed lateral
                // steering/kick momentum into the real wreck and accepted rig.
                // Gravity, contacts and recovery take over; no downward teleport.
                recovery::crash_physical(
                    &mut commands,
                    entity,
                    &mut r,
                    &mut recovery,
                    destination,
                    q,
                    Vec3::ZERO,
                    &context,
                );
                transform.translation = destination;
                transform.rotation = q;
                *visibility = Visibility::Hidden;
                if r.human_controlled() {
                    race.shake = 1.;
                    race.message = "OFF THE BRIDGE / GETTING BACK UP".into();
                    race.message_time = 3.5;
                }
                continue;
            }
        }
        if active && recovery.stage == RecoveryStage::Riding {
            let progress = r.progress;
            let route = r.route;
            r.gates.observe_race(
                &track,
                route,
                previous_position,
                destination,
                previous_progress,
                progress,
            );
            if !r.police && r.gates.completed_laps >= LAPS && r.racing() {
                let travel = if track.definition.closed {
                    (progress - previous_progress).rem_euclid(track.length)
                } else {
                    progress - previous_progress
                };
                let finish = track.race_interval().finish;
                let remaining = if track.definition.closed {
                    (finish - previous_progress).rem_euclid(track.length)
                } else {
                    finish - previous_progress
                };
                let fraction = (remaining / travel.max(0.001)).clamp(0., 1.);
                crossings.push((fraction, r.id, entity));
            }
        }
        if !dynamic || !active {
            if !local_ground_handled && let Ok(ctx) = context.single() {
                let predicate =
                    |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                if let Some((_, hit)) = ctx.cast_ray_and_get_normal(
                    destination + Vec3::Y * 0.7,
                    -Vec3::Y,
                    1.2,
                    true,
                    QueryFilter::default()
                        .exclude_rigid_body(entity)
                        .predicate(&predicate),
                ) {
                    let height = destination.y + 0.7 - hit.time_of_impact;
                    if height - destination.y <= 0.35 {
                        destination.y = height + r.hop_height;
                    }
                }
            }
            let mut final_rotation =
                q * Quat::from_rotation_y(rr_core::reverse::assisted_heading(
                    r.drive_intent.steer,
                    r.speed,
                )) * Quat::from_rotation_z(r.lean.clamp(-0.6, 0.6))
                    * Quat::from_rotation_x(-r.hop_velocity * 0.025);
            if let Some(rotation) = local_ground_rotation {
                final_rotation = rotation;
            }
            transform.translation = destination;
            transform.rotation = final_rotation;
        }
    }
    frame.crossings = crossings;
    frame.finished_before = snapshots.iter().filter(|snapshot| snapshot.6).count();
    frame.player_progress = player_progress;
    frame.traffic_targets = targets;
    frame.routes = rider_frames
        .into_iter()
        .map(|(id, value)| (id, value.0))
        .collect();
    if let Some(metrics) = metrics.as_mut() {
        metrics.ai_work.merge(work.finish(drive_started));
    }
}

#[cfg(test)]
#[path = "lazy_preliminary_tests.rs"]
mod lazy_preliminary_tests;

// Validate novel actual-Ground adjustments without replacing ordinary contacts.
#[derive(Clone, Copy)]
enum LocalGroundStep {
    Existing,
    Supported(Transform),
    Blocked,
}
fn support_pose_overlap(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    pose: Transform,
    shape: &Collider,
) -> bool {
    let mut blocked = false;
    ctx.intersect_shape(
        pose.translation,
        pose.rotation,
        shape.raw.as_ref(),
        QueryFilter::default()
            .exclude_rigid_body(owner)
            .exclude_sensors(),
        |_, _| {
            blocked = true;
            false
        },
    );
    blocked
}
fn support_motion_hit(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    from: Transform,
    to: Transform,
    shape: &Collider,
    filter: QueryFilter<'_>,
) -> Option<Entity> {
    if from.rotation == to.rotation {
        let delta = to.translation - from.translation;
        if delta == Vec3::ZERO {
            return None;
        }
        ctx.cast_shape(
            from.translation,
            from.rotation,
            delta,
            shape.raw.as_ref(),
            ShapeCastOptions {
                max_time_of_impact: 1.,
                target_distance: 0.,
                stop_at_penetration: false,
                ..default()
            },
            filter,
        )
        .map(|v| v.0)
    } else {
        let body = ctx
            .rigidbody_set
            .bodies
            .get(*ctx.rigidbody_set.entity2body().get(&owner)?)?;
        let local_center = body.local_center_of_mass();
        let positions = bevy_rapier3d::rapier::dynamics::RigidBodyPosition {
            position: bevy_rapier3d::rapier::math::Pose::from_parts(
                from.translation,
                from.rotation,
            ),
            next_position: bevy_rapier3d::rapier::math::Pose::from_parts(
                to.translation,
                to.rotation,
            ),
        };
        let errors = positions.pose_errors(local_center);
        let motion = bevy_rapier3d::geometry::NonlinearMotion {
            translation: from.translation,
            rotation: from.rotation,
            local_center,
            linear_velocity: errors.linear,
            angular_velocity: errors.angular,
        };
        ctx.cast_shape_nonlinear(&motion, shape.raw.as_ref(), 0., 1., false, filter)
            .map(|v| v.0)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct AssistedAnchorKey {
    owner: u64,
    racer: usize,
    route: usize,
    context: u64,
    body_index: u32,
    body_generation: u32,
    collider_version: u32,
    track_version: u32,
    adapter_version: u32,
    requested_xz: [u32; 2],
    nominal_q: [u32; 4],
    sdk_q: [u32; 4],
}
/// Runtime validation metadata ONLY. Never a cached support/height/collision result.
#[derive(Clone, Copy)]
pub(super) struct AssistedQueryAnchor {
    key: AssistedAnchorKey,
    expected_position: [u32; 3],
    expected_q: [u32; 4],
    last_tick: u64,
    root_start_y: f32,
}
#[derive(Clone, Copy)]
struct AssistedAnchorContext {
    racer: usize,
    route: usize,
    tick: u64,
    context: u64,
    collider_version: u32,
    track_version: u32,
    adapter_version: u32,
}
#[derive(Clone, Copy)]
struct AssistedQueryWindow {
    root_start_y: f32,
    maximum: f32,
}
#[allow(clippy::too_many_arguments)]
fn assisted_anchor_plan(
    owner: Entity,
    from: Transform,
    requested: Transform,
    projected: Transform,
    synced: bool,
    body_parts: (u32, u32),
    metadata: Option<AssistedAnchorContext>,
    previous: Option<AssistedQueryAnchor>,
    minimum: f32,
) -> (
    Option<AssistedQueryWindow>,
    Option<AssistedQueryAnchor>,
    bool,
) {
    let Some(meta) = metadata else {
        return (None, None, false);
    };
    let stationary = synced
        && rr_core::contact::assisted_stationary_query_request(
            from.translation.to_array(),
            from.rotation.to_array(),
            projected.translation.to_array(),
            projected.rotation.to_array(),
        );
    if !stationary {
        return (None, None, false);
    }
    let key = AssistedAnchorKey {
        owner: owner.to_bits(),
        racer: meta.racer,
        route: meta.route,
        context: meta.context,
        body_index: body_parts.0,
        body_generation: body_parts.1,
        collider_version: meta.collider_version,
        track_version: meta.track_version,
        adapter_version: meta.adapter_version,
        requested_xz: [
            requested.translation.x.to_bits(),
            requested.translation.z.to_bits(),
        ],
        nominal_q: requested.rotation.to_array().map(f32::to_bits),
        sdk_q: projected.rotation.to_array().map(f32::to_bits),
    };
    // Stationary acquisition: inner acquisition uses the existing rise-bound constant,
    // never a new skin or a widened observation interval.
    let mut origin = from.translation.y + rr_core::contact::ASSISTED_LOCAL_MAX_RISE;
    let Some(initial_maximum) = rr_core::contact::assisted_anchored_query_range(
        from.translation.y,
        origin,
        (projected.rotation * Vec3::Y * minimum).y,
    ) else {
        return (None, None, true);
    };
    let mut window = Some(AssistedQueryWindow {
        root_start_y: origin,
        maximum: initial_maximum,
    });
    if let Some(old) = previous
        && old.key == key
        && old.last_tick.checked_add(1) == Some(meta.tick)
        && old.expected_position == from.translation.to_array().map(f32::to_bits)
        && old.expected_q == from.rotation.to_array().map(f32::to_bits)
        && let Some(maximum) = rr_core::contact::assisted_anchored_query_range(
            from.translation.y,
            old.root_start_y,
            (projected.rotation * Vec3::Y * minimum).y,
        )
    {
        origin = old.root_start_y;
        window = Some(AssistedQueryWindow {
            root_start_y: origin,
            maximum,
        });
    }
    (
        window,
        Some(AssistedQueryAnchor {
            key,
            expected_position: from.translation.to_array().map(f32::to_bits),
            expected_q: from.rotation.to_array().map(f32::to_bits),
            last_tick: meta.tick,
            root_start_y: origin,
        }),
        false,
    )
}
// Actual shape support: the same physical shape observes its authored root support plane.
// Ground observation does not certify an actual body endpoint or motion.
#[derive(Clone, Copy)]
struct AssistedGroundPlan {
    from: Transform,
    current_plane: f32,
    requested: Transform,
    next: Option<f32>,
    anchor: Option<AssistedQueryAnchor>,
}
fn assisted_ground_plane(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    reference: Transform,
    shape: &Collider,
    ground: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
    window: Option<AssistedQueryWindow>,
    _stage: &str,
) -> Option<f64> {
    let minimum = shape.raw.compute_local_aabb().mins.y;
    if !minimum.is_finite() {
        return None;
    }
    let mut root_start = reference.translation + Vec3::Y * 0.7;
    if let Some(window) = window {
        root_start.y = window.root_start_y;
    }
    let maximum = window.map_or(1.2, |w| w.maximum);
    let query_start = root_start - reference.rotation * Vec3::Y * minimum;
    let returned = ctx.cast_shape(
        query_start,
        reference.rotation,
        Vec3::NEG_Y,
        shape.raw.as_ref(),
        ShapeCastOptions {
            max_time_of_impact: maximum,
            target_distance: 0.,
            stop_at_penetration: true,
            ..default()
        },
        QueryFilter::default()
            .exclude_rigid_body(owner)
            .exclude_sensors()
            .predicate(ground),
    );
    let (_, hit) = returned?;
    let details = hit.details?;
    if hit.status != bevy_rapier3d::parry::query::ShapeCastStatus::Converged
        || !hit.time_of_impact.is_finite()
        || hit.time_of_impact < 0.
        || hit.time_of_impact > maximum
        || (reference.rotation * Vec3::Y).dot(details.normal1) < 0.2
    {
        return None;
    }
    Some(f64::from(root_start.y) - f64::from(hit.time_of_impact))
}
#[allow(clippy::too_many_arguments)]
fn assisted_ground_plan(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    requested_from: Transform,
    requested: Transform,
    shape: &Collider,
    ground: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
    has_parent: bool,
    previous_anchor: Option<AssistedQueryAnchor>,
    anchor_metadata: Option<AssistedAnchorContext>,
) -> Option<AssistedGroundPlan> {
    if has_parent || requested_from.scale != Vec3::ONE || requested.scale != Vec3::ONE {
        return None;
    }
    let body = ctx
        .rigidbody_set
        .bodies
        .get(*ctx.rigidbody_set.entity2body().get(&owner)?)?;
    let physical = Transform::from_translation(body.position().translation)
        .with_rotation(body.position().rotation);
    let projected_from = GlobalTransform::from(requested_from).compute_transform();
    let synced = requested_from.translation == physical.translation
        && (requested_from.rotation == physical.rotation
            || projected_from.rotation == physical.rotation);
    let from = if synced { physical } else { projected_from };
    if support_pose_overlap(ctx, owner, requested_from, shape)
        || support_pose_overlap(ctx, owner, from, shape)
    {
        return None;
    }
    let current_support = assisted_ground_plane(ctx, owner, from, shape, ground, None, "current")?;
    let current_plane =
        rr_core::contact::assisted_local_supported_height(from.translation.y, 0., current_support)?;
    let projected_target = GlobalTransform::from(requested).compute_transform();
    let next_reference = Transform {
        translation: projected_target.translation.with_y(from.translation.y),
        ..projected_target
    };
    let handle = *ctx.rigidbody_set.entity2body().get(&owner)?;
    let (next_window, anchor, inner_window_rejected) = assisted_anchor_plan(
        owner,
        from,
        requested,
        projected_target,
        synced,
        handle.into_raw_parts(),
        anchor_metadata,
        previous_anchor,
        shape.raw.compute_local_aabb().mins.y,
    );
    let next = if inner_window_rejected {
        None
    } else {
        assisted_ground_plane(
            ctx,
            owner,
            next_reference,
            shape,
            ground,
            next_window,
            "next",
        )
        .and_then(|y| rr_core::contact::assisted_local_supported_height(from.translation.y, 0., y))
    };
    Some(AssistedGroundPlan {
        from,
        current_plane,
        requested,
        next,
        anchor,
    })
}
fn assisted_complete_ground_plan(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    plan: AssistedGroundPlan,
    requested: Transform,
    shape: &Collider,
    ground: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
    legacy_soft: &impl Fn(Entity) -> bool,
) -> LocalGroundStep {
    let projected = GlobalTransform::from(requested).compute_transform();
    let all = QueryFilter::default()
        .exclude_rigid_body(owner)
        .exclude_sensors();
    let not_ground = |e, c: &bevy_rapier3d::rapier::geometry::Collider| !ground(e, c);
    // Existing intentional soft contact owns its original response/hop path.
    let original_soft_hit = support_motion_hit(
        ctx,
        owner,
        plan.from,
        projected,
        shape,
        all.predicate(&not_ground),
    );
    if original_soft_hit.is_some_and(legacy_soft) {
        return LocalGroundStep::Existing;
    }
    let Some(_qualified_next) = plan.next else {
        return LocalGroundStep::Blocked;
    };
    let height = if requested.translation.x == plan.requested.translation.x
        && requested.translation.z == plan.requested.translation.z
        && requested.rotation == plan.requested.rotation
    {
        plan.next
    } else {
        let reference = Transform {
            translation: projected.translation.with_y(plan.from.translation.y),
            ..projected
        };
        assisted_ground_plane(ctx, owner, reference, shape, ground, None, "clipped_next").and_then(
            |y| rr_core::contact::assisted_local_supported_height(plan.from.translation.y, 0., y),
        )
    };
    let Some(height) = height else {
        return LocalGroundStep::Blocked;
    };
    let candidate = Transform {
        translation: requested.translation.with_y(height),
        ..requested
    };
    let projected_candidate = GlobalTransform::from(candidate).compute_transform();
    if support_pose_overlap(ctx, owner, candidate, shape)
        || support_pose_overlap(ctx, owner, projected_candidate, shape)
        || support_motion_hit(ctx, owner, plan.from, projected_candidate, shape, all).is_some()
    {
        return LocalGroundStep::Blocked;
    }
    LocalGroundStep::Supported(candidate)
}

#[cfg(test)]
mod ground_support_tests;
