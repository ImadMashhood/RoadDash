//! Opt-in subdivision of the measured Rapier synchronization span.
//! These markers observe installed systems; they do not replace physics work.
use super::*;
use bevy_rapier3d::plugin::systems;
use std::io::Write;

#[derive(Resource)]
struct Profile {
    last: Instant,
    elapsed_ms: [f64; 4],
    steps: u64,
    motion_start: Instant,
    motion_ms: [f64; 2],
    window: Instant,
    file: Option<std::io::BufWriter<std::fs::File>>,
}

fn begin(mut profile: ResMut<Profile>) {
    profile.last = Instant::now();
    profile.steps += 1;
}
fn mark<const N: usize>(mut profile: ResMut<Profile>) {
    let now = Instant::now();
    profile.elapsed_ms[N] += now.duration_since(profile.last).as_secs_f64() * 1000.;
    profile.last = now;
}
// Only this opt-in attribution run serializes the two otherwise unordered
// pre-backend motion systems. Normal gameplay has no extra ordering edges.
fn motion_begin(mut profile: ResMut<Profile>) {
    profile.motion_start = Instant::now();
}
fn motion_mark<const N: usize>(mut profile: ResMut<Profile>) {
    let now = Instant::now();
    profile.motion_ms[N] += now.duration_since(profile.motion_start).as_secs_f64() * 1000.;
    profile.motion_start = now;
}
fn flush(mut profile: ResMut<Profile>, clock: Res<SimulationClock>) {
    if profile.window.elapsed().as_secs_f64() < 1. || profile.steps == 0 {
        return;
    }
    let value = serde_json::json!({
        "schema_version": 1,
        "tick": clock.ticks,
        "fixed_steps": profile.steps,
        "window_wall_seconds": profile.window.elapsed().as_secs_f64(),
        "sync_ms_per_fixed_step": profile.elapsed_ms.map(|ms| ms / profile.steps as f64),
        "pre_backend_motion_ms_per_fixed_step": profile.motion_ms.map(|ms| ms / profile.steps as f64),
        "pre_backend_motion_names": ["mounted", "heavy_traffic"],
        "motion_attribution": "opt-in serialized motion spans; not normal scheduler performance",
        "phase_names": ["character_controls", "transform_propagation", "initialization_removal", "component_updates"],
        "scope": "opt-in synchronization markers; includes scheduling between markers; not an uninstrumented performance comparison"
    });
    if let Some(file) = &mut profile.file
        && let Err(error) = writeln!(file, "{value}").and_then(|_| file.flush())
    {
        warn!("Physics synchronization profile write failed: {error}");
        profile.file = None;
    }
    profile.elapsed_ms = [0.; 4];
    profile.motion_ms = [0.; 2];
    profile.steps = 0;
    profile.window = Instant::now();
}

pub(super) fn install(app: &mut App) {
    if std::env::var("ROADDASH_SYNC_PROFILE").as_deref() != Ok("1") {
        return;
    }
    let file = std::env::var_os("ROADDASH_LOG_DIR").and_then(|folder| {
        let folder = std::path::PathBuf::from(folder);
        let result = std::fs::create_dir_all(&folder).and_then(|_| {
            std::fs::File::create(folder.join(format!("physics-sync-{}.jsonl", std::process::id())))
        });
        match result {
            Ok(file) => Some(std::io::BufWriter::new(file)),
            Err(error) => {
                warn!("Cannot create physics synchronization profile: {error}");
                None
            }
        }
    });
    app.insert_resource(Profile {
        last: Instant::now(),
        elapsed_ms: [0.; 4],
        steps: 0,
        motion_start: Instant::now(),
        motion_ms: [0.; 2],
        window: Instant::now(),
        file,
    })
    .add_systems(
        FixedUpdate,
        (
            motion_begin
                .after(SimSet::Gameplay)
                .before(crate::world_gen::hills::mounted::update),
            motion_mark::<0>
                .after(crate::world_gen::hills::mounted::update)
                .before(crate::heavy_traffic::update),
            motion_mark::<1>.after(crate::heavy_traffic::update),
        )
            .before(PhysicsSet::SyncBackend),
    )
    .add_systems(
        FixedUpdate,
        (
            begin
                .after(super::physics_begin)
                .before(systems::update_character_controls),
            mark::<0>
                .after(systems::update_character_controls)
                .before(bevy::transform::systems::mark_dirty_trees),
            mark::<1>
                .after(bevy::transform::systems::propagate_parent_transforms)
                .before(systems::on_add_entity_with_parent),
            mark::<2>
                .after(systems::init_joints)
                .before(systems::apply_scale),
            mark::<3>
                .after(systems::update_vehicle_controllers)
                .before(super::physics_synced),
        )
            .in_set(PhysicsSet::SyncBackend),
    )
    .add_systems(Last, flush);
}
