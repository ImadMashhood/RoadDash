//! Opt-in verification. Synthetic initial conditions on the real
//! Hills road; production patrol, vehicle, contact, and knockdown thereafter.
use crate::{
    game::{Phase, Race, Rider, Traffic},
    npc::Npc,
    recovery::{Recovery, RecoveryStage},
    vehicle::{BikeState, VehiclePhysicsAdapter},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

#[derive(Resource)]
struct Trial {
    speed: f32,
    near: bool,
    renders: u32,
    start: Option<u64>,
    owner: Option<Entity>,
    target: Option<Entity>,
    forward: Vec3,
    expected_parts: usize,
    npc_hit_messages: u32,
    previous_bike: Option<Transform>,
    previous_target: Option<Transform>,
    target_shape: Option<Collider>,
    clearance_lower: f32,
    clearance_upper: f32,
    clearance_error: Option<String>,
    foreign: Vec<serde_json::Value>,
    foreign_count: u32,
    preflight: Vec<serde_json::Value>,
    pair_ticks: Vec<u64>,
    knockdown_tick: Option<u64>,
    capture_ticks: Vec<u64>,
    capture_entities: Vec<Entity>,
    captured_entities: Vec<Entity>,
    capture_acknowledgements: Vec<serde_json::Value>,
    capture_wait_renders: u32,
    capture_error: Option<String>,
    measurement_end: Option<u64>,
    measurement_error: Option<String>,
    previous_grounded: Option<(u64, bool)>,
    supported_pair_ticks: Vec<u64>,
    near_approach_ticks: u32,
    near_approach_supported: bool,
    current_batch_live: bool,
    walked: f32,
    previous_active: bool,
    knockdowns: u32,
    parts: Option<Vec<Entity>>,
    batch_stable: bool,
    finite: bool,
    probe_witnesses: u32,
    collision_events: u32,
    swept_events: u32,
    passed: bool,
    passed_tick: Option<u64>,
    supported_ticks: u32,
    samples: Vec<serde_json::Value>,
    done: bool,
}
pub(crate) fn install(app: &mut App) {
    let case = std::env::var("ROADDASH_NATIVE_ACCEPTANCE").unwrap();
    let (speed, near) = match case.as_str() {
        "human-hit60" => (60. / 3.6, false),
        "human-hit120" => (120. / 3.6, false),
        "human-near60" => (60. / 3.6, true),
        "human-near120" => (120. / 3.6, true),
        _ => panic!("unknown walking-human contact case"),
    };
    app.insert_resource(Trial {
        speed,
        near,
        renders: 0,
        start: None,
        owner: None,
        target: None,
        forward: Vec3::Z,
        expected_parts: 0,
        npc_hit_messages: 0,
        previous_bike: None,
        previous_target: None,
        walked: 0.,
        previous_active: true,
        knockdowns: 0,
        parts: None,
        batch_stable: true,
        finite: true,
        probe_witnesses: 0,
        collision_events: 0,
        swept_events: 0,
        passed: false,
        passed_tick: None,
        supported_ticks: 0,
        target_shape: None,
        clearance_lower: f32::INFINITY,
        clearance_upper: f32::INFINITY,
        clearance_error: None,
        foreign: vec![],
        foreign_count: 0,
        preflight: vec![],
        pair_ticks: vec![],
        knockdown_tick: None,
        capture_ticks: vec![],
        capture_entities: vec![],
        captured_entities: vec![],
        capture_acknowledgements: vec![],
        capture_wait_renders: 0,
        capture_error: None,
        measurement_end: None,
        measurement_error: None,
        previous_grounded: None,
        supported_pair_ticks: vec![],
        near_approach_ticks: 0,
        near_approach_supported: true,
        current_batch_live: false,
        samples: vec![],
        done: false,
    })
    .add_systems(Update, review.after(crate::ui::update_ui))
    .add_systems(FixedPostUpdate, observe);
}

fn captured(
    capture: On<bevy::render::view::screenshot::ScreenshotCaptured>,
    mut state: ResMut<Trial>,
    clock: Res<crate::runtime::SimulationClock>,
) {
    if !state.capture_entities.contains(&capture.entity)
        || state.captured_entities.contains(&capture.entity)
    {
        return;
    }
    let size = capture.image.texture_descriptor.size;
    if size.width == 0 || size.height == 0 {
        state.capture_error = Some("empty captured image".into());
        return;
    }
    state.captured_entities.push(capture.entity);
    state.capture_acknowledgements.push(serde_json::json!({"entity":capture.entity.to_bits(),"tick":clock.ticks,"width":size.width,"height":size.height}));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe(
    mut state: ResMut<Trial>,
    clock: Res<crate::runtime::SimulationClock>,
    context: ReadRapierContext,
    riders: Query<(&Transform, &Velocity, &Recovery, &BikeState, &Rider)>,
    actors: Query<(&Transform, &Npc, Has<ColliderDisabled>), Without<Rider>>,
    bodies: Query<(
        &Transform,
        &Velocity,
        &crate::recovery::OwnedBody,
        &RigidBody,
        &Collider,
    )>,
    mut collisions: MessageReader<CollisionEvent>,
    mut sweeps: MessageReader<crate::recovery::SweptContact>,
    mut hits: MessageReader<crate::combat::NpcHit>,
    ground: Query<(), With<crate::world::Ground>>,
    owned: Query<&crate::recovery::OwnedBody>,
) {
    if state.measurement_end.is_some() {
        collisions.clear();
        sweeps.clear();
        hits.clear();
        return;
    }
    let Some(_start) = state.start else {
        collisions.clear();
        sweeps.clear();
        hits.clear();
        return;
    };
    let (Some(owner), Some(target)) = (state.owner, state.target) else {
        return;
    };
    let Ok((pose, velocity, rec, bike, rider)) = riders.get(owner) else {
        state.finite = false;
        return;
    };
    let Ok((target_pose, npc, disabled)) = actors.get(target) else {
        state.finite = false;
        return;
    };
    let Ok(ctx) = context.single() else {
        state.finite = false;
        return;
    };
    let root = |e| {
        ctx.colliders
            .collider_parent(ctx.rigidbody_set, e)
            .unwrap_or(e)
    };
    let is_pair =
        |a, b| (root(a) == owner && root(b) == target) || (root(b) == owner && root(a) == target);
    let support_contact = |source, other| {
        if !ground.contains(other) {
            return false;
        }
        let Some(pair) = ctx.contact_pair(source, other) else {
            return false;
        };
        let mut normals = pair
            .manifolds()
            .filter(|m| m.num_points() > 0)
            .map(|m| {
                m.normal()
                    * if pair.collider1().is_some_and(|e| root(e) == root(source)) {
                        -1.
                    } else {
                        1.
                    }
            })
            .peekable();
        normals.peek().is_some()
            && normals.all(|n| n.y >= rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y)
    };
    let pair_count_before = state.collision_events + state.swept_events + state.probe_witnesses;
    let mut foreign_entities = vec![];
    for event in collisions.read() {
        if let CollisionEvent::Started(a, b, _) = event {
            if is_pair(*a, *b) {
                state.collision_events += 1;
            } else {
                for (source, other) in [(*a, *b), (*b, *a)] {
                    if [owner, target].contains(&root(source))
                        && !support_contact(source, other)
                        && !owned
                            .get(other)
                            .is_ok_and(|o| [owner, target].contains(&o.owner))
                    {
                        foreign_entities.push(other);
                    }
                }
            }
        }
    }
    for contact in sweeps.read() {
        if is_pair(contact.0, contact.1) {
            state.swept_events += 1;
        } else {
            for (source, other) in [(contact.0, contact.1), (contact.1, contact.0)] {
                if [owner, target].contains(&root(source))
                    && !support_contact(source, other)
                    && !owned
                        .get(other)
                        .is_ok_and(|o| [owner, target].contains(&o.owner))
                {
                    foreign_entities.push(other);
                }
            }
        }
    }
    // Ground labels alone never hide a wall: non-support manifolds invalidate
    // attribution too. This remains observation, not a changed response/filter.
    for source in [owner, target] {
        for pair in ctx.contact_pairs_with(source) {
            if !pair.has_any_active_contact() {
                continue;
            }
            let (Some(a), Some(b)) = (pair.collider1(), pair.collider2()) else {
                continue;
            };
            if is_pair(a, b) {
                continue;
            }
            let other = if root(a) == source { b } else { a };
            if owned
                .get(other)
                .is_ok_and(|o| [owner, target].contains(&o.owner))
            {
                continue;
            }
            let valid_support = support_contact(source, other);
            if !valid_support {
                foreign_entities.push(other);
            }
        }
    }
    for other in foreign_entities {
        state.foreign_count += 1;
        if state.foreign.len() < MAX_FOREIGN_DETAILS {
            state.foreign.push(serde_json::json!({"tick":clock.ticks,
                "other":collider_metadata(&ctx,other)}));
        }
    }
    state.npc_hit_messages += hits.read().filter(|h| h.0 == target).count() as u32;
    let active = npc.active();
    let was_active = state.previous_active;
    if state.previous_active && !active {
        state.knockdowns += 1;
        state.knockdown_tick = Some(clock.ticks);
    }
    state.previous_active = active;
    if was_active && bike.grounded.iter().all(|v| *v) {
        state.supported_ticks += 1;
    }
    if !active && npc.parts.len() == state.expected_parts {
        if let Some(parts) = state.parts.clone() {
            state.batch_stable &= parts == npc.parts;
        } else {
            state.parts = Some(npc.parts.clone());
        }
        state.batch_stable &= disabled;
    }
    state.finite &= pose.translation.is_finite()
        && pose.rotation.is_finite()
        && velocity.linear.is_finite()
        && velocity.angular.is_finite();
    for part in &npc.parts {
        if let Ok((p, v, owned, body_type, _)) = bodies.get(*part) {
            state.batch_stable &= owned.owner == target
                && owned.kind == crate::recovery::BodyKind::Ragdoll
                && *body_type == RigidBody::Dynamic;
            state.finite &= p.translation.is_finite()
                && p.rotation.is_finite()
                && v.linear.is_finite()
                && v.angular.is_finite();
        } else {
            state.finite = false;
        }
    }
    if active && let Some(previous) = state.previous_target {
        state.walked += Vec3::new(
            previous.translation.x - target_pose.translation.x,
            0.,
            previous.translation.z - target_pose.translation.z,
        )
        .length();
    }
    if was_active
        && let (Some(previous), Some(previous_target), Some(shape)) = (
            state.previous_bike,
            state.previous_target,
            state.target_shape.clone(),
        )
    {
        match segment_clearance(&previous, pose, &previous_target, target_pose, &shape) {
            Ok((lower, upper, hit)) => {
                state.clearance_lower = state.clearance_lower.min(lower);
                state.clearance_upper = state.clearance_upper.min(upper);
                state.probe_witnesses += u32::from(hit);
            }
            Err(error) => state.clearance_error = Some(error),
        }
    }
    state.previous_target = Some(*target_pose);
    if let Some(shape) = state.target_shape.as_ref() {
        let probe = Collider::cuboid(0.63, 0.65, 1.37);
        let mut probe_pose = *pose;
        probe_pose.translation += Vec3::Y * 0.65;
        let a = probe.raw.compute_aabb(&pose_of(&probe_pose));
        let b = shape.raw.compute_aabb(&pose_of(target_pose));
        let forward = state.forward;
        let bike_rear =
            ((a.mins + a.maxs) * 0.5).dot(forward) - ((a.maxs - a.mins) * 0.5).dot(forward.abs());
        let target_front =
            ((b.mins + b.maxs) * 0.5).dot(forward) + ((b.maxs - b.mins) * 0.5).dot(forward.abs());
        let bike_front =
            ((a.mins + a.maxs) * 0.5).dot(forward) + ((a.maxs - a.mins) * 0.5).dot(forward.abs());
        let target_rear =
            ((b.mins + b.maxs) * 0.5).dot(forward) - ((b.maxs - b.mins) * 0.5).dot(forward.abs());
        if state.near && was_active && bike_front >= target_rear && bike_rear <= target_front {
            state.near_approach_ticks += 1;
            state.near_approach_supported &= bike.grounded.iter().all(|v| *v);
        }
        if bike_rear > target_front {
            state.passed = true;
            if state.passed_tick.is_none() {
                state.passed_tick = Some(clock.ticks);
            }
        }
    }
    if state.collision_events + state.swept_events + state.probe_witnesses > pair_count_before
        && state.pair_ticks.len() < 32
    {
        state.pair_ticks.push(clock.ticks);
        if state
            .previous_grounded
            .is_some_and(|(tick, supported)| tick.checked_add(1) == Some(clock.ticks) && supported)
        {
            state.supported_pair_ticks.push(clock.ticks);
        }
    }
    state.previous_grounded = Some((clock.ticks, bike.grounded.iter().all(|v| *v)));
    if state.samples.len() < 256 {
        state.samples.push(serde_json::json!({"tick":clock.ticks,
            "bike":pose.translation.to_array(),"velocity":velocity.linear.to_array(),
            "target":target_pose.translation.to_array(),"target_active":active,
            "npc_parts":npc.parts.len(),"stage":format!("{:?}",rec.stage),
            "actual_progress":rider.progress,"actual_lane":rider.lane,
            "impact_velocity":bike.impact_velocity.to_array(),"grounded":bike.grounded}));
    }
    state.previous_bike = Some(*pose);
}

fn review(world: &mut World) {
    let mut s = world.remove_resource::<Trial>().unwrap();
    if s.done {
        world.insert_resource(s);
        return;
    }
    if world
        .get_resource::<State<crate::runtime::AppScreen>>()
        .is_some_and(|v| {
            matches!(
                v.get(),
                crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
            )
        })
    {
        world.insert_resource(s);
        return;
    }
    s.renders += 1;
    if s.measurement_end.is_some() {
        s.capture_wait_renders += 1;
        let captures_done = s.capture_entities.len() == 3 && s.captured_entities.len() == 3;
        if captures_done || s.capture_wait_renders >= 120 || s.capture_error.is_some() {
            let error = s
                .measurement_error
                .clone()
                .or_else(|| s.capture_error.clone())
                .or_else(|| {
                    (!captures_done).then(|| {
                        "three screenshots did not complete within bounded render wait".into()
                    })
                });
            finish(world, &mut s, error.as_deref());
        }
        world.insert_resource(s);
        return;
    }
    if s.renders > 2400 {
        finish(
            world,
            &mut s,
            Some("render watchdog before fixed episode completed"),
        );
        world.insert_resource(s);
        return;
    }
    match s.start {
        None => {
            if s.renders < 30 {
                world.insert_resource(s);
                return;
            }
            assert!(world.resource::<crate::track::Track>().is_hills());
            assert_eq!(
                *world.resource::<VehiclePhysicsAdapter>(),
                VehiclePhysicsAdapter::Dynamic
            );
            let racers: Vec<_> = world
                .query::<(Entity, &Rider)>()
                .iter(world)
                .map(|(e, r)| (e, r.id))
                .collect();
            let Some(owner) = racers.iter().find(|(_, id)| *id == 0).map(|(e, _)| *e) else {
                world.insert_resource(s);
                return;
            };
            if world.get::<BikeState>(owner).is_none() {
                world.insert_resource(s);
                return;
            }
            // This fixture deliberately isolates one real bike and one factory NPC;
            // it is not an ordinary fleet/full-course observation.
            let mut retired: Vec<_> = racers
                .into_iter()
                .filter(|(_, id)| *id != 0)
                .map(|(e, _)| e)
                .collect();
            retired.extend(
                world
                    .query_filtered::<Entity, Or<(
                        With<Traffic>,
                        With<Npc>,
                        With<crate::environment::CrossTraffic>,
                    )>>()
                    .iter(world),
            );
            retired.sort_unstable();
            retired.dedup();
            let (p, q, lane, target_base) = {
                let track = world.resource::<crate::track::Track>();
                let lane = if s.near {
                    (track.half_width(1200.) * 0.48).min(3.1)
                } else {
                    0.
                };
                let (p, q) = track.sample_route(0, 1200., lane);
                (p, q, lane, track.sample_route(0, 1210., 0.).0)
            };
            let forward = q * Vec3::Z;
            let right = q * Vec3::X;
            // Real factory speed1.2m/s, true walking crossing. Center is chosen once
            // for nominal10m coast intercept; actual pre-impact speed is observed.
            let mut center = target_base - right * (1.2 * 10. / s.speed);
            {
                let track = world.resource::<crate::track::Track>();
                center.y = track.terrain_height(center.x, center.z)
                    + if track.earthworks.is_some() {
                        0.04
                    } else {
                        0.2
                    };
            }
            let heading = Quat::from_rotation_y(right.x.atan2(right.z));
            let path = {
                let track = world.resource::<crate::track::Track>();
                // Player control coasts on its existing heading; no AI road-follow
                // assumption or fixture steering. Cover the full pass and12fixed
                // post-pass ticks using actual probe/target extents and launch speed.
                let distance = 10. + 2. * (1.37 + 0.40) + s.speed * (12. / 60.);
                let steps = (distance / 0.5).ceil() as usize;
                (0..=steps)
                    .map(|i| {
                        let d = distance * i as f32 / steps as f32;
                        let mut point = p + forward * d;
                        let (station, actual_lane, _) = track.project(point, 1200. + d);
                        point.y = track.sample_route(0, station, actual_lane).0.y;
                        Transform::from_translation(point).with_rotation(q)
                    })
                    .collect::<Vec<_>>()
            };
            let human_path = {
                let track = world.resource::<crate::track::Track>();
                let axis = heading * Vec3::Z;
                (0..=60)
                    .map(|i| {
                        let mut point = center + axis * (1.2 * 3. * i as f32 / 60.);
                        point.y = track.terrain_height(point.x, point.z)
                            + if track.earthworks.is_some() {
                                0.04
                            } else {
                                0.2
                            };
                        point
                    })
                    .collect::<Vec<_>>()
            };
            match preflight(world, owner, &path, &human_path) {
                Ok(receipt) => s.preflight = receipt,
                Err(reason) => {
                    finish(
                        world,
                        &mut s,
                        Some(&format!("single authored setup rejected: {reason}")),
                    );
                    world.insert_resource(s);
                    return;
                }
            }

            for entity in retired {
                world.despawn(entity);
            }
            // SystemState preserves the production Art-taking walking-human factory.
            let mut params =
                bevy::ecs::system::SystemState::<(Commands, Res<crate::world::Art>)>::new(world);
            let target = {
                let (mut commands, art) = params
                    .get_mut(world)
                    .expect("ready native actor fixture requires Commands and Art");
                crate::environment::spawn_pedestrian_patrol(
                    &mut commands,
                    &art,
                    center,
                    heading,
                    std::f32::consts::FRAC_PI_2,
                    12.,
                )
            };
            params.apply(world);
            s.target_shape = world.get::<Collider>(target).cloned();
            s.previous_target = world.get::<Transform>(target).copied();
            let incoming = forward * s.speed;
            let pose = Transform::from_translation(p).with_rotation(q);
            *world.get_mut::<Transform>(owner).unwrap() = pose;
            *world.get_mut::<Velocity>(owner).unwrap() = Velocity::linear(incoming);
            *world.get_mut::<Recovery>(owner).unwrap() = default();
            if let Some(mut force) = world.get_mut::<ExternalForce>(owner) {
                *force = default();
            }
            {
                let mut r = world.get_mut::<Rider>(owner).unwrap();
                r.progress = 1200.;
                r.route = 0;
                r.lane = lane;
                r.speed = s.speed;
                r.health = 100.;
                r.immunity = 0.;
                r.motion_velocity = incoming;
                r.motion_angular_velocity = Vec3::ZERO;
                r.drive_intent = default();
                r.steering = default();
                r.finished = None;
                r.wasted = None;
            }
            {
                let mut b = world.get_mut::<BikeState>(owner).unwrap();
                *b = BikeState {
                    position: p,
                    velocity: incoming,
                    impact_velocity: incoming,
                    yaw: forward.x.atan2(forward.z),
                    was_riding: true,
                    ..default()
                };
            }
            if let Some(mut history) = world.get_mut::<crate::runtime::PoseHistory>(owner) {
                history.previous = pose;
                history.current = pose;
            }
            world.resource_mut::<crate::controls::Controls>().buffer = default();
            world.resource_mut::<Race>().phase = Phase::Racing;
            world.resource_mut::<Race>().elapsed = 0.;
            crate::authority::begin_race(world);
            s.start = Some(world.resource::<crate::runtime::SimulationClock>().ticks);
            s.forward = forward;
            s.expected_parts = if world.resource::<crate::biomechanics::Settings>().enabled {
                16
            } else {
                11
            };
            s.owner = Some(owner);
            s.target = Some(target);
            s.previous_bike = Some(pose);
            s.samples.push(
            serde_json::json!({"setup":"synthetic initial conditions; no later pose/force writes",
            "initial_forward":forward.to_array(),"initial_velocity":incoming.to_array(),
            "target":target.to_bits(),"owner":owner.to_bits(),"lane":lane,
            "walking_factory":"environment::spawn_pedestrian_patrol"}),
        );
        }
        Some(start) => {
            let age = world.resource::<crate::runtime::SimulationClock>().ticks - start;
            let due = match s.capture_ticks.len() {
                0 => age >= 15,
                1 => s.knockdowns > 0 || s.passed,
                2 => {
                    if s.near {
                        s.passed_tick.is_some_and(|t| {
                            world.resource::<crate::runtime::SimulationClock>().ticks - t >= 6
                        })
                    } else {
                        s.knockdown_tick.is_some_and(|t| {
                            world.resource::<crate::runtime::SimulationClock>().ticks - t >= 30
                        })
                    }
                }
                _ => false,
            };
            if due {
                let file = format!("human-contact-{}.png", s.capture_ticks.len() + 1);
                let entity = world
                    .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                    .observe(bevy::render::view::screenshot::save_to_disk(file))
                    .observe(captured)
                    .id();
                s.capture_entities.push(entity);
                s.capture_ticks
                    .push(world.resource::<crate::runtime::SimulationClock>().ticks);
            }
            let near_complete = s.near
                && s.passed_tick.is_some_and(|t| {
                    world.resource::<crate::runtime::SimulationClock>().ticks - t >= 12
                });
            if age < 180 && !near_complete {
                world.insert_resource(s);
                return;
            }

            let owner = s.owner.unwrap();
            let crashes = world
                .resource::<crate::authority::Authority>()
                .journal
                .events()
                .filter(
                    |e| matches!(e,rr_core::events::Event::CrashStarted(c) if c.racer.slot()==0),
                )
                .count();
            let parts = s.parts.as_ref().map_or(0, Vec::len);
            let unique = s.parts.as_ref().is_none_or(|v| {
                v.iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>()
                    .len()
                    == v.len()
            });
            s.current_batch_live = world.get::<Npc>(s.target.unwrap()).is_some_and(|npc| {
                !npc.active()
                    && npc.parts.len() == s.expected_parts
                    && s.parts.as_ref() == Some(&npc.parts)
                    && world.get::<ColliderDisabled>(s.target.unwrap()).is_some()
                    && world.get::<RigidBodyDisabled>(s.target.unwrap()).is_some()
                    && npc.parts.iter().all(|part| {
                        world
                            .get::<crate::recovery::OwnedBody>(*part)
                            .is_some_and(|body| {
                                body.owner == s.target.unwrap()
                                    && body.kind == crate::recovery::BodyKind::Ragdoll
                            })
                            && world.get::<RigidBody>(*part) == Some(&RigidBody::Dynamic)
                            && world.get::<Collider>(*part).is_some()
                            && world.get::<Transform>(*part).is_some_and(|pose| {
                                pose.translation.is_finite() && pose.rotation.is_finite()
                            })
                            && world.get::<Velocity>(*part).is_some_and(|velocity| {
                                velocity.linear.is_finite() && velocity.angular.is_finite()
                            })
                    })
            });
            let valid = if s.near {
                s.npc_hit_messages == 0
                    && s.knockdowns == 0
                    && parts == 0
                    && crashes == 0
                    && s.passed
                    && s.walked > 0.
                    && s.supported_ticks > 0
                    && s.near_approach_ticks > 0
                    && s.near_approach_supported
                    && s.clearance_lower > 0.
                    && s.clearance_error.is_none()
                    && s.probe_witnesses == 0
                    && s.collision_events == 0
                    && s.swept_events == 0
                    && world.get::<Recovery>(owner).unwrap().stage == RecoveryStage::Riding
            } else {
                s.knockdowns == 1
                    && parts == s.expected_parts
                    && unique
                    && s.batch_stable
                    && s.current_batch_live
                    && s.knockdown_tick.is_some_and(|tick| {
                        s.supported_pair_ticks
                            .iter()
                            .any(|pair| pair.abs_diff(tick) <= 1)
                    })
                    && crashes == 1
                    && s.walked > 0.
                    && s.supported_ticks > 0
                    && s.knockdown_tick
                        .is_some_and(|t| s.pair_ticks.iter().any(|p| p.abs_diff(t) <= 1))
                    && (s.probe_witnesses + s.collision_events + s.swept_events) > 0
            };
            let error = (!valid || s.foreign_count > 0 || s.clearance_error.is_some())
                .then_some("actual walking-human contact/near-miss contract failed");
            s.measurement_end = Some(world.resource::<crate::runtime::SimulationClock>().ticks);
            s.measurement_error = error.map(str::to_owned);
        }
    }
    world.insert_resource(s);
}
fn finish(world: &mut World, s: &mut Trial, error: Option<&str>) {
    s.done = true;
    let data = serde_json::json!({"scenario":"synthetic native walking-human drive-through",
        "initial_speed_mps":s.speed,"near_miss":s.near,"error":error,
        "passed":error.is_none() && s.finite,"finite":s.finite,"walked_m":s.walked,"knockdowns":s.knockdowns,
        "batch_stable":s.batch_stable,"parts":s.parts.as_ref().map(Vec::len),
        "actual_segment_probe_witnesses":s.probe_witnesses,
        "production_npc_hit_messages":s.npc_hit_messages,
        "production_collision_events":s.collision_events,"production_swept_events":s.swept_events,
        "completed_longitudinal_pass":s.passed,"passed_tick":s.passed_tick,
        "actual_supported_ticks":s.supported_ticks,
        "swept_clearance_lower_m":s.clearance_lower,"swept_clearance_upper_m":s.clearance_upper,
        "clearance_query_error":s.clearance_error,"foreign_count":s.foreign_count,
        "foreign_details":s.foreign,"preflight":s.preflight,
        "pair_witness_ticks":s.pair_ticks,"knockdown_tick":s.knockdown_tick,
        "screenshot_request_ticks":s.capture_ticks,"screenshot_acknowledgements":s.capture_acknowledgements,
        "measurement_end_tick":s.measurement_end,"capture_wait_render_frames":s.capture_wait_renders,
        "supported_pair_ticks":s.supported_pair_ticks,"near_approach_ticks":s.near_approach_ticks,
        "near_approach_supported":s.near_approach_supported,"current_batch_live_at_measurement_end":s.current_batch_live,
        "samples":s.samples});
    std::fs::write(
        "human-contact-native.json",
        serde_json::to_vec_pretty(&data).unwrap(),
    )
    .unwrap();
    world.write_message(if error.is_none() && s.finite {
        AppExit::Success
    } else {
        AppExit::error()
    });
}

// All extra numeric bounds below control observation workload, not production
// collision tolerance, chassis geometry, forces, or actor response.
const CLEARANCE_SUBDIVISIONS: usize = 32;
const MAX_FOREIGN_DETAILS: usize = 32;

fn pose_of(t: &Transform) -> bevy_rapier3d::rapier::math::Pose {
    bevy_rapier3d::rapier::math::Pose::from_parts(t.translation, t.rotation)
}
fn interpolate(a: &Transform, b: &Transform, f: f32) -> Transform {
    Transform::from_translation(a.translation.lerp(b.translation, f))
        .with_rotation(a.rotation.slerp(b.rotation, f))
}
fn motion(a: &Transform, b: &Transform) -> bevy_rapier3d::geometry::NonlinearMotion {
    let mut rotation = b.rotation * a.rotation.inverse();
    if rotation.w < 0. {
        rotation = -rotation;
    }
    bevy_rapier3d::geometry::NonlinearMotion {
        translation: a.translation,
        rotation: a.rotation,
        local_center: Vec3::ZERO,
        linear_velocity: b.translation - a.translation,
        angular_velocity: rotation.to_scaled_axis(),
    }
}

fn collider_metadata(ctx: &RapierContext<'_>, entity: Entity) -> serde_json::Value {
    let Some(c) = ctx
        .colliders
        .entity2collider()
        .get(&entity)
        .and_then(|h| ctx.colliders.colliders.get(*h))
    else {
        return serde_json::json!({"entity":entity.to_bits(),"backend":"missing"});
    };
    let aabb = c.compute_aabb();
    serde_json::json!({"entity":entity.to_bits(),"shape_type":format!("{:?}",c.shape().shape_type()),
        "translation":c.translation().to_array(),"rotation_xyzw":c.rotation().to_array(),
        "aabb_min":aabb.mins.to_array(),"aabb_max":aabb.maxs.to_array(),
        "body_type":c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h))
            .map(|b|format!("{:?}",b.body_type()))})
}

/// Clearance bracket for the ENTIRE endpoint-interpolated two-body segment,
/// using the unchanged full production margin probe and actual factory target.
/// Lower bound is sampled distance minus the Hausdorff motion bound to the
/// nearest sample; upper bound is an actually evaluated shape separation.
/// This is not a lateral-coordinate minimum and is not hidden solver substep data.
fn segment_clearance(
    a0: &Transform,
    a1: &Transform,
    b0: &Transform,
    b1: &Transform,
    target: &Collider,
) -> Result<(f32, f32, bool), String> {
    let mut a0 = *a0;
    let mut a1 = *a1;
    a0.translation += Vec3::Y * 0.65;
    a1.translation += Vec3::Y * 0.65;
    let probe = Collider::cuboid(0.63, 0.65, 1.37);
    let bounds = target
        .raw
        .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
    let target_radius = bounds.mins.abs().max(bounds.maxs.abs()).length();
    let probe_radius = Vec3::new(0.63, 0.65, 1.37).length();
    let movement = a0.translation.distance(a1.translation)
        + b0.translation.distance(b1.translation)
        + a0.rotation.angle_between(a1.rotation) * probe_radius
        + b0.rotation.angle_between(b1.rotation) * target_radius;
    if !movement.is_finite() {
        return Err("nonfinite actual segment".into());
    }
    let mut upper = f32::INFINITY;
    for i in 0..=CLEARANCE_SUBDIVISIONS {
        let f = i as f32 / CLEARANCE_SUBDIVISIONS as f32;
        let a = interpolate(&a0, &a1, f);
        let b = interpolate(b0, b1, f);
        let d = bevy_rapier3d::parry::query::distance(
            &pose_of(&a),
            probe.raw.as_ref(),
            &pose_of(&b),
            target.raw.as_ref(),
        )
        .map_err(|_| "unsupported actual clearance query")?
        .distance;
        if !d.is_finite() {
            return Err("nonfinite clearance query".into());
        }
        upper = upper.min(d);
    }
    // Every point in a subinterval is within half its length of a sample.
    let lower = upper - movement / (2. * CLEARANCE_SUBDIVISIONS as f32);
    let hit = bevy_rapier3d::parry::query::cast_shapes_nonlinear(
        &motion(&a0, &a1).into_rapier(),
        probe.raw.as_ref(),
        &motion(b0, b1).into_rapier(),
        target.raw.as_ref(),
        0.,
        1.,
        true,
    )
    .map_err(|_| "unsupported actual pair sweep")?
    .is_some();
    Ok((lower, upper, hit))
}

/// A single authored candidate, never retried or relocated on failure. Ray samples
/// cover actual footprint corners along the path; full collider sweeps cover all
/// intervening non-sensor obstructions, INCLUDING Ground-tagged walls/geometry.
/// Support sampling is explicitly finite, not a proof against arbitrary sub-sample
/// holes. Actual wheel grounding and foreign contacts remain observed afterward.
fn preflight(
    world: &mut World,
    owner: Entity,
    path: &[Transform],
    human_path: &[Vec3],
) -> Result<Vec<serde_json::Value>, String> {
    let collider = world
        .get::<Collider>(owner)
        .ok_or("Dynamic chassis missing")?
        .clone();
    let mut params = bevy::ecs::system::SystemState::<(
        ReadRapierContext,
        Query<(), With<crate::world::Ground>>,
        Query<
            (),
            Or<(
                With<Rider>,
                With<Traffic>,
                With<Npc>,
                With<crate::environment::CrossTraffic>,
            )>,
        >,
    )>::new(world);
    let (read, ground, removed) = params
        .get(world)
        .map_err(|error| format!("preflight parameters unavailable: {error}"))?;
    let ctx = read.single().map_err(|_| "physics context not ready")?;
    let excluded = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
        let parent = ctx
            .colliders
            .collider_parent(ctx.rigidbody_set, e)
            .unwrap_or(e);
        e != owner && parent != owner && !removed.contains(parent) && !removed.contains(e)
    };
    let supported = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
    let mut receipts = vec![];
    let footprint = collider
        .raw
        .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
    for (i, p) in path.iter().enumerate() {
        for x in [footprint.mins.x, footprint.maxs.x] {
            for z in [footprint.mins.z, footprint.maxs.z] {
                let foot = p.translation + p.rotation * Vec3::new(x, 0., z);
                let Some((e, hit)) = ctx.cast_ray_and_get_normal(
                    foot + p.rotation * Vec3::Y * 0.9,
                    Vec3::NEG_Y,
                    1.35,
                    true,
                    QueryFilter::default()
                        .exclude_sensors()
                        .predicate(&supported),
                ) else {
                    return Err(format!("unsupported authored footprint sample {i}/{x}/{z}"));
                };
                if hit.normal.y < rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y
                    || (p.rotation * Vec3::Y).dot(hit.normal) < 0.2
                {
                    return Err(format!(
                        "invalid support at authored footprint sample {i}: {e:?} {hit:?}"
                    ));
                }
                if i == 0 || i + 1 == path.len() {
                    receipts.push(serde_json::json!({"sample":i,
                "corner":[x,z],"support":e.to_bits(),"point":hit.point.to_array(),
                "normal":hit.normal.to_array()}));
                }
            }
        }
        if let Some(next) = path.get(i + 1)
            && let Some((e, hit)) = ctx.cast_shape_nonlinear(
                &motion(p, next),
                collider.raw.as_ref(),
                0.,
                1.,
                true,
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&excluded),
            )
        {
            return Err(format!(
                "authored swept corridor blocked segment {i}: {} hit={hit:?}",
                collider_metadata(&ctx, e)
            ));
        }
    }
    for (i, p) in human_path.iter().enumerate() {
        for offset in [
            Vec3::X * 0.4,
            Vec3::NEG_X * 0.4,
            Vec3::Z * 0.4,
            Vec3::NEG_Z * 0.4,
        ] {
            let Some((e, hit)) = ctx.cast_ray_and_get_normal(
                *p + offset + Vec3::Y * 0.9,
                Vec3::NEG_Y,
                1.35,
                true,
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&supported),
            ) else {
                return Err(format!("unsupported walking footprint {i}"));
            };
            if hit.normal.y < rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y {
                return Err(format!("walking footprint non-support {i} {e:?} {hit:?}"));
            }
            if i == 0 || i + 1 == human_path.len() {
                receipts.push(serde_json::json!({
                "walking_sample":i,"support":e.to_bits(),"normal":hit.normal.to_array(),
                "point":hit.point.to_array()}));
            }
        }
    }
    Ok(receipts)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn human_shape() -> Collider {
        // Exact public walking-human factory shape, not a replacement in the
        // native path. These controls test the independent receipt geometry.
        Collider::compound(vec![(
            Vec3::Y * 1.15,
            Quat::IDENTITY,
            Collider::capsule_y(0.82, 0.40),
        )])
    }
    #[test]
    fn moving_human_crossing_has_an_interior_sweep_witness_with_clear_endpoints() {
        let a = Transform::from_xyz(0., 0., -5.);
        let b = Transform::from_xyz(0., 0., 5.);
        let c = Transform::from_xyz(-0.3, 0., 0.);
        let d = Transform::from_xyz(0.3, 0., 0.);
        let (lower, upper, hit) = segment_clearance(&a, &b, &c, &d, &human_shape()).unwrap();
        assert!(hit);
        assert!(lower <= 0.);
        assert_eq!(upper, 0.);
    }
    #[test]
    fn true_near_pass_has_a_positive_full_swept_clearance_bound() {
        let a = Transform::from_xyz(-3.1, 0., -5.);
        let b = Transform::from_xyz(-3.1, 0., 5.);
        let c = Transform::from_xyz(-0.3, 0., 0.);
        let d = Transform::from_xyz(0.3, 0., 0.);
        let (lower, upper, hit) = segment_clearance(&a, &b, &c, &d, &human_shape()).unwrap();
        assert!(!hit);
        assert!(lower > 0.);
        assert!(upper >= lower);
    }
}
