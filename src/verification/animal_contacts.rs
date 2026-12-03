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

mod phase_bindings;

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
    !case.near && case.speed.to_bits() == (60.0f32 / 3.6).to_bits()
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
    pre_response_confirmed_probe_hits: usize,
    independent_probe_hits: usize,
    live_static_checks: usize,
    live_geometry: Vec<Value>,
    original_target_colliders: usize,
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
            pre_response_confirmed_probe_hits: 0,
            independent_probe_hits: 0,
            live_static_checks: 0,
            live_geometry: vec![],
            original_target_colliders: 0,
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
        .add_systems(FixedPostUpdate, observe)
        .add_systems(
            PostUpdate,
            camera
                .after(crate::game::camera)
                .before(crate::game::camera_occlusion)
                .before(crate::world_gen::hills::atmosphere::reset)
                .before(crate::world_gen::hills::wildlife::animate)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Last, capture_review);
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
fn setup(world: &mut World, s: &mut Trial, case: Case) -> Result<(), String> {
    let owner = s.owner.ok_or("player missing")?;
    let target = s.target.ok_or("original target missing")?;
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
    let expected = forecast(world, target, 5. / case.speed)?;
    let base = if case.species == Species::Mount {
        6060.
    } else {
        8870.
    };
    let (station, lane, _) = world
        .resource::<Track>()
        .project_route(0, expected.translation, base);
    let (point, q) = world
        .resource::<Track>()
        .sample_route(0, station - 5., lane);
    let initial = Transform::from_translation(point).with_rotation(q);
    let forward = q * Vec3::Z;
    let mut bike_path = vec![];
    let mut animal_path = vec![];
    let mut animal_times = vec![];
    for step in 0..=40 {
        let d = step as f32 * 0.25;
        let seconds = d / case.speed;
        let (p, q) = world
            .resource::<Track>()
            .sample_route(0, station - 5. + d, lane);
        bike_path.push(Transform::from_translation(p).with_rotation(q));
        animal_path.push(forecast(world, target, seconds)?);
        animal_times.push(
            world
                .get::<mounted::Mounted>(target)
                .map_or(seconds, |m| m.phase_time(seconds)),
        );
    }
    s.preflight.push(json!({"proposal_only":true,"setup_written":false,"route":0,"source_target_name":source_name(case.species),
        "original_target_actual_pose":world.get::<Transform>(target).map(pose_json),"predicted_target_at_nominal_arrival":pose_json(&expected),
        "nominal_arrival_seconds":5./case.speed,"projected_target_station":station,"projected_target_lane":lane,
        "proposed_player_pose":pose_json(&initial),"proposed_player_station":station-5.,"road_half_width":world.resource::<Track>().half_width(station),
        "bike_path":bike_path.iter().map(pose_json).collect::<Vec<_>>(),"original_target_root_forecast":animal_path.iter().map(pose_json).collect::<Vec<_>>()}));
    preflight(
        world,
        owner,
        target,
        &bike_path,
        &animal_path,
        &animal_times,
        &mut s.preflight,
    )?;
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
        "no_health_target_pose_or_control_changes":true});
    s.shot_queue.push("pre-contact".into());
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
    let metadata = |entity| {
        ctx.colliders.entity2collider().get(&entity)
        .and_then(|h|ctx.colliders.colliders.get(*h)).map(|c|json!({"contact_skin":c.contact_skin(),"soft_ccd_prediction":c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).map(|b|b.soft_ccd_prediction())}))
    };
    Ok((
        hit && impulse,
        json!({"previous_tick":previous.tick,"current_tick":tick,"fixed_dt":dt,
        "source":"one-step unconstrained prediction from previous ACTUAL backend poses/velocities; independent geometry plus same-current-pair solver impulse",
        "counterfactual_not_executed_motion":true,"frozen_child_binding_scope":"actual prior collider shape; no continuous child gait claim",
        "a_entity":a.to_bits(),"b_entity":b.to_bits(),"a_previous":pose_json(&a0.pose),"a_predicted":pose_json(&a1),"b_previous":pose_json(&b0.pose),"b_predicted":pose_json(&b1),
        "a_linear_velocity":a0.linear_velocity_at_collider.to_array(),"a_angular_velocity":a0.angular_velocity.to_array(),"b_linear_velocity":b0.linear_velocity_at_collider.to_array(),"b_angular_velocity":b0.angular_velocity.to_array(),
        "independent_predicted_full_shape_hit":hit,"same_actual_pair_positive_solver_impulse":impulse,"geometry":geometry,"actual_pair":actual,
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
    if s.contact_tick.is_none()
        && let (Some((previous_bike, previous_target, _, _)), Some((a, b))) =
            (s.previous, s.original_shapes.as_ref())
    {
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
                            if s.events.len() < 64 {
                                s.events.push(json!({"tick":tick,"source":"independent pre-response predicted geometry with actual solver confirmation","qualified":qualified,"proof":proof}));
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
                    s.foreign.push(json!({"tick":tick,"source":source,"collider1":a.to_bits(),"collider2":b.to_bits(),"root1":ra.to_bits(),"root2":rb.to_bits(),"other_name":world.get::<Name>(other).map(Name::as_str)}));
                }
            }
        }
        if s.restored_tick.is_some() {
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
                && world
                    .get::<Visibility>(target)
                    .is_some_and(|v| *v == Visibility::Visible)
                && enabled == s.original_target_colliders;
            s.cleanup_clear = s.saved_animal.iter().chain(s.saved_cowboy.iter()).all(|e| {
                world.get_entity(*e).is_err()
                    && !ctx.colliders.entity2collider().contains_key(e)
                    && !ctx.rigidbody_set.entity2body().contains_key(e)
            });
        }
        if active && stage == RecoveryStage::Riding && s.contact_tick.is_none() {
            match backend_probe_frame(&ctx, owner, target, tick) {
                Ok(frame) => s.previous_backend_probe = Some(frame),
                Err(error) => {
                    if !s.errors.contains(&error) {
                        s.errors.push(error);
                    }
                }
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
            "wreck":wreck.map(Entity::to_bits),"wreck_velocity":wreck.and_then(|e|world.get::<Velocity>(e)).map(|v|v.linear.to_array()),
            "npc_active":active,"npc_parts":animal_parts.len(),"physical_animal_count":animal.len(),"physical_cowboy_count":cowboy.len(),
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
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .expect("native primary window");
    world.write_message(bevy::input::keyboard::KeyboardInput {
        key_code: KeyCode::KeyE,
        logical_key: bevy::input::keyboard::Key::Character("e".into()),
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
        s.errors.push("case parsed but outside original-hit60 four-case pilot; near/120 not implemented or measured".into());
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
        maybe_interact(world, &mut s);
        let elapsed = world.resource::<SimulationClock>().ticks - s.start.unwrap();
        if s.rider_recovered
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
    let Some(target) = (if s
        .shot_queue
        .first()
        .is_some_and(|label| label == "rider-recovered")
    {
        s.owner
    } else {
        s.target
    }) else {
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
        && (s.independent_probe_hits > 0 || s.pre_response_confirmed_probe_hits > 0);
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
    let complete = contact
        && separate
        && lifecycle
        && recovery
        && s.errors.is_empty()
        && s.foreign.is_empty()
        && s.captures.len() >= 4
        && captures_on_disk;
    let mut report = json!({"verifier":"original-animal-hit60-pilot/v1","native_case_completed":complete,
        "case":s.name,"requested_case_parsed":format!("{:?}",s.case),"pilot_supported":s.case.as_ref().is_ok_and(|case|pilot_supported(*case)),
        "coverage":"one requested original-hit60 case only; no16case/full-course/moving-car-carry claim",
        "setup":s.setup,"preflight":s.preflight,"events":s.events,"samples":s.samples,"first_physical_batches":s.batches,"foreign_contacts":s.foreign,
        "real_pair_observed":s.contact_tick,"animal_knockdown":s.knockdown_tick,"natural_restoration":s.restored_tick,
        "expected_animal_physical_parts":10,"expected_cowboy_physical_parts":if mounted {expected_cowboy}else{0},
        "independent_continuous_probe_hits":s.independent_probe_hits,"independent_pre_response_solver_confirmed_probe_hits":s.pre_response_confirmed_probe_hits,"postsolver_probe_scope":"actual endpoint zero-distance sweep; raw result retained even when speculative solver prevents interpenetration","actual_live_fullbody_static_checks":s.live_static_checks,"live_static_leaf_geometry":s.live_geometry,
        "separate_physical_batches":separate,"original_part_entities_retired":s.cleanup_clear,"restored_root_and_child_colliders_valid":s.restored_root_valid});
    let extra = json!({"initial_target_non_sensor_colliders":s.original_target_colliders,"rider_fell":s.rider_fell,"rider_recovered":s.rider_recovered,"finite":s.finite,
        "one_bounded_keyboard_edge":s.input,"capture_requests":s.capture_requests,"captures":s.captures,"acknowledged_pngs_nonempty_on_disk":captures_on_disk,"pending_capture":s.pending.as_ref().map(|p|p.0.to_bits()),"errors":s.errors,
        "observed_contact_and_separation":contact&&separate,"independent_contact_outcome":contact&&separate&&s.foreign.is_empty(),"independent_cleanup_outcome":lifecycle,"independent_recovery_outcome":recovery,
        "requirement_closures":[],"human_approval":false,"performance_evidence":false,"moving_vehicle_120_60_gate":"not implemented or measured",
        "limits":["source-only until actual runner receipt; a process crash is never completion",
            "no target pose/phase/health, injected hit/contact, foreign retirement or per-tick speed/control changes",
            "one initial player pose/motion; one optional real KeyboardInput E edge with authoritative distance guard",
            "forecast uses exact original root trajectory and initial child binding; animated hoof acceptance remains open",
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

    #[test]
    fn exact_case_parser_does_not_promote_unimplemented_matrix_to_pilot() {
        for species in ["mount", "cow"] {
            assert!(pilot_supported(
                parse_case(&format!("animal-{species}-hit60")).unwrap()
            ));
            for mode in ["near60", "hit120", "near120"] {
                assert!(!pilot_supported(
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
