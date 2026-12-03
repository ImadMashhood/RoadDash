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
                let water = world.resource::<crate::world_gen::hills::river::RiverCensus>();
                let mut eye = p + q * Vec3::new(100., -35., -110.);
                eye.y = eye
                    .y
                    .max(bridge::canyon_ground_height(track, eye.x, eye.z) + 25.);
                Some(
                    Transform::from_translation(eye)
                        .looking_at(p.with_y(p.y - water.minimum_deck_clearance_m), Vec3::Y),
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

fn scene_readiness(world: &mut World) -> (bool, Value) {
    let roots: Vec<_> = world
        .query::<(Entity, &WorldAssetRoot, Option<&WorldInstance>)>()
        .iter(world)
        .map(|(e, scene, instance)| (e, scene.id(), instance.map(|i| **i)))
        .collect();
    let Some(server) = world.get_resource::<AssetServer>() else {
        return (false, json!({"missing":"AssetServer"}));
    };
    let spawner = world.get_resource::<WorldInstanceSpawner>();
    let mut pending = vec![];
    for (e, id, instance) in &roots {
        let ready = server.is_loaded_with_dependencies(*id)
            && instance.is_some_and(|i| spawner.is_some_and(|p| p.instance_is_ready(i)));
        if !ready && pending.len() < 32 {
            pending.push(format!("{e:?}/{id:?}"));
        }
    }
    let materials = world
        .get_resource::<crate::material_detail::Queue>()
        .is_some_and(|q| q.settled());
    let tangents = world
        .get_resource::<crate::tangent_detail::Queue>()
        .is_some_and(|q| q.settled());
    let facade = world.get_resource::<crate::world_gen::metropolis::facades::Kit>();
    let facade_ready = facade.is_some_and(|kit| kit.ready());
    let identity = world
        .get_resource::<crate::world_gen::architecture::identity::Identity>()
        .is_none_or(|r| r.ready());
    let streaming = world
        .get_resource::<crate::world_gen::architecture::render::Streaming>()
        .is_none_or(|r| r.ready(server));
    let catalog = world
        .get_resource::<crate::world_gen::city::visuals::ModelCatalog>()
        .is_none_or(|r| r.ready(server));
    let ready = materials
        && tangents
        && facade_ready
        && identity
        && streaming
        && catalog
        && pending.is_empty();
    (
        ready,
        json!({"ready":ready,"world_asset_roots":roots.len(),"pending_first32":pending,
        "material_queue_settled":materials,"tangent_queue_settled":tangents,"facade_sources_ready":facade_ready,
        "facade":facade.map(|kit|kit.evidence()),"optional_identity_ready":identity,
        "optional_streaming_ready":streaming,"optional_catalog_ready":catalog,"lifecycle":"production LOD/readiness/fades unchanged"}),
    )
}

fn group_geometry(world: &World, root: Entity) -> (bool, Value) {
    let mut stack = vec![root];
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    let mut total = 0;
    let mut ready_count = 0;
    let mut visible_count = 0;
    while let Some(e) = stack.pop() {
        if !seen.insert(e) {
            continue;
        }
        if seen.len() > 4096 {
            return (
                false,
                json!({"error":"group hierarchy exceeds observer bound"}),
            );
        }
        if let Some(children) = world.get::<Children>(e) {
            stack.extend(children.iter());
        }
        if let Some(mesh) = world.get::<Mesh3d>(e) {
            total += 1;
            let cpu = world
                .get_resource::<Assets<Mesh>>()
                .is_some_and(|m| m.contains(mesh.0.id()));
            let source_loaded = world
                .get_resource::<AssetServer>()
                .is_some_and(|s| s.is_loaded_with_dependencies(mesh.0.id()));
            let material = world.get::<MeshMaterial3d<StandardMaterial>>(e);
            let material_ready = material.is_some_and(|h| {
                world
                    .get_resource::<Assets<StandardMaterial>>()
                    .is_some_and(|m| m.contains(h.0.id()))
            });
            let ready = (cpu || source_loaded) && material_ready;
            let visible = world.get::<ViewVisibility>(e).is_some_and(|v| v.get())
                && world.get::<InheritedVisibility>(e).is_some_and(|v| v.get());
            ready_count += usize::from(ready);
            visible_count += usize::from(ready && visible);
            rows.push(json!({"entity":e.to_bits(),"mesh":format!("{:?}",mesh.0.id()),
                "cpu_mesh_present":cpu,"source_asset_loaded":source_loaded,"standard_material_present":material_ready,
                "view_and_inherited_visible":visible,"global_pose":world.get::<GlobalTransform>(e).map(pose_json)}));
        }
    }
    let ready = total > 0 && ready_count == total && visible_count > 0;
    (
        ready,
        json!({"ready_for_capture":ready,"mesh_instances":total,"loaded_mesh_instances":ready_count,
        "eligible_visible_mesh_instances":visible_count,"instances":rows,
        "art_complete":false,"limit":"ViewVisibility is a culling result, not object recognition or proof of a GPU draw"}),
    )
}

fn visible_scene_geometry(world: &mut World) -> (bool, Value) {
    let entities: Vec<_> = world
        .query::<(Entity, &Mesh3d, &ViewVisibility, &InheritedVisibility)>()
        .iter(world)
        .filter(|(_, _, v, i)| v.get() && i.get())
        .map(|(e, _, _, _)| e)
        .collect();
    let mut rows = Vec::with_capacity(entities.len());
    let mut all_loaded = !entities.is_empty();
    for entity in entities {
        let mesh = world.get::<Mesh3d>(entity).expect("queried mesh");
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
        all_loaded &= loaded;
        rows.push(json!({"entity":entity.to_bits(),"name":world.get::<Name>(entity).map(Name::as_str),
            "mesh_source_id":format!("{:?}",mesh.0.id()),"cpu_mesh_present":cpu,"source_loaded":source,
            "standard_material":standard,"facade_material":facade,"grass_material":grass,
            "cloud_material":cloud,"solar_material":solar,
            "loaded":loaded,"global_pose":world.get::<GlobalTransform>(entity).map(pose_json)}));
    }
    (
        all_loaded,
        json!({"all_known_loaded":all_loaded,"view_and_inherited_visible_meshes":rows,
        "limit":"all primary-view-eligible meshes; not source-building count, draw confirmation or art approval"}),
    )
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
    let (scene_ready, scene) = scene_readiness(world);
    let (visible_scene_ready, visible_scene) = visible_scene_geometry(world);
    let (geometry_ready, geometry) = view.entity().map_or_else(
        || {
            (
                visible_scene_ready,
                json!({"city_prefix_visible_scene":visible_scene}),
            )
        },
        |entity| group_geometry(world, entity),
    );
    let ready = scene_ready && geometry_ready;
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
                "{} never became capture-ready: scene={scene} geometry={geometry}",
                view.label
            ));
            advance(
                &mut s,
                json!({"label":view.label,"observed":false,"reason":"readiness watchdog"}),
            );
        }
        world.insert_resource(s);
        return;
    }
    let age = tick.saturating_sub(s.begin_tick.unwrap());
    if let Some(p) = s.pending.as_mut() {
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
                "file":p.path,"ready_through_ack":p.ready_through_ack,"art_complete":false}),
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
        let request = json!({"stage":s.index,"label":view.label,"source_entity":view.entity().map(Entity::to_bits),
            "tick":tick,"elapsed":world.resource::<Race>().elapsed,"stage_age_ticks":age,
            "window":window.to_bits(),"window_title":title,"camera":camera.to_bits(),
            "final_propagated_camera":pose_json(global),"source_actor":view.entity().map(|e|actor(world,e)),
            "scene_readiness":scene,"loaded_visible_geometry":geometry,
            "all_view_eligible_geometry":visible_scene_geometry(world).1});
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
                "visible_gap_render_frames":s.visible_gap_frames,"animated_hoof_acceptance":false});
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
            json!({"label":view.label,"observed":false,"reason":"completion watchdog"}),
        );
    }
    world.insert_resource(s);
}

fn advance(s: &mut Survey, outcome: Value) {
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
    let report = json!({"verifier":"hills-encounter-observer/v1","observer_plan_completed":finished,
        "initial_setup":s.initial,"outcomes":s.outcomes,"capture_acknowledgements":s.captures,
        "census_observations":s.rows,"fixed_crossing_observations":s.fixed_rows,"errors":s.errors,
        "requirement_closures":[],"human_art_or_feel_approval":false,"performance_evidence":false,
        "mounted_or_herd_contact_acceptance":false,"animated_hoof_acceptance":false,
        "limits":["one synthetic Race start; no actor/control/health/hit/pose writes",
            "camera proximity naturally drives production crossing release and visual LOD",
            "loaded and view-eligible meshes plus game-window PNG acknowledgement require factual image review; not draw/pixel classification",
            "no ray query is labelled a physical impact; natural contacts are not certified here",
            "human feel/art, matched performance and source-ID half-retention remain independent",
            "runner must retain source/binary hashes, argv, isolated saves, environment and GPU identity"]});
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
