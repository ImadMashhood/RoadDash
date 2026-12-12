//! SOURCE PROPOSAL ONLY: production single-executor/automatic-clock launcher. UNCOMPILED.
//! Override only in-memory Vsync/save guards and smoke ManualDuration -> Automatic.
//! Physics timestep, virtual speed/maxdelta, controls and full-route driver stay unchanged.
use bevy::prelude::*;
use road_dash::{
    game::{Persistence, Phase, Race},
    runtime::SimulationClock,
    settings::Preferences,
};
use serde_json::{Value, json};

#[derive(Resource)]
struct OverrideReceipt(Value);

fn main() -> AppExit {
    assert!(
        std::env::args().any(|argument| argument == "--racer-ai-survey"),
        "this private launcher is restricted to the actual racer-ai survey"
    );
    assert!(
        std::env::var("ROADDASH_FIXED_EXECUTOR").map_or(true, |value| value == "single"),
        "production single executor required"
    );
    assert_eq!(
        std::env::var("ROADDASH_AI_SURVEY_TIMING").as_deref(),
        Ok("1"),
        "full-route timing proof required"
    );
    assert_ne!(
        std::env::var("ROADDASH_AI_SURVEY_SEGMENT").as_deref(),
        Ok("1"),
        "no synthetic segment"
    );
    assert!(
        matches!(
            road_dash::quality::selected(),
            road_dash::quality::Preset::High
        ),
        "high quality required"
    );
    assert!(
        std::env::var_os("ROADDASH_PRODUCTION_RECEIPT").is_some(),
        "unique production receipt path required"
    );
    assert!(
        std::env::var_os("ROADDASH_AI_AUTHORITY_TICKS").is_none(),
        "do not stack another authoritative trace on this probe"
    );
    let mut app = road_dash::build_app(true);
    let before_strategy = strategy_name(app.world().resource::<bevy::time::TimeUpdateStrategy>());
    app.insert_resource(bevy::time::TimeUpdateStrategy::Automatic);
    let probe = Probe::default();
    probe.0.lock().unwrap().policy = serde_json::json!({"strategy_before":before_strategy,"strategy_after":"Automatic","executor":"single per audited configure_fixed_executor default and enforced env","time_controls":"fixed timestep, virtual speed/maxdelta and physics configuration untouched","trace_enabled":std::env::var("ROADDASH_PRODUCTION_TRACE").as_deref()==Ok("1")});
    app.insert_resource(probe.clone());
    assert!(
        !app.world().resource::<Persistence>().0,
        "existing smoke app must disable profile persistence"
    );
    let receipt = {
        let mut preferences = app.world_mut().resource_mut::<Preferences>();
        uncap_preferences(&mut preferences)
    };
    app.insert_resource(OverrideReceipt(receipt))
        .add_systems(
            Last,
            (actual_window_at_racing, record_cadence_frame).chain(),
        )
        .add_systems(FixedPostUpdate, record_authoritative_tick);
    let outcome = road_dash::run_app(app);
    let data = probe.0.lock().unwrap();
    let report = serde_json::json!({"status":"RECORDED_PENDING_VALIDATION","policy":data.policy,"warm_admission":data.admission,"render_frames_after_admission":data.frames,"fixed_authoritative_ticks":data.ticks,"fixed_ticks_per_render_frame_histogram":data.histogram,"truncated":data.truncated,"fixed_tick_gaps":data.tick_gaps,"nonfinite_authoritative_fields":data.nonfinite,"clock_mode":"actualAutomatic real/virtual/fixed timelines; no manual timestep","scope":"Partial authoritative field trace, not full solver/save/replay determinism; no FPS claim without independent validation"});
    if let Some(path) = std::env::var_os("ROADDASH_PRODUCTION_RECEIPT") {
        let path = std::path::PathBuf::from(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        assert!(!path.exists(), "preserve prior production receipt");
        std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    }
    if data.admission.is_null() || data.truncated || data.tick_gaps > 0 || data.nonfinite > 0 {
        AppExit::error()
    } else {
        outcome
    }
}

fn uncap_preferences(preferences: &mut Preferences) -> Value {
    let before = serde_json::to_value(&preferences.file).unwrap();
    preferences.file.vsync = false;
    preferences.read_only = true;
    preferences.path = None;
    let after = serde_json::to_value(&preferences.file).unwrap();
    let mut before_other_fields = before.clone();
    let mut after_other_fields = after.clone();
    before_other_fields.as_object_mut().unwrap().remove("vsync");
    after_other_fields.as_object_mut().unwrap().remove("vsync");
    assert_eq!(before_other_fields, after_other_fields);
    assert!(!preferences.file.vsync && preferences.read_only && preferences.path.is_none());
    json!({
        "scope":"In-memory uncapped benchmark presentation override only; original smoke/race/physics/input/quality",
        "preferences_before":before,
        "preferences_after":after,
        "other_preferences_identical":true,
        "read_only":true,
        "path":Value::Null,
        "profile_persistence":false,
    })
}

fn actual_window_at_racing(
    mut recorded: Local<bool>,
    windows: Query<&Window>,
    race: Res<Race>,
    clock: Res<SimulationClock>,
    preferences: Res<Preferences>,
    persistence: Res<Persistence>,
    before: Res<OverrideReceipt>,
) {
    if *recorded || race.phase != Phase::Racing {
        return;
    }
    let window = windows.single().expect("exactly one native game window");
    assert_eq!(window.present_mode, bevy::window::PresentMode::AutoNoVsync);
    assert_eq!(window.resolution.physical_width(), 1440);
    assert_eq!(window.resolution.physical_height(), 900);
    assert_eq!(window.resolution.scale_factor(), 1.0);
    assert!(!preferences.file.vsync && preferences.read_only && preferences.path.is_none());
    assert!(!persistence.0);
    let row = json!({
        "status":"ACTUAL_RACING_WINDOW_UNCAPPED",
        "override":before.0,
        "window":{
            "physical_width":window.resolution.physical_width(),
            "physical_height":window.resolution.physical_height(),
            "scale_factor":window.resolution.scale_factor(),
            "logical_width":window.width(),
            "logical_height":window.height(),
            "present_mode":format!("{:?}",window.present_mode),
            "mode":format!("{:?}",window.mode),
        },
        "race":{"phase":format!("{:?}",race.phase),"elapsed":race.elapsed,"place":race.place},
        "clock":{"ticks":clock.ticks,"active_ticks":clock.active_ticks},
        "gpu_profile_requested":std::env::var("ROADDASH_GPU_PROFILE").ok(),
        "limitations":"Window present-mode setting verified; OS/driver presentation behavior and target100FPS require actual measured runs"
    });
    eprintln!("ROADDASH_UNCAPPED_ACTUAL_WINDOW {row}");
    if let Some(path) = std::env::var_os("ROADDASH_UNCAPPED_RECEIPT") {
        let path = std::path::PathBuf::from(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("private receipt parent");
        }
        assert!(!path.exists(), "preserve existing benchmark receipt");
        std::fs::write(path, serde_json::to_vec_pretty(&row).unwrap()).unwrap();
    }
    *recorded = true;
}

#[derive(Resource, Clone, Default)]
struct Probe(std::sync::Arc<std::sync::Mutex<ProbeData>>);
struct ProbeData {
    policy: Value,
    admission: Value,
    first_racing_active: Option<u64>,
    frame: u64,
    previous_ticks: u64,
    previous_active: u64,
    previous_wall: std::time::Instant,
    origin_wall: std::time::Instant,
    origin_race: f64,
    origin_active: u64,
    frames: Vec<Value>,
    ticks: Vec<Value>,
    histogram: std::collections::BTreeMap<u64, u64>,
    previous_trace_tick: Option<u64>,
    tick_gaps: u64,
    nonfinite: u64,
    truncated: bool,
}
impl Default for ProbeData {
    fn default() -> Self {
        let now = std::time::Instant::now();
        Self {
            policy: Value::Null,
            admission: Value::Null,
            first_racing_active: None,
            frame: 0,
            previous_ticks: 0,
            previous_active: 0,
            previous_wall: now,
            origin_wall: now,
            origin_race: 0.,
            origin_active: 0,
            frames: vec![],
            ticks: vec![],
            histogram: default(),
            previous_trace_tick: None,
            tick_gaps: 0,
            nonfinite: 0,
            truncated: false,
        }
    }
}
fn strategy_name(strategy: &bevy::time::TimeUpdateStrategy) -> &'static str {
    use bevy::time::TimeUpdateStrategy::*;
    match strategy {
        Automatic => "Automatic",
        ManualDuration(_) => "ManualDuration",
        ManualInstant(_) => "ManualInstant",
        FixedTimesteps(_) => "FixedTimesteps",
    }
}
#[allow(clippy::too_many_arguments)]
fn record_cadence_frame(
    probe: Res<Probe>,
    race: Res<Race>,
    clock: Res<SimulationClock>,
    real: Res<Time<Real>>,
    virtual_time: Res<Time<Virtual>>,
    fixed: Res<Time<Fixed>>,
    strategy: Res<bevy::time::TimeUpdateStrategy>,
    screen: Res<State<road_dash::runtime::AppScreen>>,
    detail: Res<road_dash::material_detail::Queue>,
    tangent: Res<road_dash::tangent_detail::Queue>,
    server: Res<AssetServer>,
    spawner: Res<bevy::world_serialization::WorldInstanceSpawner>,
    roots: Query<(
        &WorldAssetRoot,
        Option<&bevy::world_serialization::WorldInstance>,
    )>,
) {
    assert_eq!(strategy_name(&strategy), "Automatic");
    let now = std::time::Instant::now();
    let mut data = probe.0.lock().unwrap();
    data.frame += 1;
    if race.phase == Phase::Racing {
        data.first_racing_active.get_or_insert(clock.active_ticks);
    }
    let ready_queues = detail.settled() && tangent.settled();
    if data.admission.is_null() {
        let warm = data
            .first_racing_active
            .is_some_and(|start| clock.active_ticks.saturating_sub(start) >= 180);
        let cpu_ready = warm
            && race.phase == Phase::Racing
            && *screen.get() == road_dash::runtime::AppScreen::Race
            && ready_queues
            && roots.iter().all(|(root, instance)| {
                if let Some(bevy::asset::LoadState::Failed(error)) =
                    server.get_load_state(root.id())
                {
                    panic!("required production scene failed: {error}");
                }
                server.is_loaded_with_dependencies(root.id())
                    && instance.is_some_and(|instance| spawner.instance_is_ready(**instance))
            });
        if cpu_ready {
            let step = fixed.timestep().as_secs_f64();
            assert!((1. / step - 60.).abs() < 0.0001);
            assert!(
                !virtual_time.is_paused()
                    && (virtual_time.relative_speed_f64() - 1.).abs() < f64::EPSILON
            );
            data.origin_wall = now;
            data.origin_race = f64::from(race.elapsed);
            data.origin_active = clock.active_ticks;
            data.admission = serde_json::json!({"frame":data.frame,"tick":clock.ticks,"active_tick":clock.active_ticks,"race_elapsed":race.elapsed,"real_elapsed":real.elapsed_secs_f64(),"virtual_elapsed":virtual_time.elapsed_secs_f64(),"fixed_elapsed":fixed.elapsed_secs_f64(),"fixed_step_seconds":step,"virtual_max_delta_seconds":virtual_time.max_delta().as_secs_f64(),"warm_racing_fixed_ticks":180,"scene_roots":roots.iter().count(),"readiness":"CPU initial scene instances/dependencies and material/tangent queues; prepared GPU/per-draw readiness UNKNOWN"});
        }
    } else {
        let dticks = clock.ticks.saturating_sub(data.previous_ticks);
        let dactive = clock.active_ticks.saturating_sub(data.previous_active);
        *data.histogram.entry(dticks).or_default() += 1;
        if data.frames.len() < 60000 {
            let wall = (now - data.origin_wall).as_secs_f64();
            let race_delta = f64::from(race.elapsed) - data.origin_race;
            let active_seconds =
                (clock.active_ticks - data.origin_active) as f64 * fixed.timestep().as_secs_f64();
            let row = serde_json::json!({"frame":data.frame,"tick":clock.ticks,"active_tick":clock.active_ticks,"ticks_this_render":dticks,"active_ticks_this_render":dactive,"wall_frame_ms":(now-data.previous_wall).as_secs_f64()*1000.,"wall_since_admission_s":wall,"real_elapsed_s":real.elapsed_secs_f64(),"real_delta_s":real.delta_secs_f64(),"virtual_elapsed_s":virtual_time.elapsed_secs_f64(),"virtual_delta_s":virtual_time.delta_secs_f64(),"fixed_elapsed_s":fixed.elapsed_secs_f64(),"fixed_overstep_s":fixed.overstep().as_secs_f64(),"race_elapsed_s":race.elapsed,"race_elapsed_delta_s":race_delta,"race_minus_active_fixed_s":race_delta-active_seconds,"race_minus_wall_s":race_delta-wall,"active_fixed_minus_wall_s":active_seconds-wall,"phase":format!("{:?}",race.phase),"material_tangent_queues_ready":ready_queues});
            data.frames.push(row);
        } else {
            data.truncated = true;
        }
    }
    data.previous_ticks = clock.ticks;
    data.previous_active = clock.active_ticks;
    data.previous_wall = now;
}
fn record_authoritative_tick(
    probe: Res<Probe>,
    race: Res<Race>,
    clock: Res<SimulationClock>,
    fixed: Res<Time<Fixed>>,
    riders: Query<(
        &road_dash::game::Rider,
        &Transform,
        &road_dash::vehicle::BikeState,
        &road_dash::recovery::Recovery,
    )>,
) {
    if std::env::var("ROADDASH_PRODUCTION_TRACE").as_deref() != Ok("1") {
        return;
    }
    let mut data = probe.0.lock().unwrap();
    if data.admission.is_null() || race.phase != Phase::Racing {
        return;
    }
    if data.ticks.len() >= 48000 {
        data.truncated = true;
        return;
    }
    if let Some(previous) = data.previous_trace_tick {
        if clock.ticks != previous + 1 {
            data.tick_gaps += 1;
        }
    }
    data.previous_trace_tick = Some(clock.ticks);
    let mut rows: Vec<_> = riders
        .iter()
        .map(|(r, t, b, recovery)| {
            let mut words = vec![r.id as u64, r.route as u64];
            let stage = match recovery.stage {
                road_dash::recovery::RecoveryStage::Riding => 0,
                road_dash::recovery::RecoveryStage::Falling => 1,
                road_dash::recovery::RecoveryStage::GettingUp => 2,
                road_dash::recovery::RecoveryStage::Running => 3,
                road_dash::recovery::RecoveryStage::Mounting => 4,
            };
            words.push(stage);
            let values = [
                r.progress,
                r.lane,
                r.speed,
                r.health,
                t.translation.x,
                t.translation.y,
                t.translation.z,
                t.rotation.x,
                t.rotation.y,
                t.rotation.z,
                t.rotation.w,
                b.position.x,
                b.position.y,
                b.position.z,
                b.velocity.x,
                b.velocity.y,
                b.velocity.z,
            ];
            for value in values {
                if !value.is_finite() {
                    data.nonfinite += 1;
                }
                words.push(u64::from(value.to_bits()));
            }
            (r.id, words)
        })
        .collect();
    rows.sort_by_key(|row| row.0);
    let mut digest = 14695981039346656037u64;
    for (_, words) in &rows {
        for word in words {
            for byte in word.to_le_bytes() {
                digest ^= u64::from(byte);
                digest = digest.wrapping_mul(1099511628211);
            }
        }
    }
    data.ticks.push(serde_json::json!({"tick":clock.ticks,"active_tick":clock.active_ticks,"fixed_elapsed_s":fixed.elapsed_secs_f64(),"race_elapsed_s":race.elapsed,"rider_records":rows.len(),"partial_authoritative_fnv64":format!("{digest:016x}")}));
}
