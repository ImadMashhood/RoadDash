//! PRIVATE six camera cases: synthetic initial state, production input/physics/camera thereafter.
use crate::{
    game::{Race, Rider},
    recovery::{Recovery, RecoveryStage},
    runtime::{AppScreen, PoseHistory, SimulationClock},
    track::Track,
    vehicle::BikeState,
};
use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};
use bevy_rapier3d::prelude::*;
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Turn,
    Impact,
    Jump,
}
#[derive(Resource)]
struct Case {
    kind: Kind,
    output: String,
    owner: Option<Entity>,
    barrier: Option<Entity>,
    start: Option<u64>,
    frame: u64,
    ready_wait: u64,
    pending: BTreeMap<Entity, (u64, u64, u64, u64, String)>,
    acks: Vec<serde_json::Value>,
    capture_drops: Vec<u64>,
    capture_errors: Vec<String>,
    samples: Vec<serde_json::Value>,
    start_heading: Option<Vec3>,
    max_turn: f32,
    supported_road_ticks: u32,
    start_progress: f32,
    maximum_progress: f32,
    collision: bool,
    event_tick: Option<u64>,
    event_active_tick: Option<u64>,
    apex_tick: Option<u64>,
    landing_tick: Option<u64>,
    previous_vertical_speed: Option<f32>,
    input_edges: Vec<serde_json::Value>,
    held_mesh: Option<Handle<Mesh>>,
    held_material: Option<Handle<StandardMaterial>>,
    asset_checks: Vec<serde_json::Value>,
    crash: bool,
    rose: bool,
    airborne: bool,
    landed: bool,
    max_height: f32,
    start_y: f32,
    seen_air_ticks: u32,
    done: bool,
    finish_wait: u32,
    clock_hz: u32,
    initial: Option<serde_json::Value>,
}
pub struct CameraCases;
impl Plugin for CameraCases {
    fn build(&self, app: &mut App) {
        let Ok(output) = std::env::var("ROADDASH_CAMERA_PROBE") else {
            return;
        };
        let kind = match std::env::var("ROADDASH_CAMERA_CASE").as_deref() {
            Ok("turn") => Kind::Turn,
            Ok("impact") => Kind::Impact,
            Ok("jump") => Kind::Jump,
            _ => panic!("camera case must be turn/impact/jump"),
        };
        let hz = std::env::var("ROADDASH_CAMERA_PROBE_CLOCK_HZ")
            .expect("explicit120/144 software clock")
            .parse()
            .expect("integer clock");
        assert!([120, 144].contains(&hz));
        for key in [
            "ROADDASH_NATIVE_ACCEPTANCE",
            "ROADDASH_POLISH_CAPTURE",
            "ROADDASH_INSPECT_WORLD",
            "ROADDASH_WORLD_SURVEY",
        ] {
            assert!(
                std::env::var_os(key).is_none(),
                "conflicting camera fixture {key}"
            );
        }
        app.insert_resource(Case {
            kind,
            output,
            owner: None,
            barrier: None,
            start: None,
            frame: 0,
            ready_wait: 0,
            pending: BTreeMap::new(),
            acks: vec![],
            capture_drops: vec![],
            capture_errors: vec![],
            samples: vec![],
            start_heading: None,
            max_turn: 0.,
            supported_road_ticks: 0,
            start_progress: 0.,
            maximum_progress: 0.,
            collision: false,
            event_tick: None,
            event_active_tick: None,
            apex_tick: None,
            landing_tick: None,
            previous_vertical_speed: None,
            input_edges: vec![],
            held_mesh: None,
            held_material: None,
            asset_checks: vec![],
            crash: false,
            rose: false,
            airborne: false,
            landed: false,
            max_height: 0.,
            start_y: 0.,
            seen_air_ticks: 0,
            done: false,
            finish_wait: 0,
            clock_hz: hz,
            initial: None,
        })
        .insert_resource(bevy::winit::WinitSettings::continuous())
        .add_systems(Update, setup_once)
        .add_systems(
            PreUpdate,
            ordinary_keys
                .after(InputSystems)
                .before(crate::controls::capture),
        )
        .add_systems(FixedPostUpdate, observe_physics)
        .add_systems(
            Last,
            capture_and_finish.after(crate::private_camera_probe::after_propagation),
        );
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn setup_once(
    mut commands: Commands,
    mut case: ResMut<Case>,
    screen: Res<State<AppScreen>>,
    track: Res<Track>,
    art: Res<crate::world::Art>,
    clock: Res<SimulationClock>,
    mut race: ResMut<Race>,
    mut next: ResMut<NextState<AppScreen>>,
    mut riders: Query<(
        Entity,
        &mut Rider,
        &mut Transform,
        &mut Velocity,
        &Recovery,
        Option<&mut BikeState>,
        Option<&mut PoseHistory>,
    )>,
    ground: Query<(), With<crate::world::Ground>>,
    npcs: Query<(), With<crate::npc::Npc>>,
) {
    if case.start.is_some() || matches!(screen.get(), AppScreen::Boot | AppScreen::Loading) {
        return;
    }
    assert!(
        track.is_hills(),
        "exact fixture authored for retained Hills scene"
    );
    // Existing required_assets_ready transition includes material/scene readiness and8 stable mesh frames.
    // Select actual authored curvature using Track, not an invented camera trajectory.
    let start = if case.kind == Kind::Turn {
        (1000..((track.length - 600.).min(5000.) as i32))
            .step_by(5)
            .map(|s| s as f32)
            .filter(|s| (0.004..=0.03).contains(&track.curvature_route(0, *s + 20.).abs()))
            .max_by(|a, b| {
                track
                    .curvature_route(0, *a + 20.)
                    .abs()
                    .total_cmp(&track.curvature_route(0, *b + 20.).abs())
            })
            .expect("authored bend")
    } else {
        1200.
    };
    let (road, q) = track.sample_route(0, start, 0.);
    let speed = if case.kind == Kind::Turn { 12. } else { 18. };
    let position = road
        + if case.kind == Kind::Jump {
            Vec3::Y * 0.6
        } else {
            Vec3::ZERO
        };
    let velocity = q * Vec3::Z * speed
        + if case.kind == Kind::Jump {
            Vec3::Y * 6.
        } else {
            Vec3::ZERO
        };
    let rider_count = riders.iter().count();
    let (entity, mut rider, mut pose, mut v, recovery, bike, history) = riders
        .iter_mut()
        .find(|(_, r, _, _, _, _, _)| r.id == 0)
        .expect("actual player0");
    assert_eq!(
        recovery.stage,
        RecoveryStage::Riding,
        "fixture requires fresh native race"
    );
    rider.route = 0;
    rider.progress = start;
    rider.lane = 0.;
    rider.speed = speed;
    rider.motion_velocity = velocity;
    rider.motion_angular_velocity = Vec3::ZERO;
    rider.immunity = 0.;
    *pose = Transform::from_translation(position).with_rotation(q);
    *v = Velocity {
        linear: velocity,
        angular: Vec3::ZERO,
    };
    if let Some(mut state) = bike {
        *state = BikeState {
            position,
            velocity,
            yaw: (q * Vec3::Z).x.atan2((q * Vec3::Z).z),
            was_riding: true,
            ..default()
        };
    }
    if let Some(mut history) = history {
        history.previous = *pose;
        history.current = *pose;
    }
    if case.kind == Kind::Impact {
        let (p, r) = track.sample_route(0, start + 20., 0.);
        let barrier = commands
            .spawn((
                Name::new("PRIVATE camera impact barrier"),
                Visibility::Visible,
                crate::world::Obstacle,
                RigidBody::Fixed,
                Collider::cuboid(2., 0.9, 0.3),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
                Transform::from_translation(p + Vec3::Y * 0.9).with_rotation(r),
            ))
            .id();
        commands.spawn((
            Name::new("PRIVATE camera barrier visible geometry"),
            Mesh3d(art.cube.clone()),
            MeshMaterial3d(art.white.clone()),
            Transform::from_scale(Vec3::new(4., 1.8, 0.6)),
            ChildOf(barrier),
        ));
        case.barrier = Some(barrier);
    }
    race.phase = crate::game::Phase::Racing;
    race.race_in_progress = true;
    race.elapsed = 0.;
    race.continued = false;
    race.camera_mode = 0;
    next.set(AppScreen::Race);
    commands.queue(crate::authority::begin_race);
    case.held_mesh = Some(art.cube.clone());
    case.held_material = Some(art.white.clone());
    case.owner = Some(entity);
    case.start = Some(clock.ticks);
    case.start_y = position.y;
    case.start_progress = start;
    case.maximum_progress = start;
    case.start_heading = Some((q * Vec3::Z).with_y(0.).normalize_or_zero());
    case.initial = Some(
        serde_json::json!({"synthetic_initial_state":true,"ongoing_authority_writes":false,"camera_override":false,"player_entity":entity.to_bits(),"route":0,"progress":start,"curvature":track.curvature_route(0,start+20.),"position":position.to_array(),"velocity":velocity.to_array(),"rider_count_retained":rider_count,"ground_count_retained":ground.iter().count(),"npc_count_retained":npcs.iter().count(),"extra_fixture_barrier":case.barrier.map(Entity::to_bits),"jump_kind":"one initial ballistic velocity/height, real gravity/controller/Rapier thereafter; no ramp-geometry claim"}),
    );
    std::fs::write(
        format!("{}.start", case.output),
        b"actual ready/fixture initialized",
    )
    .expect("arm probe");
}
fn ordinary_keys(
    mut case: ResMut<Case>,
    clock: Res<SimulationClock>,
    track: Res<Track>,
    riders: Query<(&Rider, &Recovery, &Transform)>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    if case.start.is_none() {
        return;
    }
    let mut wanted = [false; 4];
    if !case.done
        && let Some((r, rec, p)) = riders.iter().find(|(r, _, _)| r.id == 0)
        && rec.stage == RecoveryStage::Riding
    {
        let (goal, _) = track.sample_route(r.route, r.progress + 12., 0.);
        let desired = (goal - p.translation).xz().normalize_or_zero();
        let forward = (p.rotation * Vec3::Z).xz().normalize_or_zero();
        // Positive production steer follows forward.cross(up).
        let angle = driver_steer_error(forward, desired);
        let target = if case.kind == Kind::Turn { 12. } else { 18. };
        wanted = [
            r.speed < target,
            r.speed > target + 2.,
            angle < -0.035,
            angle > 0.035,
        ];
    }
    for (key, want) in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD]
        .into_iter()
        .zip(wanted)
    {
        if transition_key(&mut keys, key, want) {
            case.input_edges.push(serde_json::json!({"tick_before_capture":clock.ticks,"active_tick_before_capture":clock.active_ticks,"key":format!("{key:?}"),"pressed":want}));
        }
    }
}
fn driver_steer_error(forward: Vec2, desired: Vec2) -> f32 {
    let production_right = Vec2::new(-forward.y, forward.x);
    desired.dot(production_right).atan2(forward.dot(desired))
}
fn transition_key(keys: &mut ButtonInput<KeyCode>, key: KeyCode, want: bool) -> bool {
    if keys.pressed(key) == want {
        return false;
    }
    if want {
        keys.press(key);
    } else {
        keys.release(key);
    }
    true
}
#[cfg(test)]
mod input_controls {
    use super::*;
    #[test]
    fn driver_handedness_matches_production_forward_cross_up() {
        let forward = Vec3::Z;
        let right = forward.cross(Vec3::Y);
        assert!(driver_steer_error(forward.xz(), right.xz()) > 0.);
        assert!(driver_steer_error(forward.xz(), (-right).xz()) < 0.);
        assert_eq!(driver_steer_error(forward.xz(), forward.xz()), 0.);
    }
    #[test]
    fn transition_only_driver_preserves_held_and_unrelated_edges() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert!(transition_key(&mut keys, KeyCode::KeyW, true));
        assert!(keys.just_pressed(KeyCode::KeyW));
        keys.clear();
        keys.press(KeyCode::Space);
        for _ in 0..3 {
            assert!(!transition_key(&mut keys, KeyCode::KeyW, true));
            assert!(keys.pressed(KeyCode::KeyW));
            assert!(!keys.just_pressed(KeyCode::KeyW));
            assert!(keys.just_pressed(KeyCode::Space));
        }
        assert!(transition_key(&mut keys, KeyCode::KeyW, false));
        assert!(keys.just_released(KeyCode::KeyW));
    }
}

fn observe_physics(
    track: Res<Track>,
    mut case: ResMut<Case>,
    clock: Res<SimulationClock>,
    riders: Query<(&Rider, &Recovery, &Transform, &Velocity, Option<&BikeState>)>,
    owned: Query<&crate::recovery::OwnedBody>,
    mut collisions: MessageReader<CollisionEvent>,
) {
    let Some(start) = case.start else { return };
    if case.done {
        return;
    }
    for collision in collisions.read() {
        if let CollisionEvent::Started(a, b, _) = *collision
            && let Some(barrier) = case.barrier
        {
            let partner = if a == barrier {
                Some(b)
            } else if b == barrier {
                Some(a)
            } else {
                None
            };
            if partner.is_some_and(|p| {
                Some(p) == case.owner || owned.get(p).is_ok_and(|o| Some(o.owner) == case.owner)
            }) {
                case.collision = true;
            }
        }
    }
    let Some((r, rec, p, v, bike)) = riders.iter().find(|(r, _, _, _, _)| r.id == 0) else {
        return;
    };
    let heading = (p.rotation * Vec3::Z).with_y(0.).normalize_or_zero();
    case.max_turn = case.max_turn.max(
        case.start_heading
            .map_or(0., |q| q.dot(heading).clamp(-1., 1.).acos()),
    );
    let grounded = bike.is_some_and(|b| b.grounded.iter().any(|v| *v));
    case.maximum_progress = case.maximum_progress.max(r.progress);
    if grounded && r.lane.abs() <= track.half_width(r.progress) && r.speed > 3. {
        case.supported_road_ticks += 1;
    }
    if !grounded {
        case.seen_air_ticks += 1;
        if case.seen_air_ticks >= 3 {
            case.airborne = true;
        }
    } else {
        case.seen_air_ticks = 0;
    }
    case.max_height = case.max_height.max(p.translation.y - case.start_y);
    case.rose |= p.translation.y > case.start_y + 0.15 && v.linear.y > 0.2;
    if case.airborne && grounded {
        case.landed = true;
    }
    if case.airborne
        && case
            .previous_vertical_speed
            .is_some_and(|previous| previous > 0.)
        && v.linear.y <= 0.
        && case.apex_tick.is_none()
    {
        case.apex_tick = Some(clock.ticks);
    }
    if case.landed && case.landing_tick.is_none() {
        case.landing_tick = Some(clock.ticks);
    }
    case.previous_vertical_speed = Some(v.linear.y);
    case.crash |= rec.stage != RecoveryStage::Riding;
    let event_now = match case.kind {
        Kind::Turn => {
            case.max_turn > 0.15
                && case.supported_road_ticks >= 120
                && case.maximum_progress - case.start_progress >= 20.
                && !case.crash
        }
        Kind::Impact => case.collision && case.crash,
        Kind::Jump => {
            case.airborne
                && case.rose
                && case.landed
                && !case.crash
                && case.landing_tick == Some(clock.ticks)
        }
    };
    if event_now && case.event_tick.is_none() {
        case.event_tick = Some(clock.ticks);
        case.event_active_tick = Some(clock.active_ticks);
    }
    if case.samples.len() < 1200 {
        case.samples.push(serde_json::json!({"tick":clock.ticks,"active_tick":clock.active_ticks,"elapsed_ticks":clock.ticks-start,"position":p.translation.to_array(),"velocity":v.linear.to_array(),"progress":r.progress,"lane":r.lane,"speed":r.speed,"grounded":grounded,"grounded_pair":bike.map(|b|b.grounded),"actual_drive_intent":r.drive_intent,"recovery":format!("{:?}",rec.stage),"heading":heading.to_array()}));
    }
}
fn captured(
    event: On<ScreenshotCaptured>,
    mut case: ResMut<Case>,
    clock: Res<SimulationClock>,
    readiness: CaptureReadiness,
) {
    if let Some((frame, tick, active_tick, probe_frame, path)) = case.pending.remove(&event.entity)
    {
        let evidence = readiness.check(&case, "ACK", clock.ticks);
        if evidence["ready"] != true {
            case.capture_errors
                .push("required assets not ready through screenshot ACK".into());
        }
        case.asset_checks.push(evidence);
        let d = event.image.texture_descriptor.size;
        if d.width == 0 || d.height == 0 {
            case.capture_errors.push(format!("empty frame{frame}"));
        }
        case.acks.push(serde_json::json!({"requested_frame":frame,"requested_tick":tick,"requested_active_tick":active_tick,"probe_frame":probe_frame,"ack_tick":clock.ticks,"path":path,"width":d.width,"height":d.height}));
    }
}
fn capture_and_finish(
    mut commands: Commands,
    mut case: ResMut<Case>,
    clock: Res<SimulationClock>,
    stamp: Res<crate::private_camera_probe::CameraFrameStamp>,
    readiness: CaptureReadiness,
    mut exit: MessageWriter<AppExit>,
) {
    if case.done {
        return;
    }
    let Some(start) = case.start else {
        case.ready_wait += 1;
        if case.ready_wait > 18000 {
            error!("camera case required readiness timeout");
            exit.write(AppExit::error());
            case.done = true;
        }
        return;
    };
    case.frame += 1;
    let elapsed = clock.ticks - start;
    // Consecutive real requested render frames around initial curve/contact/jump; no duplicated/interpolated images.
    if case.frame <= 480 {
        let evidence = readiness.check(&case, "request", clock.ticks);
        if evidence["ready"] != true {
            case.capture_errors
                .push("required assets not ready at screenshot request".into());
        }
        case.asset_checks.push(evidence);
        if case.pending.len() < 16 {
            let path = format!("{}.frames/{:06}.png", case.output, case.frame);
            std::fs::create_dir_all(format!("{}.frames", case.output)).expect("frame folder");
            let entity = commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()))
                .observe(captured)
                .id();
            let frame = case.frame;
            case.pending.insert(
                entity,
                (frame, stamp.tick, stamp.active_tick, stamp.frame, path),
            );
        } else {
            let frame = case.frame;
            case.capture_drops.push(frame);
        }
    }
    let ack_expired = case
        .pending
        .values()
        .any(|(_, requested_tick, _, _, _)| clock.ticks.saturating_sub(*requested_tick) > 240);
    if ack_expired {
        case.capture_errors
            .push("screenshot ACK deadline exceeded240 fixed ticks".into());
    }
    if elapsed < 900 {
        return;
    }
    std::fs::write(format!("{}.stop", case.output), b"bounded15sec complete").expect("probe stop");
    if (!case.pending.is_empty()
        || !std::path::Path::new(&case.output).is_file()
        || case.finish_wait == 0)
        && case.finish_wait < 300
    {
        case.finish_wait += 1;
        return;
    }
    let event = match case.kind {
        Kind::Turn => {
            case.max_turn > 0.15
                && !case.crash
                && case.supported_road_ticks >= 120
                && case.maximum_progress - case.start_progress >= 20.
        }
        Kind::Impact => case.collision && case.crash,
        Kind::Jump => case.airborne && case.rose && case.landed && !case.crash,
    };
    let event_in_capture = case.event_active_tick.is_some_and(|tick| {
        case.acks
            .iter()
            .map(|a| a["requested_active_tick"].as_u64().unwrap_or(u64::MAX))
            .min()
            .is_some_and(|first| first + 15 <= tick)
            && case
                .acks
                .iter()
                .map(|a| a["requested_active_tick"].as_u64().unwrap_or(0))
                .max()
                .is_some_and(|last| last >= tick + 30)
    });
    let captures = event_in_capture
        && case.capture_drops.is_empty()
        && case.capture_errors.is_empty()
        && case.pending.is_empty()
        && std::path::Path::new(&case.output).is_file()
        && case.acks.len() == 480;
    let report = serde_json::json!({"case":format!("{:?}",case.kind),"software_clock_hz":case.clock_hz,"physical_refresh_claim":false,"human_readability_approved":false,"synthetic_setup":case.initial,"event_verified":event,"event_tick":case.event_tick,"event_active_tick":case.event_active_tick,"apex_tick":case.apex_tick,"landing_tick":case.landing_tick,"declared_event":"turn: supported authored curve; impact: actual barrier collision plus crash; jump: first restored wheel support after observed rising airborne interval","injected_input_edges":case.input_edges,"event_inside_captured_lead_tail":event_in_capture,"max_turn_rad":case.max_turn,"supported_on_road_ticks":case.supported_road_ticks,"progress_gained":case.maximum_progress-case.start_progress,"actual_fixture_collision":case.collision,"crash_observed":case.crash,"airborne":case.airborne,"rose":case.rose,"landed":case.landed,"maximum_height_above_initial":case.max_height,"capture_complete":captures,"asset_readiness_through_requests_and_ACKs":case.asset_checks,"requested_consecutive_frames":480,"capture_drops":case.capture_drops,"capture_errors":case.capture_errors,"pending":case.pending.len(),"acknowledgements":case.acks,"fixed_samples":case.samples,"passed_functional_only":event&&captures,"limits":"No no-jitter/human readability verdict; actual software-clock rows/frames only; jump is initial ballistic state, not native ramp proof."});
    std::fs::write(
        format!("{}.case.json", case.output),
        serde_json::to_vec_pretty(&report).expect("case JSON"),
    )
    .expect("write case");
    case.done = true;
    exit.write(if event && captures {
        AppExit::Success
    } else {
        AppExit::error()
    });
}

#[derive(bevy::ecs::system::SystemParam)]
struct CaptureReadiness<'w, 's> {
    meshes: Res<'w, Assets<Mesh>>,
    materials: Res<'w, Assets<StandardMaterial>>,
    screen: Res<'w, State<AppScreen>>,
    server: Res<'w, AssetServer>,
    roots: Query<
        'w,
        's,
        (
            &'static WorldAssetRoot,
            Option<&'static bevy::world_serialization::WorldInstance>,
        ),
    >,
    spawner: Option<Res<'w, bevy::world_serialization::WorldInstanceSpawner>>,
}
impl CaptureReadiness<'_, '_> {
    fn check(&self, case: &Case, stage: &str, tick: u64) -> serde_json::Value {
        let mesh = case
            .held_mesh
            .as_ref()
            .is_some_and(|h| self.meshes.get(h).is_some());
        let material = case
            .held_material
            .as_ref()
            .is_some_and(|h| self.materials.get(h).is_some());
        let mut root_count = 0;
        let mut pending_roots = 0;
        for (root, instance) in &self.roots {
            root_count += 1;
            if !self.server.is_loaded_with_dependencies(root.id())
                || !self
                    .spawner
                    .as_ref()
                    .is_some_and(|spawner| instance.is_some_and(|i| spawner.instance_is_ready(**i)))
            {
                pending_roots += 1;
            }
        }
        let loaded = !matches!(self.screen.get(), AppScreen::Boot | AppScreen::Loading);
        serde_json::json!({"stage":stage,"tick":tick,"ready":mesh&&material&&loaded&&pending_roots==0,"held_mesh_present":mesh,"held_material_present":material,"loading_complete":loaded,"world_scene_roots":root_count,"pending_scene_roots":pending_roots,"GPU_pipeline_readiness_claim":false})
    }
}
