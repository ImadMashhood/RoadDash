//! Bounded local diagnostics. No telemetry is transmitted.
pub mod loading;
mod perf;
mod sync_profile;
use crate::runtime::{SimSet, SimulationClock};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use std::{collections::VecDeque, time::Instant};
/// Native survey verification writes files after its gameplay measurement ends.
#[derive(Resource)]
pub(crate) struct FixtureComplete;
#[derive(Resource)]
pub struct Metrics {
    pub ai_work: crate::ai_work::Counters,
    last_frame: Instant,
    frame_start: Instant,
    frame_gameplay_ms: f32,
    frame_physics_ms: f32,
    frame_physics_phases_ms: [f32; 3],
    physics_phase_start: Instant,
    frame_fixed_steps: u64,
    fixed_start: Instant,
    physics_start: Instant,
    samples: VecDeque<f32>,
    pub frames: u64,
    pub average_ms: f32,
    pub p95_ms: f32,
    pub gameplay_ms: f32,
    pub physics_ms: f32,
    pub entities: usize,
    pub colliders: usize,
    pub visible: bool,
    refresh: f32,
}
impl Default for Metrics {
    fn default() -> Self {
        Self {
            ai_work: default(),
            last_frame: Instant::now(),
            frame_start: Instant::now(),
            frame_gameplay_ms: 0.,
            frame_physics_ms: 0.,
            frame_physics_phases_ms: [0.; 3],
            physics_phase_start: Instant::now(),
            frame_fixed_steps: 0,
            fixed_start: Instant::now(),
            physics_start: Instant::now(),
            samples: VecDeque::with_capacity(240),
            frames: 0,
            average_ms: 0.0,
            p95_ms: 0.0,
            gameplay_ms: 0.0,
            physics_ms: 0.0,
            entities: 0,
            colliders: 0,
            visible: false,
            refresh: 0.0,
        }
    }
}
impl Metrics {
    pub fn evidence(&self, clock: &SimulationClock) -> serde_json::Value {
        serde_json::json!({"render_frames":self.frames,"fixed_ticks":clock.ticks,"active_fixed_ticks":clock.active_ticks,"target_hz":rr_core::SIMULATION_HZ,"wall_frame_average_ms":self.average_ms,"wall_frame_p95_ms":self.p95_ms,"last_gameplay_ms":self.gameplay_ms,"last_physics_ms":self.physics_ms,"entities":self.entities,"colliders":self.colliders,"measurement":"bounded wall-clock sample, not GPU timing or a hardware certification"})
    }
}
fn begin(mut metrics: ResMut<Metrics>) {
    metrics.fixed_start = Instant::now();
    metrics.frame_fixed_steps += 1;
}
fn physics_begin(mut metrics: ResMut<Metrics>) {
    metrics.gameplay_ms = metrics.fixed_start.elapsed().as_secs_f32() * 1000.0;
    metrics.frame_gameplay_ms += metrics.gameplay_ms;
    metrics.physics_start = Instant::now();
    metrics.physics_phase_start = metrics.physics_start;
}
fn physics_synced(mut metrics: ResMut<Metrics>) {
    physics_phase(&mut metrics, 0);
}
fn physics_stepped(mut metrics: ResMut<Metrics>) {
    physics_phase(&mut metrics, 1);
}
fn physics_phase(metrics: &mut Metrics, phase: usize) {
    let now = Instant::now();
    metrics.frame_physics_phases_ms[phase] += now
        .duration_since(metrics.physics_phase_start)
        .as_secs_f32()
        * 1000.;
    metrics.physics_phase_start = now;
}
fn physics_end(mut metrics: ResMut<Metrics>) {
    physics_phase(&mut metrics, 2);
    metrics.physics_ms = metrics.physics_start.elapsed().as_secs_f32() * 1000.0;
    metrics.frame_physics_ms += metrics.physics_ms;
}
#[derive(Component)]
struct DebugOverlay;
#[cfg(feature = "devtools")]
fn setup(mut commands: Commands) {
    commands.spawn((
        DebugOverlay,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.3, 1.0, 0.8)),
        BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.92)),
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            bottom: px(210),
            padding: UiRect::all(px(12)),
            display: Display::None,
            ..default()
        },
    ));
}
#[allow(clippy::too_many_arguments)]
fn frame(
    time: Res<Time<bevy::time::Real>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut metrics: ResMut<Metrics>,
    clock: Res<SimulationClock>,
    entities: Query<Entity>,
    colliders: Query<&Collider>,
    mut text: Query<(&mut Text, &mut Node), With<DebugOverlay>>,
    bikes: Query<(&crate::game::Rider, &crate::vehicle::BikeState)>,
    tuning: Res<crate::vehicle::Tuning>,
) {
    let now = Instant::now();
    let ms = now.duration_since(metrics.last_frame).as_secs_f32() * 1000.0;
    metrics.last_frame = now;
    metrics.frames += 1;
    if metrics.samples.len() == 240 {
        metrics.samples.pop_front();
    }
    metrics.samples.push_back(ms);
    if keys.as_ref().is_some_and(|k| k.just_pressed(KeyCode::F3)) {
        metrics.visible = !metrics.visible;
    }
    metrics.refresh += time.delta_secs();
    if metrics.refresh >= 0.5 || metrics.frames == 1 {
        metrics.refresh = 0.0;
        let mut ordered: Vec<_> = metrics.samples.iter().copied().collect();
        ordered.sort_by(f32::total_cmp);
        metrics.average_ms = ordered.iter().sum::<f32>() / ordered.len() as f32;
        metrics.p95_ms = ordered[(ordered.len().saturating_sub(1) as f32 * 0.95).ceil() as usize];
        metrics.entities = entities.iter().count();
        metrics.colliders = colliders.iter().count();
    }
    for (mut text, mut node) in &mut text {
        node.display = if metrics.visible {
            Display::Flex
        } else {
            Display::None
        };
        **text = format!(
            "F3 DIAGNOSTICS\nFPS {:5.1}  avg {:5.2}ms  p95 {:5.2}ms\n60 Hz ticks {} / active {}\ngame {:5.2}ms  physics {:5.2}ms\nentities {}  colliders {}",
            1000.0 / metrics.average_ms.max(0.01),
            metrics.average_ms,
            metrics.p95_ms,
            clock.ticks,
            clock.active_ticks,
            metrics.gameplay_ms,
            metrics.physics_ms,
            metrics.entities,
            metrics.colliders
        );
        if let Some((_, b)) = bikes.iter().find(|(r, _)| r.id == 0) {
            text.push_str(&format!(
                "\nF5 {} / F6 assist {:.2}\nRPM {:.0} gear {} slip {:.2} wheels {:?}",
                tuning.presets[tuning.selected].id,
                tuning.assist,
                b.rpm,
                b.gear + 1,
                b.slip,
                b.grounded
            ));
        }
    }
}
pub struct RoadDiagnosticsPlugin;
fn frame_begin(mut metrics: ResMut<Metrics>) {
    metrics.frame_start = Instant::now();
    metrics.ai_work = default();
    metrics.frame_gameplay_ms = 0.;
    metrics.frame_physics_ms = 0.;
    metrics.frame_physics_phases_ms = [0.; 3];
    metrics.frame_fixed_steps = 0;
}
impl Plugin for RoadDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Metrics>()
            .init_resource::<perf::PerfLog>()
            .init_resource::<perf::RenderTimes>()
            .add_systems(First, frame_begin)
            .add_systems(Last, (perf::sample, loading::milestones))
            .add_systems(FixedFirst, begin)
            .add_systems(
                FixedUpdate,
                physics_begin
                    .after(SimSet::Gameplay)
                    .after(crate::world_gen::hills::mounted::update)
                    .after(crate::heavy_traffic::update)
                    .before(PhysicsSet::SyncBackend),
            )
            .add_systems(
                FixedUpdate,
                physics_synced
                    .after(PhysicsSet::SyncBackend)
                    .before(PhysicsSet::StepSimulation),
            )
            .add_systems(
                FixedUpdate,
                physics_stepped
                    .after(PhysicsSet::StepSimulation)
                    .before(PhysicsSet::Writeback),
            )
            .add_systems(
                FixedUpdate,
                physics_end
                    .after(PhysicsSet::Writeback)
                    .before(SimSet::AfterPhysics),
            )
            .add_systems(Update, frame);
        perf::install_render(app);
        sync_profile::install(app);
        if std::env::var("ROADDASH_GPU_PROFILE").as_deref() == Ok("1") {
            app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
        }
        #[cfg(feature = "devtools")]
        app.add_systems(Startup, setup);
    }
}
/// Install before the engine starts worker threads. Preserve the default report.
pub fn install_panic_report() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let base = std::env::var_os("ROADDASH_LOG_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("roaddash-crashes"));
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let path = base.join(format!("panic-{timestamp}-{}.log", std::process::id()));
        if std::fs::create_dir_all(&base)
            .and_then(|_| {
                std::fs::write(
                    &path,
                    format!(
                        "RoadDash {}\nOS {}\n{info}\n{}\n",
                        env!("CARGO_PKG_VERSION"),
                        std::env::consts::OS,
                        std::backtrace::Backtrace::force_capture()
                    ),
                )
            })
            .is_ok()
        {
            eprintln!("Crash report: {}", path.display());
        }
        old(info);
    }));
}
