//! Opt-in observer only. One labelled Race start; thereafter only the render
//! camera and verifier-owned records/capture entities are written.
//! Captured eligible geometry is not pixel classification, art/feel approval,
//! contact certification, animated-hoof acceptance or a performance benchmark.
use crate::{
    game::{ChaseCamera, Phase, Race},
    npc::Npc,
    runtime::{AppScreen, SimulationClock},
    track::Track,
    world_gen::hills::{bridge, mounted::Mounted, river::CanyonWater},
};
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    window::PrimaryWindow,
    world_serialization::{WorldInstance, WorldInstanceSpawner},
};
use bevy_rapier3d::prelude::{Collider, ColliderDisabled, RigidBodyDisabled, Velocity};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf, time::Instant};

#[path = "hills_encounters/hoof_evidence.rs"]
mod hoof_evidence;

const CYCLE_TICKS: u64 = 25 * 60;
const READY_FRAMES: u8 = 8;
const STAGE_WAIT_SECONDS: f32 = 45.;
const WHOLE_WATCHDOG_SECONDS: f32 = 900.;

#[derive(Clone)]
enum Focus {
    City(Entity),
    CityPrefix {
        station: f32,
        wide: bool,
    },
    Mounted {
        entity: Entity,
        index: usize,
        route: usize,
        station: f32,
        cycle: bool,
    },
    River {
        entity: Entity,
        below: bool,
    },
}
#[derive(Clone)]
struct View {
    label: String,
    focus: Focus,
    ticks: u64,
    shots: Vec<u64>,
}
impl View {
    fn entity(&self) -> Option<Entity> {
        match self.focus {
            Focus::City(e) | Focus::Mounted { entity: e, .. } | Focus::River { entity: e, .. } => {
                Some(e)
            }
            Focus::CityPrefix { .. } => None,
        }
    }
}
struct Pending {
    entity: Entity,
    path: PathBuf,
    expected: (u32, u32),
    request: Value,
    acknowledgement: Option<Value>,
    ready_through_ack: bool,
    readiness_trace: ReadinessTrace,
    wall: Instant,
}
#[derive(Default)]
struct Cycle {
    last_tick: Option<u64>,
    rows: u64,
    uninterrupted: bool,
    previous_across: Option<f32>,
    min: Option<f32>,
    max: Option<f32>,
    positive: bool,
    negative: bool,
}
#[derive(Resource)]
struct Survey {
    wall: Instant,
    out: PathBuf,
    started: bool,
    initial: Value,
    selection: Result<Option<String>, String>,
    full_plan_stage_labels: Vec<String>,
    city: Vec<Entity>,
    mounts: Vec<Entity>,
    views: Vec<View>,
    index: usize,
    stage_wall: Instant,
    stable: u8,
    begin_tick: Option<u64>,
    last_census_tick: Option<u64>,
    next_shot: usize,
    pending: Option<Pending>,
    visible_gap_frames: u64,
    cycle: Cycle,
    hoof: hoof_evidence::Observer,
    rows: Vec<Value>,
    fixed_rows: Vec<Value>,
    captures: Vec<Value>,
    outcomes: Vec<Value>,
    errors: Vec<String>,
    done: bool,
}

pub(crate) fn install(app: &mut App) {
    assert!(
        std::env::var_os("ROADDASH_ONLINE_BOOT").is_none(),
        "offline observer only"
    );
    assert!(
        std::env::var_os("ROADDASH_NATIVE_ACCEPTANCE").is_none(),
        "do not combine verifier modes"
    );
    let out = std::env::var_os("ROADDASH_ENCOUNTER_SURVEY_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "screenshots/hills-encounters-{}",
                std::process::id()
            ))
        });
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).expect("create observer output parent");
    }
    std::fs::create_dir(&out)
        .expect("observer output must be a fresh directory; retain old evidence");
    let now = Instant::now();
    app.insert_resource(Survey {
        wall: now,
        out,
        started: false,
        initial: Value::Null,
        selection: match std::env::var("ROADDASH_ENCOUNTER_STAGE") {
            Ok(label) => Ok(Some(label)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(std::env::VarError::NotUnicode(_)) => {
                Err("ROADDASH_ENCOUNTER_STAGE is not UTF-8".into())
            }
        },
        full_plan_stage_labels: vec![],
        city: vec![],
        mounts: vec![],
        views: vec![],
        index: 0,
        stage_wall: now,
        stable: 0,
        begin_tick: None,
        last_census_tick: None,
        next_shot: 0,
        pending: None,
        visible_gap_frames: 0,
        cycle: Cycle::default(),
        hoof: hoof_evidence::Observer::default(),
        rows: vec![],
        fixed_rows: vec![],
        captures: vec![],
        outcomes: vec![],
        errors: vec![],
        done: false,
    })
    .insert_resource(bevy::winit::WinitSettings::continuous())
    .add_systems(Update, start.after(crate::ui::update_ui))
    .add_systems(FixedPostUpdate, observe_fixed)
    .add_systems(
        PostUpdate,
        camera
            .after(crate::game::camera)
            .before(crate::game::camera_occlusion)
            .before(crate::map_fx::animate)
            .before(crate::world_gen::hills::atmosphere::reset)
            .before(crate::world_gen::hills::wildlife::animate)
            .before(bevy::transform::TransformSystems::Propagate),
    )
    // Last runs after propagation/visibility. LOD/scene producers retain their
    // existing schedules and consume this camera normally on subsequent frames.
    .add_systems(Last, review);
}

fn start(world: &mut World) {
    if world.resource::<Survey>().started || world.resource::<Survey>().done {
        return;
    }
    if matches!(
        world.resource::<State<AppScreen>>().get(),
        AppScreen::Boot | AppScreen::Loading
    ) {
        return;
    }
    let mut s = world.remove_resource::<Survey>().expect("observer state");
    if !world.resource::<Track>().is_hills() || !crate::online::has_authority(world) {
        s.errors
            .push("requires the ordinary offline Hills scene".into());
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    let mut city: Vec<_> = world
        .query::<(Entity, &Name)>()
        .iter(world)
        .filter(|(_, name)| name.as_str().starts_with("Hills city metro-walker-"))
        .map(|(e, n)| (n.as_str().to_owned(), e))
        .collect();
    city.sort_by(|a, b| a.0.cmp(&b.0));
    s.city = city.iter().map(|(_, e)| *e).collect();
    if city.is_empty() {
        s.errors.push("no production imported-city actors".into());
    }
    for (station, wide) in [(250., false), (650., true), (1300., false)] {
        s.views.push(View {
            label: format!("city-prefix-{station}"),
            focus: Focus::CityPrefix { station, wide },
            ticks: 120,
            shots: vec![120],
        });
    }
    for (name, entity) in city {
        s.views.push(View {
            label: name.replace(' ', "-"),
            focus: Focus::City(entity),
            ticks: 120,
            shots: vec![120],
        });
    }
    let mounts: Vec<_> = world
        .query::<(Entity, &Mounted)>()
        .iter(world)
        .map(|(e, m)| (m.index, e))
        .collect();
    s.mounts = mounts.iter().map(|(_, e)| *e).collect();
    for (index, route, station, cycle) in [
        (5, 0, 6060., true),
        (6, 1, 6820., true),
        (7, 0, 7740., true),
        (8, 0, 9550., false),
        (9, 0, 10600., false),
        (10, 0, 11600., false),
    ] {
        if let Some((_, entity)) = mounts.iter().find(|(i, _)| *i == index) {
            s.views.push(View {
                label: format!("mount-{index}-route{route}-{station}"),
                focus: Focus::Mounted {
                    entity: *entity,
                    index,
                    route,
                    station,
                    cycle,
                },
                ticks: if cycle { CYCLE_TICKS } else { 480 },
                shots: if cycle {
                    vec![0, 375, 750, 1125, 1500]
                } else {
                    vec![0, 480]
                },
            });
        } else {
            s.errors
                .push(format!("missing production Mounted.index{index}"));
        }
    }
    let waters: Vec<_> = world
        .query_filtered::<Entity, With<CanyonWater>>()
        .iter(world)
        .collect();
    if waters.len() == 1 {
        for below in [false, true] {
            s.views.push(View {
                label: if below {
                    "river-under-bridge"
                } else {
                    "river-deck-overview"
                }
                .into(),
                focus: Focus::River {
                    entity: waters[0],
                    below,
                },
                ticks: 60,
                shots: vec![60],
            });
        }
    } else {
        s.errors.push(format!(
            "expected one real CanyonWater, got {}",
            waters.len()
        ));
    }
    s.full_plan_stage_labels = s.views.iter().map(|view| view.label.clone()).collect();
    if let Err(error) = select_stage(&mut s.views, &s.selection) {
        s.errors.push(error);
    }
    if !s.errors.is_empty() {
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    let before = {
        let r = world.resource::<Race>();
        json!({"phase":format!("{:?}",r.phase),"elapsed":r.elapsed})
    };
    // The sole simulation-state write in this verifier. No actor/body/control,
    // immunity, health, target or pose is modified, here or in later frames.
    {
        let mut r = world.resource_mut::<Race>();
        r.phase = Phase::Racing;
        r.countdown = 0.;
        r.elapsed = 0.;
        r.race_in_progress = true;
    }
    world
        .resource_mut::<NextState<AppScreen>>()
        .set(AppScreen::Race);
    s.initial = json!({"label":"one-time synthetic Race start; production actors and clocks thereafter",
        "before":before,"after":{"phase":"Racing","elapsed":0,"countdown":0},
        "tick":world.resource::<SimulationClock>().ticks,
        "city_source_names":s.city.iter().map(|e|world.get::<Name>(*e).map(Name::as_str)).collect::<Vec<_>>(),
        "mounted_source_indices":mounts.iter().map(|(i,_)|*i).collect::<Vec<_>>(),
        "city_slice":*world.resource::<crate::world_gen::hills::city_slice::CitySlice>(),
        "river_census":*world.resource::<crate::world_gen::hills::river::RiverCensus>(),
        "limits":"camera proximity can activate production crossing release and LOD; this is not an ordinary player traversal"});
    s.started = true;
    s.stage_wall = Instant::now();
    world.insert_resource(s);
}

fn camera(world: &mut World) {
    let Some(s) = world.get_resource::<Survey>() else {
        return;
    };
    if !s.started || s.done {
        return;
    }
    let Some(view) = s.views.get(s.index).cloned() else {
        return;
    };
    let pose = match view.focus {
        Focus::CityPrefix { station, wide } => {
            let (p, q) = world.resource::<Track>().sample_route(0, station, 0.);
            let eye = if wide {
                p + q * Vec3::new(85., 70., -100.)
            } else {
                p - q * Vec3::Z * 13. + Vec3::Y * 5.
            };
            Some(
                Transform::from_translation(eye)
                    .looking_at(p + q * Vec3::Z * 40. + Vec3::Y * 2., Vec3::Y),
            )
        }
        Focus::City(entity) => world.get::<Transform>(entity).map(|t| {
            Transform::from_translation(t.translation + t.rotation * Vec3::new(5., 2.1, 6.))
                .looking_at(t.translation + Vec3::Y * 0.95, Vec3::Y)
        }),
        Focus::Mounted { entity, .. } => world.get::<Transform>(entity).map(|t| {
            Transform::from_translation(t.translation + t.rotation * Vec3::new(6., 3., 7.))
                .looking_at(t.translation + Vec3::Y * 1.5, Vec3::Y)
        }),
        Focus::River { below, .. } => {
            let track = world.resource::<Track>();
            let (p, q) = bridge::deck_sample(track, bridge::CENTER, 0.);
            if below {
                under_bridge_view(
                    track,
                    world.resource::<crate::world_gen::hills::river::RiverSurface>(),
                )
            } else {
                Some(
                    Transform::from_translation(p + q * Vec3::new(100., 62., -100.))
                        .looking_at(p - Vec3::Y * 12., Vec3::Y),
                )
            }
        }
    };
    if let Some(pose) = pose {
        for mut t in world
            .query_filtered::<&mut Transform, With<ChaseCamera>>()
            .iter_mut(world)
        {
            *t = pose;
        }
    }
}

/// Fixed authored observer eye inside the river reach, not on its high bank.
/// contact() supplies the actual RiverSurface level at this XZ footprint; the
/// finite minimum-Y probe is only a footprint query and never a body/pose write.
fn under_bridge_view(
    track: &Track,
    surface: &crate::world_gen::hills::river::RiverSurface,
) -> Option<Transform> {
    let (deck, frame) = bridge::deck_sample(track, bridge::CENTER, 0.);
    let footprint = deck + frame * Vec3::new(32., 0., -8.);
    let water = surface.contact(footprint.with_y(f32::MIN))?;
    let eye = footprint.with_y(water.y + 8.);
    Some(Transform::from_translation(eye).looking_at(deck - Vec3::Y * 2., Vec3::Y))
}

fn pose_json(t: &GlobalTransform) -> Value {
    let (scale, rotation, translation) = t.to_scale_rotation_translation();
    json!({"position":translation.to_array(),"rotation_xyzw":rotation.to_array(),"scale":scale.to_array(),
        "finite":translation.is_finite()&&rotation.is_finite()&&scale.is_finite()})
}

fn actor(world: &World, entity: Entity) -> Value {
    let npc = world.get::<Npc>(entity);
    let patrol = world.get::<crate::environment::Patrol>(entity);
    let crossing = world.get::<crate::world_gen::metropolis::pedestrians::CrossingWalker>(entity);
    json!({"entity":entity.to_bits(),"source_name":world.get::<Name>(entity).map(Name::as_str),
        "pose":world.get::<GlobalTransform>(entity).map(pose_json),
        "npc_active":npc.map(Npc::active),"npc_kind":npc.map(|n|format!("{:?}",n.kind)),
        "ragdoll_parts":npc.map(|n|n.parts.len()),
        "mounted_index":world.get::<Mounted>(entity).map(|m|m.index),
        "has_collider":world.get::<Collider>(entity).is_some(),
        "collider_disabled":world.get::<ColliderDisabled>(entity).is_some(),
        "body_disabled":world.get::<RigidBodyDisabled>(entity).is_some(),
        "velocity":world.get::<Velocity>(entity).map(|v|v.linear.to_array()),
        "appearance":world.get::<crate::props::ActorAppearance>(entity).map(|a|a.0.as_str()),
        "patrol":patrol.map(|p|json!({"center":p.center.to_array(),"axis":p.axis.to_array(),
            "speed":p.speed,"extent":p.extent,"phase":p.phase,"one_way":p.one_way})),
        "walking_crossing":crossing.map(|p|json!({"active":p.active,"started":p.started,"completed":p.completed,
            "start":p.start.to_array(),"end":p.end.to_array()}))})
}

fn observe_fixed(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Survey>() else {
        return;
    };
    if s.started && !s.done {
        s.errors.extend(s.hoof.poll_mesh_events(world));
    }
    // FixedPostUpdate follows the entire FixedUpdate schedule, including
    // mounted::update and Rapier writeback. Read the CURRENT local hierarchy;
    // final render GlobalTransform propagation is later in PostUpdate.
    if s.started
        && !s.done
        && s.begin_tick.is_some()
        && let Some(View {
            label,
            focus: Focus::Mounted { entity, index, .. },
            ticks,
            ..
        }) = s.views.get(s.index).cloned()
    {
        let tick = world.resource::<SimulationClock>().ticks;
        if let Some(error) = s.hoof.observe(world, &label, entity, index, tick, ticks) {
            s.errors
                .push(format!("{label} actual native hoof evidence: {error}"));
        }
    }
    if s.started
        && !s.done
        && s.begin_tick.is_some()
        && s.cycle.rows < CYCLE_TICKS
        && let Some(View {
            focus:
                Focus::Mounted {
                    entity,
                    index,
                    route,
                    station,
                    cycle: true,
                },
            ..
        }) = s.views.get(s.index).cloned()
    {
        let tick = world.resource::<SimulationClock>().ticks;
        let active = world.get::<Npc>(entity).is_some_and(Npc::active)
            && world.get::<ColliderDisabled>(entity).is_none()
            && world.get::<RigidBodyDisabled>(entity).is_none();
        s.cycle.uninterrupted &= active
            && s.cycle.last_tick.is_none_or(|last| tick == last + 1)
            && world.resource::<Race>().phase == Phase::Racing;
        s.cycle.last_tick = Some(tick);
        s.cycle.rows += 1;
        if let Some(t) = world.get::<Transform>(entity) {
            let (center, q) = world.resource::<Track>().sample_route(route, station, 0.);
            let forward = (q * Vec3::Z).with_y(0.).normalize_or_zero();
            let across = (t.translation - center).dot(Vec3::Y.cross(forward));
            s.cycle.min = Some(s.cycle.min.map_or(across, |v| v.min(across)));
            s.cycle.max = Some(s.cycle.max.map_or(across, |v| v.max(across)));
            if let Some(previous) = s.cycle.previous_across {
                s.cycle.positive |= across > previous;
                s.cycle.negative |= across < previous;
            }
            s.cycle.previous_across = Some(across);
            if s.fixed_rows.len() < 6000 {
                s.fixed_rows.push(
                    json!({"stage":s.index,"tick":tick,"elapsed":world.resource::<Race>().elapsed,
                    "mounted_index":index,"across_m":across,"active":active,
                    "position":t.translation.to_array(),"rotation_xyzw":t.rotation.to_array()}),
                );
            } else {
                s.errors
                    .push("fixed observation storage bound reached".into());
            }
        } else {
            s.cycle.uninterrupted = false;
        }
    }
    world.insert_resource(s);
}

// Bounded passive diagnostics retain the original global readiness predicate.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
struct PendingRootStatus {
    entity: u64,
    asset_id: String,
    asset_path: Option<String>,
    root_name: Option<String>,
    root_visibility: Option<String>,
    inherited_visible: Option<bool>,
    view_visible: Option<bool>,
    asset_load_state: &'static str,
    dependencies_loaded: bool,
    instance_present: bool,
    instance_ready: bool,
    instance_id: Option<String>,
    roles: Vec<&'static str>,
    prop_id: Option<String>,
    prop_family: Option<String>,
    actor_skin_scene: Option<String>,
    parent_entity: Option<u64>,
    parent_name: Option<String>,
}
fn pending_root_status(
    world: &World,
    entity: Entity,
    scene: &WorldAssetRoot,
    instance: Option<&WorldInstance>,
    dependencies_loaded: bool,
    instance_ready: bool,
) -> PendingRootStatus {
    let short = |value: &str| value.chars().take(256).collect::<String>();
    let server = world.get_resource::<AssetServer>();
    let parent = world.get::<ChildOf>(entity).map(ChildOf::parent);
    let mut roles = Vec::new();
    let prop = world.get::<crate::props::PropVisual>(entity);
    if prop.is_some() {
        roles.push("prop_visual");
    }
    let actor = world.get::<crate::props::ActorBinding>(entity);
    if actor.is_some() {
        roles.push("actor_skin_world_root");
    }
    if let Some(owner) = parent {
        if let Some(slot) = world.get::<crate::world_gen::architecture::render::Slot>(owner) {
            if slot.prepared_roots().contains(&entity) {
                roles.push("architecture_prepared_hidden_candidate");
            }
            if slot.scene_roots().contains(&entity) {
                roles.push("architecture_displayed_or_retiring");
            }
        }
        if world
            .get::<crate::world_gen::city::visuals::CityLodInstance>(owner)
            .is_some()
        {
            // Active/pending/retiring fields are private: don't invent a role.
            roles.push("city_lod_owned_group_exact_role_unexported");
        }
    }
    if roles.is_empty() {
        roles.push("unclassified_world_asset_root");
    }
    let asset_load_state = match server.and_then(|s| s.get_load_state(scene.id())) {
        Some(bevy::asset::LoadState::Loaded) => "Loaded",
        Some(bevy::asset::LoadState::Loading) => "Loading",
        Some(bevy::asset::LoadState::NotLoaded) => "NotLoaded",
        Some(bevy::asset::LoadState::Failed(_)) => "Failed",
        None => "Unavailable",
    };
    PendingRootStatus {
        entity: entity.to_bits(),
        asset_id: short(&format!("{:?}", scene.id())),
        asset_path: server
            .and_then(|s| s.get_path(scene.id()))
            .map(|p| short(&p.to_string())),
        root_name: world.get::<Name>(entity).map(|n| short(n.as_str())),
        root_visibility: world.get::<Visibility>(entity).map(|v| format!("{v:?}")),
        inherited_visible: world
            .get::<InheritedVisibility>(entity)
            .map(|visibility| visibility.get()),
        view_visible: world
            .get::<ViewVisibility>(entity)
            .map(|visibility| visibility.get()),
        asset_load_state,
        dependencies_loaded,
        instance_present: instance.is_some(),
        instance_ready,
        instance_id: instance.map(|i| short(&format!("{:?}", **i))),
        roles,
        prop_id: prop.map(|p| short(&p.id)),
        prop_family: prop.map(|p| short(p.family)),
        actor_skin_scene: actor.map(|a| short(a.snapshot().1)),
        parent_entity: parent.map(Entity::to_bits),
        parent_name: parent
            .and_then(|p| world.get::<Name>(p))
            .map(|n| short(n.as_str())),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
struct SceneStatus {
    ready: bool,
    world_asset_roots: usize,
    pending_roots: usize,
    pending_first8: Vec<PendingRootStatus>,
    pending_details_omitted: usize,
    material_queue_settled: bool,
    tangent_queue_settled: bool,
    facade_sources_ready: bool,
    optional_identity_ready: bool,
    optional_streaming_ready: bool,
    optional_catalog_ready: bool,
}
// Observation-only adapter: retains every existing readiness clause and detail.
pub(super) fn arrival_capture_readiness(world: &mut World) -> (bool, Value) {
    let status = scene_readiness(world);
    (status.ready, json!(status))
}
fn scene_readiness(world: &mut World) -> SceneStatus {
    let mut roots = world.query::<(Entity, &WorldAssetRoot, Option<&WorldInstance>)>();
    let server = world.get_resource::<AssetServer>();
    let spawner = world.get_resource::<WorldInstanceSpawner>();
    let mut count = 0;
    let mut pending = 0;
    let mut pending_first8 = Vec::new();
    for (entity, scene, instance) in roots.iter(world) {
        count += 1;
        let dependencies_loaded = server.is_some_and(|s| s.is_loaded_with_dependencies(scene.id()));
        let instance_ready =
            instance.is_some_and(|i| spawner.is_some_and(|s| s.instance_is_ready(**i)));
        let ready = dependencies_loaded && instance_ready;
        pending += usize::from(!ready);
        if !ready && pending_first8.len() < 8 {
            pending_first8.push(pending_root_status(
                world,
                entity,
                scene,
                instance,
                dependencies_loaded,
                instance_ready,
            ));
        }
    }
    let materials = world
        .get_resource::<crate::material_detail::Queue>()
        .is_some_and(|q| q.settled());
    let tangents = world
        .get_resource::<crate::tangent_detail::Queue>()
        .is_some_and(|q| q.settled());
    let facade = world
        .get_resource::<crate::world_gen::metropolis::facades::Kit>()
        .is_some_and(|q| q.ready());
    let identity = world
        .get_resource::<crate::world_gen::architecture::identity::Identity>()
        .is_none_or(|q| q.ready());
    let streaming = world
        .get_resource::<crate::world_gen::architecture::render::Streaming>()
        .is_none_or(|q| server.is_some_and(|s| q.ready(s)));
    let catalog = world
        .get_resource::<crate::world_gen::city::visuals::ModelCatalog>()
        .is_none_or(|q| server.is_some_and(|s| q.ready(s)));
    SceneStatus {
        ready: server.is_some()
            && materials
            && tangents
            && facade
            && identity
            && streaming
            && catalog
            && pending == 0,
        world_asset_roots: count,
        pending_roots: pending,
        pending_details_omitted: pending.saturating_sub(pending_first8.len()),
        pending_first8,
        material_queue_settled: materials,
        tangent_queue_settled: tangents,
        facade_sources_ready: facade,
        optional_identity_ready: identity,
        optional_streaming_ready: streaming,
        optional_catalog_ready: catalog,
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
struct GeometryStatus {
    mesh_instances: usize,
    loaded_mesh_instances: usize,
    eligible_visible_mesh_instances: usize,
    hierarchy_bound_exceeded: bool,
}
impl GeometryStatus {
    fn ready(&self) -> bool {
        !self.hierarchy_bound_exceeded
            && self.mesh_instances > 0
            && self.loaded_mesh_instances == self.mesh_instances
            && self.eligible_visible_mesh_instances > 0
    }
}
fn group_geometry(world: &World, root: Entity, detailed: bool) -> (GeometryStatus, Vec<Value>) {
    let mut stack = vec![root];
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let mut status = GeometryStatus::default();
    while let Some(e) = stack.pop() {
        if !seen.insert(e) {
            continue;
        }
        if seen.len() > 4096 {
            status.hierarchy_bound_exceeded = true;
            break;
        }
        if let Some(leased) = crate::props::leased_cow_skin_root(world, e) {
            stack.push(leased);
        }
        if let Some(children) = world.get::<Children>(e) {
            stack.extend(children.iter());
        }
        if let Some(mesh) = world.get::<Mesh3d>(e) {
            status.mesh_instances += 1;
            let cpu = world
                .get_resource::<Assets<Mesh>>()
                .is_some_and(|m| m.contains(mesh.0.id()));
            let source = world
                .get_resource::<AssetServer>()
                .is_some_and(|s| s.is_loaded_with_dependencies(mesh.0.id()));
            let material = world
                .get::<MeshMaterial3d<StandardMaterial>>(e)
                .is_some_and(|h| {
                    world
                        .get_resource::<Assets<StandardMaterial>>()
                        .is_some_and(|m| m.contains(h.0.id()))
                });
            let loaded = (cpu || source) && material;
            let visible = world.get::<ViewVisibility>(e).is_some_and(|v| v.get())
                && world.get::<InheritedVisibility>(e).is_some_and(|v| v.get());
            status.loaded_mesh_instances += usize::from(loaded);
            status.eligible_visible_mesh_instances += usize::from(loaded && visible);
            if detailed {
                rows.push(json!({"entity":e.to_bits(),"mesh":format!("{:?}",mesh.0.id()),
                "cpu_mesh_present":cpu,"source_asset_loaded":source,"standard_material_present":material,
                "view_and_inherited_visible":visible,"global_pose":world.get::<GlobalTransform>(e).map(pose_json)}));
            }
        }
    }
    (status, rows)
}
fn visible_scene_geometry(world: &mut World, detailed: bool) -> (GeometryStatus, Vec<Value>) {
    let mut entities = world.query::<(Entity, &Mesh3d, &ViewVisibility, &InheritedVisibility)>();
    let mut rows = Vec::new();
    let mut status = GeometryStatus::default();
    for (entity, mesh, visible, inherited) in entities.iter(world) {
        if !visible.get() || !inherited.get() {
            continue;
        }
        status.mesh_instances += 1;
        let cpu = world.resource::<Assets<Mesh>>().contains(mesh.0.id());
        let source = world
            .resource::<AssetServer>()
            .is_loaded_with_dependencies(mesh.0.id());
        let standard = world
            .get::<MeshMaterial3d<StandardMaterial>>(entity)
            .map(|h| {
                world
                    .resource::<Assets<StandardMaterial>>()
                    .contains(h.0.id())
            });
        let facade = world
            .get::<MeshMaterial3d<crate::world_gen::metropolis::material::FacadeMaterial>>(entity)
            .map(|h| {
                world
                    .resource::<Assets<crate::world_gen::metropolis::material::FacadeMaterial>>()
                    .contains(h.0.id())
            });
        let grass =
            world
                .get::<MeshMaterial3d<
                    crate::world_gen::metropolis::geometry::grass_material::GrassMaterial,
                >>(entity)
                .map(|h| {
                    world
                        .resource::<Assets<
                            crate::world_gen::metropolis::geometry::grass_material::GrassMaterial,
                        >>()
                        .contains(h.0.id())
                });
        let cloud = world
            .get::<MeshMaterial3d<crate::world_gen::hills::clouds::CloudMaterial>>(entity)
            .map(|h| {
                world
                    .resource::<Assets<crate::world_gen::hills::clouds::CloudMaterial>>()
                    .contains(h.0.id())
            });
        let solar = world
            .get::<MeshMaterial3d<crate::sky::SolarMaterial>>(entity)
            .map(|h| {
                world
                    .resource::<Assets<crate::sky::SolarMaterial>>()
                    .contains(h.0.id())
            });
        let loaded =
            (cpu || source) && [standard, facade, grass, cloud, solar].contains(&Some(true));
        status.loaded_mesh_instances += usize::from(loaded);
        status.eligible_visible_mesh_instances += usize::from(loaded);
        if detailed {
            rows.push(json!({"entity":entity.to_bits(),"name":world.get::<Name>(entity).map(Name::as_str),
            "mesh_source_id":format!("{:?}",mesh.0.id()),"cpu_mesh_present":cpu,"source_loaded":source,
            "standard_material":standard,"facade_material":facade,"grass_material":grass,
            "cloud_material":cloud,"solar_material":solar,"loaded":loaded,
            "global_pose":world.get::<GlobalTransform>(entity).map(pose_json)}));
        }
    }
    (status, rows)
}
// Deliberately labelled noncryptographic. Archival runner records SHA256 over
// these immutable raw files; no hashing subprocess or dependency is added here.
fn evidence_digest(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    });
    format!("{hash:016x}")
}
fn write_raw<T: serde::Serialize>(out: &std::path::Path, name: &str, value: &T) -> Value {
    use std::io::Write;
    let bytes = serde_json::to_vec(value).expect("serialize observer raw evidence");
    let path = out.join(name);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("create fresh observer evidence file");
    file.write_all(&bytes).expect("write observer raw evidence");
    json!({"file":path,"bytes":bytes.len(),"digest_algorithm":"fnv1a64-noncryptographic",
        "digest":evidence_digest(&bytes),"archival_sha256_required":true})
}

const LOSS_SCENE: u8 = 1;
const LOSS_TARGET: u8 = 2;
const LOSS_WINDOW: u8 = 4;
const LOSS_ACK_DIMENSIONS: u8 = 8;
const MAX_READINESS_CHANGES: usize = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
struct WindowStatus {
    primary_window_count: usize,
    chase_camera_count: usize,
    window_entity: Option<u64>,
    camera_entity: Option<u64>,
    active: bool,
    width: u32,
    height: u32,
    target_matches: bool,
}
fn window_status(world: &mut World) -> WindowStatus {
    let mut status = WindowStatus::default();
    let mut windows = world.query_filtered::<(Entity, &Window), With<PrimaryWindow>>();
    let mut primary = None;
    for (entity, window) in windows.iter(world) {
        status.primary_window_count += 1;
        primary = Some(entity);
        status.window_entity = Some(entity.to_bits());
        status.width = window.physical_width();
        status.height = window.physical_height();
    }
    let mut cameras = world.query_filtered::<(Entity, &Camera), With<ChaseCamera>>();
    for (entity, camera) in cameras.iter(world) {
        status.chase_camera_count += 1;
        status.camera_entity = Some(entity.to_bits());
        status.active = camera.is_active;
        let target = world
            .get::<RenderTarget>(entity)
            .cloned()
            .unwrap_or_default();
        status.target_matches = primary.is_some_and(|window| {
            target.normalize(Some(window))
                == RenderTarget::Window(bevy::window::WindowRef::Entity(window))
                    .normalize(Some(window))
        });
    }
    status
}
#[derive(Clone, Debug, serde::Serialize)]
struct ReadinessSnapshot {
    tick: u64,
    scene: SceneStatus,
    target: GeometryStatus,
    window: WindowStatus,
}
impl ReadinessSnapshot {
    fn loss_mask(&self, expected: &WindowStatus) -> u8 {
        (u8::from(!self.scene.ready) * LOSS_SCENE)
            | (u8::from(!self.target.ready()) * LOSS_TARGET)
            | (u8::from(self.window != *expected) * LOSS_WINDOW)
    }
    fn same_state(&self, other: &Self) -> bool {
        self.scene == other.scene && self.target == other.target && self.window == other.window
    }
}
#[derive(Clone, Debug, serde::Serialize)]
struct FirstLoss {
    observed_tick: u64,
    loss_mask: u8,
    last_observed_snapshot: ReadinessSnapshot,
    acknowledgement_dimensions: Option<(u32, u32)>,
}
#[derive(Debug, serde::Serialize)]
struct ReadinessTrace {
    request: ReadinessSnapshot,
    last: ReadinessSnapshot,
    changes: Vec<ReadinessSnapshot>,
    omitted_changes: usize,
    first_loss: Option<FirstLoss>,
    observed_loss_mask: u8,
}
impl ReadinessTrace {
    fn new(request: ReadinessSnapshot) -> Self {
        Self {
            last: request.clone(),
            request,
            changes: Vec::new(),
            omitted_changes: 0,
            first_loss: None,
            observed_loss_mask: 0,
        }
    }
    fn observe(&mut self, snapshot: ReadinessSnapshot) {
        let loss_mask = snapshot.loss_mask(&self.request.window);
        self.observed_loss_mask |= loss_mask;
        if loss_mask != 0 && self.first_loss.is_none() {
            self.first_loss = Some(FirstLoss {
                observed_tick: snapshot.tick,
                loss_mask,
                last_observed_snapshot: snapshot.clone(),
                acknowledgement_dimensions: None,
            });
        }
        if !snapshot.same_state(&self.last) {
            if self.changes.len() < MAX_READINESS_CHANGES {
                self.changes.push(snapshot.clone());
            } else {
                self.omitted_changes += 1;
            }
        }
        self.last = snapshot;
    }
    fn observe_ack_dimensions(&mut self, tick: u64, actual: (u32, u32), expected: (u32, u32)) {
        if actual != expected || actual.0 == 0 || actual.1 == 0 {
            self.observed_loss_mask |= LOSS_ACK_DIMENSIONS;
            if self.first_loss.is_none() {
                self.first_loss = Some(FirstLoss {
                    observed_tick: tick,
                    loss_mask: LOSS_ACK_DIMENSIONS,
                    last_observed_snapshot: self.last.clone(),
                    acknowledgement_dimensions: Some(actual),
                });
            }
        }
    }
}

fn select_stage(
    views: &mut Vec<View>,
    selection: &Result<Option<String>, String>,
) -> Result<(), String> {
    let Some(label) = selection.as_ref().map_err(Clone::clone)? else {
        return Ok(());
    };
    if label.is_empty() {
        return Err("ROADDASH_ENCOUNTER_STAGE must be an exact nonempty stage label".into());
    }
    let selected = views
        .iter()
        .find(|view| view.label == *label)
        .cloned()
        .ok_or_else(|| format!("unknown exact ROADDASH_ENCOUNTER_STAGE label: {label}"))?;
    *views = vec![selected];
    Ok(())
}
fn is_full_plan(selection: &Result<Option<String>, String>, completed: bool) -> bool {
    matches!(selection, Ok(None)) && completed
}

fn captured(
    event: On<ScreenshotCaptured>,
    mut s: ResMut<Survey>,
    clock: Res<SimulationClock>,
    race: Res<Race>,
) {
    let Some(p) = s.pending.as_mut().filter(|p| p.entity == event.entity) else {
        return;
    };
    if p.acknowledgement.is_some() {
        return;
    }
    let size = event.image.texture_descriptor.size;
    p.readiness_trace
        .observe_ack_dimensions(clock.ticks, (size.width, size.height), p.expected);
    if (size.width, size.height) != p.expected || size.width == 0 || size.height == 0 {
        p.ready_through_ack = false;
    }
    p.acknowledgement = Some(
        json!({"capture_entity":event.entity.to_bits(),"tick":clock.ticks,
        "elapsed":race.elapsed,"width":size.width,"height":size.height}),
    );
}

fn review(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Survey>() else {
        return;
    };
    if s.done {
        world.insert_resource(s);
        return;
    }
    s.errors.extend(s.hoof.poll_mesh_events(world));
    if s.wall.elapsed().as_secs_f32() > WHOLE_WATCHDOG_SECONDS {
        s.errors.push("whole observer wall watchdog".into());
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    if !s.started {
        world.insert_resource(s);
        return;
    }
    if world.resource::<Race>().phase != Phase::Racing {
        s.errors.push(format!(
            "production race stopped/paused: {:?}; verifier does not restore it",
            world.resource::<Race>().phase
        ));
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    let Some(view) = s.views.get(s.index).cloned() else {
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    };
    let tick = world.resource::<SimulationClock>().ticks;
    let scene = scene_readiness(world);
    // Global visible geometry is part of the original overview readiness gate.
    // Actor/river stages retain the original target-group-only geometry gate.
    let geometry = if let Some(entity) = view.entity() {
        group_geometry(world, entity, false).0
    } else {
        visible_scene_geometry(world, false).0
    };
    let geometry_ready = geometry.ready();
    let ready = scene.ready && geometry_ready;
    if s.begin_tick.is_some() && !geometry_ready {
        s.visible_gap_frames += 1;
    }
    if s.last_census_tick
        .is_none_or(|last| tick.saturating_sub(last) >= 60)
    {
        s.last_census_tick = Some(tick);
        if s.rows.len() < 900 {
            let city: Vec<_> = s.city.iter().map(|e| actor(world, *e)).collect();
            let mounts: Vec<_> = s.mounts.iter().map(|e| actor(world, *e)).collect();
            let cattle: Vec<_> = world
                .query_filtered::<Entity, With<crate::world_gen::hills::wildlife::CrossingCow>>()
                .iter(world)
                .collect();
            s.rows.push(json!({"tick":tick,"elapsed":world.resource::<Race>().elapsed,"stage":s.index,
                "city":city,"mounts":mounts,"crossing_cattle":cattle.iter().map(|e|actor(world,*e)).collect::<Vec<_>>() }));
        } else {
            s.errors.push("census storage bound reached".into());
        }
    }
    if s.begin_tick.is_none() {
        s.stable = if ready { s.stable.saturating_add(1) } else { 0 };
        if s.stable >= READY_FRAMES {
            s.begin_tick = Some(tick);
            s.cycle = Cycle {
                uninterrupted: true,
                last_tick: Some(tick),
                ..default()
            };
        } else if s.stage_wall.elapsed().as_secs_f32() > STAGE_WAIT_SECONDS {
            s.errors.push(format!(
                "{} never became capture-ready: scene={scene:?} geometry={geometry:?}",
                view.label
            ));
            advance(
                &mut s,
                json!({"label":view.label,"observed":false,"reason":"readiness watchdog",
                    "scene_readiness":scene,"target_geometry":geometry,
                    "current_source_actor":view.entity().map(|e|actor(world,e))}),
            );
        }
        world.insert_resource(s);
        return;
    }
    let age = tick.saturating_sub(s.begin_tick.unwrap());
    if let Some(p) = s.pending.as_mut() {
        // Window changes are diagnostic only: preserve the previous gate,
        // which samples scene/target readiness and acknowledgement dimensions.
        p.readiness_trace.observe(ReadinessSnapshot {
            tick,
            scene: scene.clone(),
            target: geometry.clone(),
            window: window_status(world),
        });
        p.ready_through_ack &= ready;
        if p.wall.elapsed().as_secs_f32() > 15. {
            s.errors.push(format!(
                "{} screenshot acknowledgement watchdog",
                view.label
            ));
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        if p.acknowledgement.is_some() && std::fs::metadata(&p.path).is_ok_and(|m| m.len() > 0) {
            let p = s.pending.take().unwrap();
            if !p.ready_through_ack {
                s.errors.push(format!(
                    "{} geometry/window became unready during capture",
                    view.label
                ));
            }
            s.captures.push(
                json!({"request":p.request,"acknowledgement":p.acknowledgement,
                "file":p.path,"ready_through_ack":p.ready_through_ack,"readiness_trace":p.readiness_trace,"art_complete":false}),
            );
            s.next_shot += 1;
        }
    }
    if s.pending.is_none()
        && ready
        && view
            .shots
            .get(s.next_shot)
            .is_some_and(|offset| age >= *offset)
    {
        let windows: Vec<_> = world
            .query_filtered::<(Entity, &Window), With<PrimaryWindow>>()
            .iter(world)
            .map(|(e, w)| (e, w.physical_width(), w.physical_height(), w.title.clone()))
            .collect();
        let cameras: Vec<_> = world
            .query_filtered::<(Entity, &Camera, &GlobalTransform), With<ChaseCamera>>()
            .iter(world)
            .map(|(e, c, t)| (e, c.is_active, *t))
            .collect();
        if windows.len() != 1 || cameras.len() != 1 {
            s.errors
                .push("requires one primary game window and one chase camera".into());
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        let (window, width, height, title) = &windows[0];
        let (camera, active, global) = &cameras[0];
        let target = world
            .get::<RenderTarget>(*camera)
            .cloned()
            .unwrap_or_default();
        let game_target = RenderTarget::Window(bevy::window::WindowRef::Entity(*window));
        if !active
            || *width == 0
            || *height == 0
            || target.normalize(Some(*window)) != game_target.normalize(Some(*window))
        {
            s.errors
                .push("chase camera does not render the ready primary game window".into());
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        let path = s.out.join(format!(
            "{:02}-{}-{:02}.png",
            s.index, view.label, s.next_shot
        ));
        let detailed_scene = scene_readiness(world);
        let (visible_status, visible_rows) = visible_scene_geometry(world, true);
        let (target_status, target_rows) = view.entity().map_or_else(
            || (visible_status.clone(), Vec::new()),
            |entity| group_geometry(world, entity, true),
        );
        // Same immutable frame: detail collection may not change the gating
        // result/counts. A mismatch is an observer error, never a relaxed gate.
        if detailed_scene != scene || target_status != geometry {
            s.errors
                .push(format!("{} fast/detailed readiness mismatch", view.label));
            finish(world, &mut s);
            world.insert_resource(s);
            return;
        }
        let raw = write_raw(
            &s.out,
            &format!("geometry-{:02}-{:02}.json", s.index, s.next_shot),
            &json!({"stage":s.index,"label":view.label,"tick":tick,
                "scene_status":detailed_scene,
                "facade":world.get_resource::<crate::world_gen::metropolis::facades::Kit>().map(|q|q.evidence()),
                "target_status":target_status,"target_instances":target_rows,
                "all_visible_status":visible_status,"all_view_eligible_instances":visible_rows,
                "art_complete":false,"limit":"ViewVisibility is not pixel recognition or proof of a GPU draw"}),
        );
        let request = json!({"stage":s.index,"label":view.label,"source_entity":view.entity().map(Entity::to_bits),
            "tick":tick,"elapsed":world.resource::<Race>().elapsed,"stage_age_ticks":age,
            "window":window.to_bits(),"window_title":title,"camera":camera.to_bits(),
            "final_propagated_camera":pose_json(global),"source_actor":view.entity().map(|e|actor(world,e)),
            "scene_readiness":scene,"loaded_visible_geometry":geometry,
            "geometry_detail_raw":raw,"fast_detailed_equivalence":true});
        let entity = world
            .spawn(Screenshot::window(*window))
            .observe(save_to_disk(path.clone()))
            .observe(captured)
            .id();
        s.pending = Some(Pending {
            entity,
            path,
            expected: (*width, *height),
            request,
            acknowledgement: None,
            ready_through_ack: true,
            readiness_trace: ReadinessTrace::new(ReadinessSnapshot {
                tick,
                scene: scene.clone(),
                target: geometry.clone(),
                window: window_status(world),
            }),
            wall: Instant::now(),
        });
    }
    if age >= view.ticks && s.next_shot == view.shots.len() && s.pending.is_none() {
        let mut cycle = Value::Null;
        if let Focus::Mounted {
            route,
            station,
            cycle: true,
            ..
        } = view.focus
        {
            let half = world.resource::<Track>().half_width(station);
            let complete = s.cycle.rows >= CYCLE_TICKS
                && s.cycle.uninterrupted
                && s.cycle.positive
                && s.cycle.negative
                && s.cycle.min.is_some_and(|v| v < -half)
                && s.cycle.max.is_some_and(|v| v > half)
                && s.visible_gap_frames == 0;
            if !complete {
                s.errors.push(format!(
                    "{} full active visible cycle not observed",
                    view.label
                ));
            }
            cycle = json!({"observed_full_active_cycle":complete,"route":route,"station":station,
                "consecutive_fixed_rows":s.cycle.rows,"nominal_period_s":25,"uninterrupted_active":s.cycle.uninterrupted,
                "min_across_m":s.cycle.min,"max_across_m":s.cycle.max,"moved_both_directions":s.cycle.positive&&s.cycle.negative,
                "visible_gap_render_frames":s.visible_gap_frames,
                "animated_hoof_acceptance":complete&&s.errors.is_empty()&&s.hoof.stage(&view.label)["discrete_current_geometry_complete"]==true,
                "animated_hoof_acceptance_scope":"1500 actual current fixed-pose lower-mesh samples only; not continuous-gait, contacts, pixel/art or human approval"});
        }
        let outcome = json!({"label":view.label,"observed":true,"begin_tick":s.begin_tick,
            "end_tick":tick,"actual_elapsed":world.resource::<Race>().elapsed,"cycle":cycle});
        advance(&mut s, outcome);
    } else if s.stage_wall.elapsed().as_secs_f32()
        > STAGE_WAIT_SECONDS + view.ticks as f32 / 60. + 20.
    {
        s.errors
            .push(format!("{} stage completion watchdog", view.label));
        advance(
            &mut s,
            json!({"label":view.label,"observed":false,"reason":"completion watchdog",
                "scene_readiness":scene,"target_geometry":geometry,
                "current_source_actor":view.entity().map(|e|actor(world,e))}),
        );
    }
    world.insert_resource(s);
}

fn advance(s: &mut Survey, mut outcome: Value) {
    if let Some(label) = outcome.get("label").and_then(Value::as_str) {
        s.hoof.close_stage(label);
    }
    let hoof = outcome
        .get("label")
        .and_then(Value::as_str)
        .map(|label| s.hoof.stage(label))
        .unwrap_or(Value::Null);
    if !hoof.is_null() {
        outcome["sampled_native_hoof_geometry"] = hoof;
    }
    s.outcomes.push(outcome);
    s.index += 1;
    s.stage_wall = Instant::now();
    s.stable = 0;
    s.begin_tick = None;
    s.next_shot = 0;
    s.pending = None;
    s.visible_gap_frames = 0;
    s.cycle = Cycle::default();
}

fn finish(world: &mut World, s: &mut Survey) {
    if s.done {
        return;
    }
    s.done = true;
    let finished = s.started && s.index == s.views.len() && s.errors.is_empty();
    let census_raw = write_raw(&s.out, "census-observations.json", &s.rows);
    let fixed_raw = write_raw(&s.out, "fixed-crossing-observations.json", &s.fixed_rows);
    let hoof_rows_raw = write_raw(&s.out, "native-hoof-observations.json", &s.hoof.rows());
    let hoof_identity_raw = write_raw(
        &s.out,
        "native-hoof-mesh-identities.json",
        &s.hoof.identities(),
    );
    let hoof_summary = s.hoof.summary(&s.views);
    let hoof_sampled_acceptance = hoof_evidence::sampled_acceptance(finished, &hoof_summary);
    let full_plan_completed = is_full_plan(&s.selection, finished);
    let report = json!({"verifier":"hills-encounter-observer/v4-sampled-native-hooves","observer_plan_completed":full_plan_completed,
        "full_plan_completed":full_plan_completed,"observer_scope_completed":finished,
        "independent_stage_completed":matches!(&s.selection,Ok(Some(_))) && finished,
        "selected_scope":if matches!(&s.selection,Ok(None)) {"full_plan"} else {"independent_single_stage"},
        "stage_selection":s.selection,"full_plan_stage_labels":s.full_plan_stage_labels,
        "loss_mask_bits":{"scene_not_ready":LOSS_SCENE,"target_not_ready":LOSS_TARGET,"window_changed_observation_only":LOSS_WINDOW,"acknowledgement_dimensions_mismatch":LOSS_ACK_DIMENSIONS},
        "pending_capture":s.pending.as_ref().map(|p|json!({"request":p.request,"file":p.path,"acknowledgement":p.acknowledgement,
            "ready_through_ack":p.ready_through_ack,"readiness_trace":p.readiness_trace})),
        "initial_setup":s.initial,"outcomes":s.outcomes,"capture_acknowledgements":s.captures,
        "census_observations_raw":census_raw,"census_observation_rows":s.rows.len(),
        "fixed_crossing_observations_raw":fixed_raw,"fixed_crossing_observation_rows":s.fixed_rows.len(),"errors":s.errors,
        "requirement_closures":[],"human_art_or_feel_approval":false,"performance_evidence":false,
        "mounted_or_herd_contact_acceptance":false,"animated_hoof_acceptance":hoof_sampled_acceptance,
        "animated_hoof_acceptance_scope":"only actual fixed-pose procedural lower-mesh geometry in selected stages;1500samples percrossing,480perscenic view; not continuous/wholeoval/art/contact/performance approval",
        "sampled_native_hoof_evidence":hoof_summary,
        "native_hoof_observations_raw":hoof_rows_raw,"native_hoof_mesh_identities_raw":hoof_identity_raw,
        "limits":["one synthetic Race start; no actor/control/health/hit/pose writes",
            "camera proximity naturally drives production crossing release and visual LOD",
            "loaded and view-eligible meshes plus game-window PNG acknowledgement require factual image review; not draw/pixel classification",
            "no ray query is labelled a physical impact; natural contacts are not certified here",
            "human feel/art, matched performance and source-ID half-retention remain independent",
            "runner must retain source/binary hashes, argv, isolated saves, environment and GPU identity",
            "raw files have labelled noncryptographic FNV1a64 digests; archival runner must record SHA256",
            "observer CPU overhead and wall watchdogs are not game-performance measurements",
            "native hoof evidence checks actual current local Transform graph+immutable CPU Mesh3d triangles, not a fresh gait forecast or stale render GlobalTransform",
            "1500 native crossing samples do not prove continuous sinusoidal-gait clearance; 480 scenic samples do not cover a 78.54s oval recurrence",
            "sampled native hoof geometry does not certify contacts, nonfoot/foreign volumes, pixel visibility, art or human feel",
            "independent single-stage completion never changes the retained failed full-plan result",
            "window status changes are diagnostic only; original scene/target/ack-dimension gates stay unchanged"]});
    std::fs::write(
        s.out.join("observer-report.json"),
        serde_json::to_vec_pretty(&report).expect("serialize observer facts"),
    )
    .expect("write observer report");
    world.write_message(if finished {
        AppExit::Success
    } else {
        AppExit::error()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_and_detailed_geometry_preserve_missing_and_hidden_mesh_gates() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>();
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::new(1., 1., 1.));
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let root = app
            .world_mut()
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                ViewVisibility::VISIBLE,
                InheritedVisibility::VISIBLE,
            ))
            .id();
        let fast = group_geometry(app.world(), root, false);
        let detailed = group_geometry(app.world(), root, true);
        assert_eq!(fast.0, detailed.0);
        assert!(fast.0.ready());
        assert!(fast.1.is_empty());
        assert_eq!(detailed.1.len(), 1);
        assert_eq!(
            visible_scene_geometry(app.world_mut(), false).0,
            visible_scene_geometry(app.world_mut(), true).0
        );
        let missing = app
            .world_mut()
            .spawn((
                Mesh3d(Handle::default()),
                MeshMaterial3d(material),
                ViewVisibility::VISIBLE,
                InheritedVisibility::VISIBLE,
                ChildOf(root),
            ))
            .id();
        let fast = group_geometry(app.world(), root, false).0;
        assert_eq!(fast, group_geometry(app.world(), root, true).0);
        assert!(
            !fast.ready(),
            "one loaded visible mesh cannot hide an unloaded child"
        );
        let visible = visible_scene_geometry(app.world_mut(), false).0;
        assert_eq!(visible, visible_scene_geometry(app.world_mut(), true).0);
        assert!(
            !visible.ready(),
            "overview still requires every eligible mesh loaded"
        );
        app.world_mut()
            .entity_mut(missing)
            .insert(InheritedVisibility::HIDDEN);
        assert!(visible_scene_geometry(app.world_mut(), false).0.ready());
        assert!(
            !group_geometry(app.world(), root, false).0.ready(),
            "target gate still includes hidden descendants"
        );
        app.world_mut()
            .entity_mut(root)
            .insert(InheritedVisibility::HIDDEN);
        assert!(!visible_scene_geometry(app.world_mut(), false).0.ready());
        assert_eq!(
            group_geometry(app.world(), root, false).0,
            group_geometry(app.world(), root, true).0
        );
    }

    #[test]
    fn authored_under_bridge_eye_is_above_real_water_below_span_and_static_clear() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy_rapier3d::prelude::*;
        let mut app = bridge::fleet_collision_test_scene();
        app.world_mut()
            .run_system_once(
                |mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>,
                 track: Res<Track>| {
                    crate::world_gen::hills::river::spawn(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        None,
                        &track,
                    );
                },
            )
            .unwrap();
        for _ in 0..3 {
            app.update();
        }
        let track = app.world().resource::<Track>();
        let surface = app
            .world()
            .resource::<crate::world_gen::hills::river::RiverSurface>();
        let pose = under_bridge_view(track, surface)
            .expect("authored eye must lie inside actual water footprint");
        let water = surface.contact(pose.translation.with_y(f32::MIN)).unwrap();
        let minimum_deck = (0..=((bridge::END - bridge::START) as usize))
            .map(|i| bridge::deck_sample(track, bridge::START + i as f32, 0.).0.y)
            .fold(f32::INFINITY, f32::min);
        assert!(pose.translation.is_finite() && pose.rotation.is_finite());
        assert!(
            pose.translation.y - 1. > water.y,
            "camera envelope must remain above actual water"
        );
        assert!(
            pose.translation.y + 1. < minimum_deck,
            "eye must be below the complete deck span"
        );
        assert!(
            pose.translation.y - 1.
                > bridge::canyon_ground_height(track, pose.translation.x, pose.translation.z)
        );
        let mut parameters =
            bevy::ecs::system::SystemState::<ReadRapierContext>::new(app.world_mut());
        let read = parameters.get(app.world()).unwrap();
        let context = read.single().unwrap();
        // One-metre observer envelope contains the near-plane region; the real
        // resident canyon/bridge geometry must be clear, with no collider waiver.
        let envelope = Collider::ball(1.);
        let mut hits = Vec::new();
        context.intersect_shape(
            pose.translation,
            pose.rotation,
            envelope.raw.as_ref(),
            QueryFilter::only_fixed().exclude_sensors(),
            |e, _| {
                hits.push(e);
                true
            },
        );
        assert!(
            hits.is_empty(),
            "under-deck camera intersects resident geometry: {hits:?}"
        );
        let floor = context
            .cast_ray_and_get_normal(
                pose.translation,
                Vec3::NEG_Y,
                200.,
                true,
                QueryFilter::only_fixed().exclude_sensors(),
            )
            .expect("resident canyon floor below camera");
        assert!(
            floor.1.point.y + 1. < pose.translation.y,
            "camera must clear actual resident floor"
        );
        println!(
            "UNDER_BRIDGE_AUTHORED_EYE position={:?} water_y={} min_deck_y={} actual_floor={:?}",
            pose.translation, water.y, minimum_deck, floor.1.point
        );
    }

    #[test]
    fn exact_single_stage_selection_keeps_original_case_and_cannot_pass_full_plan() {
        let original = View {
            label: "mount-5-route0-6060".into(),
            focus: Focus::Mounted {
                entity: Entity::PLACEHOLDER,
                index: 5,
                route: 0,
                station: 6060.,
                cycle: true,
            },
            ticks: CYCLE_TICKS,
            shots: vec![0, 375, 750, 1125, 1500],
        };
        let all = vec![
            View {
                label: "city-prefix-250".into(),
                focus: Focus::CityPrefix {
                    station: 250.,
                    wide: false,
                },
                ticks: 120,
                shots: vec![120],
            },
            original.clone(),
        ];
        let selected = Ok(Some(original.label.clone()));
        let mut views = all.clone();
        select_stage(&mut views, &selected).unwrap();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].label, original.label);
        assert_eq!(views[0].entity(), original.entity());
        assert_eq!(views[0].ticks, CYCLE_TICKS);
        assert_eq!(views[0].shots, original.shots);
        assert!(matches!(
            views[0].focus,
            Focus::Mounted {
                index: 5,
                route: 0,
                station,
                cycle: true,
                ..
            } if station.to_bits()==6060.0f32.to_bits()
        ));
        assert!(!is_full_plan(&selected, true));
        assert!(!is_full_plan(&selected, false));
        assert!(is_full_plan(&Ok(None), true));
        for bad in [
            Ok(Some(String::new())),
            Ok(Some("mount-5".into())),
            Err("non-UTF8".into()),
        ] {
            let mut views = all.clone();
            assert!(select_stage(&mut views, &bad).is_err());
            assert_eq!(
                views.len(),
                all.len(),
                "unknown/empty labels never fall back to a successful whole plan"
            );
            assert!(!is_full_plan(&bad, true));
        }
    }

    #[test]
    fn readiness_loss_trace_preserves_first_reason_and_bounds_change_rows() {
        let window = WindowStatus {
            primary_window_count: 1,
            chase_camera_count: 1,
            window_entity: Some(1),
            camera_entity: Some(2),
            active: true,
            width: 1440,
            height: 900,
            target_matches: true,
        };
        let initial = ReadinessSnapshot {
            tick: 100,
            scene: SceneStatus {
                ready: true,
                ..default()
            },
            target: GeometryStatus {
                mesh_instances: 1,
                loaded_mesh_instances: 1,
                eligible_visible_mesh_instances: 1,
                hierarchy_bound_exceeded: false,
            },
            window,
        };
        let mut trace = ReadinessTrace::new(initial.clone());
        trace.observe(ReadinessSnapshot {
            tick: 101,
            ..initial.clone()
        });
        assert!(
            trace.changes.is_empty(),
            "identical counts/window need no per-frame detail"
        );
        let mut loss = initial.clone();
        loss.tick = 102;
        loss.scene.ready = false;
        trace.observe(loss.clone());
        assert_eq!(trace.first_loss.as_ref().unwrap().observed_tick, 102);
        assert_eq!(trace.first_loss.as_ref().unwrap().loss_mask, LOSS_SCENE);
        loss.target.loaded_mesh_instances = 0;
        loss.window.width = 1200;
        loss.tick = 103;
        assert_eq!(
            loss.loss_mask(&initial.window),
            LOSS_SCENE | LOSS_TARGET | LOSS_WINDOW
        );
        trace.observe(loss);
        trace.observe_ack_dimensions(104, (1200, 900), (1440, 900));
        assert_eq!(
            trace.observed_loss_mask,
            LOSS_SCENE | LOSS_TARGET | LOSS_WINDOW | LOSS_ACK_DIMENSIONS
        );
        for tick in 105..145 {
            let mut sample = initial.clone();
            sample.tick = tick;
            sample.window.width += tick as u32;
            trace.observe(sample);
        }
        assert_eq!(trace.changes.len(), MAX_READINESS_CHANGES);
        assert!(trace.omitted_changes > 0);
        assert_eq!(trace.first_loss.as_ref().unwrap().observed_tick, 102);
        let mut ack_only = ReadinessTrace::new(initial);
        ack_only.observe_ack_dimensions(201, (0, 0), (1440, 900));
        assert_eq!(
            ack_only.first_loss.as_ref().unwrap().loss_mask,
            LOSS_ACK_DIMENSIONS
        );
        assert_eq!(
            ack_only
                .first_loss
                .as_ref()
                .unwrap()
                .acknowledgement_dimensions,
            Some((0, 0))
        );
    }

    #[test]
    fn raw_evidence_digest_matches_labelled_fnv1a64_vectors() {
        assert_eq!(evidence_digest(b""), "cbf29ce484222325");
        assert_eq!(evidence_digest(b"hello"), "a430d84680aabd0b");
    }
}
