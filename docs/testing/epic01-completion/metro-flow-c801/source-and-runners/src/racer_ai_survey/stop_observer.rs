//! Opt-in, bounded, postphysics observation. Never feeds queries to a controller.
use super::*;
use std::collections::BTreeMap;

#[derive(Resource, Default, serde::Serialize)]
pub(super) struct Capture {
    records: Vec<serde_json::Value>,
    details: Vec<serde_json::Value>,
    samples_by_racer: BTreeMap<usize, usize>,
    details_by_racer: BTreeMap<usize, usize>,
    last_detail_tick: BTreeMap<usize, u64>,
    last_sample_tick: BTreeMap<usize, u64>,
    route_sweep_calls: u64,
    direct_sweep_calls: u64,
    endpoint_overlap_calls: u64,
    body_overlap_calls: u64,
}
impl Capture {
    pub(super) fn report(&self) -> serde_json::Value {
        serde_json::json!({"version":1,"first_sample":"first qualifying postphysics fixed tick","subsequent_sample_stride_fixed_ticks":30,"maximum_samples_per_racer":120,
            "detail_minimum_gap_fixed_ticks":300,"maximum_details_per_racer":3,
            "selection":"Metro rider7 station7870..7930, rider4 station9350..9410, rider0 route1 station6030..6100; Riding and recorded plan.speed exactly0",
            "production_sources":["src/game/driving.rs escape endpoint adapter","src/game.rs rival_escape_goal/ai_free_bounds","crates/rr_core/src/escape.rs route"],
            "geometry":"same ball1.1, terrain+0.85, ahead22/corridor-bound candidates clamped65; default escape filter includes sensors, excludes owner and owned rig/ground using production predicates; bound to wrapper source-file hash manifest",
            "observer_query_counts":{"route_sweeps":self.route_sweep_calls,"direct_sweeps":self.direct_sweep_calls,"endpoint_overlaps":self.endpoint_overlap_calls,"body_overlaps":self.body_overlap_calls},
            "records":self.records,"details":self.details,"samples_by_racer":self.samples_by_racer,"details_by_racer":self.details_by_racer,
            "limits":"Postphysics observation only. No trace_ai activation, policy/control/state mutation or decision casts. Recomputed endpoint/search queries are not the original predrive decision. Debug memory capped4096 bytes; descriptions max8 ancestors/max4 blockers; route preview first8 points. Functional diagnosis, no performance or collider-causality claim from appearance."})
    }
}
pub(super) fn install(app: &mut App) {
    app.init_resource::<Capture>()
        .add_systems(FixedPostUpdate, observe);
}
fn selected(id: usize, route: usize, progress: f32) -> bool {
    // Diagnostic selection only, based on the explicitly reported stops.
    (id == 7 && (7870. ..=7930.).contains(&progress))
        || (id == 4 && (9350. ..=9410.).contains(&progress))
        || (id == 0 && route == 1 && (6030. ..=6100.).contains(&progress))
}
fn backend_state(
    context: &RapierContext<'_>,
    entity: Entity,
    road: Option<Vec3>,
) -> serde_json::Value {
    let handle = context
        .rigidbody_set
        .entity2body()
        .get(&entity)
        .copied()
        .or_else(|| {
            context
                .colliders
                .entity2collider()
                .get(&entity)
                .and_then(|h| context.colliders.colliders.get(*h))
                .and_then(|c| c.parent())
        });
    let Some(body) = handle.and_then(|h| context.rigidbody_set.bodies.get(h)) else {
        return serde_json::Value::Null;
    };
    let linear = body.linvel().to_array();
    let rotation = body.rotation().to_array();
    let forward = Quat::from_array(rotation) * Vec3::Z;
    serde_json::json!({"position":body.translation().to_array(),"rotation_xyzw":rotation,
        "linear_velocity":linear,"angular_velocity":body.angvel().to_array(),
        "road_signed_speed":road.map(|f|Vec3::from_array(linear).dot(f)),
        "body_forward_signed_speed":Vec3::from_array(linear).dot(forward),
        "body_type":format!("{:?}",body.body_type())})
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe(
    mut capture: ResMut<Capture>,
    race: Res<Race>,
    clock: Res<crate::runtime::SimulationClock>,
    track: Res<Track>,
    riders: Query<(
        Entity,
        &Rider,
        &Recovery,
        &Transform,
        Option<&Collider>,
        Option<&crate::vehicle::BikeState>,
    )>,
    context: ReadRapierContext,
    ground: Query<(), With<world::Ground>>,
    owned: Query<&recovery::OwnedBody>,
    metadata: Query<(
        Option<&Name>,
        Option<&crate::online::TrafficId>,
        Option<&recovery::OwnedBody>,
        Has<world::Ground>,
        Option<&ChildOf>,
        Option<&Collider>,
        Option<&Transform>,
        Option<&GlobalTransform>,
        Option<&Traffic>,
    )>,
) {
    if race.phase != Phase::Racing {
        return;
    }
    let Ok(ctx) = context.single() else {
        return;
    };
    let describe = |entity: Entity| {
        let mut chain = Vec::new();
        let mut current = Some(entity);
        for _ in 0..8 {
            let Some(entity) = current else {
                break;
            };
            let Ok((name, traffic_id, owner, is_ground, parent, collider, local, global, traffic)) =
                metadata.get(entity)
            else {
                break;
            };
            chain.push(serde_json::json!({"entity":format!("{entity:?}"),"name":name.map(Name::as_str),
                "traffic_id":traffic_id.map(|id|id.0),"owned_by":owner.map(|part|format!("{:?}",part.owner)),"world_ground":is_ground,
                "backend":backend_state(&ctx,entity,traffic.map(|car|track.sample_route(car.route,car.progress,car.lane).1*Vec3::Z)),
                "traffic":traffic.map(|car|serde_json::json!({"route":car.route,"progress":car.progress,"lane":car.lane,"reported_speed":car.speed})),
                "is_sensor":ctx.colliders.entity2collider().get(&entity).and_then(|handle|ctx.colliders.colliders.get(*handle)).map(|collider|collider.is_sensor()),
                "backend_world_aabb":ctx.colliders.entity2collider().get(&entity).and_then(|handle|ctx.colliders.colliders.get(*handle)).map(|collider|format!("{:?}",collider.compute_aabb())),
                "shape_type":collider.map(|collider|format!("{:?}",collider.raw.shape_type())),
                "shape_local_bounds":collider.map(|collider|{let(a,b)=recovery::collider_bounds(&Transform::IDENTITY,collider);[a.to_array(),b.to_array()]}),
                "ecs_translation":local.map(|pose|pose.translation.to_array()),"ecs_rotation_xyzw":local.map(|pose|pose.rotation.to_array()),
                "global_translation":global.map(|pose|pose.translation().to_array())}));
            current = parent.map(|parent| parent.parent());
        }
        chain
    };
    for (entity, rider, recovery, pose, shape, bike) in &riders {
        if !selected(rider.id, rider.route, rider.progress)
            || recovery.stage != RecoveryStage::Riding
            || !rider.ai_plan.is_some_and(|plan| plan.speed == 0.)
            || capture
                .samples_by_racer
                .get(&rider.id)
                .copied()
                .unwrap_or(0)
                >= 120
        {
            continue;
        }
        let first_sample = !capture.last_sample_tick.contains_key(&rider.id);
        if capture
            .last_sample_tick
            .get(&rider.id)
            .is_some_and(|tick| clock.ticks.saturating_sub(*tick) < 30)
        {
            continue;
        }
        capture.last_sample_tick.insert(rider.id, clock.ticks);
        let road = track
            .sample_route(rider.route, rider.progress, rider.lane)
            .1
            * Vec3::Z;
        // Memory already derives Debug. This is read-only and capped; no new core accessor/policy.
        let mut memory = format!("{:?}", rider.ai_escape);
        let memory_truncated = memory.len() > 4096;
        if memory_truncated {
            let mut end = 4096;
            while !memory.is_char_boundary(end) {
                end -= 1;
            }
            memory.truncate(end);
        }
        capture.records.push(serde_json::json!({"tick":clock.ticks,"first_qualifying_sample":first_sample,"race_seconds":race.elapsed,"id":rider.id,"route":rider.route,
            "progress":rider.progress,"lane":rider.lane,"speed":rider.speed,"health":rider.health,"recovery":format!("{:?}",recovery.stage),
            "backend":backend_state(&ctx,entity,Some(road)),"ecs_translation":pose.translation.to_array(),"ecs_rotation_xyzw":pose.rotation.to_array(),
            "reported_motion":rider.motion_velocity.to_array(),"control":format!("{:?}",rider.drive_intent),
            "plan":rider.ai_plan.map(|plan|serde_json::json!({"lane":plan.lane,"speed":plan.speed,"avoiding":plan.avoiding})),
            "filtered_lane":rider.ai_drive.lane,"ai_drive_reverse":rider.ai_drive.reversing(),"steering_force":rider.steering.force,"side_velocity":rider.side_velocity,
            "escape_active":rider.ai_escape.active(),"escape_reverse":rider.ai_escape.reverse,"escape_heading":rider.ai_escape.heading,"escape_goal":rider.ai_escape.current_goal(),
            "escape_memory_debug":memory,"escape_memory_debug_truncated":memory_truncated,"static_guard_until":rider.ai_static_guard_until,
            "bike":bike.map(|bike|serde_json::json!({"grounded":bike.grounded,"grip_force":bike.grip_force,"applied_tire_force":bike.applied_tire_force.to_array(),"slip":bike.slip,"slip_angle":bike.slip_angle,"surface_mu":bike.surface_mu,"yaw_rate":bike.yaw_rate})),
            "semantics":"passive FixedPostUpdate after authoritative fixed physics/readback; not predrive state or renderer pose"}));
        *capture.samples_by_racer.entry(rider.id).or_default() += 1;
        let details = capture
            .details_by_racer
            .get(&rider.id)
            .copied()
            .unwrap_or(0);
        if details >= 3
            || capture
                .last_detail_tick
                .get(&rider.id)
                .is_some_and(|tick| clock.ticks.saturating_sub(*tick) < 300)
        {
            continue;
        }
        let predicate = |other, _: &bevy_rapier3d::rapier::geometry::Collider| {
            !ground.contains(other) && !owned.get(other).is_ok_and(|part| part.owner == entity)
        };
        let endpoint_filter = QueryFilter::default()
            .exclude_rigid_body(entity)
            .predicate(&predicate);
        let height = |point: Vec2| {
            Vec3::new(
                point.x,
                track.terrain_height(point.x, point.y) + 0.85,
                point.y,
            )
        };
        let position = pose.translation.xz();
        let ahead = (rider.progress + 22.).min(track.length);
        let bounds = ai_free_bounds(&track, rider.route, ahead);
        let goals = [
            rival_escape_goal(
                &track,
                rider.route,
                rider.progress,
                rider.lane,
                rider.ai_plan.map_or(0., |plan| plan.lane),
            ),
            track.sample_route(rider.route, ahead, bounds.0).0,
            track.sample_route(rider.route, ahead, bounds.1).0,
        ]
        .map(|goal| position + (goal.xz() - position).clamp_length_max(65.));
        let route_sweep_count = std::cell::Cell::new(0_u64);
        let candidates:Vec<_>=goals.into_iter().enumerate().map(|(index,goal)|{
            let mut blockers=Vec::new();ctx.intersect_shape(height(goal),Quat::IDENTITY,&Collider::ball(1.1),endpoint_filter,|other,_|{blockers.push(describe(other));blockers.len()<4});
            let delta=height(goal)-height(position);let direct=ctx.cast_shape(height(position),Quat::IDENTITY,delta.normalize_or_zero(),Collider::ball(1.1).raw.as_ref(),ShapeCastOptions{max_time_of_impact:delta.length(),stop_at_penetration:false,..default()},endpoint_filter);
            let before=route_sweep_count.get();let route=rr_core::escape::route(position.to_array(),goal.to_array(),|from,to|{route_sweep_count.set(route_sweep_count.get()+1);let from=height(Vec2::from_array(from));let delta=height(Vec2::from_array(to))-from;ctx.cast_shape(from,Quat::IDENTITY,delta.normalize_or_zero(),Collider::ball(1.1).raw.as_ref(),ShapeCastOptions{max_time_of_impact:delta.length(),stop_at_penetration:false,..default()},endpoint_filter).is_none()});
            serde_json::json!({"index":index,"observer_route_sweep_calls":route_sweep_count.get()-before,"goal":goal.to_array(),"endpoint_blockers_max4":blockers,"direct_sweep_blocker":direct.map(|(entity,hit)|serde_json::json!({"entity":describe(entity),"toi":hit.time_of_impact})),"route_available":route.is_some(),"route_points":route.as_ref().map(Vec::len),"route_first8":route.as_ref().map(|path|path.iter().take(8).copied().collect::<Vec<_>>())})
        }).collect();
        capture.route_sweep_calls += route_sweep_count.get();
        capture.direct_sweep_calls += 3;
        capture.endpoint_overlap_calls += 3;
        if shape.is_some() {
            capture.body_overlap_calls += 1;
        }
        let mut overlaps = Vec::new();
        if let Some(shape) = shape {
            ctx.intersect_shape(
                pose.translation,
                pose.rotation,
                shape.raw.as_ref(),
                endpoint_filter.exclude_sensors(),
                |other, _| {
                    overlaps.push(describe(other));
                    overlaps.len() < 4
                },
            );
        }
        let contacts: Vec<_> = ctx
            .contact_pairs_with(entity)
            .filter(|pair| pair.has_any_active_contact())
            .filter_map(|pair| {
                let other = if pair.collider1() == Some(entity) {
                    pair.collider2()
                } else {
                    pair.collider1()
                }?;
                if !predicate(
                    other,
                    ctx.colliders
                        .colliders
                        .get(*ctx.colliders.entity2collider().get(&other)?)?,
                ) {
                    return None;
                }
                Some(serde_json::json!({"other":describe(other),"active":true}))
            })
            .take(4)
            .collect();
        capture.details.push(serde_json::json!({"tick":clock.ticks,"id":rider.id,"candidates":candidates,"actual_body_overlaps_max4":overlaps,"actual_active_contacts_max4":contacts,"semantics":"postphysics passive re-evaluation, default production escape filter including sensors; body overlap probe excludes sensors. Never fed to planner; not a predrive decision receipt."}));
        *capture.details_by_racer.entry(rider.id).or_default() += 1;
        capture.last_detail_tick.insert(rider.id, clock.ticks);
    }
}
