//! PRIVATE historical-pair diagnostics only. Never install in production main.
#[path = "engine_pair_association.rs"]
mod association;
#[cfg(feature = "engine_pair_17")]
use bevy::scene::{SceneInstance as Instance, SceneSpawner as Spawner};
use bevy::{diagnostic::DiagnosticsStore, platform::time::Instant, prelude::*};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::Write,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{SyncSender, TrySendError, sync_channel},
    },
};
#[cfg(feature = "engine_pair_17")]
type Root = SceneRoot;
#[cfg(not(feature = "engine_pair_17"))]
use bevy::world_serialization::{WorldInstance as Instance, WorldInstanceSpawner as Spawner};
#[cfg(not(feature = "engine_pair_17"))]
type Root = WorldAssetRoot;
const MAX_ROWS: u64 = 16_000;
#[derive(Resource, Clone)]
struct RenderReceipt {
    diagnostics_enabled: bool,
    pending: Arc<AtomicUsize>,
    hardware: Arc<Mutex<Option<Value>>>,
    pending_detail: Arc<Mutex<(u64, Option<Value>)>>,
}
impl Default for RenderReceipt {
    fn default() -> Self {
        Self {
            diagnostics_enabled: false,
            pending: Arc::new(AtomicUsize::new(usize::MAX)),
            hardware: Arc::new(Mutex::new(None)),
            pending_detail: Arc::new(Mutex::new((0, None))),
        }
    }
}
#[derive(Resource)]
pub struct Probe {
    diagnostic_changes: DiagnosticBudgets,
    render_diagnostic_revision: u64,
    target: u64,
    setup: Option<u64>,
    first_racing: Option<u64>,
    ready_frames: u8,
    rows: u64,
    dropped: u64,
    gpu_valid: BTreeMap<String, u64>,
    seen: BTreeMap<String, Instant>,
    start: Instant,
    sender: Option<SyncSender<Value>>,
    writer: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    out: PathBuf,
    render: RenderReceipt,
    errors: Vec<String>,
    exit: bevy::ecs::message::MessageCursor<AppExit>,
    done: bool,
}
impl Probe {
    /// Called ONLY before an original survey increments its frame/arms/setup.
    pub(crate) fn admit(&mut self, tick: u64) -> Result<bool, String> {
        if self.setup.is_some() {
            return Ok(true);
        }
        if tick < self.target {
            return Ok(false);
        }
        if tick > self.target || self.ready_frames < 8 {
            let error = format!(
                "predeclared start missed/unready: target={} actual={} settled_frames={}",
                self.target, tick, self.ready_frames
            );
            if self.errors.len() < 16 {
                self.errors.push(error.clone());
            }
            return Err(error);
        }
        self.setup = Some(tick);
        Ok(true)
    }
    fn write(&mut self, row: Value) {
        if self.rows >= MAX_ROWS {
            self.dropped += 1;
            return;
        }
        self.rows += 1;
        if let Some(sender) = &self.sender {
            match sender.try_send(row) {
                Ok(()) => {}
                Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => self.dropped += 1,
            }
        }
    }
}
pub(crate) fn install(app: &mut App) -> Result<(), String> {
    if std::env::var("ROADDASH_ENGINE_PAIR").as_deref() != Ok("1") {
        return Ok(());
    }
    if std::env::var("ROADDASH_GPU_PROFILE").as_deref() != Ok("1") {
        return Err("explicit GPU_PROFILE=1 required".into());
    }
    let raw = std::env::var("ROADDASH_ENGINE_PAIR_START_TICK")
        .map_err(|_| "explicit start tick required")?;
    let target = raw.parse::<u64>().map_err(|_| "invalid start tick")?;
    if target > 6000 {
        return Err("start tick exceeds declared preparation bound6000".into());
    }
    let diagnostics_enabled = diagnostics_requested(
        std::env::var("ROADDASH_ENGINE_PAIR_DIAGNOSTICS")
            .ok()
            .as_deref(),
    );
    if !diagnostics_mode_allowed(
        diagnostics_enabled,
        std::env::var("ROADDASH_HILLS_PERF").ok().as_deref(),
        std::env::var("ROADDASH_SURVEY_CAPTURE").ok().as_deref(),
    ) {
        return Err("ENGINE_PAIR_DIAGNOSTICS requires explicit functional HILLS_PERF=0/SURVEY_CAPTURE=1; no measurement diagnostics".into());
    }
    let out =
        PathBuf::from(std::env::var_os("ROADDASH_ENGINE_PAIR_OUT").ok_or("fresh output required")?);
    std::fs::create_dir(&out).map_err(|e| e.to_string())?;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join("samples.jsonl"))
        .map_err(|e| e.to_string())?;
    let (sender, receiver) = sync_channel::<Value>(8);
    let writer = std::thread::spawn(move || {
        let mut writer = std::io::BufWriter::new(file);
        while let Ok(row) = receiver.recv() {
            serde_json::to_writer(&mut writer, &row)?;
            writer.write_all(b"\n")?;
        }
        writer.flush()
    });
    let render = RenderReceipt {
        diagnostics_enabled,
        ..Default::default()
    };
    if let Some(app_render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        app_render.insert_resource(render.clone()).add_systems(
            bevy::render::Render,
            render_probe.after(bevy::render::RenderSystems::PostCleanup),
        );
    }
    if diagnostics_enabled {
        association::install(app);
    }
    app.insert_resource(Probe {
        diagnostic_changes: DiagnosticBudgets::default(),
        render_diagnostic_revision: 0,
        target,
        setup: None,
        first_racing: None,
        ready_frames: 0,
        rows: 0,
        dropped: 0,
        gpu_valid: BTreeMap::new(),
        seen: BTreeMap::new(),
        start: Instant::now(),
        sender: Some(sender),
        writer: Some(writer),
        out,
        render,
        errors: vec![],
        exit: default(),
        done: false,
    })
    .add_systems(FixedPostUpdate, fixed_probe)
    .add_systems(Last, observe);
    Ok(())
}
fn render_probe(
    cache: Res<bevy::render::render_resource::PipelineCache>,
    info: Res<bevy::render::renderer::RenderAdapterInfo>,
    device: Res<bevy::render::renderer::RenderDevice>,
    queue: Res<bevy::render::renderer::RenderQueue>,
    receipt: Res<RenderReceipt>,
) {
    receipt
        .pending
        .store(cache.waiting_pipelines().count(), Ordering::Relaxed);
    if let Some(snapshot) = when_diagnostics(receipt.diagnostics_enabled, || {
        // Public cache iterator index equals CachedPipelineId (Vec-backed in both pinned engines).
        // State and descriptor are observed only; no polling, blocking or queue mutation.
        let waiting_total = cache.waiting_pipelines().count();
        let mut waiting = std::collections::BTreeSet::new();
        for id in cache.waiting_pipelines() {
            waiting.insert(id);
            if waiting.len() > 32 {
                waiting.pop_last();
            }
        }
        let mut detail = Vec::new();
        for (id, pipeline) in cache.pipelines().enumerate() {
            if !waiting.contains(&id) || detail.len() >= 32 {
                continue;
            }
            use bevy::render::render_resource::CachedPipelineState;
            let state = match &pipeline.state {
                CachedPipelineState::Queued => "Queued",
                CachedPipelineState::Creating(..) => "Creating",
                CachedPipelineState::Ok(..) => "Ok",
                CachedPipelineState::Err(..) => "Err",
            };
            // Descriptor Debug includes actual shader handles, entry points and labels.
            // Bound UTF-8 output explicitly; truncation is UNKNOWN detail, never ready.
            let descriptor = format!("{:?}", pipeline.descriptor);
            detail.push(json!({"cache_id":id,"state":state,"descriptor":descriptor.chars().take(4096).collect::<String>(),"descriptor_truncated":descriptor.chars().count()>4096}));
        }
        json!({"waiting_total":waiting_total,"pipelines":detail,"identity_cap":32,"truncated":waiting_total>32})
    }) {
        if let Ok(mut previous) = receipt.pending_detail.lock() {
            if previous.1.as_ref() != Some(&snapshot) {
                previous.0 += 1;
                previous.1 = Some(snapshot);
            }
        }
    }
    if let Ok(mut hardware) = receipt.hardware.lock()
        && hardware.is_none()
    {
        *hardware = Some(
            json!({"adapter_name":info.name,"vendor":info.vendor,"device":info.device,"device_type":format!("{:?}",info.device_type),"driver":info.driver,"driver_info":info.driver_info,"backend":format!("{:?}",info.backend),"device_features":format!("{:?}",device.features()),"timestamp_period_ns":queue.get_timestamp_period(),"timestamp_query_supported":device.features().contains(bevy::render::settings::WgpuFeatures::TIMESTAMP_QUERY)}),
        );
    }
}
fn fixed_probe(
    race: Res<crate::game::Race>,
    clock: Res<crate::runtime::SimulationClock>,
    probe: Option<ResMut<Probe>>,
) {
    if let Some(mut probe) = probe
        && probe.setup.is_some()
        && probe.first_racing.is_none()
        && race.phase == crate::game::Phase::Racing
    {
        probe.first_racing = Some(clock.ticks)
    }
}
fn readiness(world: &mut World, pending: usize) -> Value {
    let mut query = world.query::<(&Root, Option<&Instance>)>();
    let server = world.get_resource::<AssetServer>();
    let spawner = world.get_resource::<Spawner>();
    let mut roots = 0;
    let mut unready = 0;
    for (asset, instance) in query.iter(world) {
        roots += 1;
        if !server.is_some_and(|s| s.is_loaded_with_dependencies(asset.id()))
            || !instance.is_some_and(|i| spawner.is_some_and(|s| s.instance_is_ready(**i)))
        {
            unready += 1
        }
    }
    let material = world
        .get_resource::<crate::material_detail::Queue>()
        .is_some_and(|q| q.settled());
    let tangents = world
        .get_resource::<crate::tangent_detail::Queue>()
        .is_some_and(|q| q.settled());
    let kit = world
        .get_resource::<crate::world_gen::metropolis::facades::Kit>()
        .is_none_or(|q| q.ready());
    let identity = world
        .get_resource::<crate::world_gen::architecture::identity::Identity>()
        .is_none_or(|q| q.ready());
    let stream = world
        .get_resource::<crate::world_gen::architecture::render::Streaming>()
        .is_none_or(|q| server.is_some_and(|s| q.ready(s)));
    let city = world
        .get_resource::<crate::world_gen::city::visuals::ModelCatalog>()
        .is_none_or(|q| server.is_some_and(|s| q.ready(s)));
    json!({"ready":roots>0&&unready==0&&material&&tangents&&kit&&identity&&stream&&city&&pending==0,
        "roots":roots,"unready_roots":unready,"materials":material,"tangents":tangents,"kit":kit,"identity":identity,"stream":stream,"city":city,"pending_pipelines":pending})
}
fn projection_receipt(projection: &Projection) -> Value {
    match projection {
        Projection::Perspective(p) => {
            #[cfg(feature = "engine_pair_17")]
            let plane = Vec4::new(0., 0., -1., -p.near);
            #[cfg(not(feature = "engine_pair_17"))]
            let plane = if p.near_clip_plane.x == 0.
                && p.near_clip_plane.y == 0.
                && p.near_clip_plane.z == -1.
            {
                // Installed20 camera takes the standard perspective fast path;
                // near_clip_plane.w is unused there, while p.near is effective.
                Vec4::new(0., 0., -1., -p.near)
            } else {
                p.near_clip_plane
            };
            json!({"kind":"perspective","fov_aspect_near_far_bits":([p.fov,p.aspect_ratio,p.near,p.far].map(f32::to_bits)),"effective_clip_plane_bits":plane.to_array().map(f32::to_bits)})
        }
        Projection::Orthographic(p) => {
            json!({"kind":"orthographic","near_far_scale_bits":([p.near,p.far,p.scale].map(f32::to_bits)),"viewport_origin_bits":p.viewport_origin.to_array().map(f32::to_bits),"area_min_bits":p.area.min.to_array().map(f32::to_bits),"area_max_bits":p.area.max.to_array().map(f32::to_bits),"scaling_mode":format!("{:?}",p.scaling_mode)})
        }
        _ => json!({"unsupported_projection":true}),
    }
}
fn settings(world: &mut World) -> Value {
    let mut windows = world.query_filtered::<&Window, With<bevy::window::PrimaryWindow>>();
    let window=windows.iter(world).next().map(|w|json!({"actual_resolution":[w.resolution.physical_width(),w.resolution.physical_height()],"scale_factor":w.resolution.scale_factor(),"focused":w.focused,"present_mode":format!("{:?}",w.present_mode)}));
    let mut cameras = world.query::<(
        &Camera,
        &GlobalTransform,
        &Projection,
        Option<&Msaa>,
        Option<&bevy::core_pipeline::tonemapping::Tonemapping>,
        Option<&bevy::camera::Exposure>,
    )>();
    let cameras:Vec<_>=cameras.iter(world).map(|(c,g,p,m,t,e)|json!({"active":c.is_active,"order":c.order,"projection":projection_receipt(p),"actual_camera_matrix_f32_bits":g.to_matrix().to_cols_array().map(f32::to_bits),"msaa":format!("{m:?}"),"tonemapping":format!("{t:?}"),"exposure":e.map(|e|e.ev100)})).collect();
    let mut lights = world.query::<&DirectionalLight>();
    let lights:Vec<_>=lights.iter(world).map(|l|{
        #[cfg(feature="engine_pair_17")]let shadow=l.shadows_enabled;
        #[cfg(not(feature="engine_pair_17"))]let shadow=l.shadow_maps_enabled;
        json!({"illuminance":l.illuminance,"color":l.color.to_linear().to_f32_array(),"shadow":shadow,"depth_bias":l.shadow_depth_bias,"normal_bias":l.shadow_normal_bias})
    }).collect();
    #[cfg(feature = "engine_pair_17")]
    let ambient = world.get_resource::<AmbientLight>();
    #[cfg(not(feature = "engine_pair_17"))]
    let ambient = world.get_resource::<GlobalAmbientLight>();
    let ambient = ambient
        .map(|a| json!({"color":a.color.to_linear().to_f32_array(),"brightness":a.brightness}));
    let shadows = world
        .get_resource::<bevy::light::DirectionalLightShadowMap>()
        .map(|s| s.size);
    json!({"window":window,"ambient":ambient,"shadow_map_size":shadows,"cameras":cameras,"directional_lights":lights,"parallel_physics":cfg!(feature="parallel_physics"),"fixed_executor":std::env::var("ROADDASH_FIXED_EXECUTOR").unwrap_or_else(|_|"single".into())})
}
fn observe(world: &mut World) {
    if !world.contains_resource::<Probe>() {
        return;
    }
    world.resource_scope(|world,mut probe:Mut<Probe>|{
        if probe.done{return}
        let ready=readiness(world,probe.render.pending.load(Ordering::Relaxed));
        probe.ready_frames=if ready["ready"]==true{probe.ready_frames.saturating_add(1)}else{0};
        let tick=world.resource::<crate::runtime::SimulationClock>().ticks;
        let race=world.resource::<crate::game::Race>();let phase=format!("{:?}",race.phase);let elapsed=race.elapsed;
        let virtual_time=world.resource::<Time>().elapsed_secs_f64();
        let mut gpu=Vec::new();
        if let Some(store)=world.get_resource::<DiagnosticsStore>(){
            for diagnostic in store.iter().filter(|d|d.path().as_str().ends_with("/elapsed_gpu")){
                let path=diagnostic.path().as_str().to_owned();let old=probe.seen.get(&path).copied();
                for measurement in diagnostic.measurements().filter(|m|old.is_none_or(|old|m.time>old)){
                    probe.seen.insert(path.clone(),measurement.time);
                    if measurement.value.is_finite()&&measurement.value>=0.{*probe.gpu_valid.entry(path.clone()).or_default()+=1;
                        gpu.push(json!({"path":path,"device_timestamp_elapsed_ms":measurement.value,"age_at_main_observation_ms":measurement.time.elapsed().as_secs_f64()*1000.,"source_gpu_submission_frame":null}));
                    }else{if probe.errors.len()<16 { probe.errors.push(format!("nonfinite/negative GPU sample {path}")); }}
                }
            }
        }
        let metrics=world.get_resource::<crate::diagnostics::Metrics>().map(|m|json!({"gameplay_ms":m.gameplay_ms,"physics_ms":m.physics_ms,"wall_p95_ms":m.p95_ms}));
        let setting=settings(world);
        let diagnostic = when_diagnostics(probe.render.diagnostics_enabled, || {
            let cameras=diagnostic_camera_states(world);
            let materials=world.get_resource::<crate::material_detail::Queue>().map(|q|q.pair_pending_diagnostic(world.get_resource::<AssetServer>()));
            let (revision,pipelines)=probe.render.pending_detail.lock().ok().map(|v|v.clone()).unwrap_or((0,None));
            (revision,json!({"materials":materials,"pipelines":pipelines,"cameras":cameras,"associations":association::snapshot(world)}))
        });
        let (diagnostic_change,unseen_render_changes)=if let Some((revision,value))=diagnostic {
            let unseen=revision.saturating_sub(probe.render_diagnostic_revision);
            probe.render_diagnostic_revision=revision;
            {let post_setup=probe.setup.is_some();
            (probe.diagnostic_changes.observe(post_setup,value),unseen)}
        } else { (None,0) };
        let hardware=probe.render.hardware.lock().ok().and_then(|v|v.clone());
        let row=probe.rows;
        let since=probe.start.elapsed().as_secs_f64();
        let setup=probe.setup;let first_racing=probe.first_racing;
        let omitted_pre=probe.diagnostic_changes.pre.omitted;let omitted_post=probe.diagnostic_changes.post.omitted;
        probe.write(json!({"row":row,"probe_elapsed_wall_s":since,"observed_fixed_tick":tick,"virtual_elapsed_s":virtual_time,"phase":phase,"race_elapsed":elapsed,"setup_tick":setup,"first_fixed_racing_tick":first_racing,"readiness":ready,"settings":setting,"hardware":hardware,"diagnostic_change":diagnostic_change,"unobserved_intermediate_render_changes":unseen_render_changes.saturating_sub(1),"diagnostic_changes_omitted_pre":omitted_pre,"diagnostic_changes_omitted_post":omitted_post,"cpu_latest":metrics,"new_gpu_measurements":gpu,"gpu_frame_attribution":"async actual DiagnosticMeasurement; observation tick is NOT GPU source frame"}));
        let exiting=world.get_resource::<Messages<AppExit>>().is_some_and(|messages|probe.exit.read(messages).next().is_some());
        if exiting{
            probe.done=true;probe.sender.take();
            if let Some(writer)=probe.writer.take(){match writer.join(){Ok(Ok(()))=>{},_=>probe.errors.push("collector writer error/panic".into())}}
            let summary=json!({"schema":"historical-engine-pair-probe/v1","requested_start_tick":probe.target,"actual_setup_tick":probe.setup,"first_fixed_racing_tick":probe.first_racing,"rows":probe.rows,"row_cap":MAX_ROWS,"dropped_rows":probe.dropped,"diagnostics_enabled":probe.render.diagnostics_enabled,"diagnostic_changes_emitted_pre":probe.diagnostic_changes.pre.emitted,"diagnostic_changes_emitted_post":probe.diagnostic_changes.post.emitted,"diagnostic_changes_omitted_pre":probe.diagnostic_changes.pre.omitted,"diagnostic_changes_omitted_post":probe.diagnostic_changes.post.omitted,"gpu_valid_measurements_per_path":probe.gpu_valid,"errors":probe.errors,"phase_gate_passed":probe.setup==Some(probe.target),"gpu_source_frame_attribution_available":false,"engine03_closure":false});
            if let Err(error)=std::fs::write(probe.out.join("summary.json"),serde_json::to_vec_pretty(&summary).unwrap()) {eprintln!("ENGINE_PAIR_COLLECTOR_FAILURE {error}")}
        }
    });
}

const MAX_PRE_DIAGNOSTIC_CHANGES: u64 = 64;
const MAX_DIAGNOSTIC_CHANGES: u64 = 128;
/// Read once at install; absent/0/invalid means no new diagnostic formatting.
fn diagnostics_requested(flag: Option<&str>) -> bool {
    flag == Some("1")
}
fn diagnostics_mode_allowed(enabled: bool, perf: Option<&str>, capture: Option<&str>) -> bool {
    !enabled || (perf == Some("0") && capture == Some("1"))
}
fn when_diagnostics<T>(enabled: bool, capture: impl FnOnce() -> T) -> Option<T> {
    if enabled { Some(capture()) } else { None }
}
struct DiagnosticBudgets {
    pre: Changes,
    post: Changes,
}
impl Default for DiagnosticBudgets {
    fn default() -> Self {
        Self {
            pre: Changes::new(MAX_PRE_DIAGNOSTIC_CHANGES),
            post: Changes::new(MAX_DIAGNOSTIC_CHANGES),
        }
    }
}
impl DiagnosticBudgets {
    fn observe(&mut self, post_setup: bool, value: Value) -> Option<Value> {
        let budget = if post_setup {
            &mut self.post
        } else {
            &mut self.pre
        };
        budget.observe(value).map(|snapshot|json!({"scope":if post_setup {"post_setup"}else{"pre_admission"},"snapshot":snapshot}))
    }
}
struct Changes {
    limit: u64,
    last: Option<Value>,
    emitted: u64,
    omitted: u64,
}
impl Changes {
    fn new(limit: u64) -> Self {
        Self {
            limit,
            last: None,
            emitted: 0,
            omitted: 0,
        }
    }
    fn observe(&mut self, value: Value) -> Option<Value> {
        let same = self
            .last
            .as_ref()
            .is_some_and(|last| association::semantic(last) == association::semantic(&value));
        // Keep the latest exact observation/bridge even if it consumes no change budget.
        self.last = Some(value.clone());
        if same {
            return None;
        }
        if self.emitted >= self.limit {
            self.omitted += 1;
            return None;
        }
        self.emitted += 1;
        Some(value)
    }
}
/// Only setup preference selection; no Window or gameplay writes.
pub(crate) fn requested_preferences(smoke: bool, flag: Option<&str>) -> bool {
    !smoke || flag == Some("1")
}
pub(crate) fn insert_requested_preferences(
    app: &mut App,
    smoke: bool,
    flag: Option<&str>,
    path: impl FnOnce() -> PathBuf,
) {
    if requested_preferences(smoke, flag) {
        app.insert_resource(crate::settings::Preferences::load(path()));
    }
}
fn diagnostic_camera_states(world: &mut World) -> Value {
    let mut query = world.query::<(Entity, &Camera, Option<&Camera3d>, Option<&Name>)>();
    let mut rows = BTreeMap::new();
    let mut total = 0usize;
    for (entity, camera, scene, name) in query.iter(world) {
        total += 1;
        rows.insert(
            entity.to_bits(),
            json!({"entity":format!("{entity:?}"),"name":name.map(Name::as_str),
            "active":camera.is_active,"order":camera.order,"camera3d":scene.is_some()}),
        );
        if rows.len() > 32 {
            rows.pop_last();
        }
    }
    json!({"total":total,"states":rows.into_values().collect::<Vec<_>>(),"truncated":total>32})
}
#[cfg(test)]
mod pair_diagnostic_tests {
    use super::*;
    #[test]
    fn disabled_diagnostics_never_invoke_formatting_capture() {
        for flag in [None, Some("0"), Some("invalid")] {
            assert!(
                when_diagnostics(diagnostics_requested(flag), || panic!(
                    "disabled diagnostic capture called"
                ))
                .is_none()
            );
        }
        assert_eq!(
            when_diagnostics(diagnostics_requested(Some("1")), || 42),
            Some(42)
        );
    }
    #[test]
    fn diagnostic_flag_requires_explicit_functional_mode() {
        assert!(diagnostics_mode_allowed(true, Some("0"), Some("1")));
        for (perf, capture) in [
            (Some("1"), Some("0")),
            (None, None),
            (Some("0"), None),
            (None, Some("1")),
        ] {
            assert!(!diagnostics_mode_allowed(true, perf, capture));
            assert!(diagnostics_mode_allowed(false, perf, capture));
        }
    }
    #[test]
    fn exhausted_startup_budget_cannot_hide_first_post_setup_snapshot() {
        let mut budgets = DiagnosticBudgets::default();
        for i in 0..MAX_PRE_DIAGNOSTIC_CHANGES {
            assert!(budgets.observe(false, json!({"pending":i})).is_some());
        }
        let same = json!({"pending":"last startup state"});
        assert!(budgets.observe(false, same.clone()).is_none());
        assert_eq!(budgets.pre.omitted, 1);
        let first = budgets
            .observe(true, same.clone())
            .expect("post-setup evidence must have its own fresh budget");
        assert_eq!(first["scope"], "post_setup");
        assert_eq!(first["snapshot"], same);
        assert!(budgets.observe(true, same).is_none());
        assert_eq!(budgets.post.emitted, 1);
        assert_eq!(budgets.post.omitted, 0);
    }
    #[test]
    fn preference_opt_in_preserves_normal_and_smoke_defaults() {
        for flag in [None, Some("0"), Some("garbage")] {
            assert!(requested_preferences(false, flag));
            assert!(!requested_preferences(true, flag));
        }
        assert!(requested_preferences(true, Some("1")));
    }
    #[test]
    fn opted_in_smoke_loads_actual_preferences_and_default_smoke_does_not() {
        let path = std::env::temp_dir().join(format!(
            "roaddash-pair-prefs-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut file = crate::settings::PreferencesFile::default();
        file.vsync = false;
        std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
        let mut app = App::new();
        insert_requested_preferences(&mut app, true, None, || {
            panic!("normal smoke must not access preferences path")
        });
        assert!(
            !app.world()
                .contains_resource::<crate::settings::Preferences>()
        );
        insert_requested_preferences(&mut app, true, Some("1"), || path.clone());
        let loaded = app.world().resource::<crate::settings::Preferences>();
        assert!(!loaded.file.vsync);
        assert_eq!(loaded.path.as_ref(), Some(&path));
        assert!(!loaded.read_only);
        let window = app.world_mut().spawn(Window::default()).id();
        app.add_systems(Update, crate::settings::apply_preferences);
        app.update();
        assert_eq!(
            app.world().get::<Window>(window).unwrap().present_mode,
            bevy::window::PresentMode::AutoNoVsync
        );
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn diagnostic_changes_are_bounded_and_unchanged_state_is_silent() {
        let mut state = Changes::new(MAX_DIAGNOSTIC_CHANGES);
        assert!(state.observe(json!({"pending":1})).is_some());
        assert!(state.observe(json!({"pending":1})).is_none());
        for i in 1..MAX_DIAGNOSTIC_CHANGES {
            assert!(state.observe(json!({"pending":i+1})).is_some());
        }
        assert!(state.observe(json!({"pending":0})).is_none());
        assert_eq!(state.emitted, MAX_DIAGNOSTIC_CHANGES);
        assert_eq!(state.omitted, 1);
        assert!(state.observe(json!({"pending":0})).is_none());
        assert_eq!(state.omitted, 1);
    }
    #[test]
    fn actual_camera_activation_is_observed_without_mutation() {
        let mut world = World::new();
        let entity = world.spawn((Camera::default(), Camera3d::default())).id();
        let before = diagnostic_camera_states(&mut world);
        world.get_mut::<Camera>(entity).unwrap().is_active = false;
        let after = diagnostic_camera_states(&mut world);
        assert_eq!(before["states"][0]["active"], true);
        assert_eq!(after["states"][0]["active"], false);
        assert!(!world.get::<Camera>(entity).unwrap().is_active);
    }
}
