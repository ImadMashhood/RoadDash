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
    preparation_retired_entities: Vec<Entity>,
    preparation_retired_roots: usize,
    preparation_isolation_tick: Option<u64>,
    preparation_removals_synced: bool,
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
    super::query_warmup::install(app);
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
        preparation_retired_entities: vec![],
        preparation_retired_roots: 0,
        preparation_isolation_tick: None,
        preparation_removals_synced: false,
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
            // Retire the already authorized non-pair actors ONCE, before the
            // ordinary sync/step. ECS despawn alone does not retire backend handles.
            if s.preparation_isolation_tick.is_none() {
                let (roots, entities) = isolate_actors(world, owner);
                s.preparation_retired_roots = roots;
                s.preparation_retired_entities = entities;
                s.preparation_isolation_tick =
                    Some(world.resource::<crate::runtime::SimulationClock>().ticks);
            }
            match super::query_warmup::ready(world) {
                Ok(true) => {}
                Ok(false) => {
                    world.insert_resource(s);
                    return;
                }
                Err(error) => {
                    finish(world, &mut s, Some(&error));
                    world.insert_resource(s);
                    return;
                }
            }
            match retired_backend_clear(world, &s.preparation_retired_entities) {
                Ok(true) => s.preparation_removals_synced = true,
                Ok(false) => {
                    finish(
                        world,
                        &mut s,
                        Some(
                            "retired actor backend handles remain after ordinary warm-up sync/step",
                        ),
                    );
                    world.insert_resource(s);
                    return;
                }
                Err(error) => {
                    finish(world, &mut s, Some(&error));
                    world.insert_resource(s);
                    return;
                }
            }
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
                center.y = crate::environment::pedestrian_floor_with_support(
                    track,
                    center,
                    world.get_resource::<crate::world_gen::metropolis::geometry::PavementSupport>(),
                );
            }
            let heading = Quat::from_rotation_y(right.x.atan2(right.z));
            let path = authored_bike_path(world.resource::<crate::track::Track>(), p, q, s.speed);
            let human_path = authored_human_path_with_support(
                world.resource::<crate::track::Track>(),
                center,
                heading,
                world.get_resource::<crate::world_gen::metropolis::geometry::PavementSupport>(),
            );
            // SystemState preserves the production Art-taking walking-human factory.
            let mut params = bevy::ecs::system::SystemState::<(
                Commands,
                Res<crate::world::Art>,
                Res<crate::track::Track>,
                Option<Res<crate::world_gen::metropolis::geometry::PavementSupport>>,
            )>::new(world);
            let target = {
                let (mut commands, art, track, pavement) = params
                    .get_mut(world)
                    .expect("ready native actor fixture requires Commands and Art");
                crate::environment::spawn_grounded_pedestrian_patrol_with_support(
                    &mut commands,
                    &art,
                    &track,
                    center,
                    heading,
                    std::f32::consts::FRAC_PI_2,
                    12.,
                    pavement.as_deref(),
                )
            };
            params.apply(world);
            match preflight(world, owner, target, &path, &human_path, heading) {
                Ok(receipt) => s.preflight = receipt,
                Err((reason, diagnostics)) => {
                    s.preflight = diagnostics;
                    finish(
                        world,
                        &mut s,
                        Some(&format!("single authored setup rejected: {reason}")),
                    );
                    world.insert_resource(s);
                    return;
                }
            }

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
            "walking_factory":"environment::spawn_grounded_pedestrian_patrol delegates to unchanged raw factory"}),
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
        "samples":s.samples,"preparation_query_warmup":world.get_resource::<super::query_warmup::QueryWarmup>(),
        "preparation_actor_isolation":{"tick":s.preparation_isolation_tick,"retired_roots":s.preparation_retired_roots,
        "retired_entities_including_descendants":s.preparation_retired_entities.len(),
        "first32_retired_entity_ids":s.preparation_retired_entities.iter().take(32).map(|entity|entity.to_bits()).collect::<Vec<_>>(),
        "ordinary_backend_removals_synced":s.preparation_removals_synced}});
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
        angular_velocity: if a.rotation == b.rotation {
            Vec3::ZERO
        } else {
            rotation.to_scaled_axis()
        },
    }
}

fn preflight_sweep(
    context: &RapierContext<'_>,
    a: &Transform,
    b: &Transform,
    shape: &dyn bevy_rapier3d::parry::shape::Shape,
    filter: QueryFilter<'_>,
) -> Option<(Entity, bevy_rapier3d::geometry::ShapeCastHit)> {
    if a.rotation == b.rotation {
        context.cast_shape(
            a.translation,
            a.rotation,
            b.translation - a.translation,
            shape,
            ShapeCastOptions {
                max_time_of_impact: 1.,
                stop_at_penetration: true,
                ..default()
            },
            filter,
        )
    } else {
        context.cast_shape_nonlinear(&motion(a, b), shape, 0., 1., true, filter)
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

/// The same one-time pair isolation as before, now ahead of the ordinary
/// removal synchronization. Retain descendant IDs solely to verify no ghosts.
fn isolate_actors(world: &mut World, owner: Entity) -> (usize, Vec<Entity>) {
    let mut roots: Vec<_> = world
        .query_filtered::<Entity, Or<(
            With<Rider>,
            With<Traffic>,
            With<Npc>,
            With<crate::environment::CrossTraffic>,
        )>>()
        .iter(world)
        .filter(|entity| *entity != owner)
        .collect();
    roots.sort_unstable();
    roots.dedup();
    let mut stack = roots.clone();
    let mut entities = std::collections::BTreeSet::new();
    while let Some(entity) = stack.pop() {
        if entities.insert(entity)
            && let Some(children) = world.get::<Children>(entity)
        {
            stack.extend(children.iter());
        }
    }
    for entity in &roots {
        world.despawn(*entity);
    }
    (roots.len(), entities.into_iter().collect())
}
fn retired_backend_clear(world: &mut World, entities: &[Entity]) -> Result<bool, String> {
    let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = parameters
        .get(world)
        .map_err(|error| format!("retirement readiness context unavailable: {error}"))?;
    let context = read
        .single()
        .map_err(|_| "retirement readiness context missing")?;
    Ok(entities.iter().all(|entity| {
        !context.colliders.entity2collider().contains_key(entity)
            && !context.rigidbody_set.entity2body().contains_key(entity)
    }))
}

/// Exact native path production, shared with the actual-scene regression.
fn authored_bike_path(track: &crate::track::Track, p: Vec3, q: Quat, speed: f32) -> Vec<Transform> {
    let forward = q * Vec3::Z;
    let distance = 10. + 2. * (1.37 + 0.40) + speed * (12. / 60.);
    let steps = (distance / 0.5).ceil() as usize;
    (0..=steps)
        .map(|i| {
            let d = distance * i as f32 / steps as f32;
            let mut point = p + forward * d;
            let (station, lane, _) = track.project(point, 1200. + d);
            point.y = track.sample_route(0, station, lane).0.y;
            Transform::from_translation(point).with_rotation(q)
        })
        .collect()
}
#[cfg(test)]
fn authored_human_path(track: &crate::track::Track, center: Vec3, heading: Quat) -> Vec<Vec3> {
    authored_human_path_with_support(track, center, heading, None)
}
fn authored_human_path_with_support(
    track: &crate::track::Track,
    center: Vec3,
    heading: Quat,
    pavement: Option<&crate::world_gen::metropolis::geometry::PavementSupport>,
) -> Vec<Vec3> {
    let axis = heading * Vec3::Z;
    (0..=60)
        .map(|i| {
            let mut point = center + axis * (1.2 * 3. * i as f32 / 60.);
            point.y = crate::environment::pedestrian_floor_with_support(track, point, pavement);
            point
        })
        .collect()
}

/// Full actual factory body clearance, including Ground-tagged road/sidewalk
/// geometry. No support tolerances, ground offsets or shape replacement.
pub(crate) fn walking_static_preflight(
    world: &mut World,
    target: Entity,
    path: &[Transform],
) -> Result<Vec<serde_json::Value>, (String, Vec<serde_json::Value>)> {
    let shape = world
        .get::<Collider>(target)
        .ok_or_else(|| ("factory walker collider missing".into(), vec![]))?
        .clone();
    let mut parameters = bevy::ecs::system::SystemState::<(
        ReadRapierContext,
        Query<(), With<crate::world::Ground>>,
    )>::new(world);
    let (read, ground) = parameters
        .get(world)
        .map_err(|e| (format!("walker volume parameters unavailable: {e}"), vec![]))?;
    let context = read
        .single()
        .map_err(|_| ("walker volume physics context unavailable".into(), vec![]))?;
    let static_filter = QueryFilter::only_fixed().exclude_sensors();
    let support = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(entity);
    let bounds = shape
        .raw
        .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
    let mut rows = vec![];
    for (index, pose) in path.iter().enumerate() {
        let mut hits = vec![];
        context.intersect_shape(
            pose.translation,
            pose.rotation,
            shape.raw.as_ref(),
            static_filter,
            |entity, _| {
                let mut value = collider_metadata(&context, entity);
                value["ground"] = serde_json::json!(ground.contains(entity));
                value["road_chunk"] =
                    serde_json::json!(world.get::<crate::environment::RoadChunk>(entity).is_some());
                hits.push(value);
                hits.len() < 8
            },
        );
        if !hits.is_empty() {
            rows.push(serde_json::json!({"walking_volume_sample":index,"pose":{"translation":pose.translation.to_array(),"rotation":pose.rotation.to_array()},"actual_factory_local_bounds":[bounds.mins.to_array(),bounds.maxs.to_array()],"static_intersections_max8":hits}));
            return Err((
                format!("walking full-body static volume blocked at sample {index}"),
                rows,
            ));
        }
        for offset in [
            Vec3::X * bounds.maxs.x,
            Vec3::X * bounds.mins.x,
            Vec3::Z * bounds.maxs.z,
            Vec3::Z * bounds.mins.z,
        ] {
            let origin = pose.translation + offset + Vec3::Y * 0.9;
            let hit = context.cast_ray_and_get_normal(
                origin,
                Vec3::NEG_Y,
                1.35,
                true,
                QueryFilter::default().exclude_sensors().predicate(&support),
            );
            if !hit.as_ref().is_some_and(|(_, hit)| {
                hit.normal.y >= rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y
            }) {
                rows.push(serde_json::json!({"walking_volume_sample":index,"support_ray_origin":origin.to_array(),"support_max_toi":1.35,"support_hit":hit.map(|(e,h)|serde_json::json!({"collider":collider_metadata(&context,e),"point":h.point.to_array(),"normal":h.normal.to_array()}))}));
                return Err((
                    format!("walking full-body path lacks accepted support at sample {index}"),
                    rows,
                ));
            }
        }
        if let Some(next) = path.get(index + 1)
            && let Some((entity, hit)) =
                preflight_sweep(&context, pose, next, shape.raw.as_ref(), static_filter)
        {
            rows.push(serde_json::json!({"walking_volume_segment":index,"from":pose.translation.to_array(),"to":next.translation.to_array(),"blocker":collider_metadata(&context,entity),"hit":format!("{hit:?}")}));
            return Err((
                format!("walking full-body static sweep blocked at segment {index}"),
                rows,
            ));
        }
        if index == 0 || index + 1 == path.len() {
            rows.push(serde_json::json!({"walking_volume_sample":index,"full_factory_body_static_clear":true,"supported":true,"position":pose.translation.to_array(),"actual_factory_local_bounds":[bounds.mins.to_array(),bounds.maxs.to_array()]}));
        }
    }
    if path.is_empty() {
        return Err(("empty walking volume path".into(), rows));
    }
    Ok(rows)
}
fn preflight(
    world: &mut World,
    owner: Entity,
    target: Entity,
    path: &[Transform],
    human_path: &[Vec3],
    heading: Quat,
) -> Result<Vec<serde_json::Value>, (String, Vec<serde_json::Value>)> {
    let mut rows = approach_preflight(world, owner, path, human_path)?;
    let poses: Vec<_> = human_path
        .iter()
        .map(|point| Transform::from_translation(*point).with_rotation(heading))
        .collect();
    match walking_static_preflight(world, target, &poses) {
        Ok(mut volume) => {
            rows.append(&mut volume);
            Ok(rows)
        }
        Err((reason, mut volume)) => {
            rows.append(&mut volume);
            Err((reason, rows))
        }
    }
}
/// Diagnostic rays never contribute to admission. Acceptance remains the original
/// Ground-only, non-sensor 1.35m ray and unchanged normal/corridor conditions.
fn approach_preflight(
    world: &mut World,
    owner: Entity,
    path: &[Transform],
    human_path: &[Vec3],
) -> Result<Vec<serde_json::Value>, (String, Vec<serde_json::Value>)> {
    let collider = world
        .get::<Collider>(owner)
        .ok_or_else(|| ("Dynamic chassis missing".into(), vec![]))?
        .clone();
    let mut params = bevy::ecs::system::SystemState::<(
        ReadRapierContext,
        Query<(), With<crate::world::Ground>>,
        Query<(Option<&Name>, Option<&Transform>)>,
    )>::new(world);
    let (read, ground, names) = params
        .get(world)
        .map_err(|error| (format!("preflight parameters unavailable: {error}"), vec![]))?;
    let ctx = read
        .single()
        .map_err(|_| ("physics context not ready".into(), vec![]))?;
    let excluded = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
        let parent = ctx
            .colliders
            .collider_parent(ctx.rigidbody_set, e)
            .unwrap_or(e);
        e != owner && parent != owner
    };
    let supported = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
    let describe = |entity: Entity| {
        let mut value = collider_metadata(&ctx, entity);
        value["ecs_ground"] = serde_json::json!(ground.contains(entity));
        value["parent_ground"] = serde_json::json!(
            ctx.colliders
                .collider_parent(ctx.rigidbody_set, entity)
                .is_some_and(|parent| ground.contains(parent))
        );
        if let Ok((name, pose)) = names.get(entity) {
            value["name"] = serde_json::json!(name.map(Name::as_str));
            value["ecs_translation"] = serde_json::json!(pose.map(|p| p.translation.to_array()));
        }
        value
    };
    let ray_record = |hit: Option<(Entity, bevy_rapier3d::geometry::RayIntersection)>| {
        hit.map(|(entity,hit)|serde_json::json!({
        "collider":describe(entity),"toi":hit.time_of_impact,"point":hit.point.to_array(),"normal":hit.normal.to_array()}))
    };
    let failed_probe =
        |label: &str,
         index: usize,
         pose: &Transform,
         foot: Vec3,
         origin: Vec3,
         short: Option<(Entity, bevy_rapier3d::geometry::RayIntersection)>| {
            let ground_filter = QueryFilter::default()
                .exclude_sensors()
                .predicate(&supported);
            let unfiltered = QueryFilter::default()
                .exclude_sensors()
                .exclude_rigid_body(owner);
            let track = world.resource::<crate::track::Track>();
            let requested = track.sample_route(0, 1200., 0.);
            let projected = track.project(requested.0, 1200.);
            serde_json::json!({"failed_preflight":label,"sample":index,
            "proposed_pose":{"translation":pose.translation.to_array(),"rotation_xyzw":pose.rotation.to_array()},
            "foot":foot.to_array(),"acceptance_ray":{"origin":origin.to_array(),"direction":Vec3::NEG_Y.to_array(),"maximum_toi":1.35,"ground_only":true,"result":ray_record(short)},
            "ecs_ground_count":ground.iter().count(),"backend_collider_count":ctx.colliders.entity2collider().len(),
            "backend_ground_count":ctx.colliders.entity2collider().keys().filter(|e|ground.contains(**e)).count(),
            "backend_parent_ground_count":ctx.colliders.entity2collider().keys().filter(|e|ctx.colliders.collider_parent(ctx.rigidbody_set,**e).is_some_and(|parent|ground.contains(parent))).count(),
            "path_first_pose":path.first().map(|p|serde_json::json!({"translation":p.translation.to_array(),"rotation_xyzw":p.rotation.to_array()})),
            "original_1200_centerline":requested.0.to_array(),"original_1200_rotation":requested.1.to_array(),
            "projected_1200_centerline":{"station":projected.0,"lane":projected.1,"distance":projected.2,"resampled":track.sample_route(0,projected.0,projected.1).0.to_array()},
            "terrain_at_foot":track.terrain_height(foot.x,foot.z),
            "diagnostic_only_probes":{
                "long_ground_down_128":ray_record(ctx.cast_ray_and_get_normal(origin,Vec3::NEG_Y,128.,true,ground_filter)),
                "short_unfiltered_down_1_35":ray_record(ctx.cast_ray_and_get_normal(origin,Vec3::NEG_Y,1.35,true,unfiltered)),
                "long_unfiltered_down_128":ray_record(ctx.cast_ray_and_get_normal(origin,Vec3::NEG_Y,128.,true,unfiltered)),
                "long_ground_up_128":ray_record(ctx.cast_ray_and_get_normal(origin,Vec3::Y,128.,true,ground_filter))},
            "limits":"Bounded diagnosis before setup/start is armed. These extra probes never admit a pose, replace support, relocate the candidate, or change the unchanged 1.35m acceptance/filter/normal limits."})
        };
    let mut receipts = vec![];
    let footprint = collider
        .raw
        .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
    for (i, p) in path.iter().enumerate() {
        for x in [footprint.mins.x, footprint.maxs.x] {
            for z in [footprint.mins.z, footprint.maxs.z] {
                let foot = p.translation + p.rotation * Vec3::new(x, 0., z);
                let origin = foot + p.rotation * Vec3::Y * 0.9;
                let Some((e, hit)) = ctx.cast_ray_and_get_normal(
                    origin,
                    Vec3::NEG_Y,
                    1.35,
                    true,
                    QueryFilter::default()
                        .exclude_sensors()
                        .predicate(&supported),
                ) else {
                    receipts.push(failed_probe(
                        "unsupported authored footprint",
                        i,
                        p,
                        foot,
                        origin,
                        None,
                    ));
                    return Err((
                        format!("unsupported authored footprint sample {i}/{x}/{z}"),
                        receipts,
                    ));
                };
                if hit.normal.y < rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y
                    || (p.rotation * Vec3::Y).dot(hit.normal) < 0.2
                {
                    receipts.push(failed_probe(
                        "invalid authored footprint normal",
                        i,
                        p,
                        foot,
                        origin,
                        Some((e, hit)),
                    ));
                    return Err((
                        format!("invalid support at authored footprint sample {i}: {e:?} {hit:?}"),
                        receipts,
                    ));
                }
                if i == 0 || i + 1 == path.len() {
                    receipts.push(serde_json::json!({"sample":i,"corner":[x,z],"support":e.to_bits(),"point":hit.point.to_array(),"normal":hit.normal.to_array()}));
                }
            }
        }
        if let Some(next) = path.get(i + 1)
            && let Some((e, hit)) = preflight_sweep(
                &ctx,
                p,
                next,
                collider.raw.as_ref(),
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&excluded),
            )
        {
            receipts.push(serde_json::json!({"failed_preflight":"swept corridor","sample":i,"collider":describe(e),"from":p.translation.to_array(),"to":next.translation.to_array(),"hit":format!("{hit:?}")}));
            return Err((
                format!(
                    "authored swept corridor blocked segment {i}: {} hit={hit:?}",
                    collider_metadata(&ctx, e)
                ),
                receipts,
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
            let foot = *p + offset;
            let origin = foot + Vec3::Y * 0.9;
            let Some((e, hit)) = ctx.cast_ray_and_get_normal(
                origin,
                Vec3::NEG_Y,
                1.35,
                true,
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&supported),
            ) else {
                receipts.push(failed_probe(
                    "unsupported walking footprint",
                    i,
                    &Transform::from_translation(*p),
                    foot,
                    origin,
                    None,
                ));
                return Err((format!("unsupported walking footprint {i}"), receipts));
            };
            if hit.normal.y < rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y {
                receipts.push(failed_probe(
                    "walking footprint non-support",
                    i,
                    &Transform::from_translation(*p),
                    foot,
                    origin,
                    Some((e, hit)),
                ));
                return Err((
                    format!("walking footprint non-support {i} {e:?} {hit:?}"),
                    receipts,
                ));
            }
            if i == 0 || i + 1 == human_path.len() {
                receipts.push(serde_json::json!({"walking_sample":i,"support":e.to_bits(),"normal":hit.normal.to_array(),"point":hit.point.to_array()}));
            }
        }
    }
    Ok(receipts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_hills_1200_authored_projection_preflight_supports_production_dynamic_bike() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
        assert!(
            app.world()
                .resource::<crate::world_gen::hills::city_slice::CitySlice>()
                .surfaces
                > 0
        );
        for mut config in app
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(app.world_mut())
        {
            // Query/coordinate reproduction only: freeze dynamics without adding support geometry.
            config.simulation_mode = SimulationMode::CollisionOnly;
        }
        app.insert_resource(VehiclePhysicsAdapter::Dynamic)
            .init_resource::<crate::vehicle::Tuning>();
        let (p, q, target_base, earthworks) = {
            let track = app.world().resource::<crate::track::Track>();
            let (p, q) = track.sample_route(0, 1200., 0.);
            (
                p,
                q,
                track.sample_route(0, 1210., 0.).0,
                track.earthworks.is_some(),
            )
        };
        let owner = app
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_translation(p).with_rotation(q),
            ))
            .id();
        let foreign_pose = {
            let track = app.world().resource::<crate::track::Track>();
            let (p, q) = track.sample_route(0, 1205., 0.);
            Transform::from_translation(p).with_rotation(q)
        };
        let foreign = app.world_mut().spawn((Rider::new(1), foreign_pose)).id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        assert_eq!(
            *app.world().get::<RigidBody>(owner).unwrap(),
            RigidBody::Dynamic
        );
        assert!(app.world().get::<BikeState>(owner).is_some());
        for _ in 0..3 {
            app.update();
        }
        let track = app.world().resource::<crate::track::Track>();
        let speed = 60. / 3.6;
        let right = q * Vec3::X;
        let mut center = target_base - right * (1.2 * 10. / speed);
        center.y = track.terrain_height(center.x, center.z) + if earthworks { 0.04 } else { 0.2 };
        let heading = Quat::from_rotation_y(right.x.atan2(right.z));
        let path = authored_bike_path(track, p, q, speed);
        let human_path = authored_human_path(track, center, heading);
        println!(
            "ACTOR_PREFLIGHT original={p:?} projected_path_first={:?} projection={:?}",
            path[0],
            track.project(p, 1200.)
        );
        let live_foreign = approach_preflight(app.world_mut(), owner, &path, &human_path);
        assert!(
            live_foreign
                .as_ref()
                .is_err_and(|(reason, _)| reason.contains("swept corridor blocked")),
            "a live foreign bike must never be silently excluded: {live_foreign:?}"
        );
        let (_, retired) = isolate_actors(app.world_mut(), owner);
        assert!(retired.contains(&foreign));
        assert!(!retired_backend_clear(app.world_mut(), &retired).unwrap());
        let ghost = approach_preflight(app.world_mut(), owner, &path, &human_path);
        assert!(
            ghost
                .as_ref()
                .is_err_and(|(reason, _)| reason.contains("swept corridor blocked")),
            "despawned ECS root still blocks until normal adapter removal: {ghost:?}"
        );
        for _ in 0..3 {
            app.update();
        }
        assert!(retired_backend_clear(app.world_mut(), &retired).unwrap());
        println!("ACTOR_PREFLIGHT_LIVE_AND_GHOST_REJECTED_then_NORMAL_SYNC_CLEAR");
        let result = approach_preflight(app.world_mut(), owner, &path, &human_path);
        if let Err((reason, diagnostics)) = &result {
            println!(
                "ACTOR_PREFLIGHT_RED {reason}: {}",
                serde_json::to_string_pretty(diagnostics).unwrap()
            );
        }
        assert!(
            result.is_ok(),
            "the unchanged exact1200 path must be supported by actual production Hills/CitySlice colliders: {result:?}"
        );
        // Keep the actual producer's geometry, but reproduce a FRESH backend
        // under the same production Garage clock gating as native startup.
        let static_geometry: Vec<_> = app
            .world_mut()
            .query::<(
                &Collider,
                &GlobalTransform,
                &RigidBody,
                Has<crate::world::Ground>,
                Option<&Name>,
            )>()
            .iter(app.world())
            .filter(|(_, _, body, _, _)| **body == RigidBody::Fixed)
            .map(|(shape, pose, _, ground, name)| {
                (
                    shape.clone(),
                    pose.compute_transform(),
                    ground,
                    name.cloned(),
                )
            })
            .collect();
        let track = app
            .world_mut()
            .remove_resource::<crate::track::Track>()
            .unwrap();
        let mut cold = App::new();
        cold.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(TimestepMode::Fixed {
            dt: 1. / 60.,
            substeps: 1,
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .insert_resource(track)
        .insert_resource(Race::default())
        .init_resource::<crate::game::DriveFrame>()
        .insert_resource(VehiclePhysicsAdapter::Dynamic)
        .init_resource::<crate::vehicle::Tuning>()
        .add_systems(
            FixedUpdate,
            crate::game::begin_drive_step.before(PhysicsSet::SyncBackend),
        );
        for (shape, pose, ground, name) in static_geometry {
            let mut entity = cold.world_mut().spawn((shape, pose, RigidBody::Fixed));
            if ground {
                entity.insert(crate::world::Ground);
            }
            if let Some(name) = name {
                entity.insert(name);
            }
        }
        let cold_owner = cold
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_translation(p).with_rotation(q),
            ))
            .id();
        cold.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        for _ in 0..3 {
            cold.update();
        }
        let garage = approach_preflight(cold.world_mut(), cold_owner, &path, &human_path);
        println!(
            "ACTOR_PREFLIGHT_COLD_GARAGE {}",
            serde_json::to_string_pretty(&garage).unwrap()
        );
        let (reason, diagnostics) = garage
            .expect_err("fresh Garage query readiness must reproduce the native unsupported ray");
        assert_eq!(
            reason,
            "unsupported authored footprint sample 0/-0.36/-1.05"
        );
        assert!(diagnostics[0]["backend_ground_count"].as_u64().unwrap() > 0);
        assert!(diagnostics[0]["acceptance_ray"]["result"].is_null());
        // Enable the REAL clock's normal phase gate, without relocating any
        // shape, rebuilding geometry or changing the support ray/admission.
        for mut config in cold
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(cold.world_mut())
        {
            config.simulation_mode = SimulationMode::CollisionOnly;
        }
        cold.init_resource::<crate::runtime::SimulationClock>();
        super::super::query_warmup::install(&mut cold);
        assert_eq!(
            super::super::query_warmup::ready(cold.world_mut()),
            Ok(false)
        );
        let before = cold.world().resource::<Time<Fixed>>().elapsed_secs_f64();
        let countdown_before = cold.world().resource::<Race>().countdown;
        cold.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ));
        cold.update();
        assert_eq!(
            cold.world().resource::<Time<Fixed>>().elapsed_secs_f64(),
            before
        );
        assert_eq!(
            super::super::query_warmup::ready(cold.world_mut()),
            Ok(false),
            "a zero-fixed-tick render cannot make preflight ready"
        );
        assert_eq!(cold.world().resource::<Race>().countdown, countdown_before);
        assert!(approach_preflight(cold.world_mut(), cold_owner, &path, &human_path).is_err());
        cold.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        for _ in 0..3 {
            cold.update();
        }
        assert_eq!(
            super::super::query_warmup::ready(cold.world_mut()),
            Ok(true)
        );
        assert_eq!(cold.world().resource::<Race>().elapsed, 0.);
        let preparation = serde_json::to_value(
            cold.world()
                .resource::<super::super::query_warmup::QueryWarmup>(),
        )
        .unwrap();
        assert_eq!(preparation["countdown_start_requests"], 1);
        assert!(preparation["completed_fixed_elapsed"].as_f64().unwrap() > before);
        println!("ACTOR_PREFLIGHT_SHARED_WARMUP {preparation}");
        let ready = approach_preflight(cold.world_mut(), cold_owner, &path, &human_path);
        println!("ACTOR_PREFLIGHT_COLD_AFTER_NORMAL_CLOCK_GATE {ready:?}");
        assert!(
            ready.is_ok(),
            "identical geometry/path/acceptance must work once a real step has populated queries: {ready:?}"
        );
    }
    #[test]
    fn old_terrain_walker_overlaps_road_then_shared_production_floor_clears_volume() {
        use bevy::ecs::system::RunSystemOnce;
        fn sample(app: &mut App, target: Entity) -> serde_json::Value {
            let world = app.world_mut();
            let pose = *world.get::<Transform>(target).unwrap();
            let shape = world.get::<Collider>(target).unwrap().clone();
            let bounds = shape.raw.compute_aabb(&pose_of(&pose));
            let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
            let read = parameters.get(world).unwrap();
            let context = read.single().unwrap();
            let mut hits = vec![];
            context.intersect_shape(
                pose.translation,
                pose.rotation,
                shape.raw.as_ref(),
                QueryFilter::only_fixed().exclude_sensors(),
                |entity, _| {
                    let mut data = collider_metadata(&context, entity);
                    data["ground"] =
                        serde_json::json!(world.get::<crate::world::Ground>(entity).is_some());
                    data["road_chunk"] = serde_json::json!(
                        world.get::<crate::environment::RoadChunk>(entity).is_some()
                    );
                    data["name"] = serde_json::json!(world.get::<Name>(entity).map(Name::as_str));
                    hits.push(data);
                    hits.len() < 8
                },
            );
            serde_json::json!({"target":target.to_bits(),"pose":{"translation":pose.translation.to_array(),"rotation":pose.rotation.to_array()},
                "factory_shape_type":format!("{:?}",shape.raw.shape_type()),"world_bounds":[bounds.mins.to_array(),bounds.maxs.to_array()],
                "static_intersections_max8":hits,"terrain_at_root":world.resource::<crate::track::Track>().terrain_height(pose.translation.x,pose.translation.z)})
        }
        let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
        app.insert_resource(crate::world::Art {
            props: None,
            models: None,
            cube: Handle::default(),
            sphere: Handle::default(),
            wheel: Handle::default(),
            dark: Handle::default(),
            metal: Handle::default(),
            white: Handle::default(),
            colors: vec![Handle::default(); 15],
            helmets: vec![Handle::default(); 15],
            bike_colors: vec![Handle::default(); 15],
        });
        app.insert_resource(Race {
            phase: Phase::Racing,
            elapsed: 0.,
            ..default()
        });
        let (center, heading) = {
            let track = app.world().resource::<crate::track::Track>();
            let (_, q) = track.sample_route(0, 1200., 0.);
            let right = q * Vec3::X;
            let mut center = track.sample_route(0, 1210., 0.).0 - right * (1.2 * 10. / (60. / 3.6));
            center.y = track.terrain_height(center.x, center.z)
                + if track.earthworks.is_some() {
                    0.04
                } else {
                    0.2
                };
            (center, Quat::from_rotation_y(right.x.atan2(right.z)))
        };
        let mut parameters =
            bevy::ecs::system::SystemState::<(Commands, Res<crate::world::Art>)>::new(
                app.world_mut(),
            );
        let target = {
            let (mut commands, art) = parameters.get_mut(app.world_mut()).unwrap();
            crate::environment::spawn_pedestrian_patrol(
                &mut commands,
                &art,
                center,
                heading,
                std::f32::consts::FRAC_PI_2,
                12.,
            )
        };
        parameters.apply(app.world_mut());
        let initial = sample(&mut app, target);
        app.world_mut().resource_mut::<Race>().elapsed = 0.25;
        app.world_mut()
            .run_system_once(crate::environment::patrol)
            .unwrap();
        let after_patrol = sample(&mut app, target);
        let report = serde_json::json!({"initial_factory":initial,"after_production_patrol":after_patrol,
            "setup":"exact native human-hit60 1200/1210 candidate; actual factory collider and actual Hills/CitySlice static geometry",
            "production_patrol_elapsed":0.25,"native_execution":false,
            "limits":"Explicit archived old-terrain placement control followed by the integrated shared production floor. No x/z relocation, replacement plane, shape or force change. A downward footprint ray alone is not a full-volume clearance certificate."});
        std::fs::write(
            std::env::temp_dir().join("epic01-hills-human-floor-correction.json"),
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
        println!(
            "HUMAN_STATIC_VOLUME {}",
            serde_json::to_string_pretty(&report).unwrap()
        );
        assert!(
            report["initial_factory"]["static_intersections_max8"]
                .as_array()
                .unwrap()
                .iter()
                .any(|hit| hit["ground"] == true && hit["road_chunk"] == true),
            "old terrain-floor control must reproduce the archived overlap"
        );
        assert!(
            report["after_production_patrol"]["static_intersections_max8"]
                .as_array()
                .unwrap()
                .is_empty(),
            "persistent shared production floor must clear the actual full body: {report}"
        );
    }

    #[test]
    fn actual_hills_hit_and_near_walking_paths_clear_full_factory_body_after_shared_floor() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
        for mut config in app
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(app.world_mut())
        {
            config.simulation_mode = SimulationMode::CollisionOnly;
        }
        app.insert_resource(test_art())
            .insert_resource(VehiclePhysicsAdapter::Dynamic)
            .init_resource::<crate::vehicle::Tuning>();
        let (p, q) = app
            .world()
            .resource::<crate::track::Track>()
            .sample_route(0, 1200., 0.);
        let owner = app
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_translation(p).with_rotation(q),
            ))
            .id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        let _ = isolate_actors(app.world_mut(), owner);
        for _ in 0..3 {
            app.update();
        }
        let mut reports = vec![];
        for (speed, near) in [
            (60. / 3.6, false),
            (120. / 3.6, false),
            (60. / 3.6, true),
            (120. / 3.6, true),
        ] {
            let (p, q, center, heading, path, human_path) = {
                let track = app.world().resource::<crate::track::Track>();
                let lane = if near {
                    (track.half_width(1200.) * 0.48).min(3.1)
                } else {
                    0.
                };
                let (p, q) = track.sample_route(0, 1200., lane);
                let right = q * Vec3::X;
                let mut center = track.sample_route(0, 1210., 0.).0 - right * (1.2 * 10. / speed);
                center.y = crate::environment::pedestrian_floor(track, center);
                let heading = Quat::from_rotation_y(right.x.atan2(right.z));
                (
                    p,
                    q,
                    center,
                    heading,
                    authored_bike_path(track, p, q, speed),
                    authored_human_path(track, center, heading),
                )
            };
            let mut parameters = bevy::ecs::system::SystemState::<(
                Commands,
                Res<crate::world::Art>,
                Res<crate::track::Track>,
            )>::new(app.world_mut());
            let target = {
                let (mut commands, art, track) = parameters.get_mut(app.world_mut()).unwrap();
                crate::environment::spawn_grounded_pedestrian_patrol(
                    &mut commands,
                    &art,
                    &track,
                    center,
                    heading,
                    std::f32::consts::FRAC_PI_2,
                    12.,
                )
            };
            parameters.apply(app.world_mut());
            let result = preflight(app.world_mut(), owner, target, &path, &human_path, heading);
            reports.push(serde_json::json!({"initial_speed":speed,"near":near,"bike_pose":[p.to_array(),(q*Vec3::Z).to_array()],"target_root":center.to_array(),"result":result}));
            assert!(
                result.is_ok(),
                "actual full body/whole path must clear after shared production support: {reports:?}"
            );
            app.world_mut().despawn(target);
        }
        std::fs::write(
            std::env::temp_dir().join("epic01-hills-human-floor-four-paths.json"),
            serde_json::to_vec_pretty(&reports).unwrap(),
        )
        .unwrap();
    }
    #[test]
    fn near_bike_ground_sweep_records_exact_contact_and_linear_control() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
        for mut config in app
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(app.world_mut())
        {
            config.simulation_mode = SimulationMode::CollisionOnly;
        }
        app.insert_resource(VehiclePhysicsAdapter::Dynamic)
            .init_resource::<crate::vehicle::Tuning>();
        let (p, q) = app
            .world()
            .resource::<crate::track::Track>()
            .sample_route(0, 1200., 0.);
        let owner = app
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_translation(p).with_rotation(q),
            ))
            .id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        let _ = isolate_actors(app.world_mut(), owner);
        for _ in 0..3 {
            app.update();
        }
        let collider = app.world().get::<Collider>(owner).unwrap().clone();
        let mut reports = vec![];
        for speed in [60. / 3.6, 120. / 3.6] {
            let path = {
                let track = app.world().resource::<crate::track::Track>();
                let lane = (track.half_width(1200.) * 0.48).min(3.1);
                let (p, q) = track.sample_route(0, 1200., lane);
                authored_bike_path(track, p, q, speed)
            };
            let mut params =
                bevy::ecs::system::SystemState::<ReadRapierContext>::new(app.world_mut());
            let read = params.get(app.world()).unwrap();
            let ctx = read.single().unwrap();
            let excluded = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
                e != owner
                    && ctx
                        .colliders
                        .collider_parent(ctx.rigidbody_set, e)
                        .unwrap_or(e)
                        != owner
            };
            let filter = QueryFilter::default()
                .exclude_sensors()
                .predicate(&excluded);
            let expected_segments = path.len().checked_sub(1).unwrap();
            assert!(
                expected_segments > 0,
                "authored path must query real segments"
            );
            let ground_colliders = ctx
                .colliders
                .entity2collider()
                .keys()
                .filter(|e| **e != owner && app.world().get::<crate::world::Ground>(**e).is_some())
                .count();
            assert!(
                ground_colliders > 0,
                "unchanged full Ground must be present"
            );
            let mut nonlinear_queries = 0;
            let mut linear_queries = 0;
            let mut nonlinear_hits = 0;
            let mut linear_hits = 0;
            let mut failures = vec![];
            let mut linear_failures = vec![];
            for (index, pair) in path.windows(2).enumerate() {
                let a = &pair[0];
                let b = &pair[1];
                // Preserve the exact old roundoff-bearing query input. Before
                // ADR257 this reproduced a false hit (source b35f1f0153 and the
                // retained query-integrated-checks receipt); corrected queries
                // must now clear EVERY segment without removing Ground.
                let mut historical_motion = motion(a, b);
                let mut delta = b.rotation * a.rotation.inverse();
                if delta.w < 0. {
                    delta = -delta;
                }
                historical_motion.angular_velocity = delta.to_scaled_axis();
                let linear = ctx.cast_shape(
                        a.translation,
                        a.rotation,
                        b.translation - a.translation,
                        collider.raw.as_ref(),
                        ShapeCastOptions {
                            max_time_of_impact: 1.,
                            stop_at_penetration: true,
                            ..default()
                        },
                        filter,
                    ).map(|(e,h)| serde_json::json!({"collider":collider_metadata(&ctx,e),"hit":format!("{h:?}")}));
                linear_queries += 1;
                if let Some(hit) = &linear {
                    linear_hits += 1;
                    if linear_failures.len() < 3 {
                        linear_failures.push(serde_json::json!({"segment":index,"hit":hit}));
                    }
                }
                nonlinear_queries += 1;
                if let Some((entity, hit)) = ctx.cast_shape_nonlinear(
                    &historical_motion,
                    collider.raw.as_ref(),
                    0.,
                    1.,
                    true,
                    filter,
                ) {
                    nonlinear_hits += 1;
                    if failures.len() >= 3 {
                        continue;
                    }
                    let handle = ctx.colliders.entity2collider()[&entity];
                    let other = &ctx.colliders.colliders[handle];
                    let samples:Vec<_>=(0..=8).map(|i| {
                            let f=i as f32/8.; let pose=interpolate(a,b,f);
                            let contact=bevy_rapier3d::parry::query::contact(&pose_of(&pose),collider.raw.as_ref(),other.position(),other.shape(),0.1);
                            let value=match contact {
                                Ok(Some(c))=>serde_json::json!({"signed_distance":c.dist,"point1":c.point1.to_array(),"point2":c.point2.to_array(),"normal1":c.normal1.to_array()}),
                                Ok(None)=>serde_json::json!({"contact_within_0_1":false}),
                                Err(e)=>serde_json::json!({"unsupported":format!("{e:?}")}),
                            };
                            let intersection=bevy_rapier3d::parry::query::intersection_test(&pose_of(&pose),collider.raw.as_ref(),other.position(),other.shape());
                            serde_json::json!({"fraction":f,"translation":pose.translation.to_array(),"rotation":pose.rotation.to_array(),"exact_contact":value,"intersection":format!("{intersection:?}")})
                        }).collect();
                    failures.push(serde_json::json!({"segment":index,"from":a.translation.to_array(),"to":b.translation.to_array(),"nonlinear_hit":format!("{hit:?}"),"collider":collider_metadata(&ctx,entity),"linear_same_shape_filter":linear,"exact_same_collider_samples":samples}));
                }
            }
            // Safety negative: the same full body and unchanged filter must
            // still detect a real downward crossing of the resident Ground.
            let start = &path[0];
            let (ground_entity, ground_hit) = ctx
                .cast_shape(
                    start.translation,
                    start.rotation,
                    -Vec3::Y,
                    collider.raw.as_ref(),
                    ShapeCastOptions {
                        max_time_of_impact: 1.,
                        stop_at_penetration: true,
                        ..default()
                    },
                    filter,
                )
                .expect("same linear query/filter must retain a real Ground crossing");
            assert!(
                app.world()
                    .get::<crate::world::Ground>(ground_entity)
                    .is_some()
            );
            assert!(ground_hit.time_of_impact > 0. && ground_hit.time_of_impact < 1.);
            reports.push(serde_json::json!({"speed":speed,"expected_segments":expected_segments,
                    "nonlinear_queries":nonlinear_queries,"linear_queries":linear_queries,
                    "ground_colliders_retained":ground_colliders,"nonlinear_hits":nonlinear_hits,
                    "linear_hits":linear_hits,"failures_max3":failures,"linear_failures_max3":linear_failures,
                    "real_ground_linear_control":{"collider":collider_metadata(&ctx,ground_entity),"hit":format!("{ground_hit:?}")}}));
            assert_eq!(nonlinear_queries, expected_segments);
            assert_eq!(linear_queries, expected_segments);
        }
        std::fs::write(
            std::env::temp_dir().join("epic01-near-bike-ground-sweep-diagnosis.json"),
            serde_json::to_vec_pretty(&reports).unwrap(),
        )
        .unwrap();
        assert_eq!(reports.len(), 2, "both60/120km/h paths must execute");
        for report in &reports {
            assert_eq!(report["nonlinear_hits"], 0, "{report}");
            assert_eq!(report["linear_hits"], 0, "{report}");
        }
    }
    #[test]
    fn unchanged_rotation_preflight_keeps_real_ground_and_wall_blockers() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = crate::world_gen::hills::bridge::fleet_collision_test_scene();
        for mut config in app
            .world_mut()
            .query::<&mut RapierConfiguration>()
            .iter_mut(app.world_mut())
        {
            config.simulation_mode = SimulationMode::CollisionOnly;
        }
        app.insert_resource(VehiclePhysicsAdapter::Dynamic)
            .init_resource::<crate::vehicle::Tuning>();
        let (p, q) = app
            .world()
            .resource::<crate::track::Track>()
            .sample_route(0, 1200., 0.);
        let owner = app
            .world_mut()
            .spawn((
                Rider::new(0),
                Transform::from_translation(p).with_rotation(q),
            ))
            .id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        let _ = isolate_actors(app.world_mut(), owner);
        let wall_center = p + Vec3::new(20., 10., 0.);
        let wall = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                Collider::cuboid(0.5, 3., 3.),
                Transform::from_translation(wall_center),
            ))
            .id();
        for _ in 0..3 {
            app.update();
        }
        let shape = app.world().get::<Collider>(owner).unwrap().clone();
        let mut params = bevy::ecs::system::SystemState::<(
            ReadRapierContext,
            Query<(), With<crate::world::Ground>>,
        )>::new(app.world_mut());
        let (read, ground) = params.get(app.world()).unwrap();
        let context = read.single().unwrap();
        let is_ground =
            |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
        let a = Transform::from_translation(p + Vec3::Y * 10.).with_rotation(q);
        let b = Transform::from_translation(p - Vec3::Y * 10.).with_rotation(q);
        assert_eq!(motion(&a, &b).angular_velocity, Vec3::ZERO);
        let hit = preflight_sweep(
            &context,
            &a,
            &b,
            shape.raw.as_ref(),
            QueryFilter::default()
                .exclude_sensors()
                .predicate(&is_ground),
        )
        .expect("unchanged full body must hit the real Hills Ground");
        assert!(ground.contains(hit.0));
        let a = Transform::from_translation(wall_center - Vec3::X * 5.).with_rotation(q);
        let b = Transform::from_translation(wall_center + Vec3::X * 5.).with_rotation(q);
        let only_wall = |e: Entity, _: &bevy_rapier3d::rapier::geometry::Collider| e == wall;
        let hit = preflight_sweep(
            &context,
            &a,
            &b,
            shape.raw.as_ref(),
            QueryFilter::default()
                .exclude_sensors()
                .predicate(&only_wall),
        )
        .expect("unchanged full body must hit a real fixed wall");
        assert_eq!(hit.0, wall);
        let mut rotating = b;
        rotating.rotation = q * Quat::from_rotation_y(0.1);
        assert_ne!(motion(&a, &rotating).angular_velocity, Vec3::ZERO);
    }
    fn test_art() -> crate::world::Art {
        crate::world::Art {
            props: None,
            models: None,
            cube: Handle::default(),
            sphere: Handle::default(),
            wheel: Handle::default(),
            dark: Handle::default(),
            metal: Handle::default(),
            white: Handle::default(),
            colors: vec![Handle::default(); 15],
            helmets: vec![Handle::default(); 15],
            bike_colors: vec![Handle::default(); 15],
        }
    }
    #[test]
    fn legacy_walking_spawn_and_actual_patrol_keep_the_previous_height_rule() {
        use bevy::ecs::system::RunSystemOnce;
        for source in [
            include_str!("../../content/tracks/valley.json"),
            include_str!("../../content/tracks/city5300.json"),
        ] {
            let track = crate::track::Track::from_json(source).unwrap();
            let (mut p, q) = track.sample_route(0, 200., 9.);
            p.y += 5.;
            let mut app = App::new();
            app.insert_resource(track)
                .insert_resource(test_art())
                .insert_resource(Race {
                    phase: Phase::Racing,
                    elapsed: 0.25,
                    ..default()
                });
            let mut parameters = bevy::ecs::system::SystemState::<(
                Commands,
                Res<crate::world::Art>,
                Res<crate::track::Track>,
            )>::new(app.world_mut());
            let target = {
                let (mut commands, art, track) = parameters.get_mut(app.world_mut()).unwrap();
                crate::environment::spawn_grounded_pedestrian_patrol(
                    &mut commands,
                    &art,
                    &track,
                    p,
                    q,
                    1.,
                    12.,
                )
            };
            parameters.apply(app.world_mut());
            assert_eq!(
                app.world().get::<Transform>(target).unwrap().translation,
                p,
                "non-Hills authored initial position must remain exact"
            );
            app.world_mut()
                .run_system_once(crate::environment::patrol)
                .unwrap();
            let actual = app.world().get::<Transform>(target).unwrap().translation;
            let track = app.world().resource::<crate::track::Track>();
            assert_eq!(
                actual.y,
                track.terrain_height(actual.x, actual.z)
                    + if track.earthworks.is_some() {
                        0.04
                    } else {
                        0.2
                    }
            );
        }
    }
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
