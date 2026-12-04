//! Controlled original-animal native pilot. Source-only until a runner executes
//! it. One player initial state; production animals/contact/cleanup thereafter.
//! No injected collision/NpcHit, target writes, foreign retirement, or speed loop.
use crate::{
    game::{ChaseCamera, Phase, Race, Rider},
    npc::Npc,
    recovery::{BodyKind, OwnedBody, Recovery, RecoveryStage, SweptContact},
    runtime::{AppScreen, SimulationClock},
    track::Track,
    vehicle::{BikeState, VehiclePhysicsAdapter},
    world_gen::hills::{mounted, wildlife},
};
use bevy::{
    ecs::message::MessageCursor,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    window::PrimaryWindow,
    world_serialization::{WorldInstance, WorldInstanceSpawner},
};
use bevy_rapier3d::prelude::*;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf, time::Instant};

mod cow_gait;
mod cow_motion;
mod fall_render_witness;
mod legal_yield;
mod phase_bindings;
mod yield_probe;

const MAX_TICKS: u64 = 40 * 60;
const WALL_SECONDS: f32 = 180.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Species {
    Mount,
    Cow,
}
#[derive(Clone, Copy, Debug)]
struct Case {
    species: Species,
    speed: f32,
    near: bool,
}
fn parse_case(name: &str) -> Result<Case, String> {
    let parts: Vec<_> = name.split('-').collect();
    if parts.len() != 3 || parts[0] != "animal" {
        return Err(format!("unknown exact animal case {name}"));
    }
    let species = match parts[1] {
        "mount" => Species::Mount,
        "cow" => Species::Cow,
        _ => return Err(format!("unknown animal species {name}")),
    };
    let (speed, near) = match parts[2] {
        "hit60" => (60. / 3.6, false),
        "hit120" => (120. / 3.6, false),
        "near60" => (60. / 3.6, true),
        "near120" => (120. / 3.6, true),
        _ => return Err(format!("unknown exact animal speed/mode {name}")),
    };
    Ok(Case {
        species,
        speed,
        near,
    })
}
fn pilot_supported(case: Case) -> bool {
    [60.0_f32 / 3.6, 120.0_f32 / 3.6]
        .iter()
        .any(|speed| case.speed.to_bits() == speed.to_bits())
}
fn source_name(species: Species) -> &'static str {
    match species {
        Species::Mount => "Hills mounted cowboy 5",
        Species::Cow => "Hills crossing cattle herd 0 member 12",
    }
}
#[derive(Resource)]
struct Trial {
    wall: Instant,
    out: PathBuf,
    name: String,
    case: Result<Case, String>,
    owner: Option<Entity>,
    target: Option<Entity>,
    start: Option<u64>,
    ready_frames: u8,
    setup: Value,
    preflight: Vec<Value>,
    errors: Vec<String>,
    done: bool,
    collision_cursor: MessageCursor<CollisionEvent>,
    sweep_cursor: MessageCursor<SweptContact>,
    previous: Option<(Transform, Transform, Vec3, Vec3)>,
    original_shapes: Option<(Collider, Collider)>,
    previous_backend_probe: Option<BackendProbeFrame>,
    near_was_behind: bool,
    near_pass_tick: Option<u64>,
    near_closest_requested: bool,
    near_clearance_lower: f32,
    near_clearance_upper: f32,
    near_interval_count: usize,
    near_pair_hit_intervals: usize,
    near_closest: Value,
    pass_axis: Vec3,
    pass_origin: Vec3,
    brake_pressed_tick: Option<u64>,
    brake_released_tick: Option<u64>,
    brake_actual_tick: Option<u64>,
    near_stopped_tick: Option<u64>,
    brake_policy: Vec<Value>,
    backend_approach: Vec<Value>,
    carry_samples: Vec<Value>,
    pre_response_confirmed_probe_hits: usize,
    canonical_active_pair_probe_hits: usize,
    independent_probe_hits: usize,
    postsolver_probe_intervals: usize,
    live_static_checks: usize,
    live_geometry: Vec<Value>,
    original_target_colliders: usize,
    initial_target_visibility: Option<Visibility>,
    restored_root_valid: bool,
    last_active: bool,
    contact_tick: Option<u64>,
    knockdown_tick: Option<u64>,
    restored_tick: Option<u64>,
    rider_fell: bool,
    rider_recovered: bool,
    saved_animal: BTreeSet<Entity>,
    saved_cowboy: BTreeSet<Entity>,
    cleanup_clear: bool,
    events: Vec<Value>,
    samples: Vec<Value>,
    batches: Vec<Value>,
    foreign: Vec<Value>,
    finite: bool,
    input: Value,
    input_pressed: bool,
    input_released: bool,
    shot_queue: Vec<String>,
    pending: Option<(Entity, PathBuf, u64, u32, u32)>,
    captures: Vec<Value>,
    capture_requests: Vec<Value>,
    pending_ready: bool,
    pending_wall: Option<Instant>,
    acknowledgement: Option<(u64, u32, u32)>,
    capture_wait: Option<Instant>,
}
pub(crate) fn install(app: &mut App) {
    super::query_warmup::install(app);
    cow_motion::install(app);
    fall_render_witness::install(app);
    cow_gait::install(app);
    let name = std::env::var("ROADDASH_NATIVE_ACCEPTANCE").expect("explicit animal case");
    let case = parse_case(&name);
    let out = std::env::var_os("ROADDASH_ANIMAL_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "output/testing/animal-pilot-{}",
                std::process::id()
            ))
        });
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p).expect("animal output parent");
    }
    std::fs::create_dir(&out).expect("fresh animal output directory required");
    // Explicit existing adapter selection, matching human contact verification.
    // No suspension, force, mass, collision, rig or recovery coefficient changes.
    app.insert_resource(VehiclePhysicsAdapter::Dynamic)
        .insert_resource(bevy::winit::WinitSettings::continuous())
        .insert_resource(Trial {
            wall: Instant::now(),
            out,
            name,
            case,
            owner: None,
            target: None,
            start: None,
            ready_frames: 0,
            setup: Value::Null,
            preflight: vec![],
            errors: vec![],
            done: false,
            collision_cursor: default(),
            sweep_cursor: default(),
            previous: None,
            original_shapes: None,
            previous_backend_probe: None,
            near_was_behind: false,
            near_pass_tick: None,
            near_closest_requested: false,
            near_clearance_lower: f32::INFINITY,
            near_clearance_upper: f32::INFINITY,
            near_interval_count: 0,
            near_pair_hit_intervals: 0,
            near_closest: Value::Null,
            pass_axis: Vec3::Z,
            pass_origin: Vec3::ZERO,
            brake_pressed_tick: None,
            brake_released_tick: None,
            brake_actual_tick: None,
            near_stopped_tick: None,
            brake_policy: Vec::new(),
            backend_approach: Vec::new(),
            carry_samples: Vec::new(),
            pre_response_confirmed_probe_hits: 0,
            canonical_active_pair_probe_hits: 0,
            independent_probe_hits: 0,
            postsolver_probe_intervals: 0,
            live_static_checks: 0,
            live_geometry: vec![],
            original_target_colliders: 0,
            initial_target_visibility: None,
            restored_root_valid: false,
            last_active: true,
            contact_tick: None,
            knockdown_tick: None,
            restored_tick: None,
            rider_fell: false,
            rider_recovered: false,
            saved_animal: BTreeSet::new(),
            saved_cowboy: BTreeSet::new(),
            cleanup_clear: false,
            events: vec![],
            samples: vec![],
            batches: vec![],
            foreign: vec![],
            finite: true,
            input: Value::Null,
            input_pressed: false,
            input_released: false,
            shot_queue: vec![],
            pending: None,
            captures: vec![],
            capture_requests: vec![],
            pending_ready: true,
            pending_wall: None,
            acknowledgement: None,
            capture_wait: None,
        })
        .add_systems(Update, review.after(crate::ui::update_ui))
        .add_systems(FixedPostUpdate, (observe, yield_probe::observe).chain())
        .add_systems(
            FixedUpdate,
            legal_yield::pre_force
                .after(crate::crash_behavior::stagger)
                .before(crate::vehicle::forces),
        )
        .add_systems(
            FixedUpdate,
            observe_near_pre_force
                .after(crate::game::DriveSet::Complete)
                .after(crate::crash_behavior::stagger)
                .before(crate::vehicle::forces),
        )
        .add_systems(
            PostUpdate,
            camera
                .after(crate::game::camera)
                .before(crate::game::camera_occlusion)
                .before(crate::world_gen::hills::atmosphere::reset)
                .before(crate::world_gen::hills::wildlife::animate)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Last, (cow_motion::observe, capture_review).chain());
}
fn pose(t: &Transform) -> bevy_rapier3d::rapier::math::Pose {
    bevy_rapier3d::rapier::math::Pose::from_parts(t.translation, t.rotation)
}
fn pose_json(t: &Transform) -> Value {
    json!({"position":t.translation.to_array(),"rotation":t.rotation.to_array()})
}
fn forecast(world: &World, target: Entity, seconds: f32) -> Result<Transform, String> {
    let track = world.resource::<Track>();
    if let Some(m) = world.get::<mounted::Mounted>(target) {
        return mounted::pose_with_support(track, m.index, m.phase_time(seconds), m.support())
            .map_err(|error| format!("mounted production support forecast {error:?}"));
    }
    let p = world
        .get::<crate::environment::Patrol>(target)
        .ok_or("original cow Patrol missing")?;
    let phase = (seconds * p.speed / p.extent + p.phase).rem_euclid(4.);
    let fraction = if phase < 2. { phase - 1. } else { 3. - phase };
    let mut point = p.center + p.axis * fraction * p.extent;
    point.y = world
        .get::<wildlife::CrossingGround>(target)
        .ok_or("original cow support cache missing")?
        .at(fraction)
        + 0.015;
    Ok(
        Transform::from_translation(point).with_rotation(wildlife::cattle_heading(
            p.axis * if phase < 2. { 1. } else { -1. },
        )),
    )
}
fn global_ready(world: &mut World) -> bool {
    let mut roots = world.query::<(&WorldAssetRoot, Option<&WorldInstance>)>();
    let Some(server) = world.get_resource::<AssetServer>() else {
        return false;
    };
    let spawner = world.get_resource::<WorldInstanceSpawner>();
    roots.iter(world).all(|(asset, instance)| {
        server.is_loaded_with_dependencies(asset.id())
            && instance.is_some_and(|i| spawner.is_some_and(|p| p.instance_is_ready(**i)))
    }) && world
        .get_resource::<crate::material_detail::Queue>()
        .is_some_and(|q| q.settled())
        && world
            .get_resource::<crate::tangent_detail::Queue>()
            .is_some_and(|q| q.settled())
        && world
            .get_resource::<crate::world_gen::metropolis::facades::Kit>()
            .is_none_or(|q| q.ready())
        && world
            .get_resource::<crate::world_gen::architecture::identity::Identity>()
            .is_none_or(|q| q.ready())
        && world
            .get_resource::<crate::world_gen::architecture::render::Streaming>()
            .is_none_or(|q| q.ready(server))
        && world
            .get_resource::<crate::world_gen::city::visuals::ModelCatalog>()
            .is_none_or(|q| q.ready(server))
}
fn drawable(world: &World, roots: &[Entity]) -> bool {
    let mut stack = roots.to_vec();
    let mut seen = BTreeSet::new();
    let mut count = 0;
    let mut visible = 0;
    while let Some(e) = stack.pop() {
        if !seen.insert(e) {
            continue;
        }
        if seen.len() > 4096 {
            return false;
        }
        if let Some(leased) = crate::props::leased_cow_skin_root(world, e) {
            stack.push(leased);
        }
        if let Some(c) = world.get::<Children>(e) {
            stack.extend(c.iter());
        }
        if let Some(mesh) = world.get::<Mesh3d>(e) {
            count += 1;
            let loaded = world
                .get_resource::<Assets<Mesh>>()
                .is_some_and(|m| m.contains(mesh.0.id()))
                || world
                    .get_resource::<AssetServer>()
                    .is_some_and(|s| s.is_loaded_with_dependencies(mesh.0.id()));
            let material = world
                .get::<MeshMaterial3d<StandardMaterial>>(e)
                .is_some_and(|h| {
                    world
                        .get_resource::<Assets<StandardMaterial>>()
                        .is_some_and(|m| m.contains(h.0.id()))
                });
            if !loaded || !material {
                return false;
            }
            visible += usize::from(
                world.get::<ViewVisibility>(e).is_some_and(|v| v.get())
                    && world.get::<InheritedVisibility>(e).is_some_and(|v| v.get()),
            );
        }
    }
    count > 0 && visible > 0
}
/// Query-only aggregate of every actual non-sensor collider bound to a root.
/// Child animation is also inspected live; forecast keeps initial relative limb
/// transforms and is never described as full animated-hoof acceptance.
fn flatten_query_shape(
    shape: &bevy_rapier3d::parry::shape::SharedShape,
    translation: Vec3,
    rotation: Quat,
    path: &mut Vec<usize>,
    leaves: &mut Vec<(Vec3, Quat, Collider)>,
    provenance: &mut Vec<Value>,
) -> Result<(), String> {
    if !translation.is_finite() || !rotation.is_finite() || !rotation.is_normalized() {
        return Err(format!(
            "invalid original compound pose at path {path:?}: {translation:?}/{rotation:?}"
        ));
    }
    if path.len() > 64 {
        return Err("original compound nesting exceeds bounded query traversal".into());
    }
    if let Some(compound) = shape.as_compound() {
        if compound.shapes().is_empty() {
            return Err(format!("empty original compound at path {path:?}"));
        }
        for (index, (child_pose, child)) in compound.shapes().iter().enumerate() {
            // Exact root-relative parent pose times the original child pose.
            // SharedShape clones retain each leaf; no hull/box approximation.
            let child_translation = translation + rotation * child_pose.translation;
            let child_rotation = rotation * child_pose.rotation;
            path.push(index);
            let result = flatten_query_shape(
                child,
                child_translation,
                child_rotation,
                path,
                leaves,
                provenance,
            );
            path.pop();
            result?;
        }
    } else if shape.as_composite_shape().is_some() {
        return Err(format!(
            "unsupported noncompound composite {:?} at original path {path:?}",
            shape.shape_type()
        ));
    } else {
        leaves.push((translation, rotation, Collider::from(shape.clone())));
        provenance.push(json!({"source_compound_child_path":path,"original_leaf_shape_type":format!("{:?}",shape.shape_type()),
            "root_relative_translation":translation.to_array(),"root_relative_rotation":rotation.to_array()}));
    }
    Ok(())
}

fn aggregate(world: &mut World, root: Entity) -> Result<(Collider, Vec<Value>), String> {
    let origin = *world
        .get::<Transform>(root)
        .ok_or("original root pose missing")?;
    let mut params = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = params
        .get(world)
        .map_err(|e| format!("aggregate context: {e}"))?;
    let ctx = read
        .single()
        .map_err(|_| "aggregate backend context missing")?;
    let mut shapes = vec![];
    let mut rows = vec![];
    for (e, handle) in ctx.colliders.entity2collider() {
        let owner = ctx
            .colliders
            .collider_parent(ctx.rigidbody_set, *e)
            .unwrap_or(*e);
        if owner != root {
            continue;
        }
        let c = ctx
            .colliders
            .colliders
            .get(*handle)
            .ok_or("selected backend collider missing")?;
        if c.is_sensor() {
            continue;
        }
        let p = origin.rotation.inverse() * (c.translation() - origin.translation);
        let q = origin.rotation.inverse() * c.rotation();
        let mut provenance = Vec::new();
        flatten_query_shape(
            c.shared_shape(),
            p,
            q,
            &mut Vec::new(),
            &mut shapes,
            &mut provenance,
        )
        .map_err(|error| format!("root {root:?}, backend collider {e:?}/{handle:?}: {error}"))?;
        // One row per original backend collider, independent of leaf count.
        // Cleanup/restore identity compares these same original entities.
        rows.push(json!({"entity":e.to_bits(),"root":root.to_bits(),"backend_collider_handle":format!("{handle:?}"),
            "shape_type":format!("{:?}",c.shape().shape_type()),"flattened_leaf_count":provenance.len(),"original_leaf_provenance":provenance,
            "local_translation":p.to_array(),"local_rotation":q.to_array(),"backend_translation":c.translation().to_array()}));
    }
    if shapes.is_empty() {
        return Err("selected original root has no enabled backend colliders".into());
    }
    Ok((Collider::compound(shapes), rows))
}
fn sweep(
    ctx: &RapierContext<'_>,
    a: &Transform,
    b: &Transform,
    shape: &Collider,
    filter: QueryFilter<'_>,
) -> Option<(Entity, bevy_rapier3d::geometry::ShapeCastHit)> {
    if a.rotation == b.rotation {
        ctx.cast_shape(
            a.translation,
            a.rotation,
            b.translation - a.translation,
            shape.raw.as_ref(),
            ShapeCastOptions {
                max_time_of_impact: 1.,
                stop_at_penetration: true,
                ..default()
            },
            filter,
        )
    } else {
        let mut rotation = b.rotation * a.rotation.inverse();
        if rotation.w < 0. {
            rotation = -rotation;
        }
        let motion = bevy_rapier3d::geometry::NonlinearMotion {
            translation: a.translation,
            rotation: a.rotation,
            local_center: Vec3::ZERO,
            linear_velocity: b.translation - a.translation,
            angular_velocity: rotation.to_scaled_axis(),
        };
        ctx.cast_shape_nonlinear(&motion, shape.raw.as_ref(), 0., 1., true, filter)
    }
}
fn blocker_metadata(world: &World, ctx: &RapierContext<'_>, entity: Entity) -> Value {
    let Some(handle) = ctx.colliders.entity2collider().get(&entity) else {
        return json!({"entity":entity.to_bits(),"backend":"missing"});
    };
    let Some(collider) = ctx.colliders.colliders.get(*handle) else {
        return json!({"entity":entity.to_bits(),"backend_handle":format!("{handle:?}"),"backend":"missing"});
    };
    let bounds = collider.compute_aabb();
    json!({"entity":entity.to_bits(),"entity_debug":format!("{entity:?}"),"name":world.get::<Name>(entity).map(Name::as_str),
        "backend_handle":format!("{handle:?}"),"rigid_body_entity":ctx.colliders.collider_parent(ctx.rigidbody_set,entity).map(Entity::to_bits),
        "body_type":collider.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).map(|b|format!("{:?}",b.body_type())),
        "bodyless":collider.parent().is_none(),"sensor":collider.is_sensor(),"shape_type":format!("{:?}",collider.shape().shape_type()),
        "backend_pose":{"translation":collider.translation().to_array(),"rotation":collider.rotation().to_array()},
        "ecs_local_pose":world.get::<Transform>(entity).map(pose_json),"aabb_min":bounds.mins.to_array(),"aabb_max":bounds.maxs.to_array(),
        "tags":{"ground":world.get::<crate::world::Ground>(entity).is_some(),"road_chunk":world.get::<crate::environment::RoadChunk>(entity).is_some(),
            "terrain":world.get::<crate::environment::Terrain>(entity).is_some(),"obstacle":world.get::<crate::world::Obstacle>(entity).is_some(),
            "rideable_step":world.get::<crate::vehicle::RideableStep>(entity).is_some()}})
}
/// Current typed identity only. Full Entity generations are never replaced by
/// an inferred index, name, allocation order or visual model.
fn foreign_actor_identity(
    world: &World,
    entity: Entity,
    collider: Entity,
    body_root: Option<Entity>,
) -> Value {
    let live = world.get_entity(entity).is_ok();
    let rider = world.get::<Rider>(entity);
    let traffic = world.get::<crate::game::Traffic>(entity);
    let npc = world.get::<Npc>(entity);
    let owned = world.get::<OwnedBody>(entity);
    let traffic_id = world.get::<crate::online::TrafficId>(entity).map(|id| id.0);
    let typed = rider.is_some()
        || traffic.is_some()
        || npc.is_some()
        || owned.is_some()
        || traffic_id.is_some()
        || world.get::<crate::environment::Cow>(entity).is_some()
        || world.get::<wildlife::CrossingCow>(entity).is_some();
    json!({"entity":entity.to_bits(),"entity_debug":format!("{entity:?}"),"exact_generation_live":live,
        "identity_status":if !live {"absent/stale ECS generation"}else if typed {"actual current typed components"}else{"current entity has no listed actor identity components"},
        "name":world.get::<Name>(entity).map(Name::as_str),
        "traffic_id":traffic_id,
        "traffic":traffic.map(|t|json!({"route":t.route,"progress":t.progress,"lane":t.lane,"signed_command_speed":t.speed})),
        "rider":rider.map(|r|json!({"id":r.id,"police":r.police,"speed":r.speed,"motion_velocity":r.motion_velocity.to_array(),"motion_velocity_finite":r.motion_velocity.is_finite(),
            "recovery_stage":world.get::<Recovery>(entity).map(|r|format!("{:?}",r.stage))})),
        "cow_marker":live.then(||world.get::<crate::environment::Cow>(entity).is_some()),
        "crossing_cow_marker":live.then(||world.get::<wildlife::CrossingCow>(entity).is_some()),
        "npc":npc.map(|n|json!({"kind":format!("{:?}",n.kind),"active":n.active(),"elapsed":n.elapsed,"parts_count":n.parts.len(),
            "retired_awaiting_clear":n.retired_awaiting_clear,"current_parts_contains_exact_collider":n.parts.contains(&collider),
            "current_parts_contains_exact_body_root":body_root.is_some_and(|root|n.parts.contains(&root))})),
        "owned_body":owned.map(|b|json!({"owner":b.owner.to_bits(),"owner_debug":format!("{:?}",b.owner),
            "owner_generation_live":world.get_entity(b.owner).is_ok(),"kind":match b.kind{BodyKind::Ragdoll=>"Ragdoll",BodyKind::Wreck=>"Wreck",BodyKind::Runner=>"Runner"}})),
        "collider_disabled":live.then(||world.get::<ColliderDisabled>(entity).is_some()),
        "body_disabled":live.then(||world.get::<RigidBodyDisabled>(entity).is_some())})
}

/// FixedPostUpdate metadata for this event tick, not an invented event-substep
/// witness or a pre-response velocity. Reads existing world/backend only.
fn foreign_collider_observation(world: &World, ctx: &RapierContext<'_>, entity: Entity) -> Value {
    let body_root = ctx.colliders.collider_parent(ctx.rigidbody_set, entity);
    let root = body_root.unwrap_or(entity);
    let resolved = world
        .get::<OwnedBody>(root)
        .map_or(root, |owned| owned.owner);
    let handle = ctx.colliders.entity2collider().get(&entity);
    let backend = handle.and_then(|h| ctx.colliders.colliders.get(*h));
    let body = backend
        .and_then(|c| c.parent())
        .and_then(|h| ctx.rigidbody_set.bodies.get(h));
    json!({"schema":1,"phase":"FixedPostUpdate animal observe; latest completed backend; event may have originated in an earlier substep of this fixed tick",
        "collider":foreign_actor_identity(world,entity,entity,body_root),
        "rigid_body_root":body_root.map(|root|foreign_actor_identity(world,root,entity,body_root)),
        "resolved_owner_or_root":foreign_actor_identity(world,resolved,entity,body_root),
        "backend_status":if handle.is_none(){"missing exact-generation collider mapping"}else if backend.is_none(){"mapped handle absent/stale"}else if world.get_entity(entity).is_err(){"backend still present; ECS generation absent/stale"}else{"current backend collider present"},
        "collider_geometry":blocker_metadata(world,ctx,entity),
        "backend_collider_enabled":backend.map(|c|c.is_enabled()),
        "backend_body":body.map(|b|json!({"type":format!("{:?}",b.body_type()),"enabled":b.is_enabled(),"sleeping":b.is_sleeping(),
            "position":b.position().translation.to_array(),"rotation":b.position().rotation.to_array(),
            "position_finite":b.position().translation.is_finite(),"rotation_finite":b.position().rotation.is_finite(),
            "linear_velocity":b.linvel().to_array(),"angular_velocity":b.angvel().to_array(),
            "velocity_finite":b.linvel().is_finite()&&b.angvel().is_finite(),"ccd_enabled":b.is_ccd_enabled(),"soft_ccd_prediction":b.soft_ccd_prediction()})),
        "velocity_limit":"position-based kinematic end-substep velocity can be zero despite authored motion; no stationary or pre-impact inference"})
}

fn failed_sweep_diagnostic(
    world: &World,
    ctx: &RapierContext<'_>,
    entity: Entity,
    hit: &bevy_rapier3d::geometry::ShapeCastHit,
    a: &Transform,
    b: &Transform,
    shape: &Collider,
) -> Value {
    let mut contacts = Vec::new();
    if let Some(collider) = ctx
        .colliders
        .entity2collider()
        .get(&entity)
        .and_then(|h| ctx.colliders.colliders.get(*h))
    {
        for (label, t) in [("start", 0.), ("midpoint", 0.5), ("end", 1.)] {
            let candidate = Transform::from_translation(a.translation.lerp(b.translation, t))
                .with_rotation(a.rotation.slerp(b.rotation, t));
            let contact = match bevy_rapier3d::parry::query::contact(
                &pose(&candidate),
                shape.raw.as_ref(),
                collider.position(),
                collider.shape(),
                1.35,
            ) {
                Ok(Some(c)) => {
                    json!({"signed_distance":c.dist,"cast_world_witness":c.point1.to_array(),"blocker_world_witness":c.point2.to_array(),
                    "cast_normal":c.normal1.to_array(),"blocker_normal":c.normal2.to_array()})
                }
                Ok(None) => json!({"contact_within_diagnostic_prediction":false}),
                Err(error) => json!({"unsupported_contact_query":format!("{error:?}")}),
            };
            contacts.push(json!({"label":label,"pose":pose_json(&candidate),"contact":contact}));
        }
    }
    json!({"blocker":blocker_metadata(world,ctx,entity),"query_kind":if a.rotation==b.rotation {"linear"}else{"nonlinear"},
        "query_status":format!("{:?}",hit.status),"time_of_impact":hit.time_of_impact,"blocker_subshape":hit.subshape1,"cast_subshape":hit.subshape2,
        "query_details":hit.details.map(|d|json!({"blocker_world_witness":d.witness1.to_array(),"cast_local_witness":d.witness2.to_array(),
            "blocker_world_normal":d.normal1.to_array(),"cast_local_normal":d.normal2.to_array()})),
        "from":pose_json(a),"to":pose_json(b),"cast_shape_type":format!("{:?}",shape.raw.shape_type()),
        "diagnostic_prediction_m":1.35,"diagnostic_signed_contacts":contacts,"diagnostic_only_acceptance_unchanged":true})
}
fn preflight(
    world: &mut World,
    owner: Entity,
    target: Entity,
    bike_path: &[Transform],
    animal_path: &[Transform],
    animal_times: &[f32],
    rows: &mut Vec<Value>,
) -> Result<(), String> {
    let phase_capture = world
        .get::<mounted::Mounted>(target)
        .is_some()
        .then(|| phase_bindings::Capture::new(world, target))
        .transpose()?;
    let (bike, bike_rows) = aggregate(world, owner)?;
    let (animal, animal_rows) = aggregate(world, target)?;
    {
        let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
        let read = parameters
            .get(world)
            .map_err(|e| format!("preflight context {e}"))?;
        let ctx = read.single().map_err(|_| "preflight context absent")?;
        let ground = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
            world.get::<crate::world::Ground>(e).is_some()
        };
        let foreign = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
            let r = ctx
                .colliders
                .collider_parent(ctx.rigidbody_set, e)
                .unwrap_or(e);
            r != owner && r != target
        };
        rows.push(json!({"bike_original_colliders":bike_rows,"animal_original_colliders":animal_rows,
        "future_child_animation":if phase_capture.is_some(){"mounted per-phase same-production leg bindings; continuous gait certificate UNPROVEN"}else{"original cow root forecast with initial relative collider transforms"},
        "foreign_admission":"all current live foreign collider volumes included; future foreign motion observed, not forecast as static"}));
        for (label, path, shape) in [("bike", bike_path, &bike), ("animal", animal_path, &animal)] {
            if label == "animal" && phase_capture.is_some() {
                continue;
            }
            let bounds = shape
                .raw
                .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
            for (i, p) in path.iter().enumerate() {
                let mut blockers = vec![];
                ctx.intersect_shape(
                    p.translation,
                    p.rotation,
                    shape.raw.as_ref(),
                    QueryFilter::default().exclude_sensors().predicate(&foreign),
                    |e, _| {
                        blockers.push(e.to_bits());
                        blockers.len() < 8
                    },
                );
                if !blockers.is_empty() {
                    rows.push(json!({"rejected_actor":label,"sample":i,"pose":pose_json(p),
                    "overlap_blockers":blockers.iter().map(|bits|blocker_metadata(world,&ctx,Entity::from_bits(*bits))).collect::<Vec<_>>()}));
                    return Err(format!(
                        "{label} full original collider volume blocked at {i}: {blockers:?}"
                    ));
                }
                if let Some(next) = path.get(i + 1)
                    && let Some((e, hit)) = sweep(
                        &ctx,
                        p,
                        next,
                        shape,
                        QueryFilter::default().exclude_sensors().predicate(&foreign),
                    )
                {
                    let track = world.resource::<Track>();
                    rows.push(json!({"rejected_actor":label,"segment":i,"route":0,
                    "from_route_projection":track.project_route(0,p.translation,if label=="bike" {6055.}else{6060.}),
                    "to_route_projection":track.project_route(0,next.translation,if label=="bike" {6055.}else{6060.}),
                    "failed_sweep":failed_sweep_diagnostic(world,&ctx,e,&hit,p,next,shape)}));
                    return Err(format!(
                        "{label} whole-path full-body sweep blocked segment{i}: {e:?}"
                    ));
                }
                for offset in [
                    Vec3::X * bounds.mins.x,
                    Vec3::X * bounds.maxs.x,
                    Vec3::Z * bounds.mins.z,
                    Vec3::Z * bounds.maxs.z,
                ] {
                    let origin = p.translation + p.rotation * offset + Vec3::Y * 0.9;
                    let Some((e, h)) = ctx.cast_ray_and_get_normal(
                        origin,
                        Vec3::NEG_Y,
                        1.35,
                        true,
                        QueryFilter::default().exclude_sensors().predicate(&ground),
                    ) else {
                        return Err(format!("{label} support absent sample{i} at{origin:?}"));
                    };
                    if h.normal.y < rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y {
                        return Err(format!("{label} rejected support normal sample{i}"));
                    }
                    if i == 0 || i + 1 == path.len() {
                        rows.push(json!({"actor":label,"sample":i,"support_entity":e.to_bits(),"point":h.point.to_array(),"normal":h.normal.to_array()}));
                    }
                }
            }
        }
    }
    if let Some(capture) = phase_capture {
        capture.check(world, owner, animal_path, animal_times, rows)?;
    }
    Ok(())
}
type ApproachPaths = (Vec<Transform>, Vec<Transform>, Vec<f32>);
fn approach_paths(
    world: &World,
    target: Entity,
    station: f32,
    lane: f32,
    speed: f32,
) -> Result<ApproachPaths, String> {
    let mut bike = Vec::new();
    let mut animal = Vec::new();
    let mut times = Vec::new();
    for step in 0..=40 {
        let distance = step as f32 * 0.25;
        let seconds = distance / speed;
        let (point, rotation) =
            world
                .resource::<Track>()
                .sample_route(0, station - 5. + distance, lane);
        bike.push(Transform::from_translation(point).with_rotation(rotation));
        animal.push(forecast(world, target, seconds)?);
        times.push(
            world
                .get::<mounted::Mounted>(target)
                .map_or(seconds, |m| m.phase_time(seconds)),
        );
    }
    Ok((bike, animal, times))
}

fn near_visibility_preserved(world: &World, target: Entity, initial: Option<Visibility>) -> bool {
    initial.is_some_and(|initial| {
        initial != Visibility::Hidden
            && world.get::<Visibility>(target) == Some(&initial)
            && world
                .get::<InheritedVisibility>(target)
                .is_some_and(|visibility| visibility.get())
    })
}

fn setup(world: &mut World, s: &mut Trial, case: Case) -> Result<(), String> {
    let owner = s.owner.ok_or("player missing")?;
    let target = s.target.ok_or("original target missing")?;
    if std::env::var_os("ROADDASH_CAPTURE_RECOVERY_CONTACTS").is_some()
        && !world.contains_resource::<crate::npc::RespawnProbe>()
    {
        world.insert_resource(crate::npc::RespawnProbe::new(target));
    }
    if case.species == Species::Cow && !case.near {
        yield_probe::arm(world, owner, target);
        legal_yield::arm(world, owner, target);
    }
    let race = world.resource::<Race>();
    if !matches!(race.phase, Phase::Garage | Phase::Countdown) || race.elapsed != 0. {
        return Err("ordinary initial Countdown elapsed before global readiness; no clock/target reset attempted".into());
    }
    if !world.get::<Npc>(target).is_some_and(Npc::active) {
        return Err("original actor not active; no forced restoration".into());
    }
    if world
        .get::<Recovery>(owner)
        .is_none_or(|r| r.stage != RecoveryStage::Riding)
    {
        return Err("player not Riding at one-time setup".into());
    }
    if case.near {
        s.initial_target_visibility = world.get::<Visibility>(target).copied();
        if !near_visibility_preserved(world, target, s.initial_target_visibility) {
            return Err("near initial actor visibility absent/hidden/inherited-hidden".into());
        }
    }
    let expected = forecast(world, target, 5. / case.speed)?;
    let base = if case.species == Species::Mount {
        6060.
    } else {
        8870.
    };
    let (station, target_lane, _) =
        world
            .resource::<Track>()
            .project_route(0, expected.translation, base);
    let (bike_template, _) = aggregate(world, owner)?;
    let (animal_template, _) = aggregate(world, target)?;
    let phase_capture = if case.near && case.species == Species::Mount {
        Some(phase_bindings::Capture::new(world, target)?)
    } else {
        None
    };
    let mut lanes = vec![target_lane];
    if case.near {
        let (origin, road_rotation) =
            world
                .resource::<Track>()
                .sample_route(0, station, target_lane);
        let phase = world
            .get::<mounted::Mounted>(target)
            .map_or(5. / case.speed, |m| m.phase_time(5. / case.speed));
        let shape = phase_capture.as_ref().map_or_else(
            || Ok(animal_template.clone()),
            |capture| capture.aggregate_at(expected, phase),
        )?;
        let relative = bevy_rapier3d::rapier::math::Pose::from_parts(
            road_rotation.inverse() * (expected.translation - origin),
            road_rotation.inverse() * expected.rotation,
        );
        let animal_bounds = shape.raw.compute_aabb(&relative);
        let bike_bounds = bike_template
            .raw
            .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
        let full_bike_width = bike_bounds.maxs.x - bike_bounds.mins.x;
        lanes = vec![
            target_lane - (animal_bounds.maxs.x - bike_bounds.mins.x + full_bike_width),
            target_lane - (animal_bounds.mins.x - bike_bounds.maxs.x - full_bike_width),
        ];
        if case.species == Species::Cow {
            // Same two geometry-derived lanes; prefer the existing opposite
            // side of the moving cohort. Exact original preflight still runs
            // before any initial-state write; the other side remains fallback.
            lanes.sort_by(|a, b| b.total_cmp(a));
            s.preflight.push(json!({"initial_lane_preference":"existing positive Cow near lane first",
                "reason":"nominal sampled all40 healthy-patrol/full-horizontal-box stopping screen rejects retained negative side near cows13/14; this is not actual3D or native proof",
                "source_screen_sha256":"be0172926269c3765e19234c04719844bda1b57b20e811b4ad7b8364d280c697",
                "native_scope":"original40s selected/foreign/fall/whole-volume checks remain decisive; old negative-lane failures retained"}));
        } else {
            lanes.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        }
        s.preflight.push(json!({"near_bounded_initial_lane_candidates":lanes,"source":"actual full-phase animal envelope plus one actual full bike width clearance; no target writes",
            "nominal_arrival_animal_bounds":[animal_bounds.mins.to_array(),animal_bounds.maxs.to_array()],"actual_bike_bounds":[bike_bounds.mins.to_array(),bike_bounds.maxs.to_array()]}));
    }
    let mut selected = None;
    for (candidate, lane) in lanes.iter().copied().enumerate() {
        let (bike_path, animal_path, times) =
            approach_paths(world, target, station, lane, case.speed)?;
        let initial = bike_path[0];
        let mut evidence = Vec::new();
        let mut outcome = preflight(
            world,
            owner,
            target,
            &bike_path,
            &animal_path,
            &times,
            &mut evidence,
        );
        if case.near && outcome.is_ok() {
            let mut minimum = f32::INFINITY;
            for (index, (bike_pose, animal_pose)) in bike_path.iter().zip(&animal_path).enumerate()
            {
                let shape = phase_capture.as_ref().map_or_else(
                    || Ok(animal_template.clone()),
                    |capture| capture.aggregate_at(*animal_pose, times[index]),
                )?;
                let distance = bevy_rapier3d::parry::query::distance(
                    &pose(bike_pose),
                    bike_template.raw.as_ref(),
                    &pose(animal_pose),
                    shape.raw.as_ref(),
                )
                .map_err(|_| "near initial actual full-shape distance unsupported")?
                .distance;
                minimum = minimum.min(distance);
                if !distance.is_finite() || distance <= 0. {
                    outcome = Err(format!("near initial full-volume overlap sample{index}"));
                    break;
                }
            }
            evidence.push(json!({"near_predicted_full_phase_geometry_minimum_distance":minimum,"scope":"bounded setup samples; native actual per-collider interval proof still required"}));
        }
        s.preflight.push(json!({"proposal_only":true,"setup_written":false,"bounded_candidate":candidate,"proposed_lane":lane,
            "source_target_name":source_name(case.species),"original_target_actual_pose":world.get::<Transform>(target).map(pose_json),
            "predicted_target_at_nominal_arrival":pose_json(&expected),"nominal_arrival_seconds":5./case.speed,
            "projected_target_station":station,"projected_target_lane":target_lane,"proposed_player_pose":pose_json(&initial),
            "proposed_player_station":station-5.,"road_half_width":world.resource::<Track>().half_width(station),
            "bike_path":bike_path.iter().map(pose_json).collect::<Vec<_>>(),"original_target_root_forecast":animal_path.iter().map(pose_json).collect::<Vec<_>>(),
            "preflight_error":outcome.as_ref().err(),"evidence":evidence}));
        if outcome.is_ok() {
            selected = Some((lane, initial));
            break;
        }
        if !case.near {
            return outcome;
        }
    }
    let (lane, initial) =
        selected.ok_or("all bounded authored initial lane candidates blocked; no setup written")?;
    let point = initial.translation;
    let q = initial.rotation;
    let forward = q * Vec3::Z;
    s.pass_axis = forward.with_y(0.).normalize();
    s.pass_origin = expected.translation;
    let (target_shape, target_colliders) = aggregate(world, target)?;
    s.original_target_colliders = target_colliders.len();
    s.original_shapes = Some((aggregate(world, owner)?.0, target_shape));
    if world.get::<Velocity>(owner).is_none()
        || world.get::<BikeState>(owner).is_none()
        || world.get::<Rider>(owner).is_none()
    {
        return Err("original Dynamic player components incomplete; no setup written".into());
    }
    let before = *world
        .get::<Transform>(owner)
        .ok_or("player Transform missing")?;
    let original_target = *world
        .get::<Transform>(target)
        .ok_or("target Transform missing")?;
    let incoming = forward * case.speed;
    *world
        .get_mut::<Transform>(owner)
        .ok_or("player pose missing")? = initial;
    *world
        .get_mut::<Velocity>(owner)
        .ok_or("player velocity missing")? = Velocity::linear(incoming);
    {
        let mut rider = world
            .get_mut::<Rider>(owner)
            .ok_or("player Rider missing")?;
        rider.progress = station - 5.;
        rider.route = 0;
        rider.lane = lane;
        rider.speed = case.speed;
        rider.motion_velocity = incoming;
        rider.motion_angular_velocity = Vec3::ZERO;
    }
    {
        let mut bike = world
            .get_mut::<BikeState>(owner)
            .ok_or("production Dynamic BikeState missing")?;
        bike.position = point;
        bike.velocity = incoming;
        bike.impact_velocity = incoming;
        bike.yaw = forward.x.atan2(forward.z);
    }
    if let Some(mut h) = world.get_mut::<crate::runtime::PoseHistory>(owner) {
        h.previous = initial;
        h.current = initial;
    }
    let mut race = world.resource_mut::<Race>();
    race.phase = Phase::Racing;
    race.elapsed = 0.;
    race.countdown = 0.;
    race.race_in_progress = true;
    world
        .resource_mut::<NextState<AppScreen>>()
        .set(AppScreen::Race);
    crate::authority::begin_race(world);
    s.start = Some(world.resource::<SimulationClock>().ticks);
    s.previous = Some((initial, original_target, incoming, Vec3::ZERO));
    s.setup = json!({"label":"one initial player state; all original animals unchanged",
        "before_player":pose_json(&before),"player":pose_json(&initial),"target":pose_json(&original_target),"source_name":source_name(case.species),
        "incoming_velocity":incoming.to_array(),"route":0,"station":station-5.,"lane":lane,"adapter":"Dynamic",
        "baseline":!world.resource::<crate::biomechanics::Settings>().enabled,
        "original_crossing_cow_roots":world.query_filtered::<Entity,With<wildlife::CrossingCow>>().iter(world).count(),
        "original_mounted_roots":world.query_filtered::<Entity,With<mounted::Mounted>>().iter(world).count(),
        "initial_target_visibility":s.initial_target_visibility.map(|v|format!("{v:?}")),
        "initial_target_inherited_visible":world.get::<InheritedVisibility>(target).map(|visibility|visibility.get()),
        "no_health_target_pose_or_control_changes":true});
    s.shot_queue
        .push(if case.near { "pre-pass" } else { "pre-contact" }.into());
    Ok(())
}
fn nonlinear(a: &Transform, b: &Transform) -> bevy_rapier3d::geometry::NonlinearMotion {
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
fn pair_probe(
    a0: &Transform,
    a1: &Transform,
    b0: &Transform,
    b1: &Transform,
    a: &Collider,
    b: &Collider,
) -> Result<(bool, Value), String> {
    let radius = |shape: &Collider| {
        let bounds = shape
            .raw
            .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
        bounds.mins.abs().max(bounds.maxs.abs()).length()
    };
    let movement = a0.translation.distance(a1.translation)
        + b0.translation.distance(b1.translation)
        + a0.rotation.angle_between(a1.rotation) * radius(a)
        + b0.rotation.angle_between(b1.rotation) * radius(b);
    let mut upper = f32::INFINITY;
    for i in 0..=16 {
        let f = i as f32 / 16.;
        let pa = Transform::from_translation(a0.translation.lerp(a1.translation, f))
            .with_rotation(a0.rotation.slerp(a1.rotation, f));
        let pb = Transform::from_translation(b0.translation.lerp(b1.translation, f))
            .with_rotation(b0.rotation.slerp(b1.rotation, f));
        let distance = bevy_rapier3d::parry::query::distance(
            &pose(&pa),
            a.raw.as_ref(),
            &pose(&pb),
            b.raw.as_ref(),
        )
        .map_err(|_| "unsupported original-body distance query")?
        .distance;
        if !distance.is_finite() {
            return Err("nonfinite original-body distance".into());
        }
        upper = upper.min(distance);
    }
    let lower = upper - movement / 32.;
    let hit = bevy_rapier3d::parry::query::cast_shapes_nonlinear(
        &nonlinear(a0, a1).into_rapier(),
        a.raw.as_ref(),
        &nonlinear(b0, b1).into_rapier(),
        b.raw.as_ref(),
        0.,
        1.,
        true,
    )
    .map_err(|_| "unsupported original-body pair sweep")?
    .is_some();
    Ok((
        hit,
        json!({"actual_root_interval_lower_m":lower,"actual_root_interval_upper_m":upper,"continuous_shape_hit":hit,
        "shape_binding":"original backend aggregate including initial child bindings; live articulation is checked separately"}),
    ))
}
struct BackendProbeCollider {
    entity: Entity,
    root: Entity,
    pose: Transform,
    shape: Collider,
    linear_velocity_at_collider: Vec3,
    angular_velocity: Vec3,
}
struct BackendProbeFrame {
    tick: u64,
    colliders: Vec<BackendProbeCollider>,
}
fn backend_probe_frame(
    ctx: &RapierContext<'_>,
    owner: Entity,
    target: Entity,
    tick: u64,
) -> Result<BackendProbeFrame, String> {
    let mut colliders = Vec::new();
    for (entity, handle) in ctx.colliders.entity2collider() {
        let root = ctx
            .colliders
            .collider_parent(ctx.rigidbody_set, *entity)
            .unwrap_or(*entity);
        if root != owner && root != target {
            continue;
        }
        let c = ctx
            .colliders
            .colliders
            .get(*handle)
            .ok_or("probe current collider absent")?;
        if c.is_sensor() || !c.is_enabled() {
            continue;
        }
        let body = c
            .parent()
            .and_then(|handle| ctx.rigidbody_set.bodies.get(handle));
        let linear = body.map_or(Vec3::ZERO, |b| b.velocity_at_point(c.translation()));
        let angular = body.map_or(Vec3::ZERO, |b| b.angvel());
        if !c.translation().is_finite()
            || !c.rotation().is_finite()
            || !c.rotation().is_normalized()
            || !linear.is_finite()
            || !angular.is_finite()
        {
            return Err("nonfinite actual backend probe frame".into());
        }
        colliders.push(BackendProbeCollider {
            entity: *entity,
            root,
            pose: Transform::from_translation(c.translation()).with_rotation(c.rotation()),
            shape: Collider::from(c.shared_shape().clone()),
            linear_velocity_at_collider: linear,
            angular_velocity: angular,
        });
    }
    Ok(BackendProbeFrame { tick, colliders })
}
struct FrameClearance {
    lower: f32,
    upper: f32,
    hit: bool,
    pairs: usize,
    closest: Value,
}
fn actual_frame_clearance(
    previous: &BackendProbeFrame,
    current: &BackendProbeFrame,
    owner: Entity,
    target: Entity,
) -> Result<FrameClearance, String> {
    let identities = |frame: &BackendProbeFrame| {
        frame
            .colliders
            .iter()
            .filter(|c| c.root == owner || c.root == target)
            .map(|c| (c.entity, c.root))
            .collect::<BTreeSet<_>>()
    };
    if identities(previous) != identities(current) {
        return Err("near original collider identity census changed".into());
    }
    let mut result = FrameClearance {
        lower: f32::INFINITY,
        upper: f32::INFINITY,
        hit: false,
        pairs: 0,
        closest: Value::Null,
    };
    if previous.tick.checked_add(1) != Some(current.tick) {
        return Err("near-pass actual backend frames are not consecutive".into());
    }
    for a0 in previous.colliders.iter().filter(|c| c.root == owner) {
        let a1 = current
            .colliders
            .iter()
            .find(|c| c.entity == a0.entity && c.root == owner)
            .ok_or("near original chassis collider disappeared")?;
        for b0 in previous.colliders.iter().filter(|c| c.root == target) {
            let b1 = current
                .colliders
                .iter()
                .find(|c| c.entity == b0.entity && c.root == target)
                .ok_or("near original target collider disappeared")?;
            let (hit, proof) =
                pair_probe(&a0.pose, &a1.pose, &b0.pose, &b1.pose, &a0.shape, &b0.shape)?;
            let lower = proof["actual_root_interval_lower_m"]
                .as_f64()
                .ok_or("interval lower absent")? as f32;
            let upper = proof["actual_root_interval_upper_m"]
                .as_f64()
                .ok_or("interval upper absent")? as f32;
            result.hit |= hit;
            result.pairs += 1;
            if lower < result.lower {
                result.lower = lower;
                result.closest = json!({"from_tick":previous.tick,"to_tick":current.tick,"bike_collider":a0.entity.to_bits(),"target_collider":b0.entity.to_bits(),"query":proof,
                "scope":"actual complete backend collider shapes/poses; endpoint rigid motion per fixed interval, not analytic intrastep gait"});
            }
            result.upper = result.upper.min(upper);
        }
    }
    if result.pairs == 0 || !result.lower.is_finite() || !result.upper.is_finite() {
        return Err("near actual full-geometry interval absent/nonfinite".into());
    }
    Ok(result)
}
fn frame_forward_range(
    frame: &BackendProbeFrame,
    root: Entity,
    axis: Vec3,
    origin: Vec3,
) -> Option<(f32, f32)> {
    let mut low = f32::INFINITY;
    let mut high = f32::NEG_INFINITY;
    for c in frame.colliders.iter().filter(|c| c.root == root) {
        let b = c.shape.raw.compute_aabb(&pose(&c.pose));
        let center = ((b.mins + b.maxs) * 0.5 - origin).dot(axis);
        let extent = ((b.maxs - b.mins) * 0.5).dot(axis.abs());
        low = low.min(center - extent);
        high = high.max(center + extent);
    }
    (low.is_finite() && high.is_finite()).then_some((low, high))
}
fn record_near_geometry(
    s: &mut Trial,
    current: &BackendProbeFrame,
    owner: Entity,
    target: Entity,
) -> Result<(), String> {
    if s.near_pass_tick.is_some() {
        return Ok(());
    }
    let (bike_low, bike_high) = frame_forward_range(current, owner, s.pass_axis, s.pass_origin)
        .ok_or("near current chassis envelope absent")?;
    let (target_low, target_high) =
        frame_forward_range(current, target, s.pass_axis, s.pass_origin)
            .ok_or("near current full target envelope absent")?;
    if bike_high < target_low {
        s.near_was_behind = true;
    }
    if let Some(previous) = s.previous_backend_probe.as_ref() {
        let result = actual_frame_clearance(previous, current, owner, target)?;
        s.near_interval_count += 1;
        s.near_pair_hit_intervals += usize::from(result.hit);
        if result.lower < s.near_clearance_lower {
            s.near_clearance_lower = result.lower;
            s.near_closest = result.closest;
        }
        s.near_clearance_upper = s.near_clearance_upper.min(result.upper);
        if result.hit || result.lower <= 0. {
            return Err("near actual complete-volume interval not proven clear".into());
        }
    }
    if !s.near_closest_requested && bike_high >= target_low && bike_low <= target_high {
        s.near_closest_requested = true;
        s.shot_queue.push("closest-pass".into());
    }
    if s.near_was_behind && bike_low > target_high && s.near_interval_count > 0 {
        s.near_pass_tick = Some(current.tick);
        s.shot_queue.push("clear-pass".into());
    }
    Ok(())
}

fn matched_positive_solver_impulse(ctx: &RapierContext<'_>, a: Entity, b: Entity) -> (bool, Value) {
    let Some(pair) = ctx.contact_pair(a, b) else {
        return (false, json!({"actual_pair":false}));
    };
    let mut points = Vec::new();
    let mut positive = false;
    for manifold in pair.manifolds() {
        for solver in manifold.solver_contacts() {
            if let Some(point) = manifold.point(solver.contact_id() as usize) {
                let qualifies = solver.dist().is_finite()
                    && point.dist().is_finite()
                    && point.impulse().is_finite()
                    && point.impulse() > 0.;
                positive |= qualifies;
                if points.len() < 16 {
                    points.push(json!({"contact_id":solver.contact_id(),"solver_distance":solver.dist(),"geometric_distance":point.dist(),"same_geometric_point_normal_impulse":point.impulse(),"positive_finite":qualifies}));
                }
            }
        }
    }
    (
        pair.has_any_active_contact() && positive,
        json!({"actual_pair":true,"active":pair.has_any_active_contact(),"matched_solver_points":points}),
    )
}
fn canonical_point_in_band(solver_distance: f32, geometric_distance: f32, band: f32) -> bool {
    band.is_finite()
        && band >= 0.
        && solver_distance.is_finite()
        && geometric_distance.is_finite()
        && solver_distance <= band
        && geometric_distance <= band
}
fn canonical_active_solid_pair(
    ctx: &RapierContext<'_>,
    (a, b): (Entity, Entity),
    (owner, target): (Entity, Entity),
) -> (bool, Value) {
    use bevy_rapier3d::rapier::dynamics::RigidBodyType;
    let collider = |e| {
        ctx.colliders
            .entity2collider()
            .get(&e)
            .and_then(|h| ctx.colliders.colliders.get(*h))
    };
    let (Some(ca), Some(cb)) = (collider(a), collider(b)) else {
        return (
            false,
            json!({"qualified":false,"reason":"current exact-generation collider absent"}),
        );
    };
    let root = |e| {
        ctx.colliders
            .collider_parent(ctx.rigidbody_set, e)
            .unwrap_or(e)
    };
    let (ra, rb) = (root(a), root(b));
    let roots_match = (ra == owner && rb == target) || (ra == target && rb == owner);
    let body = |c: &bevy_rapier3d::rapier::geometry::Collider| {
        c.parent().and_then(|h| ctx.rigidbody_set.bodies.get(h))
    };
    let (ba, bb) = (body(ca), body(cb));
    let at = ba.map_or(RigidBodyType::Fixed, |b| b.body_type());
    let bt = bb.map_or(RigidBodyType::Fixed, |b| b.body_type());
    let types =
        ca.active_collision_types().test(at, bt) || cb.active_collision_types().test(at, bt);
    let groups = ca.collision_groups().test(cb.collision_groups());
    let solver_groups = ca.solver_groups().test(cb.solver_groups());
    let enabled = ca.is_enabled()
        && cb.is_enabled()
        && ba.is_none_or(|b| b.is_enabled())
        && bb.is_none_or(|b| b.is_enabled());
    let solid = !ca.is_sensor() && !cb.is_sensor();
    let prediction = ctx.simulation.integration_parameters.prediction_distance();
    let band = prediction + ca.contact_skin() + cb.contact_skin();
    let mut qualified_point = false;
    let mut points = Vec::new();
    let pair = ctx.contact_pair(a, b);
    let exact_active = pair.as_ref().is_some_and(|p| {
        p.has_any_active_contact()
            && ((p.collider1() == Some(a) && p.collider2() == Some(b))
                || (p.collider1() == Some(b) && p.collider2() == Some(a)))
    });
    if let Some(pair) = pair {
        for m in pair.manifolds() {
            for solver in m.solver_contacts() {
                if let Some(g) = m.point(solver.contact_id() as usize) {
                    let valid = canonical_point_in_band(solver.dist(), g.dist(), band)
                        && solver.point().is_finite()
                        && g.local_p1().is_finite()
                        && g.local_p2().is_finite()
                        && g.impulse().is_finite();
                    qualified_point |= valid;
                    if points.len() < 16 {
                        points.push(json!({"contact_id":solver.contact_id(),"solver_distance":solver.dist(),"same_geometric_point_distance":g.dist(),"same_point_impulse":g.impulse(),"within_actual_backend_band":valid}));
                    }
                }
            }
        }
    }
    let qualified = roots_match
        && enabled
        && solid
        && groups
        && solver_groups
        && types
        && exact_active
        && qualified_point;
    (
        qualified,
        json!({"qualified":qualified,"roots_match_original_owner_target":roots_match,"enabled":enabled,"nonsensor":solid,
        "collision_groups_match":groups,"solver_groups_match":solver_groups,"both_active_type_masks_or":types,
        "exact_current_active_pair":exact_active,"matched_solver_point_within_band":qualified_point,"matched_points":points,
        "actual_prediction_distance":prediction,"a_contact_skin":ca.contact_skin(),"b_contact_skin":cb.contact_skin(),"canonical_band":band,
        "impulse_applied_claim":false,"method":"current solid speculative/active pair in actual backend contact band; not executed trajectory or positive impulse proof"}),
    )
}

fn pre_response_probe(
    ctx: &RapierContext<'_>,
    previous: &BackendProbeFrame,
    tick: u64,
    dt: f32,
    (a, b): (Entity, Entity),
    (owner, target): (Entity, Entity),
) -> Result<(bool, Value), String> {
    let previous_a = previous.colliders.iter().find(|c| c.entity == a);
    let previous_b = previous.colliders.iter().find(|c| c.entity == b);
    let (Some(a0), Some(b0)) = (previous_a, previous_b) else {
        return Ok((
            false,
            json!({"qualification":"original exact-generation pair absent from prior frame"}),
        ));
    };
    if previous.tick.checked_add(1) != Some(tick)
        || !dt.is_finite()
        || dt <= 0.
        || !((a0.root == owner && b0.root == target) || (a0.root == target && b0.root == owner))
    {
        return Ok((
            false,
            json!({"qualification":"nonconsecutive tick/invalid dt/original owner-target mismatch"}),
        ));
    }
    let extrapolate = |c: &BackendProbeCollider| {
        Transform::from_translation(c.pose.translation + c.linear_velocity_at_collider * dt)
            .with_rotation(Quat::from_scaled_axis(c.angular_velocity * dt) * c.pose.rotation)
    };
    let a1 = extrapolate(a0);
    let b1 = extrapolate(b0);
    let (hit, geometry) = pair_probe(&a0.pose, &a1, &b0.pose, &b1, &a0.shape, &b0.shape)?;
    let (impulse, actual) = matched_positive_solver_impulse(ctx, a, b);
    let (canonical, canonical_pair) = canonical_active_solid_pair(ctx, (a, b), (owner, target));
    let metadata = |entity| {
        ctx.colliders.entity2collider().get(&entity).and_then(|h|ctx.colliders.colliders.get(*h)).map(|c|{
            let body=c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h));
            json!({"contact_skin":c.contact_skin(),"soft_ccd_prediction":body.map(|b|b.soft_ccd_prediction()),
                "ccd_enabled":body.map(|b|b.is_ccd_enabled()),"ccd_active":body.map(|b|b.is_ccd_active()),
                "current_backend_linear_velocity":body.map(|b|b.linvel().to_array()),"current_backend_angular_velocity":body.map(|b|b.angvel().to_array()),
                "ccd_cause_or_clamp_claim":false})
        })
    };
    Ok((
        hit && impulse,
        json!({"previous_tick":previous.tick,"current_tick":tick,"fixed_dt":dt,
        "source":"one-step unconstrained prediction from previous ACTUAL backend poses/velocities; independent geometry plus same-current-pair solver impulse",
        "counterfactual_not_executed_motion":true,"frozen_child_binding_scope":"actual prior collider shape; no continuous child gait claim",
        "a_entity":a.to_bits(),"b_entity":b.to_bits(),"a_previous":pose_json(&a0.pose),"a_predicted":pose_json(&a1),"b_previous":pose_json(&b0.pose),"b_predicted":pose_json(&b1),
        "a_linear_velocity":a0.linear_velocity_at_collider.to_array(),"a_angular_velocity":a0.angular_velocity.to_array(),"b_linear_velocity":b0.linear_velocity_at_collider.to_array(),"b_angular_velocity":b0.angular_velocity.to_array(),
        "independent_predicted_full_shape_hit":hit,"same_actual_pair_positive_solver_impulse":impulse,"geometry":geometry,"actual_pair":actual,
        "independent_predicted_hit_with_canonical_active_solid_pair":hit&&canonical,"canonical_active_solid_pair":canonical_pair,
        "canonical_prediction_distance":ctx.simulation.integration_parameters.prediction_distance(),"a_backend":metadata(a),"b_backend":metadata(b),
        "no_added_margin_or_injected_contact":true}),
    ))
}

fn live_static_clear(world: &mut World, root: Entity, rows: &mut Vec<Value>) -> Result<(), String> {
    if world.get::<mounted::Mounted>(root).is_some() {
        return phase_bindings::live_static_clear(world, root, rows);
    }
    let current = *world
        .get::<Transform>(root)
        .ok_or("live root transform missing")?;
    let (shape, _) = aggregate(world, root)?;
    let mut state = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = state
        .get(world)
        .map_err(|e| format!("live geometry context {e}"))?;
    let ctx = read.single().map_err(|_| "live geometry context missing")?;
    let mut hits = vec![];
    ctx.intersect_shape(
        current.translation,
        current.rotation,
        shape.raw.as_ref(),
        QueryFilter::only_fixed().exclude_sensors(),
        |e, _| {
            hits.push((
                e.to_bits(),
                world.get::<Name>(e).map(|n| n.as_str().to_owned()),
            ));
            hits.len() < 8
        },
    );
    if hits.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "actual animated full-body static/Ground intersection at root{root:?}: {hits:?}"
        ))
    }
}
fn observe(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    let Some(start) = s.start else {
        world.insert_resource(s);
        return;
    };
    if s.done {
        world.insert_resource(s);
        return;
    }
    let tick = world.resource::<SimulationClock>().ticks;
    if tick - start > MAX_TICKS {
        world.insert_resource(s);
        return;
    }
    let (Some(owner), Some(target)) = (s.owner, s.target) else {
        world.insert_resource(s);
        return;
    };
    let Some(bike_pose) = world.get::<Transform>(owner).copied() else {
        s.errors.push("player pose lost".into());
        world.insert_resource(s);
        return;
    };
    let Some(target_pose) = world.get::<Transform>(target).copied() else {
        s.errors.push("original target lost".into());
        world.insert_resource(s);
        return;
    };
    let Some(npc) = world.get::<Npc>(target) else {
        s.errors.push("original target Npc lost".into());
        world.insert_resource(s);
        return;
    };
    let active = npc.active();
    let previously_active = s.last_active;
    let animal_parts: BTreeSet<_> = npc.parts.iter().copied().collect();
    let (stage, rescues, wreck, parts) = world
        .get::<Recovery>(owner)
        .map(|r| (r.stage, r.rescues, r.wreck, r.parts.len()))
        .unwrap_or((RecoveryStage::Falling, u32::MAX, None, 0));
    let bike = world.get::<BikeState>(owner);
    let incoming = bike.map_or(Vec3::ZERO, |b| b.impact_velocity);
    let target_v = s.previous.map_or(Vec3::ZERO, |(_, previous, _, _)| {
        (target_pose.translation - previous.translation) * 60.
    });
    let grounded = bike.is_some_and(|b| b.grounded.iter().all(|v| *v));
    if stage != RecoveryStage::Riding {
        s.rider_fell = true;
    } else if s.rider_fell {
        s.rider_recovered = true;
    }
    s.finite &= bike_pose.translation.is_finite()
        && target_pose.translation.is_finite()
        && incoming.is_finite();
    let mut physical = vec![];
    let mut animal = BTreeSet::new();
    let mut cowboy = BTreeSet::new();
    let mut bodies = world.query::<(
        Entity,
        &OwnedBody,
        &Transform,
        &Velocity,
        &RigidBody,
        &Collider,
        Option<&ImpulseJoint>,
    )>();
    for (e, o, t, v, body, shape, joint) in bodies.iter(world) {
        if o.owner != target {
            continue;
        }
        s.finite &= t.translation.is_finite()
            && t.rotation.is_finite()
            && v.linear.is_finite()
            && v.angular.is_finite();
        if animal_parts.contains(&e) {
            animal.insert(e);
        } else {
            cowboy.insert(e);
        }
        physical.push(json!({"entity":e.to_bits(),"owner":o.owner.to_bits(),"kind":match o.kind{BodyKind::Ragdoll=>"Ragdoll",BodyKind::Wreck=>"Wreck",BodyKind::Runner=>"Runner"},
            "position":t.translation.to_array(),"rotation":t.rotation.to_array(),"velocity":v.linear.to_array(),"angular_velocity":v.angular.to_array(),
            "body":format!("{body:?}"),"shape":format!("{:?}",shape.raw.shape_type()),"joint_parent":joint.map(|j|j.parent.to_bits()),
            "animal_factory_part":animal_parts.contains(&e)}));
    }
    if s.last_active && !active {
        s.knockdown_tick.get_or_insert(tick);
        s.shot_queue.push("separated-physical-bodies".into());
    }
    if !animal.is_empty() && s.saved_animal.is_empty() {
        s.saved_animal = animal.clone();
        s.batches
            .push(json!({"tick":tick,"label":"animal first physical batch","bodies":physical}));
    }
    if !cowboy.is_empty() && s.saved_cowboy.is_empty() {
        s.saved_cowboy = cowboy.clone();
        s.batches
            .push(json!({"tick":tick,"label":"cowboy separate physical batch","bodies":physical}));
    }
    if !s.last_active && active {
        s.restored_tick.get_or_insert(tick);
        s.shot_queue.push("natural-animal-restoration".into());
    }
    s.last_active = active;
    if active && s.contact_tick.is_none() {
        for root in [owner, target] {
            match live_static_clear(world, root, &mut s.live_geometry) {
                Ok(()) => s.live_static_checks += 1,
                Err(error) => {
                    if !s.errors.contains(&error) {
                        s.errors.push(error);
                    }
                }
            }
        }
    }
    if !s.case.as_ref().is_ok_and(|case| case.near)
        && s.contact_tick.is_none()
        && let (Some((previous_bike, previous_target, _, _)), Some((a, b))) =
            (s.previous, s.original_shapes.as_ref())
    {
        s.postsolver_probe_intervals += 1;
        match pair_probe(
            &previous_bike,
            &bike_pose,
            &previous_target,
            &target_pose,
            a,
            b,
        ) {
            Ok((hit, proof)) => {
                if hit {
                    s.independent_probe_hits += 1;
                    if s.events.len() < 64 {
                        s.events.push(json!({"tick":tick,"source":"independent continuous original-body interval","proof":proof}));
                    }
                }
            }
            Err(error) => {
                if !s.errors.contains(&error) {
                    s.errors.push(error);
                }
            }
        }
    }
    // Retain genuine event messages. Independent cursors never emit them or
    // consume them on behalf of the production knockdown/recovery systems.
    let mut event_pairs = vec![];
    for e in s
        .collision_cursor
        .read(world.resource::<Messages<CollisionEvent>>())
    {
        if let CollisionEvent::Started(a, b, _) = e {
            event_pairs.push((*a, *b, "CollisionEvent"));
        }
    }
    for e in s
        .sweep_cursor
        .read(world.resource::<Messages<SweptContact>>())
    {
        event_pairs.push((e.0, e.1, "production SweptContact"));
    }
    let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    if let Ok(read) = parameters.get(world)
        && let Ok(ctx) = read.single()
    {
        let root = |e| {
            let body = ctx
                .colliders
                .collider_parent(ctx.rigidbody_set, e)
                .unwrap_or(e);
            world
                .get::<OwnedBody>(body)
                .map_or(body, |owned| owned.owner)
        };
        for (a, b, source) in event_pairs {
            let (ra, rb) = (root(a), root(b));
            let pair = (ra == owner && rb == target) || (rb == owner && ra == target);
            if pair {
                if (active || previously_active)
                    && s.pre_response_confirmed_probe_hits == 0
                    && s.canonical_active_pair_probe_hits == 0
                    && let Some(previous) = s.previous_backend_probe.as_ref()
                {
                    match pre_response_probe(
                        &ctx,
                        previous,
                        tick,
                        world.resource::<Time<Fixed>>().delta_secs(),
                        (a, b),
                        (owner, target),
                    ) {
                        Ok((qualified, proof)) => {
                            if qualified {
                                s.pre_response_confirmed_probe_hits += 1;
                            }
                            if proof["independent_predicted_hit_with_canonical_active_solid_pair"]
                                .as_bool()
                                == Some(true)
                            {
                                s.canonical_active_pair_probe_hits += 1;
                            }
                            if s.events.len() < 64 {
                                s.events.push(json!({"tick":tick,"source":"independent pre-response geometry; distinct impulse and canonical active-pair corroboration",
                                    "positive_impulse_qualified":qualified,"canonical_active_pair_qualified":proof["independent_predicted_hit_with_canonical_active_solid_pair"],"proof":proof}));
                            }
                        }
                        Err(error) => {
                            if !s.errors.contains(&error) {
                                s.errors.push(error);
                            }
                        }
                    }
                }
                if active || previously_active {
                    s.contact_tick.get_or_insert(tick);
                }
                if s.events.len() < 64 {
                    let manifolds=ctx.contact_pair(a,b).map(|p|p.manifolds().map(|m|{
                        let normal=m.normal();
                        let previous_relative=s.previous.map(|(_,_,bike,target)|bike-target);
                        json!({"normal":normal.to_array(),"previous_relative_dot_raw_manifold_normal":previous_relative.map(|v|v.dot(normal)),
                            "manifold_collider1_root":p.collider1().map(root).map(Entity::to_bits),
                            "solver_contacts":m.solver_contacts().map(|c|json!({"point":c.point().to_array(),"signed_distance":c.dist()})).collect::<Vec<_>>()})
                    }).collect::<Vec<_>>());
                    s.events.push(json!({"tick":tick,"source":source,"collider1":a.to_bits(),"collider2":b.to_bits(),"root1":ra.to_bits(),"root2":rb.to_bits(),
                        "manifolds":manifolds,"previous_tick_actual":s.previous.map(|(p,t,v,tv)|json!({"bike_pose":pose_json(&p),"target_pose":pose_json(&t),"incoming":v.to_array(),"target_velocity":tv.to_array()})),
                        "current_bike_impact_velocity":incoming.to_array(),"current_target_derivative":target_v.to_array(),"current_grounded":grounded,
                        "shared_speed_fraction":rr_core::crash::shared_speed_fraction(world.get::<Rider>(owner).map_or(240.,|r|r.bike_mass+70.),363.),
                        "expected_civilian_seed_from_previous_actual_incoming":s.previous.map(|(_,_,v,_)|
                            (v*rr_core::crash::shared_speed_fraction(world.get::<Rider>(owner).map_or(240.,|r|r.bike_mass+70.),363.)).to_array()),
                        "launch_limit":"seed expectation is policy input, not a claim that post-solver body velocities equal it"}));
                }
            } else if ra != rb && (ra == owner || rb == owner || ra == target || rb == target) {
                let other = if ra == owner || ra == target { b } else { a };
                let is_ground = world.get::<crate::world::Ground>(other).is_some();
                if !is_ground && s.foreign.len() < 64 {
                    s.foreign.push(json!({"tick":tick,"source":source,"collider1":a.to_bits(),"collider2":b.to_bits(),"root1":ra.to_bits(),"root2":rb.to_bits(),"other_name":world.get::<Name>(other).map(Name::as_str),
                        "foreign_metadata_schema":1,"collider1_current_observation":foreign_collider_observation(world,&ctx,a),
                        "collider2_current_observation":foreign_collider_observation(world,&ctx,b)}));
                }
            }
        }
        if s.restored_tick.is_some() || s.case.as_ref().is_ok_and(|case| case.near) {
            let enabled = ctx
                .colliders
                .entity2collider()
                .iter()
                .filter(|(e, h)| {
                    ctx.colliders
                        .collider_parent(ctx.rigidbody_set, **e)
                        .unwrap_or(**e)
                        == target
                        && ctx
                            .colliders
                            .colliders
                            .get(**h)
                            .is_some_and(|c| !c.is_sensor())
                })
                .count();
            s.restored_root_valid = active
                && world.get::<ColliderDisabled>(target).is_none()
                && world.get::<RigidBodyDisabled>(target).is_none()
                && if s.case.as_ref().is_ok_and(|case| case.near) {
                    near_visibility_preserved(world, target, s.initial_target_visibility)
                } else {
                    // Original hit restoration contract remains explicit Visible.
                    world
                        .get::<Visibility>(target)
                        .is_some_and(|v| *v == Visibility::Visible)
                }
                && enabled == s.original_target_colliders;
            s.cleanup_clear = s.saved_animal.iter().chain(s.saved_cowboy.iter()).all(|e| {
                world.get_entity(*e).is_err()
                    && !ctx.colliders.entity2collider().contains_key(e)
                    && !ctx.rigidbody_set.entity2body().contains_key(e)
            });
        }
        if s.case.as_ref().is_ok_and(|case| case.near)
            && let Some(body) = ctx
                .rigidbody_set
                .entity2body()
                .get(&owner)
                .and_then(|handle| ctx.rigidbody_set.bodies.get(*handle))
        {
            let signed = body
                .linvel()
                .dot((body.rotation() * Vec3::Z).with_y(0.).normalize_or_zero());
            let speed = body.linvel().length();
            let actual_brake = world
                .get::<BikeState>(owner)
                .is_some_and(|bike| bike.intent.brake);
            let dt = world.resource::<Time<Fixed>>().delta_secs();
            let reverse_eligible =
                rr_core::reverse::acceleration(signed, false, true, 1., dt).is_some();
            if s.brake_pressed_tick.is_some() && s.brake_released_tick.is_none() && actual_brake {
                s.brake_actual_tick.get_or_insert(tick);
                if s.brake_policy.len() < 32 {
                    s.brake_policy.push(json!({"tick":tick,"actual_brake_intent":true,"actual_signed_forward_speed":signed,"actual_total_speed":speed,"existing_reverse_policy_eligible":reverse_eligible,
                    "actual_applied_tire_force":world.get::<BikeState>(owner).map(|bike|bike.applied_tire_force.to_array())}));
                }
                // This is POST-solver velocity. Eligibility here controls the
                // next input edge; it does not prove reverse force was applied.
            }
            if s.brake_released_tick.is_some()
                && s.brake_actual_tick.is_some()
                && !actual_brake
                && rr_core::reverse::acceleration(speed, false, true, 1., dt).is_some()
            {
                if s.near_stopped_tick.is_none() {
                    s.brake_policy.push(json!({"tick":tick,"actual_brake_intent":false,"actual_signed_forward_speed":signed,"actual_total_speed":speed,
                    "stop_witness":"total backend speed inside existing reverse-entry near-zero policy, with brake released; no authored velocity/pose write"}));
                }
                s.near_stopped_tick.get_or_insert(tick);
            }
        }
        if active && stage == RecoveryStage::Riding && s.contact_tick.is_none() {
            match backend_probe_frame(&ctx, owner, target, tick) {
                Ok(frame) => {
                    if s.backend_approach.len() < 32 {
                        let bodies=frame.colliders.iter().map(|c|json!({"entity":c.entity.to_bits(),"root":c.root.to_bits(),"pose":pose_json(&c.pose),"actual_linear_velocity_at_collider":c.linear_velocity_at_collider.to_array(),"actual_angular_velocity":c.angular_velocity.to_array(),"speed_mps":c.linear_velocity_at_collider.length()})).collect::<Vec<_>>();
                        s.backend_approach
                            .push(json!({"tick":tick,"actual_backend_colliders":bodies}));
                    }
                    if s.case.as_ref().is_ok_and(|case| case.near)
                        && let Err(error) = record_near_geometry(&mut s, &frame, owner, target)
                        && !s.errors.contains(&error)
                    {
                        s.errors.push(error);
                    }
                    s.previous_backend_probe = Some(frame);
                }
                Err(error) => {
                    if !s.errors.contains(&error) {
                        s.errors.push(error);
                    }
                }
            }
        }
        if s.knockdown_tick.is_some_and(|first| tick <= first + 120)
            && (s.carry_samples.is_empty() || tick.is_multiple_of(15))
        {
            let mut bodies = Vec::new();
            let mut momentum = Vec3::ZERO;
            let mut total_mass = 0.;
            for (entity, handle) in ctx.rigidbody_set.entity2body() {
                if world
                    .get::<OwnedBody>(*entity)
                    .is_none_or(|o| o.owner != target)
                {
                    continue;
                }
                if let Some(body) = ctx.rigidbody_set.bodies.get(*handle) {
                    let mass = body.mass();
                    let velocity = body.linvel();
                    momentum += velocity * mass;
                    total_mass += mass;
                    bodies.push(json!({"entity":entity.to_bits(),"mass":mass,"backend_velocity":velocity.to_array(),"backend_position":body.translation().to_array()}));
                }
            }
            if !bodies.is_empty() {
                s.carry_samples.push(json!({"tick":tick,"bodies":bodies,"total_actual_mass":total_mass,"actual_world_linear_momentum":momentum.to_array(),"actual_mass_weighted_velocity":(momentum/total_mass).to_array(),"claim":"post-physics carry observation; no momentum conservation or moving-car gate claim"}));
            }
        }
        // Full actual chassis/target shapes, not a surrogate probe. Discrete
        // signed contact records supplement rather than replace real events.
        if s.events.len() < 64
            && s.contact_tick.is_none()
            && let (Some(a), Some(b)) =
                (world.get::<Collider>(owner), world.get::<Collider>(target))
            && let Ok(Some(c)) = bevy_rapier3d::parry::query::contact(
                &pose(&bike_pose),
                a.raw.as_ref(),
                &pose(&target_pose),
                b.raw.as_ref(),
                0.,
            )
        {
            s.events.push(json!({"tick":tick,"source":"independent actual root-shape contact","signed_distance":c.dist,
                "bike_world_witness":c.point1.to_array(),"target_world_witness":c.point2.to_array(),"normal":c.normal1.to_array()}));
        }
    }
    if rescues != 0
        && !s
            .errors
            .iter()
            .any(|e| e == "exceptional rider rescue observed")
    {
        s.errors.push("exceptional rider rescue observed".into());
    }
    if s.samples.len() < 512 && (tick - start < 120 || tick.is_multiple_of(15)) {
        s.samples.push(json!({"tick":tick,"race_elapsed":world.resource::<Race>().elapsed,"bike":pose_json(&bike_pose),"target":pose_json(&target_pose),
            "incoming_velocity":incoming.to_array(),"target_derivative":target_v.to_array(),"grounded":grounded,"rider_stage":format!("{stage:?}"),"rider_rescues":rescues,"rider_parts":parts,
            "temporary_npc_wait":world.get::<Recovery>(owner).map(|r|json!({"owner":r.temporary_standup_npc.map(Entity::to_bits),"deadline":r.temporary_standup.deadline(),"recovery_elapsed":r.elapsed})),
            "wreck":wreck.map(Entity::to_bits),"wreck_velocity":wreck.and_then(|e|world.get::<Velocity>(e)).map(|v|v.linear.to_array()),
            "npc_active":active,"npc_parts":animal_parts.len(),"physical_animal_count":animal.len(),"physical_cowboy_count":cowboy.len(),
            "npc_retired_awaiting_clear":world.get::<Npc>(target).is_some_and(|n|n.retired_awaiting_clear),"npc_lifecycle_elapsed":world.get::<Npc>(target).map(|n|n.elapsed),
            "disabled_root":world.get::<ColliderDisabled>(target).is_some(),"disabled_body":world.get::<RigidBodyDisabled>(target).is_some()}));
    }
    s.previous = Some((bike_pose, target_pose, incoming, target_v));
    world.insert_resource(s);
}
fn maybe_interact(world: &mut World, s: &mut Trial) {
    if s.input_pressed && !s.input_released {
        emit_key(world, false);
        s.input_released = true;
        return;
    }
    if s.input_pressed
        || s.start
            .is_none_or(|start| world.resource::<SimulationClock>().ticks - start > MAX_TICKS)
    {
        return;
    }
    let Some(owner) = s.owner else {
        return;
    };
    let Some(r) = world.get::<Recovery>(owner) else {
        return;
    };
    if r.stage != RecoveryStage::Running || r.foot.mode != rr_core::recovery::FootMode::Manual {
        return;
    }
    let (Some(runner), Some(wreck)) = (r.runner, r.wreck) else {
        return;
    };
    let (Some(person), Some(bike), Some(v)) = (
        world.get::<Transform>(runner),
        world.get::<Transform>(wreck),
        world.get::<Velocity>(wreck),
    ) else {
        return;
    };
    if world
        .get::<OwnedBody>(wreck)
        .is_none_or(|body| body.owner != owner)
    {
        return;
    }
    let config = &world.resource::<crate::recovery::RecoveryTuning>().0;
    let contact = crate::recovery::bike_contact_point(bike, person.translation);
    let reach = contact - person.translation;
    let direction = (bike.translation + bike.rotation * Vec3::Y * 0.85 - person.translation)
        .with_y(0.)
        .normalize_or_zero();
    let facing = reach.with_y(0.).length() < 0.1
        || (person.rotation * Vec3::Z).dot(direction) >= config.mount_facing;
    if reach.with_y(0.).length() <= config.mount_radius
        && reach.y.abs() <= config.mount_height
        && v.linear.length() <= config.mount_speed
        && facing
    {
        s.input = json!({"label":"one genuine KeyboardInput E edge; no OS-human claim","tick":world.resource::<SimulationClock>().ticks,
            "runner":runner.to_bits(),"owned_wreck":wreck.to_bits(),"horizontal_distance":reach.with_y(0.).length(),"vertical_distance":reach.y.abs(),"wreck_speed":v.linear.length(),"facing":facing});
        emit_key(world, true);
        s.input_pressed = true;
    }
}
fn emit_key(world: &mut World, pressed: bool) {
    emit_key_code(world, KeyCode::KeyE, pressed);
}
fn emit_key_code(world: &mut World, key: KeyCode, pressed: bool) {
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .expect("native primary window");
    world.write_message(bevy::input::keyboard::KeyboardInput {
        key_code: key,
        logical_key: bevy::input::keyboard::Key::Character(
            match key {
                KeyCode::KeyS => "s",
                KeyCode::KeyW => "w",
                _ => "e",
            }
            .into(),
        ),
        state: if pressed {
            bevy::input::ButtonState::Pressed
        } else {
            bevy::input::ButtonState::Released
        },
        text: None,
        repeat: false,
        window,
    });
}
#[cfg(test)]
fn near_brake_pulse_safe(signed_speed: f32, maximum_input_frame_s: f32, dt: f32) -> bool {
    signed_speed.is_finite()
        && maximum_input_frame_s.is_finite()
        && maximum_input_frame_s >= 0.
        && rr_core::reverse::acceleration(
            signed_speed - crate::vehicle::FINISH_BRAKE_MPS2 * maximum_input_frame_s,
            false,
            true,
            1.,
            dt,
        )
        .is_none()
}
/// Exact next-render-frame fixed-step count for the existing smoke clock.
/// No wall FPS, max-delta service-force estimate, or new simulation clock.
fn near_input_ticks(
    manual: std::time::Duration,
    overstep: std::time::Duration,
    step: std::time::Duration,
) -> Result<u128, String> {
    if step.is_zero() {
        return Err("near brake fixed timestep is zero".into());
    }
    overstep
        .as_nanos()
        .checked_add(manual.as_nanos())
        .map(|sum| sum / step.as_nanos())
        .ok_or_else(|| "near brake next-frame budget overflow".into())
}
fn near_input_budget(world: &World) -> Result<u128, String> {
    let Some(bevy::time::TimeUpdateStrategy::ManualDuration(duration)) =
        world.get_resource::<bevy::time::TimeUpdateStrategy>()
    else {
        return Err("held near brake requires actual ManualDuration smoke clock".into());
    };
    let virtual_time = world.resource::<Time<Virtual>>();
    if virtual_time.is_paused()
        || virtual_time.relative_speed_f64() != 1.
        || *duration > virtual_time.max_delta()
    {
        return Err("held near brake unsupported paused/scaled/clamped clock".into());
    }
    let fixed = world.resource::<Time<Fixed>>();
    let count = near_input_ticks(*duration, fixed.overstep(), fixed.timestep())?;
    if count > 1 {
        return Err("held near brake cannot guard multiple next-frame fixed evaluations".into());
    }
    Ok(count)
}
/// Read-only actual pre-force policy observation, after driving has consumed
/// real input edges. No body/velocity/input writes, no contact mutation.
fn observe_near_pre_force(world: &mut World) {
    let Some(s) = world.get_resource::<Trial>() else {
        return;
    };
    if s.done
        || !s.case.as_ref().is_ok_and(|c| c.near)
        || s.brake_pressed_tick.is_none()
        || s.brake_released_tick.is_some()
    {
        return;
    }
    let Some(owner) = s.owner else {
        return;
    };
    let Some(rider) = world.get::<Rider>(owner) else {
        return;
    };
    let Some(transform) = world.get::<Transform>(owner) else {
        return;
    };
    let Some(velocity) = world.get::<Velocity>(owner) else {
        return;
    };
    let force_input_unchanged = world
        .get::<BikeState>(owner)
        .is_some_and(|bike| bike.was_riding)
        && rider.human_controlled()
        && rider.finished.is_none()
        && rider.wasted.is_none()
        && world
            .get::<Recovery>(owner)
            .is_some_and(|r| r.stage == RecoveryStage::Riding)
        && world.resource::<Race>().phase == Phase::Racing;
    let intent = rider.drive_intent;
    let forward = (transform.rotation * Vec3::Z)
        .with_y(0.)
        .normalize_or_zero();
    let actual_velocity = velocity.linear;
    let signed = actual_velocity.dot(forward);
    let dt = world.resource::<Time<Fixed>>().delta_secs();
    let reverse = rr_core::reverse::acceleration(
        signed,
        intent.throttle,
        intent.brake,
        intent.brake_strength(),
        dt,
    );
    let tick = world.resource::<SimulationClock>().ticks;
    let observation = json!({"tick":tick,"phase":"FixedUpdate after final Cleanup::stagger before vehicle::forces",
        "actual_signed_forward_speed":signed,"actual_velocity":velocity.linear.to_array(),
        "actual_forward_axis":forward.to_array(),"actual_drive_intent":format!("{intent:?}"),
        "actual_reverse_policy_acceleration":reverse,"fixed_dt":dt,
        "actual_ordinary_riding_input_unmodified_by_mount_reset":force_input_unchanged,"authority_writes":false});
    let mut s = world.resource_mut::<Trial>();
    if !force_input_unchanged
        || !signed.is_finite()
        || !actual_velocity.is_finite()
        || !forward.is_finite()
        || forward == Vec3::ZERO
    {
        let error = "near pre-force ordinary Riding input/velocity/axis is invalid".to_string();
        if !s.errors.contains(&error) {
            s.errors.push(error);
        }
    }
    // Keep terminal braking observations too, with a bounded rolling tail.
    if s.brake_policy.len() >= 64 {
        s.brake_policy.remove(1);
    }
    s.brake_policy.push(observation);
    if reverse.is_some()
        && !s
            .errors
            .iter()
            .any(|e| e == "near held brake requested actual pre-force reverse")
    {
        s.errors
            .push("near held brake requested actual pre-force reverse".into());
    }
}
fn actual_backend_forward_speed(world: &mut World, owner: Entity) -> Result<f32, String> {
    let mut params = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = params
        .get(world)
        .map_err(|e| format!("near brake backend context {e}"))?;
    let ctx = read
        .single()
        .map_err(|_| "near brake backend context absent")?;
    let body = ctx
        .rigidbody_set
        .entity2body()
        .get(&owner)
        .and_then(|h| ctx.rigidbody_set.bodies.get(*h))
        .ok_or("near brake actual body absent")?;
    let axis = (body.rotation() * Vec3::Z).with_y(0.).normalize_or_zero();
    let signed = body.linvel().dot(axis);
    if !body.linvel().is_finite() || !axis.is_finite() || axis == Vec3::ZERO || !signed.is_finite()
    {
        return Err("near brake actual forward speed/axis is invalid".into());
    }
    Ok(signed)
}
fn current_ecs_forward_speed(world: &World, owner: Entity) -> Result<f32, String> {
    let transform = world
        .get::<Transform>(owner)
        .ok_or("near brake authoritative Transform missing")?;
    let velocity = world
        .get::<Velocity>(owner)
        .ok_or("near brake authoritative Velocity missing")?;
    let axis = (transform.rotation * Vec3::Z)
        .with_y(0.)
        .normalize_or_zero();
    let signed = velocity.linear.dot(axis);
    if !velocity.linear.is_finite()
        || !axis.is_finite()
        || axis == Vec3::ZERO
        || !signed.is_finite()
    {
        return Err("near brake authoritative forward speed/axis is invalid".into());
    }
    Ok(signed)
}
fn release_near_brake(backend: f32, authoritative: f32, dt: f32) -> Result<bool, String> {
    if !backend.is_finite() || !authoritative.is_finite() || !dt.is_finite() || dt <= 0. {
        return Err("near brake dual-frame release observation is invalid".into());
    }
    Ok([backend, authoritative]
        .into_iter()
        .any(|speed| rr_core::reverse::acceleration(speed, false, true, 1., dt).is_some()))
}
fn maybe_near_brake(world: &mut World, s: &mut Trial) {
    let tick = world.resource::<SimulationClock>().ticks;
    let elapsed = tick - s.start.unwrap();
    if s.near_pass_tick.is_some() && s.brake_released_tick.is_none() && elapsed < MAX_TICKS {
        let Some(owner) = s.owner else {
            return;
        };
        let result = near_input_budget(world).and_then(|budget| {
            let backend = actual_backend_forward_speed(world, owner)?;
            let authoritative = current_ecs_forward_speed(world, owner)?;
            let release = release_near_brake(
                backend,
                authoritative,
                world.resource::<Time<Fixed>>().delta_secs(),
            )?;
            Ok((budget, backend, authoritative, release))
        });
        let (budget, signed, ecs_signed, next_reverse) = match result {
            Ok(result) => result,
            Err(error) => {
                if s.brake_pressed_tick.is_some() {
                    emit_key_code(world, KeyCode::KeyS, false);
                    s.brake_released_tick = Some(tick);
                }
                if !s.errors.contains(&error) {
                    s.errors.push(error);
                }
                return;
            }
        };
        let dt = world.resource::<Time<Fixed>>().delta_secs();
        if s.brake_pressed_tick.is_none() {
            if next_reverse {
                let error = "near full-pass brake begins already reverse-eligible".to_string();
                if !s.errors.contains(&error) {
                    s.errors.push(error);
                }
                return;
            }
            emit_key_code(world, KeyCode::KeyS, true);
            s.brake_pressed_tick = Some(tick);
            s.brake_policy.push(json!({"tick":tick,"edge":"pressed",
                "plan":"hold real S across guarded single-fixed-step input frames; release before next eligible reverse force",
                "fixed_dt":dt,"actual_next_fixed_tick_budget":budget,
                "actual_backend_signed_forward_speed":signed,"actual_authoritative_ecs_signed_forward_speed":ecs_signed,"authority_writes":false}));
        } else if next_reverse {
            emit_key_code(world, KeyCode::KeyS, false);
            s.brake_released_tick = Some(tick);
            s.brake_policy.push(json!({"tick":tick,"edge":"released",
                "reason":"current post-step velocity would enter reverse on next force evaluation; actual key release is consumed first",
                "actual_next_fixed_tick_budget":budget,"actual_backend_signed_forward_speed":signed,
                "actual_authoritative_ecs_signed_forward_speed":ecs_signed,
                "either_current_frame_reverse_eligible":true,"authority_writes":false}));
        }
    }
    if s.near_stopped_tick.is_some()
        && !s
            .shot_queue
            .iter()
            .any(|s| s == "braked-and-stopped-after-pass")
        && !s
            .captures
            .iter()
            .any(|s| s["label"] == "braked-and-stopped-after-pass")
    {
        s.shot_queue.push("braked-and-stopped-after-pass".into());
    }
}

fn review(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    if s.done {
        world.insert_resource(s);
        return;
    }
    if s.wall.elapsed().as_secs_f32() > WALL_SECONDS {
        s.errors.push("180s wall watchdog".into());
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    if matches!(
        world.resource::<State<AppScreen>>().get(),
        AppScreen::Boot | AppScreen::Loading
    ) {
        world.insert_resource(s);
        return;
    }
    let case = match &s.case {
        Ok(case) => *case,
        Err(error) => {
            s.errors.push(error.clone());
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
    };
    if !pilot_supported(case) {
        s.errors
            .push("case speed outside implemented 60/120 matrix".into());
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    if s.pending_wall
        .is_some_and(|time| time.elapsed().as_secs_f32() > 15.)
    {
        s.errors
            .push("15s game-window capture acknowledgement bound".into());
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    if s.start.is_none() {
        if !world.resource::<Track>().is_hills() || !crate::online::has_authority(world) {
            s.errors.push("offline Hills required".into());
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        s.owner = world
            .query::<(Entity, &Rider)>()
            .iter(world)
            .find(|(_, r)| r.id == 0)
            .map(|(e, _)| e);
        s.target = world
            .query::<(Entity, &Name)>()
            .iter(world)
            .find(|(_, n)| n.as_str() == source_name(case.species))
            .map(|(e, _)| e);
        if s.owner.is_none() || s.target.is_none() {
            s.errors.push(format!(
                "original player/target missing: {}",
                source_name(case.species)
            ));
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        match super::query_warmup::ready(world) {
            Ok(true) => {}
            Ok(false) => {
                world.insert_resource(s);
                return;
            }
            Err(e) => {
                s.errors.push(e);
                finish(world, &mut s);
                world.insert_resource(s);
                return;
            }
        }
        let ready = global_ready(world) && drawable(world, &[s.target.unwrap()]);
        s.ready_frames = if ready {
            s.ready_frames.saturating_add(1)
        } else {
            0
        };
        if s.ready_frames >= 8
            && let Err(e) = setup(world, &mut s, case)
        {
            s.errors
                .push(format!("single authored setup rejected: {e}"));
            finish(world, &mut s);
        }
    } else {
        if world.resource::<Race>().phase != Phase::Racing {
            s.errors.push(format!(
                "production race left Racing: {:?}",
                world.resource::<Race>().phase
            ));
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        if case.near {
            maybe_near_brake(world, &mut s);
        } else {
            maybe_interact(world, &mut s);
            legal_yield::update(world, &mut s);
        }
        let elapsed = world.resource::<SimulationClock>().ticks - s.start.unwrap();
        if s.rider_recovered
            && !case.near
            && !s.shot_queue.iter().any(|s| s == "rider-recovered")
            && !s.captures.iter().any(|v| v["label"] == "rider-recovered")
        {
            s.shot_queue.push("rider-recovered".into());
        }
        if elapsed >= MAX_TICKS {
            if s.pending.is_none() && s.shot_queue.is_empty() {
                finish(world, &mut s);
            } else if s.capture_wait.is_none() {
                s.capture_wait = Some(Instant::now());
            } else if s
                .capture_wait
                .is_some_and(|t| t.elapsed().as_secs_f32() > 15.)
            {
                s.errors
                    .push("final screenshot acknowledgement bound".into());
                finish(world, &mut s);
            }
        }
    }
    world.insert_resource(s);
}
fn camera(world: &mut World) {
    let Some(s) = world.get_resource::<Trial>() else {
        return;
    };
    if s.done {
        return;
    }
    let Some(target) =
        (if s.shot_queue.first().is_some_and(|label| {
            label == "rider-recovered" || label == "braked-and-stopped-after-pass"
        }) {
            s.owner
        } else {
            s.target
        })
    else {
        return;
    };
    let focus = if let Some(n) = world.get::<Npc>(target)
        && let Some(e) = n.parts.first()
    {
        world.get::<Transform>(*e).copied()
    } else {
        world.get::<Transform>(target).copied()
    };
    if let Some(focus) = focus {
        let pose = Transform::from_translation(focus.translation + Vec3::new(7., 4., 8.))
            .looking_at(focus.translation + Vec3::Y, Vec3::Y);
        for mut t in world
            .query_filtered::<&mut Transform, With<ChaseCamera>>()
            .iter_mut(world)
        {
            *t = pose;
        }
    }
}
fn captured(event: On<ScreenshotCaptured>, mut s: ResMut<Trial>, clock: Res<SimulationClock>) {
    let Some((entity, _, _, _, _)) = s.pending.as_ref() else {
        return;
    };
    if *entity != event.entity {
        return;
    }
    let size = event.image.texture_descriptor.size;
    s.acknowledgement = Some((clock.ticks, size.width, size.height));
}

fn capture_review(world: &mut World) {
    if cow_gait::busy(world) {
        return;
    }
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    if s.done || s.shot_queue.is_empty() {
        world.insert_resource(s);
        return;
    }
    let Some(target) = s.target else {
        world.insert_resource(s);
        return;
    };
    let label = s.shot_queue[0].clone();
    let active = world.get::<Npc>(target).is_some_and(Npc::active);
    let phase_ready = !(label == "separated-physical-bodies" && active
        || label == "pre-contact" && s.contact_tick.is_some());
    if !phase_ready && s.pending.is_none() {
        s.errors.push(format!(
            "{label} capture window expired; current state is not relabelled"
        ));
        s.shot_queue.remove(0);
        world.insert_resource(s);
        return;
    }
    let roots: Vec<_> = if label == "rider-recovered" {
        s.owner.into_iter().collect()
    } else if active {
        vec![target]
    } else {
        s.saved_animal
            .iter()
            .chain(s.saved_cowboy.iter())
            .copied()
            .filter(|e| world.get_entity(*e).is_ok())
            .collect()
    };
    let separated_ready = label != "separated-physical-bodies"
        || (drawable(world, &s.saved_animal.iter().copied().collect::<Vec<_>>())
            && (s
                .case
                .as_ref()
                .is_ok_and(|case| case.species == Species::Cow)
                || drawable(world, &s.saved_cowboy.iter().copied().collect::<Vec<_>>())));
    let ready = global_ready(world) && drawable(world, &roots) && separated_ready;
    if let Some((_, path, request_tick, width, height)) = s.pending.clone() {
        s.pending_ready &= ready && phase_ready;
        if let Some((ack_tick, actual_width, actual_height)) = s.acknowledgement
            && std::fs::metadata(&path).is_ok_and(|m| m.len() > 0)
        {
            let dimensions_match = width == actual_width
                && height == actual_height
                && actual_width > 0
                && actual_height > 0;
            if !dimensions_match {
                s.errors.push("capture dimension mismatch".into());
            }
            if !s.pending_ready {
                s.errors.push(
                    "global/target readiness lost through game-window acknowledgement".into(),
                );
            }
            s.captures.push(json!({"label":label,"file":path,"request_tick":request_tick,"ack_tick":ack_tick,
                "width":actual_width,"height":actual_height,"ready_through_ack":s.pending_ready,"dimensions_match":dimensions_match}));
            s.pending = None;
            s.pending_wall = None;
            s.acknowledgement = None;
            s.shot_queue.remove(0);
        }
        world.insert_resource(s);
        return;
    }
    if !ready {
        world.insert_resource(s);
        return;
    }
    let window = world
        .query_filtered::<(Entity, &Window), With<PrimaryWindow>>()
        .iter(world)
        .map(|(e, w)| (e, w.physical_width(), w.physical_height()))
        .collect::<Vec<_>>();
    let cameras = world
        .query_filtered::<(Entity, &Camera, &GlobalTransform), With<ChaseCamera>>()
        .iter(world)
        .map(|(e, c, t)| (e, c.is_active, t.translation().to_array()))
        .collect::<Vec<_>>();
    if window.len() != 1
        || cameras.len() != 1
        || !cameras[0].1
        || window[0].1 == 0
        || window[0].2 == 0
    {
        s.errors
            .push("ready primary game window/chase camera required".into());
        world.insert_resource(s);
        return;
    }
    let target = world
        .get::<bevy::camera::RenderTarget>(cameras[0].0)
        .cloned()
        .unwrap_or_default();
    let expected = bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(window[0].0));
    if target.normalize(Some(window[0].0)) != expected.normalize(Some(window[0].0)) {
        s.errors
            .push("chase camera is not rendering the captured primary window".into());
        world.insert_resource(s);
        return;
    }
    let label = s.shot_queue[0].clone();
    s.capture_requests.push(json!({"label":label,"tick":world.resource::<SimulationClock>().ticks,
        "primary_window":window[0].0.to_bits(),"physical_dimensions":[window[0].1,window[0].2],"final_camera":cameras[0].2,
        "global_loaded_ready":true,"target_loaded_visible":true,"animal_active":active}));
    s.pending_ready = true;
    s.pending_wall = Some(Instant::now());
    s.acknowledgement = None;
    let path = s.out.join(format!("{:02}-{label}.png", s.captures.len()));
    let entity = world
        .spawn(Screenshot::window(window[0].0))
        .observe(save_to_disk(path.clone()))
        .observe(captured)
        .id();
    s.pending = Some((
        entity,
        path,
        world.resource::<SimulationClock>().ticks,
        window[0].1,
        window[0].2,
    ));
    world.insert_resource(s);
}
fn finish(world: &mut World, s: &mut Trial) {
    legal_yield::release(world);
    if s.done {
        return;
    }
    s.done = true;
    let mounted = s.case.as_ref().is_ok_and(|c| c.species == Species::Mount);
    let expected_cowboy = if world.resource::<crate::biomechanics::Settings>().enabled {
        16
    } else {
        11
    };
    let separate = s.saved_animal.len() == 10
        && (!mounted
            || (s.saved_cowboy.len() == expected_cowboy
                && s.saved_animal.is_disjoint(&s.saved_cowboy)));
    let contact = s.contact_tick.is_some()
        && s.knockdown_tick.is_some()
        && s.rider_fell
        && (s.independent_probe_hits > 0
            || s.pre_response_confirmed_probe_hits > 0
            || s.canonical_active_pair_probe_hits > 0);
    let lifecycle = s.restored_tick.is_some() && s.cleanup_clear && s.restored_root_valid;
    let recovery = s.rider_recovered
        && s.finite
        && s.owner
            .and_then(|e| world.get::<Recovery>(e))
            .is_some_and(|r| r.rescues == 0);
    let captures_on_disk = !s.captures.is_empty()
        && s.captures.iter().all(|capture| {
            capture["file"]
                .as_str()
                .is_some_and(|path| std::fs::metadata(path).is_ok_and(|m| m.len() > 0))
        });
    let near = s.case.as_ref().is_ok_and(|case| case.near);
    let requested_speed = s.case.as_ref().map_or(0., |case| case.speed * 3.6);
    let no_target_owned_bodies = s.target.is_some_and(|target| {
        world
            .query::<&OwnedBody>()
            .iter(world)
            .all(|body| body.owner != target)
    });
    let near_actor_unchanged = s.target.is_some_and(|target| {
        world
            .get::<Npc>(target)
            .is_some_and(|npc| npc.active() && npc.parts.is_empty())
    }) && no_target_owned_bodies
        && s.saved_animal.is_empty()
        && s.saved_cowboy.is_empty()
        && s.restored_root_valid;
    let near_rider_healthy = !s.rider_fell
        && s.owner.is_some_and(|owner| {
            world
                .get::<Recovery>(owner)
                .is_some_and(|r| r.stage == RecoveryStage::Riding && r.rescues == 0)
        });
    let near_pass = near
        && s.near_was_behind
        && s.near_pass_tick.is_some()
        && s.near_closest_requested
        && s.near_interval_count > 0
        && s.near_pair_hit_intervals == 0
        && s.near_clearance_lower > 0.
        && s.contact_tick.is_none()
        && s.knockdown_tick.is_none()
        && near_actor_unchanged
        && near_rider_healthy
        && s.brake_pressed_tick.is_some()
        && s.brake_released_tick.is_some()
        && s.brake_actual_tick.is_some()
        && s.near_stopped_tick.is_some();
    let actual_speed_and_carry_recorded =
        !s.backend_approach.is_empty() && (near || !s.carry_samples.is_empty());
    let original_hit_contract = contact && separate && lifecycle && recovery;
    let original_complete = (if near {
        near_pass
    } else {
        original_hit_contract
    }) && (!s
        .case
        .as_ref()
        .is_ok_and(|case| case.speed.to_bits() == (120.0_f32 / 3.6).to_bits())
        || actual_speed_and_carry_recorded)
        && s.finite
        && s.errors.is_empty()
        && s.foreign.is_empty()
        && s.captures.len() >= 4
        && captures_on_disk;
    let complete = original_complete && legal_yield::completed_or_disabled(world);
    let mut report = json!({"verifier":"original-animal-contact-matrix/v4-held-brake","native_case_completed":complete,
        "case":s.name,"requested_case_parsed":format!("{:?}",s.case),"pilot_supported":s.case.as_ref().is_ok_and(|case|pilot_supported(*case)),
        "coverage":"one requested case of16: mount/cow x default/baseline x hit/near x60/120; aggregate matrix completion needs16 separate matched receipts; no full-course/moving-car-carry claim",
        "requested_mode":if near{"near"}else{"hit"},"requested_speed_kmh":requested_speed,
        "actual_backend_approach":s.backend_approach,"actual_postphysics_animal_carry":s.carry_samples,"actual_speed_and_carry_recorded":actual_speed_and_carry_recorded,
        "near_pass":{"completed":near_pass,"was_fully_behind":s.near_was_behind,"fully_ahead_tick":s.near_pass_tick,"closest_view_requested":s.near_closest_requested,
            "actual_full_collider_intervals":s.near_interval_count,"intersecting_intervals":s.near_pair_hit_intervals,"minimum_interval_clearance_lower_m":s.near_clearance_lower,"minimum_sampled_clearance_upper_m":s.near_clearance_upper,"closest_interval":s.near_closest,
            "target_unchanged":near_actor_unchanged,"rider_no_fall_no_rescue":near_rider_healthy,"brake_press_tick":s.brake_pressed_tick,"brake_release_tick":s.brake_released_tick,"actual_brake_tick":s.brake_actual_tick,"actual_stopped_tick":s.near_stopped_tick,"brake_policy_observations":s.brake_policy,
            "input_scope":"two real KeyS edges after full-volume pass; one physics-advancing input frame only, then brake-off coasting and actual near-zero stop witness; no authority writes/human claim",
            "geometry_scope":"all actual original backend colliders including animated children; rigid endpoint fixed-interval sweep/distance bound, not exact intrastep articulation"},
        "setup":s.setup,"preflight":s.preflight,"events":s.events,"samples":s.samples,"first_physical_batches":s.batches,"foreign_contacts":s.foreign,
        "opt_in_respawn_diagnostics":world.get_resource::<crate::npc::RespawnProbe>().map(|probe|probe.rows()),
        "opt_in_post_remount_yield_preflight":yield_probe::report(world),
        "real_pair_observed":s.contact_tick,"animal_knockdown":s.knockdown_tick,"natural_restoration":s.restored_tick,
        "expected_animal_physical_parts":10,"expected_cowboy_physical_parts":if mounted {expected_cowboy}else{0},
        "independent_continuous_probe_hits":s.independent_probe_hits,"postsolver_probe_intervals_evaluated":s.postsolver_probe_intervals,"independent_pre_response_solver_confirmed_probe_hits":s.pre_response_confirmed_probe_hits,"independent_pre_response_canonical_active_pair_probe_hits":s.canonical_active_pair_probe_hits,"postsolver_probe_scope":"actual endpoint zero-distance sweep; raw result retained even when speculative solver prevents interpenetration","actual_live_fullbody_static_checks":s.live_static_checks,"live_static_leaf_geometry":s.live_geometry,
        "separate_physical_batches":separate,"original_part_entities_retired":s.cleanup_clear,"restored_root_and_child_colliders_valid":s.restored_root_valid});
    let extra = json!({"initial_target_non_sensor_colliders":s.original_target_colliders,"rider_fell":s.rider_fell,"rider_recovered":s.rider_recovered,"finite":s.finite,
        "one_bounded_keyboard_edge":s.input,"capture_requests":s.capture_requests,"captures":s.captures,"acknowledged_pngs_nonempty_on_disk":captures_on_disk,"pending_capture":s.pending.as_ref().map(|p|p.0.to_bits()),"errors":s.errors,
        "observed_contact_and_separation":contact&&separate,"independent_contact_outcome":contact&&separate&&s.foreign.is_empty(),"independent_cleanup_outcome":lifecycle,"independent_recovery_outcome":recovery,
        "requirement_closures":[],"human_approval":false,"performance_evidence":false,"moving_vehicle_120_60_gate":"separate moving-car gate: not claimed by this animal matrix",
        "limits":["source-only until actual runner receipt; a process crash is never completion",
            "no target pose/phase/health, injected hit/contact, foreign retirement or per-tick speed/control writes; near uses two genuine brake input edges after full pass",
            "one initial player pose/motion; one optional real KeyboardInput E edge with authoritative distance guard",
            "mounted forecast uses same production supported root and per-phase leg bindings; actual near proof includes current animated child colliders; no analytic intrastep articulation claim",
            "all original animals/traffic remain; live interference invalidates clean attribution",
            "40simulation-second measurement plus15s bounded final capture drain;180wall watchdog; no forced cleanup or rescue",
            "raw source/binary/GPU/window provenance must be retained by runner"]});
    let Value::Object(extra) = extra else {
        unreachable!("report extension is an object")
    };
    report
        .as_object_mut()
        .expect("report is an object")
        .extend(extra);
    if let Some(gait) = cow_gait::report(world) {
        report["supplementary_cow_gait"] = gait;
    }
    if let Some(witness) = fall_render_witness::report(world) {
        report["mounted_fall_render_witness"] = witness;
    }
    if let Some(motion) = cow_motion::report(world) {
        report["actual_cow_motion"] = motion;
    }
    if let Some(study) = legal_yield::report(world) {
        report["verifier"] = json!("extra-real-input-cow-yield-diagnostic/v1");
        report["original_e_only_16_case_protocol"] = json!(false);
        report["extra_real_input_variant"] = study;
        report["unmodified_acceptance_expression"] = json!(original_complete);
        report["limits"].as_array_mut().unwrap().push(json!("EXTRA real S2.5m reverse/W stop/OFF diagnostic; not the original E-only16-case protocol; original40s/foreign/fall/cleanup/capture assertions unchanged"));
    }
    std::fs::write(
        s.out.join("animal-native-pilot.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .expect("write animal pilot report");
    world.write_message(if complete {
        AppExit::Success
    } else {
        AppExit::error()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flattened_original_compounds_preserve_transformed_leaf_contacts_and_gaps() {
        let child = Vec3::new(1., 0., 0.);
        let child_rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let sources = vec![
            (
                Vec3::new(-2., 1., 0.),
                Quat::from_rotation_y(0.6),
                Collider::compound(vec![
                    (child, child_rotation, Collider::cuboid(1.2, 0.25, 0.2)),
                    (Vec3::new(-1., 0., 3.), Quat::IDENTITY, Collider::ball(0.3)),
                ]),
            ),
            (
                Vec3::new(6., 1., 4.),
                Quat::from_rotation_y(-0.4),
                Collider::compound(vec![
                    (
                        Vec3::Y,
                        Quat::from_rotation_z(0.3),
                        Collider::capsule_y(0.4, 0.2),
                    ),
                    (
                        Vec3::new(2., 0., 0.),
                        Quat::from_rotation_x(0.2),
                        Collider::cuboid(0.3, 0.4, 0.5),
                    ),
                ]),
            ),
        ];
        let mut leaves = Vec::new();
        let mut rows = Vec::new();
        for (position, rotation, shape) in &sources {
            flatten_query_shape(
                &shape.raw,
                *position,
                *rotation,
                &mut Vec::new(),
                &mut leaves,
                &mut rows,
            )
            .unwrap();
        }
        assert_eq!(leaves.len(), 4);
        assert_eq!(rows.len(), 4);
        assert!(
            leaves
                .iter()
                .all(|(_, _, shape)| shape.raw.as_composite_shape().is_none())
        );
        let centre = sources[0].0 + sources[0].1 * child;
        let axis = sources[0].1 * child_rotation;
        let probes = [
            (centre, true),
            (centre + axis * Vec3::X * 0.9, true),
            (sources[0].0 + sources[0].1 * Vec3::new(-1., 0., 3.), true),
            (sources[1].0 + sources[1].1 * Vec3::Y, true),
            (Vec3::new(0., 1., 0.), false), // Empty gap inside overall AABB.
            (centre + axis * Vec3::Z * 0.9, false), // Detect wrong child rotation.
            (Vec3::new(30., 1., 30.), false),
        ];
        let flattened = Collider::compound(leaves); // Must not panic on nested composites.
        let probe = Collider::ball(0.03);
        for (point, expected_hit) in probes {
            let point_pose = pose(&Transform::from_translation(point));
            let mut union_hit = false;
            let mut union_distance = f32::INFINITY;
            for (position, rotation, shape) in &sources {
                let source_pose =
                    pose(&Transform::from_translation(*position).with_rotation(*rotation));
                union_hit |= bevy_rapier3d::parry::query::intersection_test(
                    &source_pose,
                    shape.raw.as_ref(),
                    &point_pose,
                    probe.raw.as_ref(),
                )
                .unwrap()
                .intersecting;
                union_distance = union_distance.min(
                    bevy_rapier3d::parry::query::distance(
                        &source_pose,
                        shape.raw.as_ref(),
                        &point_pose,
                        probe.raw.as_ref(),
                    )
                    .unwrap()
                    .distance,
                );
            }
            let actual_hit = bevy_rapier3d::parry::query::intersection_test(
                &bevy_rapier3d::rapier::math::Pose::IDENTITY,
                flattened.raw.as_ref(),
                &point_pose,
                probe.raw.as_ref(),
            )
            .unwrap()
            .intersecting;
            let actual_distance = bevy_rapier3d::parry::query::distance(
                &bevy_rapier3d::rapier::math::Pose::IDENTITY,
                flattened.raw.as_ref(),
                &point_pose,
                probe.raw.as_ref(),
            )
            .unwrap()
            .distance;
            assert_eq!(union_hit, expected_hit, "control probe {point:?}");
            assert_eq!(actual_hit, union_hit, "flattened probe {point:?}");
            assert!(
                (actual_distance - union_distance).abs() < 1e-5,
                "query-equivalence distance at {point:?}: {actual_distance}/{union_distance}"
            );
        }
    }

    #[test]
    fn query_flatten_rejects_unsupported_composites_and_invalid_original_poses() {
        let mesh = Collider::trimesh(vec![Vec3::ZERO, Vec3::X, Vec3::Z], vec![[0, 1, 2]]).unwrap();
        let mut leaves = Vec::new();
        let mut rows = Vec::new();
        let error = flatten_query_shape(
            &mesh.raw,
            Vec3::ZERO,
            Quat::IDENTITY,
            &mut Vec::new(),
            &mut leaves,
            &mut rows,
        )
        .unwrap_err();
        assert!(error.contains("unsupported noncompound composite"));
        assert!(leaves.is_empty() && rows.is_empty());
        let ball = Collider::ball(0.2);
        let error = flatten_query_shape(
            &ball.raw,
            Vec3::new(f32::NAN, 0., 0.),
            Quat::IDENTITY,
            &mut Vec::new(),
            &mut leaves,
            &mut rows,
        )
        .unwrap_err();
        assert!(error.contains("invalid original compound pose"));
        let error = flatten_query_shape(
            &ball.raw,
            Vec3::ZERO,
            Quat::from_xyzw(0., 0., 0., 0.),
            &mut Vec::new(),
            &mut leaves,
            &mut rows,
        )
        .unwrap_err();
        assert!(error.contains("invalid original compound pose"));
        assert!(leaves.is_empty() && rows.is_empty());
    }

    #[test]
    fn independent_original_body_interval_detects_crossing_and_separated_path() {
        let a = Collider::cuboid(0.5, 0.5, 0.5);
        let b = Collider::cuboid(0.5, 0.5, 0.5);
        let start = Transform::from_xyz(0., 0., -3.);
        let end = Transform::from_xyz(0., 0., 3.);
        let target = Transform::IDENTITY;
        let (hit, _) = pair_probe(&start, &end, &target, &target, &a, &b).unwrap();
        assert!(
            hit,
            "continuous physical interval cannot miss an between-endpoint impact"
        );
        let far = Transform::from_xyz(5., 0., 0.);
        let (hit, proof) = pair_probe(&start, &end, &far, &far, &a, &b).unwrap();
        assert!(!hit);
        assert!(proof["actual_root_interval_lower_m"].as_f64().unwrap() > 0.);
    }

    fn physical_probe_case(lateral: f32) -> (usize, usize, f32) {
        use bevy::ecs::system::SystemState;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        let moving = app
            .world_mut()
            .spawn((
                RigidBody::Dynamic,
                Collider::cuboid(0.5, 0.5, 0.5),
                GravityScale(0.),
                Transform::from_xyz(lateral, 0., -4.),
                Velocity::linear(Vec3::Z * 20.),
            ))
            .id();
        let target = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                Collider::cuboid(0.5, 0.5, 0.5),
                Transform::IDENTITY,
            ))
            .id();
        let mut previous = None;
        let mut qualified = 0;
        let mut impulses = 0;
        for tick in 0..40 {
            app.update();
            let world = app.world_mut();
            let mut params = SystemState::<ReadRapierContext>::new(world);
            let read = params.get(world).unwrap();
            let ctx = read.single().unwrap();
            if let Some(previous) = previous.as_ref() {
                let (hit, proof) = pre_response_probe(
                    &ctx,
                    previous,
                    tick,
                    1. / 60.,
                    (moving, target),
                    (moving, target),
                )
                .unwrap();
                qualified += usize::from(hit);
                let actual = matched_positive_solver_impulse(&ctx, moving, target).0;
                impulses += usize::from(actual);
                if hit {
                    assert!(actual, "geometry alone cannot qualify: {proof}");
                }
            }
            previous = Some(backend_probe_frame(&ctx, moving, target, tick).unwrap());
        }
        let z = app.world().get::<Transform>(moving).unwrap().translation.z;
        (qualified, impulses, z)
    }
    #[test]
    fn pre_response_geometric_probe_requires_actual_pair_impulse_and_rejects_full_volume_near_pass()
    {
        let (qualified, impulses, _) = physical_probe_case(0.);
        assert!(
            impulses > 0,
            "real dynamic/fixed response required, no injected message/contact"
        );
        assert!(
            qualified > 0,
            "full-shape predicted contact must coincide with actual positive same-point solver impulse"
        );
        let (qualified, impulses, end_z) = physical_probe_case(2.);
        assert_eq!(qualified, 0);
        assert_eq!(impulses, 0);
        assert!(
            end_z > 2.,
            "negative must complete an actual full-volume pass"
        );
    }

    fn speculative_pair_case(speed: f32, lateral: f32) -> (usize, usize, usize, usize) {
        use bevy::ecs::system::SystemState;
        let dt = 1.0_f32 / 60.;
        let prediction =
            bevy_rapier3d::rapier::dynamics::IntegrationParameters::default().prediction_distance();
        let gap = if speed > 0. {
            speed * dt * 2. + prediction * 0.5
        } else {
            prediction * 0.5
        };
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        let moving = app
            .world_mut()
            .spawn((
                RigidBody::KinematicVelocityBased,
                Collider::cuboid(0.5, 0.5, 0.5),
                ActiveCollisionTypes::all(),
                Transform::from_xyz(lateral, 0., -1. - gap),
                Velocity::linear(Vec3::Z * speed),
            ))
            .id();
        let target = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                Collider::cuboid(0.5, 0.5, 0.5),
                ActiveCollisionTypes::all(),
                Transform::IDENTITY,
            ))
            .id();
        let mut previous = None;
        let mut canonical_geometry = 0;
        let mut positive_gap_zero_impulse = 0;
        let mut active_without_geometry = 0;
        let mut no_pair = 0;
        for tick in 0..10 {
            app.update();
            let world = app.world_mut();
            let mut params = SystemState::<ReadRapierContext>::new(world);
            let read = params.get(world).unwrap();
            let ctx = read.single().unwrap();
            if let Some(previous) = previous.as_ref() {
                let (impulse_hit, proof) = pre_response_probe(
                    &ctx,
                    previous,
                    tick,
                    dt,
                    (moving, target),
                    (moving, target),
                )
                .unwrap();
                let (canonical, actual) =
                    canonical_active_solid_pair(&ctx, (moving, target), (moving, target));
                if actual["exact_current_active_pair"] == false {
                    no_pair += 1;
                }
                let predicted = proof["independent_predicted_full_shape_hit"]
                    .as_bool()
                    .unwrap_or(false);
                if canonical && !predicted {
                    active_without_geometry += 1;
                }
                if proof["independent_predicted_hit_with_canonical_active_solid_pair"] == true {
                    canonical_geometry += 1;
                    assert!(canonical && predicted);
                    let positive_gap =
                        actual["matched_points"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|p| {
                                p["within_actual_backend_band"] == true
                                    && p["same_geometric_point_distance"]
                                        .as_f64()
                                        .is_some_and(|d| d > 0.)
                            });
                    if positive_gap && !matched_positive_solver_impulse(&ctx, moving, target).0 {
                        positive_gap_zero_impulse += 1;
                        assert!(
                            !impulse_hit,
                            "distinct canonical method must not pretend impulse was applied"
                        );
                    }
                }
            }
            previous = Some(backend_probe_frame(&ctx, moving, target, tick).unwrap());
        }
        (
            canonical_geometry,
            positive_gap_zero_impulse,
            active_without_geometry,
            no_pair,
        )
    }

    fn captured_native_dynamic_ccd_speculative_case() -> (usize, usize) {
        use bevy::ecs::system::{RunSystemOnce, SystemState};
        // Exact f32 prior frame from frozen1f80/e504 tick145; actual backend
        // velocities, not the nominal walking derivative or injected contacts.
        let bike_pose = Transform::from_translation(Vec3::new(
            f32::from_bits(0xc40b6d94),
            f32::from_bits(0x428c0bc1),
            f32::from_bits(0x459a1d6e),
        ))
        .with_rotation(Quat::from_xyzw(
            f32::from_bits(0x316da190),
            f32::from_bits(0xbd625d47),
            f32::from_bits(0x2ec765a8),
            f32::from_bits(0x3f7f9bd8),
        ));
        let mount_pose = Transform::from_translation(Vec3::new(
            f32::from_bits(0xc40b6433),
            f32::from_bits(0x428bfd71),
            f32::from_bits(0x459a2975),
        ))
        .with_rotation(Quat::from_xyzw(
            0.,
            f32::from_bits(0x3f3ebcfd),
            0.,
            f32::from_bits(0xbf2abf86),
        ));
        let incoming = Vec3::new(
            f32::from_bits(0xbfe418d4),
            f32::from_bits(0x3d6c5eb1),
            f32::from_bits(0x4180635d),
        );
        let substeps = rr_content::biomechanics::Config::from_json(include_str!(
            "../../content/biomechanics.json"
        ))
        .unwrap()
        .physics_substeps;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(TimestepMode::Fixed {
            dt: 1. / 60.,
            substeps,
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ))
        .insert_resource(VehiclePhysicsAdapter::Dynamic)
        .insert_resource(
            crate::vehicle::Tuning::from_json(include_str!("../../content/handling.json")).unwrap(),
        );
        let moving = app.world_mut().spawn((Rider::new(0), bike_pose)).id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        *app.world_mut().get_mut::<Velocity>(moving).unwrap() = Velocity {
            linear: incoming,
            angular: Vec3::new(
                f32::from_bits(0xb3951c21),
                f32::from_bits(0x22118c10),
                f32::from_bits(0xb1a179d0),
            ),
        };
        // Frozen actual mounted root compound from unchanged production source;
        // exclude animated children because the recorded event is root/root.
        let target = app
            .world_mut()
            .spawn((
                RigidBody::KinematicVelocityBased,
                mount_pose,
                Velocity::linear(Vec3::new(
                    f32::from_bits(0x3c6fffff),
                    f32::from_bits(0xbb6fffff),
                    0.,
                )),
                Collider::compound(vec![
                    (
                        Vec3::new(0., 1.34, 0.),
                        Quat::IDENTITY,
                        Collider::cuboid(0.41, 0.44, 0.98),
                    ),
                    (
                        Vec3::new(0., 1.91, 0.85),
                        Quat::IDENTITY,
                        Collider::cuboid(0.25, 0.41, 0.55),
                    ),
                    (
                        Vec3::new(0., 2.35, -0.1),
                        Quat::IDENTITY,
                        Collider::capsule_y(0.33, 0.19),
                    ),
                ]),
                Friction::coefficient(0.65),
                ActiveCollisionTypes::all(),
            ))
            .id();
        app.update();
        // Synchronize the one initial state without advancing it; afterwards
        // no body/velocity/contact writes, only ordinary accepted physics steps.
        {
            let world = app.world_mut();
            let mut configs = world.query::<&mut RapierConfiguration>();
            for mut config in configs.iter_mut(world) {
                config.physics_pipeline_active = false;
            }
        }
        app.world_mut().run_schedule(FixedUpdate);
        let mut previous = {
            let world = app.world_mut();
            let mut params = SystemState::<ReadRapierContext>::new(world);
            let read = params.get(world).unwrap();
            let ctx = read.single().unwrap();
            backend_probe_frame(&ctx, moving, target, 0).unwrap()
        };
        {
            let world = app.world_mut();
            let mut configs = world.query::<&mut RapierConfiguration>();
            for mut config in configs.iter_mut(world) {
                config.physics_pipeline_active = true;
            }
        }
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        let mut canonical_geometry = 0;
        let mut zero_impulse_positive_gap = 0;
        for tick in 1..=8 {
            app.update();
            let world = app.world_mut();
            let mut params = SystemState::<ReadRapierContext>::new(world);
            let read = params.get(world).unwrap();
            let ctx = read.single().unwrap();
            let (impulse_hit, proof) = pre_response_probe(
                &ctx,
                &previous,
                tick,
                1. / 60.,
                (moving, target),
                (moving, target),
            )
            .unwrap();
            if proof["independent_predicted_hit_with_canonical_active_solid_pair"] == true {
                canonical_geometry += 1;
                let actual = &proof["canonical_active_solid_pair"];
                let positive_gap =
                    actual["matched_points"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|point| {
                            point["within_actual_backend_band"] == true
                                && point["same_geometric_point_distance"]
                                    .as_f64()
                                    .is_some_and(|distance| distance > 0.)
                        });
                if positive_gap && !matched_positive_solver_impulse(&ctx, moving, target).0 {
                    zero_impulse_positive_gap += 1;
                    assert!(!impulse_hit);
                }
            }
            previous = backend_probe_frame(&ctx, moving, target, tick).unwrap();
        }
        (canonical_geometry, zero_impulse_positive_gap)
    }
    #[test]
    fn canonical_active_zero_impulse_speculative_pair_corroborates_only_predicted_full_shape_hit() {
        let (geometry, zero_impulse) = captured_native_dynamic_ccd_speculative_case();
        assert!(
            geometry > 0,
            "actual enabled nonsensor backend pair plus independent zero-margin geometry"
        );
        assert!(
            zero_impulse > 0,
            "must exercise POSITIVE-gap same-active-point ZERO-impulse case, no synthetic contacts"
        );
        let (geometry, _, active_without_geometry, _) = speculative_pair_case(0., 0.);
        assert_eq!(
            geometry, 0,
            "actual active speculative pair alone is insufficient"
        );
        assert!(
            active_without_geometry > 0,
            "stationary separated actual pair must remain active inside canonical band"
        );
        let (geometry, zero_impulse, _, no_pair) = speculative_pair_case(1., 2.);
        assert_eq!(geometry, 0);
        assert_eq!(zero_impulse, 0);
        assert!(
            no_pair > 0,
            "real full-volume lateral near-pass has no pair"
        );
    }
    #[test]
    fn canonical_contact_band_uses_actual_prediction_and_skins_without_extra_margin() {
        let prediction =
            bevy_rapier3d::rapier::dynamics::IntegrationParameters::default().prediction_distance();
        let skins = [0.003_f32, 0.004_f32];
        let actual_band = prediction + skins[0] + skins[1];
        assert!(canonical_point_in_band(
            actual_band,
            actual_band,
            actual_band
        ));
        assert!(!canonical_point_in_band(
            actual_band.next_up(),
            actual_band,
            actual_band
        ));
        assert!(!canonical_point_in_band(
            actual_band,
            actual_band.next_up(),
            actual_band
        ));
        assert!(!canonical_point_in_band(0., f32::NAN, actual_band));
        assert!(!canonical_point_in_band(0., 0., f32::INFINITY));
    }

    fn clearance_frame(
        tick: u64,
        owner: Entity,
        target: Entity,
        child: Entity,
        bike: Vec3,
        child_position: Vec3,
    ) -> BackendProbeFrame {
        let collider = |entity, root, position| BackendProbeCollider {
            entity,
            root,
            pose: Transform::from_translation(position),
            shape: Collider::cuboid(0.5, 0.5, 0.5),
            linear_velocity_at_collider: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
        };
        BackendProbeFrame {
            tick,
            colliders: vec![
                collider(owner, owner, bike),
                collider(target, target, Vec3::new(5., 0., 0.)),
                collider(child, target, child_position),
            ],
        }
    }
    #[test]
    fn full_near_interval_sees_child_collision_and_true_completed_volume_pass() {
        let mut world = World::new();
        let owner = world.spawn_empty().id();
        let target = world.spawn_empty().id();
        let child = world.spawn_empty().id();
        let before = clearance_frame(1, owner, target, child, Vec3::new(0., 0., -3.), Vec3::ZERO);
        let after = clearance_frame(2, owner, target, child, Vec3::new(0., 0., 3.), Vec3::ZERO);
        let collision = actual_frame_clearance(&before, &after, owner, target).unwrap();
        assert_eq!(
            collision.pairs, 2,
            "root AND actual child volume must participate"
        );
        assert!(
            collision.hit,
            "clear root cannot hide a child full-volume crossing"
        );
        let before = clearance_frame(
            1,
            owner,
            target,
            child,
            Vec3::new(2., 0., -3.),
            Vec3::new(0., 0., 5.),
        );
        let after = clearance_frame(
            2,
            owner,
            target,
            child,
            Vec3::new(2., 0., 3.),
            Vec3::new(0., 0., 5.),
        );
        let clear = actual_frame_clearance(&before, &after, owner, target).unwrap();
        assert!(!clear.hit && clear.lower > 0.);
        let bike = frame_forward_range(&after, owner, Vec3::Z, Vec3::ZERO).unwrap();
        let animal = frame_forward_range(&after, target, Vec3::Z, Vec3::ZERO).unwrap();
        assert!(
            bike.0 <= animal.1,
            "passing only root is NOT completed full-animal pass"
        );
        let completed = clearance_frame(
            3,
            owner,
            target,
            child,
            Vec3::new(2., 0., 8.),
            Vec3::new(0., 0., 5.),
        );
        assert!(
            actual_frame_clearance(&after, &completed, owner, target)
                .unwrap()
                .lower
                > 0.
        );
        assert!(
            frame_forward_range(&completed, owner, Vec3::Z, Vec3::ZERO)
                .unwrap()
                .0
                > frame_forward_range(&completed, target, Vec3::Z, Vec3::ZERO)
                    .unwrap()
                    .1
        );
    }

    #[test]
    fn bounded_near_brake_pulse_uses_existing_reverse_entry_policy() {
        let dt = 1. / 60.;
        let maximum_frame = 0.25 + dt;
        assert!(near_brake_pulse_safe(60. / 3.6, maximum_frame, dt));
        assert!(near_brake_pulse_safe(120. / 3.6, maximum_frame, dt));
        assert!(!near_brake_pulse_safe(0., maximum_frame, dt));
        assert!(!near_brake_pulse_safe(f32::NAN, maximum_frame, dt));
        assert!(!near_brake_pulse_safe(
            crate::vehicle::FINISH_BRAKE_MPS2 * maximum_frame,
            maximum_frame,
            dt
        ));
    }

    #[test]
    fn held_near_brake_exact_frame_budget_and_reverse_boundary() {
        use std::time::Duration;
        let dt = Duration::from_secs_f64(1. / 60.);
        assert_eq!(near_input_ticks(dt, Duration::ZERO, dt).unwrap(), 1);
        assert_eq!(
            near_input_ticks(Duration::ZERO, Duration::ZERO, dt).unwrap(),
            0
        );
        assert_eq!(near_input_ticks(dt * 2, Duration::ZERO, dt).unwrap(), 2);
        assert!(near_input_ticks(dt, Duration::ZERO, Duration::ZERO).is_err());
        // A service-brake step may cross into the near-zero region. Its
        // AFTER-step eligibility is not evidence reverse force was applied.
        assert!(rr_core::reverse::acceleration(0.2, false, true, 1., dt.as_secs_f32()).is_none());
        assert!(rr_core::reverse::acceleration(0.03, false, true, 1., dt.as_secs_f32()).is_some());
        assert!(rr_core::reverse::acceleration(0.03, false, false, 1., dt.as_secs_f32()).is_none());
    }

    #[test]
    fn held_near_brake_rejects_unsupported_real_clock_resources() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let dt = Duration::from_secs_f64(1. / 60.);
        let mut world = World::new();
        world.insert_resource(Time::<Virtual>::default());
        world.insert_resource(Time::<Fixed>::from_hz(60.));
        world.insert_resource(TimeUpdateStrategy::ManualDuration(dt));
        assert_eq!(near_input_budget(&world).unwrap(), 1);
        world.insert_resource(TimeUpdateStrategy::ManualDuration(dt * 2));
        assert!(near_input_budget(&world).is_err());
        world.insert_resource(TimeUpdateStrategy::Automatic);
        assert!(near_input_budget(&world).is_err());
        world.insert_resource(TimeUpdateStrategy::ManualDuration(dt));
        world.resource_mut::<Time<Virtual>>().pause();
        assert!(near_input_budget(&world).is_err());
        world.resource_mut::<Time<Virtual>>().unpause();
        world.resource_mut::<Time<Virtual>>().set_relative_speed(2.);
        assert!(near_input_budget(&world).is_err());
    }

    #[test]
    fn held_near_brake_releases_for_either_authoritative_or_backend_axis() {
        let mut world = World::new();
        let owner = world
            .spawn((Transform::default(), Velocity::linear(Vec3::X)))
            .id();
        let ecs = current_ecs_forward_speed(&world, owner).unwrap();
        let backend_axis = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Vec3::Z;
        let backend = Vec3::X.dot(backend_axis);
        let dt = 1. / 60.;
        assert!(backend > 0.9 && ecs == 0.);
        assert!(release_near_brake(backend, ecs, dt).unwrap());
        assert!(release_near_brake(ecs, backend, dt).unwrap());
        assert!(rr_core::reverse::acceleration(ecs, false, false, 1., dt).is_none());
        assert!(!release_near_brake(backend, backend, dt).unwrap());
        world.entity_mut(owner).remove::<Velocity>();
        assert!(current_ecs_forward_speed(&world, owner).is_err());
        assert!(release_near_brake(f32::NAN, backend, dt).is_err());
    }

    #[test]
    fn held_near_brake_real_key_release_survives_zero_fixed_frames() {
        use crate::controls::{Bindings, Controls};
        use bevy::input::{InputPlugin, InputSystems};
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        #[derive(Resource, Default)]
        struct FixedBrakes(Vec<bool>);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
            .insert_resource(Time::<Fixed>::from_hz(60.))
            .insert_resource(Bindings::parse(include_str!("../../content/input.json")).unwrap())
            .init_resource::<Controls>()
            .init_resource::<crate::settings::Preferences>()
            .init_resource::<crate::settings::SettingsPanel>()
            .init_resource::<Race>()
            .init_resource::<FixedBrakes>()
            .add_systems(PreUpdate, crate::controls::capture.after(InputSystems))
            .add_systems(
                FixedUpdate,
                |controls: Res<Controls>, mut samples: ResMut<FixedBrakes>| {
                    samples.0.push(controls.buffer.held.brake)
                },
            );
        app.world_mut().spawn(PrimaryWindow);
        app.world_mut().spawn((Rider::new(0), Recovery::default()));
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.update();
        emit_key_code(app.world_mut(), KeyCode::KeyS, true);
        app.update();
        assert!(app.world().resource::<Controls>().buffer.held.brake);
        app.update();
        assert!(app.world().resource::<Controls>().buffer.held.brake);
        assert!(app.world().resource::<FixedBrakes>().0.is_empty());
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1. / 60.,
        )));
        app.update();
        assert_eq!(app.world().resource::<FixedBrakes>().0, vec![true]);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        emit_key_code(app.world_mut(), KeyCode::KeyS, false);
        app.update();
        assert!(!app.world().resource::<Controls>().buffer.held.brake);
        assert_eq!(app.world().resource::<FixedBrakes>().0, vec![true]);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1. / 60.,
        )));
        app.update();
        assert_eq!(app.world().resource::<FixedBrakes>().0, vec![true, false]);
        assert!(
            rr_core::reverse::acceleration(
                0.03,
                false,
                app.world().resource::<Controls>().buffer.held.brake,
                1.,
                1. / 60.
            )
            .is_none()
        );
    }

    #[test]
    fn near_visibility_requires_exact_initial_mode_and_actual_inherited_visibility() {
        let mut world = World::new();
        let target = world
            .spawn((Visibility::Inherited, InheritedVisibility::VISIBLE))
            .id();
        let initial = world.get::<Visibility>(target).copied();
        assert!(near_visibility_preserved(&world, target, initial));
        world.entity_mut(target).insert(Visibility::Visible);
        assert!(
            !near_visibility_preserved(&world, target, initial),
            "different local mode is not an unchanged actor"
        );
        world
            .entity_mut(target)
            .insert((Visibility::Inherited, InheritedVisibility::HIDDEN));
        assert!(
            !near_visibility_preserved(&world, target, initial),
            "hidden ancestor remains a failure"
        );
        world
            .entity_mut(target)
            .insert((Visibility::Hidden, InheritedVisibility::VISIBLE));
        assert!(!near_visibility_preserved(
            &world,
            target,
            Some(Visibility::Hidden)
        ));
        assert!(!near_visibility_preserved(&world, target, None));
        world.entity_mut(target).remove::<Visibility>();
        assert!(!near_visibility_preserved(&world, target, initial));
    }

    #[test]
    fn exact_case_parser_accepts_only_implemented_full_animal_matrix() {
        for species in ["mount", "cow"] {
            assert!(pilot_supported(
                parse_case(&format!("animal-{species}-hit60")).unwrap()
            ));
            for mode in ["near60", "hit120", "near120"] {
                assert!(pilot_supported(
                    parse_case(&format!("animal-{species}-{mode}")).unwrap()
                ));
            }
        }
        for bad in [
            "",
            "animal-mount",
            "animal-horse-hit60",
            "animal-cow-hit61",
            "animal-cow-hit60-extra",
        ] {
            assert!(parse_case(bad).is_err());
        }
    }
}

#[cfg(test)]
mod query_tests;

#[cfg(test)]
mod foreign_observation_tests {
    use super::*;
    use bevy::ecs::system::SystemState;

    fn observation_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .add_systems(
            FixedUpdate,
            (|mut configs: Query<&mut RapierConfiguration>| {
                for mut c in &mut configs {
                    c.simulation_mode = SimulationMode::CollisionOnly;
                }
            })
            .after(PhysicsSet::SyncBackend)
            .before(PhysicsSet::StepSimulation),
        );
        app
    }
    #[test]
    fn foreign_observation_records_actual_unnamed_traffic_and_current_owned_npc_part() {
        let mut app = observation_app();
        let traffic = app
            .world_mut()
            .spawn((
                crate::online::TrafficId(17),
                crate::game::Traffic {
                    route: 1,
                    progress: 8850.,
                    lane: -2.,
                    speed: -12.,
                },
                RigidBody::KinematicPositionBased,
                Collider::cuboid(0.9, 0.9, 1.9),
                Transform::from_xyz(10., 1., 20.),
            ))
            .id();
        let owner = app
            .world_mut()
            .spawn((
                Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                crate::environment::Cow,
                wildlife::CrossingCow,
                Transform::IDENTITY,
                ColliderDisabled,
                RigidBodyDisabled,
            ))
            .id();
        let part = app
            .world_mut()
            .spawn((
                RigidBody::Dynamic,
                Collider::cuboid(0.1, 0.2, 0.1),
                Transform::from_xyz(11., 1., 20.),
                Velocity::linear(Vec3::new(2., 0., 1.)),
                OwnedBody {
                    owner,
                    kind: BodyKind::Ragdoll,
                },
            ))
            .id();
        app.world_mut().get_mut::<Npc>(owner).unwrap().parts = vec![part];
        let rider = app
            .world_mut()
            .spawn((Rider::new(9), Transform::IDENTITY))
            .id();
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let mut params = SystemState::<ReadRapierContext>::new(world);
        let read = params.get(world).unwrap();
        let ctx = read.single().unwrap();
        let a = foreign_collider_observation(world, &ctx, traffic);
        let b = foreign_collider_observation(world, &ctx, part);
        let r = foreign_collider_observation(world, &ctx, rider);
        assert_eq!(
            a["collider"]["name"],
            Value::Null,
            "no name inference is necessary"
        );
        assert_eq!(a["resolved_owner_or_root"]["traffic_id"], 17);
        assert_eq!(
            a["resolved_owner_or_root"]["traffic"]["signed_command_speed"],
            -12.
        );
        assert_eq!(a["backend_body"]["type"], "KinematicPositionBased");
        assert_eq!(
            a["backend_body"]["linear_velocity"],
            json!([0., 0., 0.]),
            "end-substep zero velocity is recorded, never replaced by component speed"
        );
        assert_eq!(b["collider"]["owned_body"]["kind"], "Ragdoll");
        assert_eq!(b["rigid_body_root"]["entity"], part.to_bits());
        assert_eq!(b["resolved_owner_or_root"]["entity"], owner.to_bits());
        assert_eq!(
            b["resolved_owner_or_root"]["npc"]["current_parts_contains_exact_collider"],
            true
        );
        assert_eq!(b["resolved_owner_or_root"]["cow_marker"], true);
        assert_eq!(b["resolved_owner_or_root"]["body_disabled"], true);
        assert_eq!(b["backend_body"]["type"], "Dynamic");
        assert_eq!(r["resolved_owner_or_root"]["rider"]["id"], 9);
        assert_eq!(r["backend_body"], Value::Null);
    }
    #[test]
    fn foreign_observation_keeps_unknown_and_stale_generations_explicit() {
        let mut app = observation_app();
        let entity = app
            .world_mut()
            .spawn((RigidBody::Fixed, Collider::ball(0.5), Transform::IDENTITY))
            .id();
        for _ in 0..3 {
            app.update();
        }
        {
            let world = app.world_mut();
            let mut params = SystemState::<ReadRapierContext>::new(world);
            let read = params.get(world).unwrap();
            let ctx = read.single().unwrap();
            let row = foreign_collider_observation(world, &ctx, entity);
            assert_eq!(row["collider"]["exact_generation_live"], true);
            assert_eq!(row["collider"]["traffic_id"], Value::Null);
            assert_eq!(row["collider"]["rider"], Value::Null);
            assert_eq!(
                row["collider"]["identity_status"],
                "current entity has no listed actor identity components"
            );
        }
        app.world_mut().despawn(entity);
        let replacement = app.world_mut().spawn(crate::online::TrafficId(999)).id();
        assert_ne!(replacement, entity, "full-generation identity must differ");
        let world = app.world_mut();
        let mut params = SystemState::<ReadRapierContext>::new(world);
        let read = params.get(world).unwrap();
        let ctx = read.single().unwrap();
        let row = foreign_collider_observation(world, &ctx, entity);
        assert_eq!(row["collider"]["exact_generation_live"], false);
        assert_eq!(
            row["collider"]["identity_status"],
            "absent/stale ECS generation"
        );
        assert_eq!(row["collider"]["traffic_id"], Value::Null);
        assert_eq!(row["collider"]["cow_marker"], Value::Null);
        assert_eq!(row["resolved_owner_or_root"]["entity"], entity.to_bits());
    }
}
