use crate::{
    recovery::{self, Recovery, RecoveryStage},
    sound::{AudioCue, Cue},
};
use crate::{
    track::{LAPS, Track},
    world::{self, Art},
};
use bevy::{camera::Exposure, prelude::*};
use bevy_rapier3d::prelude::*;
use serde::{Deserialize, Serialize};

pub use rr_core::cast::NAMES;

use crate::{
    content::{ContentIdentity, GameContent},
    controls::Controls,
};
pub use rr_core::Phase;

#[derive(Resource)]
pub struct Race {
    pub rival_difficulty: rr_core::pursuit::RivalDifficulty,
    pub arrested: bool,
    pub player_wasted: Option<(rr_core::race::WasteCause, f32)>,
    pub continued: bool,
    pub player_finish_runout: Option<f32>,
    pub race_in_progress: bool,
    pub phase: Phase,
    pub countdown: f32,
    pub elapsed: f32,
    pub message: String,
    pub message_time: f32,
    pub takedowns: u32,
    pub place: usize,
    pub camera_mode: usize,
    pub shake: f32,
    pub earned: u32,
}
impl Default for Race {
    fn default() -> Self {
        Self {
            rival_difficulty: default(),
            arrested: false,
            player_wasted: None,
            continued: false,
            player_finish_runout: None,
            race_in_progress: false,
            phase: Phase::Garage,
            countdown: 3.0,
            elapsed: 0.0,
            message: String::new(),
            message_time: 0.0,
            takedowns: 0,
            place: 15,
            camera_mode: 0,
            shake: 0.0,
            earned: 0,
        }
    }
}

#[derive(Resource)]
pub struct Persistence(pub bool);
impl Default for Persistence {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Resource, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default = "current_save_schema")]
    pub schema_version: u32,
    #[serde(skip, default = "save_allowed")]
    writable: bool,
    pub races: u32,
    pub wins: u32,
    pub credits: u32,
    pub best_seconds: Option<f32>,
}
fn current_save_schema() -> u32 {
    rr_core::SAVE_SCHEMA_VERSION
}
fn save_allowed() -> bool {
    true
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            schema_version: current_save_schema(),
            writable: true,
            races: 0,
            wins: 0,
            credits: 0,
            best_seconds: None,
        }
    }
}
impl Profile {
    pub fn load() -> Self {
        Self::load_at(&save_path())
    }
    fn load_at(path: &std::path::Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => match Self::decode(&bytes) {
                Ok(profile) => profile,
                Err(e) => {
                    warn!("Save preserved without overwrite: {e}");
                    Self {
                        writable: false,
                        ..default()
                    }
                }
            },
            Err(_) => Self::default(),
        }
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let profile: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if profile.schema_version != current_save_schema() {
            return Err(format!(
                "unsupported save schema {}",
                profile.schema_version
            ));
        }
        if profile
            .best_seconds
            .is_some_and(|t| !t.is_finite() || t < 0.0)
        {
            return Err("invalid best time".into());
        }
        Ok(profile)
    }
    fn save(&self) {
        self.save_at(&save_path());
    }
    fn save_at(&self, path: &std::path::Path) {
        if !self.writable {
            warn!(
                "Not overwriting an unreadable/unsupported profile; restore or move it before saving new progress"
            );
            return;
        }
        let temporary = path.with_extension("tmp");
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
            std::fs::rename(temporary, path)
        })();
        if let Err(e) = result {
            warn!("Unable to save profile: {e}");
        }
    }
}
fn save_path() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("ROADDASH_SAVE_DIR") {
        return std::path::PathBuf::from(dir).join("profile.json");
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("roaddash/profile.json")
}

#[derive(Component)]
#[require(Recovery, crate::animation::Animator, ActiveHooks = ActiveHooks::FILTER_CONTACT_PAIRS)]
pub struct Rider {
    pub online_busted: bool,
    pub online_takedowns: u32,
    pub networked: bool,
    pub remote_human: bool,
    pub police: bool,
    pub id: usize,
    pub route: usize,
    pub progress: f32,
    pub lane: f32,
    pub speed: f32,
    /// Temporary balance percentage; legacy field name retained for compatibility.
    pub health: f32,
    pub race_health: rr_core::race::RaceHealth,
    pub wasted: Option<rr_core::race::WasteCause>,
    pub original_condition: rr_core::original_crash::Condition,
    pub nitro: f32,
    pub crashed: f32,
    pub immunity: f32,
    pub attack: f32,
    pub attack_side: f32,
    pub kicking: bool,
    pub lean: f32,
    pub finished: Option<f32>,
    pub finished_on_foot: bool,
    pub(crate) podium_finish: bool,
    assisted_query_anchor: Option<driving::AssistedQueryAnchor>,
    pub hop_height: f32,
    pub hop_velocity: f32,
    pub impact_cooldown: f32,
    pub motion_velocity: Vec3,
    pub motion_angular_velocity: Vec3,
    pub gates: crate::track::GateProgress,
    pub hits: rr_core::HitChain,
    pub side_velocity: f32,
    pub drive_intent: rr_core::VehicleIntent,
    pub bike_mass: f32,
    pub palette_index: usize,
    pub roster_slot: usize,
    pub steering: rr_core::steering::SteeringMemory,
    pub raw_steer: f32,
    pub ai_profile: rr_core::pursuit::Profile,
    pub relationships: [f32; 10],
    pub combat_mind: rr_core::rival_ai::Mind,
    pub ai_drive: rr_core::cast::DriveMemory,
    pub ai_pass: rr_core::traffic_avoidance::Memory,
    pub ai_plan: Option<rr_core::traffic_avoidance::Plan>,
    ai_held_plan: Option<crate::ai_work::HeldPlan>,
    pub ai_static_guard_until: f32,
    pub(crate) ai_trace_next: Option<f32>,
    pub ai_escape: rr_core::escape::Memory,
    pub fight_stamina: f32,
    pub attack_serial: u32,
    pub(crate) weapon_hand: usize,
    pub(crate) weapon: Option<rr_core::weapons::Weapon>,
    pub(crate) strike: Option<rr_core::motion::StrikeClock>,
    pub(crate) hit_reaction: Option<rr_core::motion::HitReaction>,
}
impl Rider {
    pub(crate) fn can_fight(&self, target: usize) -> bool {
        if self.police {
            target == 0
        } else {
            self.combat_mind.can_fight(target)
        }
    }

    pub fn conditions(&self) -> rr_core::crash_thresholds::Conditions {
        rr_core::crash_thresholds::Conditions {
            balance: self.health,
            fight_stamina: self.fight_stamina,
            bike_durability: self.race_health.bike,
            rider_condition: self.race_health.rider,
        }
    }
    pub fn racing(&self) -> bool {
        self.finished.is_none() && self.wasted.is_none()
    }
    pub(crate) fn race_rank(&self) -> rr_core::race::RaceRank {
        rr_core::race::RaceRank {
            grid_id: self.id,
            laps: self.gates.completed_laps,
            progress: self.progress,
            finish: self.finished,
            wasted: self.wasted.is_some(),
        }
    }
    pub fn human_controlled(&self) -> bool {
        if self.networked {
            self.remote_human
        } else {
            self.id == 0
        }
    }
    pub(crate) fn new(id: usize) -> Self {
        Self {
            online_busted: false,
            online_takedowns: 0,
            networked: false,
            remote_human: false,
            police: id == crate::police::OFFICER_ID,
            id,
            route: id % 2,
            progress: -8.0 - (id / 2) as f32 * 4.0,
            lane: if id.is_multiple_of(2) { -2.0 } else { 2.0 },
            speed: 0.0,
            health: 100.0,
            race_health: default(),
            wasted: None,
            original_condition: crate::original_crash::initial_condition(),
            nitro: 100.0,
            crashed: 0.0,
            immunity: 2.0,
            attack: 0.0,
            attack_side: 0.0,
            kicking: false,
            lean: 0.0,
            finished: None,
            finished_on_foot: false,
            podium_finish: false,
            assisted_query_anchor: None,
            hop_height: 0.0,
            hop_velocity: 0.0,
            impact_cooldown: 0.0,
            motion_velocity: Vec3::ZERO,
            motion_angular_velocity: Vec3::ZERO,
            gates: default(),
            hits: default(),
            side_velocity: 0.0,
            drive_intent: default(),
            bike_mass: 170.0,
            palette_index: id,
            roster_slot: id,
            steering: default(),
            raw_steer: 0.0,
            ai_profile: rr_content::rivals::profile(id),
            relationships: rr_content::rivals::profile(id).relationships,
            fight_stamina: rr_content::rivals::profile(id).stamina,
            attack_serial: 0,
            weapon_hand: 1,
            weapon: None,
            strike: None,
            hit_reaction: None,
            combat_mind: rr_core::rival_ai::Mind::new(id),
            ai_drive: default(),
            ai_pass: default(),
            ai_plan: None,
            ai_held_plan: None,
            ai_static_guard_until: 0.,
            ai_trace_next: None,
            ai_escape: default(),
        }
    }
}
#[derive(Component)]
pub struct ChaseCamera;
#[derive(Component)]
#[require(TrafficYield)]
pub struct Traffic {
    pub route: usize,
    pub progress: f32,
    pub lane: f32,
    pub speed: f32,
}
#[derive(Component, Default)]
pub struct TrafficYield {
    pub city_only: bool,
    cruise: Option<f32>,
    lane_ratio: Option<f32>,
    honk_remaining: f32,
    last_elapsed: f32,
    lane_slot: usize,
    start_progress: Option<f32>,
    passing: rr_core::civilian::Memory,
    pass_geometry_clear: bool,
    merge_geometry_clear: bool,
    pass_geometry_remaining: f32,
    // Previous fixed-step street-relative placement, shared by all racer observers.
    lateral_sample: Option<(f32, f32)>,
    lateral_speed: f32,
    lateral_goal: Option<f32>,
}
#[derive(Component)]
pub struct Debris(pub f32);

/// Nominal home/opposing lane in the traffic sampler's own frame.
fn civilian_lanes(
    track: &Track,
    route: usize,
    station: f32,
    direction: f32,
    slot: usize,
    ratio: f32,
) -> (f32, f32, f32) {
    if let Some(m) = &track.metropolis {
        let sections = &m.street_life.lane_sections;
        (
            rr_core::streets::lane_center(sections, route, station, direction > 0., slot),
            rr_core::streets::lane_center(sections, route, station, direction < 0., 0),
            rr_core::streets::markings(sections, route, station).0,
        )
    } else {
        let home = ratio * track.half_width(station);
        (home, -home, 0.)
    }
}

const HILLS_OPENING_CARS: usize = 6;
const HILLS_BASE_CARS: usize = 24;
const HILLS_HEAVY_END: usize =
    HILLS_BASE_CARS + crate::heavy_traffic::SEMIS + crate::heavy_traffic::TRACTORS;
fn hills_car_start(index: usize) -> Option<f32> {
    match index {
        0 => Some(350.),  // follows the 450 m semi
        3 => Some(2650.), // follows the 2750 m tractor
        i if (HILLS_HEAVY_END..HILLS_HEAVY_END + HILLS_OPENING_CARS).contains(&i) => {
            Some([880., 80., 920., 960., 150., 1000.][i - HILLS_HEAVY_END])
        }
        _ => None,
    }
}

fn assign_roster(rider: &mut Rider, track: &Track, content: &GameContent, selection: usize) {
    rider.roster_slot = rr_core::cast::roster_slot(rider.id, selection);
    if let Some(character) = content.0.riders.get(rider.roster_slot) {
        rider.palette_index = character.palette_index;
    }
    if let Some(spawn) = track.definition.spawns.get(rider.roster_slot) {
        rider.route = rider.roster_slot % 2;
        rider.progress = track.grid_station(spawn.distance);
        rider.lane = spawn.lane;
    }
}

/// Authoritative roster startup; it needs authored content and terrain, never GPU assets.
pub fn setup_racers(mut commands: Commands, track: Res<Track>, content: Res<GameContent>) {
    spawn_racers(&mut commands, &track, &content);
}
fn spawn_racers(commands: &mut Commands, track: &Track, content: &GameContent) {
    commands.insert_resource(Profile::load());
    for id in 0..NAMES.len() {
        let mut rider = Rider::new(id);
        assign_roster(&mut rider, track, content, 0);
        let (p, q) = track.sample_route(rider.route, rider.progress, rider.lane);
        let root = crate::actors::bike(commands, content.0.riders[id].palette_index, true);
        let character = &content.0.riders[rider.roster_slot];
        commands.entity(root).insert((
            rider,
            Transform::from_translation(p).with_rotation(q),
            recovery::bike_body(),
            ContentIdentity {
                rider: character.id.clone(),
                bike: character.bike_id.clone(),
            },
        ));
    }
}

pub fn setup_race(mut commands: Commands, track: Res<Track>, content: Res<GameContent>) {
    spawn_racers(&mut commands, &track, &content);
    let car_count = if track.is_hills() {
        HILLS_HEAVY_END + HILLS_OPENING_CARS
    } else {
        track
            .metropolis
            .as_ref()
            .map_or(24, |m| m.street_life.main_traffic)
    };
    for i in 0..car_count {
        let city_only = track.metropolis.is_some() && i >= 64;
        let heavy = track
            .is_hills()
            .then(|| crate::heavy_traffic::selection(i))
            .flatten();
        let progress = if let Some((_, station)) = heavy {
            station
        } else if let Some(station) = hills_car_start(i).filter(|_| track.is_hills()) {
            station
        } else if city_only {
            3400. + (i - 64) as f32 * (track.length - 3600.) / (car_count - 64).max(1) as f32
        } else if track.metropolis.is_some() {
            700. + i as f32 * (track.length - 900.) / 64.
        } else {
            100. + i as f32 * track.length
                / if track.is_hills() {
                    24.
                } else {
                    car_count as f32
                }
        };
        let mut lane =
            (if i % 3 == 0 { 1.0 } else { -1.0 }) * (track.half_width(progress) * 0.48).min(3.1);
        let mut speed: f32 = if lane > 0.0 { 18.0 } else { -13.0 };
        if let Some((kind, _)) = heavy {
            speed = kind.cruise() * speed.signum();
        }
        let route = if track.metropolis.is_some() {
            (i / 2) % 2
        } else {
            i % 2
        };
        if let Some(m) = &track.metropolis {
            speed = if i % 2 == 0 {
                15. + (i % 5) as f32
            } else {
                -12. - (i % 4) as f32
            };
            lane = rr_core::streets::lane_center(
                &m.street_life.lane_sections,
                route,
                progress,
                speed > 0.,
                (i / 4) % 2,
            );
        }
        let (position, heading) = track.street_sample(route, progress, lane);
        if track.metropolis.is_some() {
            lane = track.lane_at(route, progress, position);
        }
        let heading = if speed < 0. {
            heading * Quat::from_rotation_y(std::f32::consts::PI)
        } else {
            heading
        };
        let root = commands
            .spawn((
                Transform::from_translation(position).with_rotation(heading),
                Visibility::default(),
                TrafficYield {
                    city_only,
                    lane_slot: (i / 4) % 2,
                    start_progress: Some(progress),
                    ..default()
                },
                crate::online::TrafficId(i as u32),
                Traffic {
                    route,
                    progress,
                    lane,
                    speed,
                },
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::new(0.0, 0.95, 0.0),
                    Quat::IDENTITY,
                    Collider::cuboid(0.95, 0.9, 1.95),
                )]),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
            ))
            .id();
        if let Some((kind, _)) = heavy {
            crate::heavy_traffic::spawn_physical(&mut commands, root, kind, i);
        } else {
            let stock = Collider::compound(vec![(
                Vec3::new(0., 0.95, 0.),
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]);
            commands.entity(root).insert((
                crate::vehicle_profiles::traffic_collider(
                    crate::vehicle_profiles::traffic_model_id(i),
                    stock,
                ),
                crate::actors::PendingTraffic {
                    index: i,
                    heavy: None,
                },
            ));
            if crate::props::vehicle_is_pickup(i) {
                commands.entity(root).insert(crate::sound::PickupEngine);
            }
        }
    }
}

pub(crate) fn attach_traffic(
    commands: &mut Commands,
    art: &Art,
    root: Entity,
    i: usize,
    heavy: Option<crate::heavy_traffic::Kind>,
) {
    if let Some(kind) = heavy {
        crate::heavy_traffic::attach(commands, art, root, kind, i);
        return;
    }
    if let Some(props) = &art.props {
        let visual = props.vehicle(commands, i);
        crate::runtime::attach_visuals(commands, root, &[visual]);
        return;
    }
    let mut parts = vec![];
    for (p, s, mat) in [
        (
            Vec3::new(0.0, 0.70, 0.0),
            Vec3::new(1.85, 0.65, 3.8),
            art.colors[(i + 2) % 8].clone(),
        ),
        (
            Vec3::new(0.0, 1.25, -0.18),
            Vec3::new(1.62, 0.65, 1.9),
            art.dark.clone(),
        ),
        (
            Vec3::new(0.0, 0.8, 1.91),
            Vec3::new(1.4, 0.16, 0.05),
            art.white.clone(),
        ),
    ] {
        parts.push(world::part(
            commands,
            art.cube.clone(),
            mat,
            p,
            s,
            Quat::IDENTITY,
        ));
    }
    for x in [-0.94, 0.94] {
        for z in [-1.15, 1.15] {
            parts.push(world::part(
                commands,
                art.wheel.clone(),
                art.dark.clone(),
                Vec3::new(x, 0.4, z),
                Vec3::ONE,
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            ));
        }
    }
    crate::runtime::attach_visuals(commands, root, &parts);
}

pub fn setup_camera(mut commands: Commands, track: Res<Track>) {
    let spawn = &track.definition.spawns[0];
    let (p, q) = track.sample(track.grid_station(spawn.distance), spawn.lane);
    commands.spawn((
        Camera3d::default(),
        bevy::audio::SpatialListener::new(0.35),
        bevy::core_pipeline::tonemapping::Tonemapping::Reinhard,
        Exposure { ev100: 13.0 },
        ChaseCamera,
        DistanceFog {
            color: Color::srgb(0.48, 0.63, 0.66),
            falloff: FogFalloff::Linear {
                start: 130.0,
                end: 630.0,
            },
            ..default()
        },
        Transform::from_translation(p + q * Vec3::new(0.0, 4.0, -8.0))
            .looking_at(p + Vec3::Y, Vec3::Y),
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn input(
    mut controls: ResMut<Controls>,
    mut muted: ResMut<crate::sound::Muted>,
    mut race: ResMut<Race>,
    mut riders: Query<(
        Entity,
        &mut Rider,
        &mut Recovery,
        Option<&mut crate::vehicle::BikeState>,
    )>,
    mut debris: Query<Entity, With<Debris>>,
    mut commands: Commands,
    mut menu_action: ResMut<crate::ui::MenuAction>,
    screen: Option<Res<State<crate::runtime::AppScreen>>>,
    track: Res<Track>,
    panel: Res<crate::settings::SettingsPanel>,
    mut body_sets: Query<&mut RapierRigidBodySet>,
    frontend: Option<Res<crate::frontend::Frontend>>,
    mut grid_weapons: ResMut<crate::weapons::GridWeapons>,
    (preferences, content): (Res<crate::settings::Preferences>, Res<GameContent>),
    (online, network): (
        Option<Res<crate::online::Online>>,
        Option<Res<crate::online::NetState>>,
    ),
) {
    if panel.open {
        menu_action.0 = false;
        return;
    }
    if screen.as_ref().is_some_and(|s| {
        matches!(
            s.get(),
            crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
        )
    }) {
        return;
    }
    let online_active = online.as_ref().is_some_and(|o| o.lobby.is_some());
    if online_active {
        controls.pause = false;
        controls.restart = false;
    }
    if crate::online::remote_client(online.as_deref()) {
        if std::mem::take(&mut controls.mute) {
            muted.0 = !muted.0;
        }
        if std::mem::take(&mut controls.camera) {
            race.camera_mode = (race.camera_mode + 1) % 3;
        }
        controls.start = false;
        menu_action.0 = false;
        return;
    }
    let activate = std::mem::take(&mut menu_action.0);
    let resume = activate && race.phase == Phase::Paused;
    if std::mem::take(&mut controls.mute) {
        muted.0 = !muted.0;
    }
    if frontend.as_ref().is_some_and(|f| f.owns(race.phase))
        && !online
            .as_ref()
            .is_some_and(|o| o.phase == crate::online::OnlinePhase::Racing)
    {
        menu_action.0 = false;
        return;
    }
    if std::mem::take(&mut controls.camera) {
        race.camera_mode = (race.camera_mode + 1) % 3;
    }
    if std::mem::take(&mut controls.pause) || resume {
        race.phase = match race.phase {
            Phase::Racing => Phase::Paused,
            Phase::Paused => Phase::Racing,
            p => p,
        };
    }
    let start = (network.as_ref().is_some_and(|n| n.launch)
        || std::mem::take(&mut controls.start)
        || (activate && !resume))
        && matches!(race.phase, Phase::Garage | Phase::Finished);
    let restart = std::mem::take(&mut controls.restart)
        && matches!(race.phase, Phase::Racing | Phase::Paused | Phase::Finished);
    if start || restart {
        commands.queue(crate::authority::begin_race);
        grid_weapons.roll(
            riders
                .iter()
                .filter(|(_, r, _, _)| r.id != 0 && !r.police)
                .map(|(_, r, _, _)| r.id),
        );
        commands.queue(crate::destruction::request_reset);
        let mode = race.camera_mode;
        *race = Race::default();
        race.camera_mode = mode;
        if !online_active {
            race.rival_difficulty = preferences.file.rival_difficulty;
        }
        race.phase = Phase::Countdown;
        controls.buffer.clear_edges();
        controls.look = Vec2::ZERO;
        controls.foot = Vec2::ZERO;
        for (entity, mut rider, mut recovery, state) in &mut riders {
            crate::crash_behavior::restore_chassis(&mut commands, entity);
            let palette = rider.palette_index;
            *rider = Rider::new(rider.id);
            if !rider.police {
                rider.weapon = rr_core::cast::character(rider.id).and_then(|c| c.weapon);
            }
            if rider.police {
                rider.combat_mind.struck_by(0);
            }
            if rider.police {
                rider.palette_index = palette;
                rider.progress = track.length * rr_content::police::builtin().patrol_fraction;
                rider.route = 0;
                rider.lane = 2.0;
            } else {
                let selected = if online_active {
                    0
                } else {
                    preferences.file.gear.suit as usize
                };
                assign_roster(&mut rider, &track, &content, selected);
                if let Some(character) = content.0.riders.get(rider.roster_slot) {
                    commands.entity(entity).insert(ContentIdentity {
                        rider: character.id.clone(),
                        bike: character.bike_id.clone(),
                    });
                }
            }
            *recovery = Recovery::default();
            let (position, rotation) = track.sample_route(rider.route, rider.progress, rider.lane);
            let pose = Transform::from_translation(position).with_rotation(rotation);
            // Explicit reset/teleport must update Rapier's current AND next pose.
            // Merely replacing Bevy transforms can be overwritten by backend
            // writeback when the visible hierarchical chassis is kinematic.
            for mut set in &mut body_sets {
                if let Some(handle) = set.entity2body().get(&entity).copied()
                    && let Some(body) = set.bodies.get_mut(handle)
                {
                    let location = bevy_rapier3d::rapier::math::Pose3::from_parts(
                        position.to_array().into(),
                        bevy_rapier3d::rapier::math::Rot3::from_xyzw(
                            rotation.x, rotation.y, rotation.z, rotation.w,
                        ),
                    );
                    body.set_body_type(
                        bevy_rapier3d::rapier::dynamics::RigidBodyType::KinematicPositionBased,
                        true,
                    );
                    body.set_position(location, true);
                    body.set_next_kinematic_position(location);
                    body.set_linvel(Vec3::ZERO, true);
                    body.set_angvel(Vec3::ZERO, true);
                    body.reset_forces(true);
                    body.reset_torques(true);
                }
            }
            if let Some(mut state) = state {
                let preset = state.preset;
                *state = crate::vehicle::BikeState {
                    position,
                    preset,
                    ..default()
                };
            }
            // Reset the complete authority/presentation snapshot before the next fixed tick.
            commands
                .entity(entity)
                .insert((
                    pose,
                    GlobalTransform::from(pose),
                    Velocity::zero(),
                    ExternalForce::default(),
                    RigidBody::KinematicPositionBased,
                    Visibility::Visible,
                    crate::runtime::PoseHistory {
                        previous: pose,
                        current: pose,
                    },
                ))
                .remove::<ColliderDisabled>()
                .remove::<RigidBodyDisabled>();
        }
        for e in &mut debris {
            commands.entity(e).despawn();
        }
    }
}

mod crossing_walkers;
mod driving;
#[cfg(test)]
mod endpoint_retry_backend_tests;
mod oriented_escape;
mod racer_perception;
mod racing;
mod traffic_driving;
pub use driving::drive;
pub use racer_perception::RacerPerceptionPlugin;
pub use racing::{DriveFrame, DriveSet};
pub(crate) use racing::{adjudicate as adjudicate_race, begin_step as begin_drive_step};
pub(crate) use traffic_driving::drive as drive_traffic;

pub(crate) use racing::finish_rider;

pub(crate) fn spectated_rider<'a>(riders: impl Iterator<Item = &'a Rider>) -> Option<&'a Rider> {
    riders
        .filter(|r| !r.police && r.racing())
        .min_by(|a, b| a.race_rank().standings_cmp(b.race_rank()))
}

pub fn wrapped_gap(gap: f32, length: f32) -> f32 {
    (gap + length * 0.5).rem_euclid(length) - length * 0.5
}

pub fn debris_cleanup(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    race: Res<Race>,
    mut debris: Query<(Entity, &mut Debris)>,
) {
    if race.phase == Phase::Paused {
        return;
    }
    for (e, mut life) in &mut debris {
        life.0 -= time.delta_secs();
        if life.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn camera(
    time: Res<Time>,
    race: Res<Race>,
    track: Res<Track>,
    riders: Query<(Entity, &Rider, &Recovery)>,
    fixed: Res<Time<Fixed>>,
    preferences: Res<crate::settings::Preferences>,
    controls: Res<Controls>,
    bodies: Query<(&Transform, Option<&crate::runtime::PoseHistory>), Without<ChaseCamera>>,
    context: ReadRapierContext,
    owned: Query<&crate::recovery::OwnedBody>,
    mut recovery_heading: Local<Option<Quat>>,
    actors: Query<(), With<crate::npc::Npc>>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    online: Option<Res<crate::online::NetState>>,
    network_poses: Query<&crate::online::replication::NetworkPose>,
) {
    let local = riders
        .iter()
        .find(|(_, r, _)| r.id == online.as_ref().map_or(0, |s| s.local_slot));
    let followed = if race.continued && race.phase == Phase::Racing {
        spectated_rider(riders.iter().map(|(_, r, _)| r))
            .and_then(|leader| riders.iter().find(|(_, r, _)| r.id == leader.id))
            .or(local)
    } else {
        local
    };
    let Some((player_entity, player, recovery)) = followed else {
        return;
    };
    if race.phase == Phase::Paused {
        return;
    }
    let (road, rotation) = track.sample_route(player.route, player.progress, player.lane);
    let recovering = recovery.stage != RecoveryStage::Riding;
    let rotation = if !recovering && race.phase != Phase::Garage {
        bodies.get(player_entity).map_or(rotation, |(t, h)| {
            let pose = network_poses.get(player_entity).map_or_else(
                |_| crate::runtime::interpolated(t, h, fixed.overstep_fraction()),
                |n| n.shown(),
            );
            let heading = pose.rotation * Vec3::Z;
            Quat::from_rotation_y(heading.x.atan2(heading.z))
        })
    } else {
        rotation
    };
    let rotation = if recovering {
        *recovery_heading.get_or_insert(rotation)
    } else {
        *recovery_heading = None;
        rotation
    };
    let focus = if recovering {
        recovery
            .torso
            .or(recovery.runner)
            .and_then(|e| bodies.get(e).ok())
            .map_or(road + Vec3::Y, |(t, history)| {
                crate::runtime::interpolated(t, history, fixed.overstep_fraction()).translation
                    + Vec3::Y * 0.3
            })
    } else {
        bodies.get(player_entity).map_or(road, |(t, history)| {
            crate::runtime::interpolated(t, history, fixed.overstep_fraction()).translation
        }) + Vec3::Y * 1.2
    };
    let (offset, look) = if recovering {
        (Vec3::new(0.0, 3.0, -6.0), 0.0)
    } else {
        match race.camera_mode {
            1 => (Vec3::new(0.0, 1.1, -3.4), 2.0),
            2 => (Vec3::new(0.0, 2.0, -6.0), 4.0),
            _ => (Vec3::new(0.0, 1.5, -4.6), 3.0),
        }
    };
    let dt = time.delta_secs().min(0.05);
    let comfort = &preferences.file.comfort;
    let follow = if comfort.anti_nausea {
        comfort.smoothing.min(7.0)
    } else {
        comfort.smoothing
    };
    let view_rotation = rotation
        * Quat::from_rotation_y(-controls.look.x * 1.25)
        * Quat::from_rotation_x(controls.look.y * 0.35);
    let anticipation = if recovering || comfort.anti_nausea {
        Vec3::ZERO
    } else {
        rotation * Vec3::NEG_X * player.drive_intent.steer * (player.speed * 0.025).min(1.2)
    };
    for (mut transform, mut projection) in &mut cameras {
        let shake = Vec3::new(
            (time.elapsed_secs() * 81.0).sin(),
            (time.elapsed_secs() * 63.0).cos(),
            0.0,
        ) * race.shake
            * 0.15
            * if comfort.anti_nausea {
                0.0
            } else {
                comfort.shake
            };
        let target = if race.phase == Phase::Garage {
            road + rotation * Vec3::new(5.0, 3.0, -6.0)
        } else {
            focus + view_rotation * offset + anticipation + shake
        };
        // Retry/scene warps must not fly the camera across the intervening world.
        let snapped = race.phase == Phase::Countdown
            || transform.translation.distance_squared(target) > 75.0 * 75.0;
        let blend = if snapped {
            1.0
        } else {
            1.0 - (-dt * follow).exp()
        };
        let riding_view = !recovering && race.phase != Phase::Garage;
        let lead = if riding_view {
            player.motion_velocity / follow
        } else {
            Vec3::ZERO
        };
        let mut position = transform.translation.lerp(target + lead, blend);
        if riding_view {
            // Follow lag must never become an unrequested speed-dependent zoom-out.
            position = focus + (position - focus).clamp_length_max(offset.length() + 0.35);
        }
        // Prevent the camera itself from passing through solid scenery.
        if let Ok(context) = context.single() {
            let delta = position - focus;
            let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                riders.get(e).is_err() && owned.get(e).is_err() && !actors.contains(e)
            };
            let filter = QueryFilter::from(
                QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_KINEMATIC,
            )
            .exclude_rigid_body(player_entity)
            .exclude_sensors()
            .predicate(&predicate);
            let proxy = Collider::ball(0.3);
            let mut best = focus;
            let mut best_distance = 0.0;
            // Keep the chase direction under low ceilings rather than collapsing onto the head.
            for (pivot, boom) in [
                (focus, delta),
                (focus, delta.with_y(0.0)),
                (focus - Vec3::Y * 0.5, delta.with_y(0.0)),
            ] {
                let direction = boom.normalize_or_zero();
                let hit = context.cast_shape(
                    pivot,
                    Quat::IDENTITY,
                    direction,
                    proxy.raw.as_ref(),
                    ShapeCastOptions {
                        max_time_of_impact: boom.length(),
                        target_distance: 0.02,
                        ..default()
                    },
                    filter,
                );
                let length = hit.map_or(boom.length(), |(_, h)| (h.time_of_impact - 0.05).max(0.0));
                let candidate = pivot + direction * length;
                let distance = (candidate - focus).xz().length();
                if distance > best_distance {
                    best = candidate;
                    best_distance = distance;
                }
                if length >= boom.length() - 0.01 {
                    break;
                }
            }
            position = best;
        }
        transform.translation = position;
        let look_target = focus + rotation * Vec3::Z * look + anticipation;
        let looking = if (look_target - position).xz().length_squared() < 0.0025 {
            transform.rotation
        } else {
            Transform::from_translation(position)
                .looking_at(look_target, Vec3::Y)
                .rotation
        };
        transform.rotation = transform
            .rotation
            .slerp(looking, 1.0 - (-dt * follow).exp());
        if let Projection::Perspective(p) = projection.as_mut() {
            p.fov = comfort.fov(player.speed, recovering);
        }
    }
}

/// Avoid a rival's helmet filling the chase camera on a packed grid.
/// This only hides the mesh; combat and collision rules remain active.
const CAMERA_OCCLUSION_RADIUS_M: f32 = 1.4;
fn rival_obscures_camera(camera: Vec3, rival: Vec3) -> bool {
    camera.distance(rival + Vec3::Y * 1.3) < CAMERA_OCCLUSION_RADIUS_M
}
#[allow(clippy::type_complexity)]
pub fn camera_occlusion(
    state: Option<Res<crate::online::NetState>>,
    fixed: Res<Time<Fixed>>,
    camera: Query<&Transform, With<ChaseCamera>>,
    mut riders: Query<
        (
            &Rider,
            &Recovery,
            &Transform,
            Option<&crate::runtime::PoseHistory>,
            Option<&crate::online::replication::NetworkPose>,
            &mut Visibility,
        ),
        Without<ChaseCamera>,
    >,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let local_slot = state.as_ref().map_or(0, |state| state.local_slot);
    for (rider, recovery, transform, history, network, mut visibility) in &mut riders {
        if rider.id == local_slot {
            continue;
        }
        let shown = network.map_or_else(
            || crate::runtime::interpolated(transform, history, fixed.overstep_fraction()),
            |network| network.shown(),
        );
        *visibility = if recovery.stage != RecoveryStage::Riding
            || rival_obscures_camera(camera.translation, shown.translation)
        {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
}

// Inspect these explicit routes independently of candidate search order. Rejected
// speculative alternatives must not change next tick's guard or exhaustively
// querying candidates would alter behavior compared with first-safe selection.
fn ai_static_guard_blocked(
    current: f32,
    desired: f32,
    committed: Option<f32>,
    blocked: impl Fn(f32) -> bool,
) -> bool {
    blocked(current) || blocked(desired) || committed.is_some_and(blocked)
}

fn rival_escape_goal(
    track: &Track,
    route: usize,
    progress: f32,
    lane: f32,
    plan_lane: f32,
) -> Vec3 {
    let ahead = (progress + 22.).min(track.length);
    let street = track.street_offset(route, progress);
    let off_hills_road =
        track.is_hills() && (lane - street).abs() > track.half_width(progress) + 0.35;
    let goal_lane = if off_hills_road {
        track.street_offset(route, ahead)
    } else {
        plan_lane
    };
    track.sample_route(route, ahead, goal_lane).0
}

// Both modern courses share the approved race-flow policy. Geometry and route
// coordinates remain map-specific; legacy Valley retains its comparison policy.
fn ai_uses_local_flow(track: &Track) -> bool {
    track.is_hills() || track.metropolis.is_some()
}

// Rival bounds include both sides of the road, walkable sidewalk and a
// narrow outer clearance. Static swept shapes decide whether each candidate
// is actually usable; there is no right-side or oncoming-lane permission flag.
pub(crate) fn ai_free_bounds(track: &Track, route: usize, progress: f32) -> (f32, f32) {
    let center = track.street_offset(route, progress);
    let width = (0..=120)
        .step_by(10)
        .map(|ahead| {
            let station = (progress + ahead as f32).min(track.length - 0.01);
            track
                .metropolis
                .as_ref()
                .map_or(track.half_width(station), |m| {
                    rr_core::streets::markings(&m.street_life.lane_sections, route, station).2
                })
        })
        .fold(f32::MAX, f32::min);
    let sidewalk_and_clearance = if track.metropolis.is_some()
        || (track.is_hills() && (-300. ..1000.).contains(&progress))
    {
        2.7
    } else if let Some(city) = &track.city_surface {
        city.sidewalk_width_m + 0.3
    } else {
        1.5
    };
    let half = width + sidewalk_and_clearance - 0.65;
    (center - half, center + half)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::track::ROAD_HALF;
    #[test]
    fn following_riders_remain_visible_outside_the_camera_contact_zone() {
        let camera = Vec3::new(0.0, 2.0, -6.0);
        assert!(rival_obscures_camera(camera, Vec3::new(0.0, 0.7, -5.0)));
        assert!(!rival_obscures_camera(camera, Vec3::new(0.0, 0.7, -3.8)));
        assert!(!rival_obscures_camera(camera, Vec3::new(2.0, 0.7, -5.0)));
    }
    #[test]
    fn metropolis_and_hills_share_race_flow_while_legacy_valley_is_preserved() {
        assert!(ai_uses_local_flow(&Track::hills().unwrap()));
        assert!(ai_uses_local_flow(&Track::metropolis().unwrap()));
        assert!(!ai_uses_local_flow(
            &Track::from_json(include_str!("../content/tracks/valley.json")).unwrap()
        ));
    }
    #[test]
    fn stalled_hills_city_rival_has_an_escape_goal_inside_the_carriageway() {
        let track = Track::hills().unwrap();
        let station = 831.19;
        let lane = 8.62;
        let blocked_plan_lane = 8.05;
        let ahead = station + 22.;
        let (start, _) = track.sample_route(0, station, lane);
        let (blocked_goal, _) = track.sample_route(0, ahead, blocked_plan_lane);
        let goal = rival_escape_goal(&track, 0, station, lane, blocked_plan_lane);
        let (street, _) = track.street_sample(0, ahead, 0.);
        assert!(goal.xz().distance(street.xz()) < 0.05);

        // A solid fixture around the old sidewalk goal prevents every path
        // from terminating there. The paved target lets escape run normally.
        let blocked = blocked_goal.xz();
        let clear = |from: [f32; 2], to: [f32; 2]| {
            let from = Vec2::from_array(from);
            let to = Vec2::from_array(to);
            let step = to - from;
            let t = ((blocked - from).dot(step) / step.length_squared()).clamp(0., 1.);
            (from + step * t).distance(blocked) > 2.
        };
        assert!(rr_core::escape::route(start.xz().to_array(), blocked.to_array(), clear).is_none());
        assert_eq!(
            rr_core::escape::route(start.xz().to_array(), goal.xz().to_array(), clear),
            Some(vec![goal.xz().to_array()])
        );
        assert_eq!(
            rival_escape_goal(&track, 0, station, 0., blocked_plan_lane),
            blocked_goal
        );
    }

    #[test]
    fn static_guard_tracks_requested_or_committed_lines_only() {
        assert!(ai_static_guard_blocked(2., -3., None, |x| x == 2.));
        assert!(ai_static_guard_blocked(2., -3., None, |x| x == -3.));
        assert!(ai_static_guard_blocked(2., -3., Some(-4.), |x| x == -4.));
        assert!(!ai_static_guard_blocked(2., -3., Some(-4.), |x| x == 4.8));
    }
    #[test]
    fn metropolis_free_corridor_never_erases_current_road() {
        let t = Track::metropolis().unwrap();
        let mut failed = vec![];
        for route in 0..2 {
            for station in (500..11500).step_by(5) {
                let bounds = ai_free_bounds(&t, route, station as f32);
                if bounds.0 > bounds.1 {
                    failed.push((route, station, bounds));
                }
            }
        }
        assert!(
            failed.is_empty(),
            "{} erased envelopes, first {:?}",
            failed.len(),
            &failed[..failed.len().min(15)]
        );
    }
    #[test]
    fn police_still_only_target_the_wanted_player_after_incident_coin() {
        let mut officer = Rider::new(crate::police::OFFICER_ID);
        for _ in 0..4 {
            officer.combat_mind.struck_by(0);
            assert!(officer.can_fight(0));
            assert!(!officer.can_fight(1));
        }
    }
    #[test]
    fn rival_bounds_include_both_sides_and_clear_sidewalk_band() {
        let track = Track::metropolis().unwrap();
        for station in [1600., 3040., 7200.] {
            let (left, right) = ai_free_bounds(&track, 0, station);
            let center = track.street_offset(0, station);
            let (_, _, pavement) = rr_core::streets::markings(
                &track.metropolis.as_ref().unwrap().street_life.lane_sections,
                0,
                station,
            );
            assert!(left < center - pavement - 1.);
            assert!(right > center + pavement + 1.);
        }
    }
    #[test]
    fn fleeing_rider_near_edge_cannot_plan_beyond_free_corridor() {
        let mut app = simulation();
        let mut definition = app.world().resource::<Track>().definition.clone();
        for point in &mut definition.control_points {
            point.half_width = 3.;
        }
        app.insert_resource(Track::from_definition(definition).unwrap());
        let player = app
            .world_mut()
            .query::<(Entity, &Rider)>()
            .iter(app.world())
            .find(|(_, r)| r.id == 0)
            .unwrap()
            .0;
        let (p, q) = app.world().resource::<Track>().sample(20., 2.5);
        {
            let mut rider = app.world_mut().get_mut::<Rider>(player).unwrap();
            rider.progress = 20.;
            rider.lane = 2.5;
        }
        app.world_mut()
            .entity_mut(player)
            .insert(Transform::from_translation(p).with_rotation(q));
        let mut rival = Rider::new(1);
        rival.progress = 20.;
        rival.lane = 3.5;
        rival.speed = 20.;
        while rival.combat_mind.struck_by(0) != rr_core::rival_ai::Response::Flee {}
        let (p, q) = app.world().resource::<Track>().sample(20., 3.5);
        let entity = app
            .world_mut()
            .spawn((
                rival,
                Transform::from_translation(p).with_rotation(q),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().resource_mut::<Race>().elapsed = 10.;
        step(&mut app, 3);
        let rider = app.world().get::<Rider>(entity).unwrap();
        let bounds = ai_free_bounds(app.world().resource::<Track>(), rider.route, rider.progress);
        assert_eq!(
            rider.combat_mind.decision,
            rr_core::rival_ai::Decision::Flee
        );
        assert!(rider.ai_plan.unwrap().lane <= bounds.1 + 0.001);
    }
    #[test]
    fn metropolis_rider_can_take_an_empty_opposite_racing_line() {
        let mut app = simulation();
        app.insert_resource(Track::metropolis().unwrap());
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
        let start = 1600.;
        let lane = {
            let track = app.world().resource::<Track>();
            let (left, right) = ai_free_bounds(track, 0, start);
            (left + right) * 0.5
        };
        let mut rider = Rider::new(4); // Its free racing line is across the centre.
        rider.progress = start;
        rider.lane = lane;
        rider.speed = 25.;
        let (position, rotation) = app.world().resource::<Track>().sample(start, lane);
        let entity = app
            .world_mut()
            .spawn((
                rider,
                Transform::from_translation(position).with_rotation(rotation),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().resource_mut::<Race>().elapsed = 10.;
        step(&mut app, 5);
        let planned = app.world().get::<Rider>(entity).unwrap().ai_plan.unwrap();
        let track = app.world().resource::<Track>();
        let (divider, _, _) = rr_core::streets::markings(
            &track.metropolis.as_ref().unwrap().street_life.lane_sections,
            0,
            start,
        );
        assert!(
            planned.lane > track.street_offset(0, start) + divider,
            "rider forced home: {planned:?}"
        );
        step(&mut app, 240);
        let racer = app.world().get::<Rider>(entity).unwrap();
        let track = app.world().resource::<Track>();
        let (divider, _, _) = rr_core::streets::markings(
            &track.metropolis.as_ref().unwrap().street_life.lane_sections,
            0,
            racer.progress,
        );
        let boundary = track.street_offset(0, racer.progress) + divider;
        assert!(
            racer.lane > boundary,
            "rider stayed on the outbound side: lane={} progress={} divider={boundary}",
            racer.lane,
            racer.progress,
        );
    }
    #[test]
    fn metropolis_clear_street_rider_leaves_stall_and_passes_stopped_leader() {
        for start in [2940., 3250.] {
            let mut app = simulation();
            app.insert_resource(Track::metropolis().unwrap());
            app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
            // Those exact stations previously had inverted look-ahead bounds.
            let lane = {
                let track = app.world().resource::<Track>();
                let (a, b) = ai_free_bounds(track, 0, start);
                (a + b) * 0.5
            };
            let mut rider = Rider::new(1);
            rider.progress = start;
            rider.lane = lane;
            let (p, q) = app.world().resource::<Track>().sample(start, lane);
            let owner = app
                .world_mut()
                .spawn((
                    rider,
                    Transform::from_translation(p).with_rotation(q),
                    Visibility::Visible,
                    recovery::bike_body(),
                ))
                .id();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut().resource_mut::<Race>().elapsed = 10.;
            step(&mut app, 180);
            let r = app.world().get::<Rider>(owner).unwrap();
            assert!(
                r.progress > start + 8.,
                "stalled at {start}: {}/{}",
                r.progress,
                r.speed
            );
        }
        let mut app = simulation();
        app.insert_resource(Track::metropolis().unwrap());
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
        // Reproduce the reported queue window near station 3,040.
        let start = 3040.0;
        let lane = app.world().resource::<Track>().street_offset(0, start) + 1.2;
        let mut playerq = app.world_mut().query::<(Entity, &Rider)>();
        let leader = playerq
            .iter(app.world())
            .find(|(_, r)| r.id == 0)
            .unwrap()
            .0;
        let offset = app.world().resource::<Track>().street_offset(0, start);
        let leaderlane = lane
            + app
                .world()
                .resource::<Track>()
                .street_offset(0, start + 18.)
            - offset;
        let (p, q) = app
            .world()
            .resource::<Track>()
            .sample(start + 18., leaderlane);
        {
            let mut r = app.world_mut().get_mut::<Rider>(leader).unwrap();
            r.progress = start + 18.;
            r.lane = leaderlane;
        }
        app.world_mut()
            .entity_mut(leader)
            .insert(Transform::from_translation(p).with_rotation(q));
        let mut rider = Rider::new(1);
        rider.progress = start;
        rider.lane = lane;
        rider.speed = 2.;
        let (p, q) = app.world().resource::<Track>().sample(start, lane);
        let owner = app
            .world_mut()
            .spawn((
                rider,
                Transform::from_translation(p).with_rotation(q),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().resource_mut::<Race>().elapsed = 10.;
        let mut sidegap = 0_f32;
        for _ in 0..900 {
            app.update();
            let track = app.world().resource::<Track>();
            let r = app.world().get::<Rider>(owner).unwrap();
            sidegap =
                sidegap.max((r.lane - track.street_offset(0, r.progress) - (lane - offset)).abs());
            assert_eq!(r.health, 100.);
        }
        let r = app.world().get::<Rider>(owner).unwrap();
        assert!(
            r.progress > start + 35.,
            "never passed stopped leader: {start}/{}",
            r.progress
        );
        assert!(sidegap > 1.7, "no lateral pass: {sidegap}");
    }
    #[test]
    fn traffic_brakes_and_rate_limits_horns_then_resumes_when_rider_clears() {
        #[derive(Resource, Default)]
        struct Honks(u32);
        let mut app = simulation();
        app.init_resource::<Honks>().add_systems(
            FixedUpdate,
            (|mut cues: MessageReader<AudioCue>, mut count: ResMut<Honks>| {
                count.0 += cues.read().filter(|c| matches!(c.kind, Cue::Honk)).count() as u32;
            })
            .after(crate::runtime::SimSet::Gameplay),
        );
        let owner = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        let (p, q) = app.world().resource::<Track>().sample(500.0, 2.0);
        *app.world_mut().get_mut::<Transform>(owner).unwrap() =
            Transform::from_translation(p).with_rotation(q);
        {
            let mut r = app.world_mut().get_mut::<Rider>(owner).unwrap();
            r.progress = 500.0;
            r.lane = 2.0;
        }
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Falling;
        let car = app
            .world_mut()
            .spawn((
                Traffic {
                    route: 0,
                    progress: 450.0,
                    lane: 2.0,
                    speed: 18.0,
                },
                Transform::default(),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        for _ in 0..600 {
            app.update();
        }
        let stopped = app.world().get::<Traffic>(car).unwrap();
        assert!(
            stopped.progress < 495.1 && stopped.progress > 493.0,
            "{}",
            stopped.progress
        );
        assert!(stopped.speed < 0.1);
        assert!((2..=4).contains(&app.world().resource::<Honks>().0));
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Riding;
        for _ in 0..120 {
            app.update();
        }
        assert!(app.world().get::<Traffic>(car).unwrap().speed > 3.5);
    }
    #[test]
    fn collision_detachment_uses_forward_pre_solver_velocity_not_the_bounce() {
        #[derive(Resource, Default)]
        struct Detached(Vec<Vec3>);
        let mut app = simulation();
        step(&mut app, 3);
        let owner = {
            let w = app.world_mut();
            let mut q = w.query::<(Entity, &mut Rider)>();
            let (e, mut r) = q.single_mut(w).unwrap();
            r.immunity = 0.0;
            r.motion_velocity = Vec3::NEG_Z * 12.0;
            r.speed = 12.0;
            e
        };
        let origin = app.world().get::<Transform>(owner).unwrap().translation;
        let before = Vec3::Z * (100.0 / 3.6);
        app.world_mut()
            .entity_mut(owner)
            .insert(crate::vehicle::BikeState {
                impact_velocity: before,
                ..default()
            });
        let car = app
            .world_mut()
            .spawn((
                Traffic {
                    route: 0,
                    progress: 300.0,
                    lane: 0.0,
                    speed: 60.0 / 3.6,
                },
                Transform::from_translation(origin + Vec3::Z * 10.),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.init_resource::<Detached>().add_systems(
            FixedUpdate,
            (|mut snapshot: ResMut<Detached>, bodies: Query<(&recovery::OwnedBody, &Velocity)>| {
                if snapshot.0.is_empty() {
                    snapshot.0.extend(bodies.iter().map(|(_, v)| v.linear));
                }
            })
            .after(crate::runtime::SimSet::Gameplay)
            .before(PhysicsSet::SyncBackend),
        );
        app.world_mut()
            .write_message(recovery::SweptContact(owner, car));
        step(&mut app, 1);
        let samples = &app.world().resource::<Detached>().0;
        assert_eq!(samples.len(), 12);
        for v in samples {
            assert!(
                v.distance(before * 0.4) < 0.001,
                "knockoff inherited reversed solver velocity: {v:?}"
            );
        }
    }
    #[test]
    fn retry_teleports_dynamic_body_and_history_even_on_a_zero_tick_frame() {
        use crate::runtime::PoseHistory;
        use crate::vehicle::{BikeState, VehiclePhysicsAdapter};
        for (phase, zero_tick) in [Phase::Racing, Phase::Paused, Phase::Finished]
            .into_iter()
            .flat_map(|p| [(p, true), (p, false)])
        {
            let mut app = simulation();
            step(&mut app, 3);
            *app.world_mut().resource_mut::<VehiclePhysicsAdapter>() =
                VehiclePhysicsAdapter::Dynamic;
            step(&mut app, 1);
            let far = app.world().resource::<Track>().sample(3200.0, 1.0);
            let pose = Transform::from_translation(far.0).with_rotation(far.1);
            let owner = {
                let w = app.world_mut();
                let mut q = w.query::<(Entity, &mut Rider)>();
                let (e, mut r) = q.single_mut(w).unwrap();
                r.progress = 3200.0;
                r.lane = 1.0;
                r.speed = 30.0;
                e
            };
            let child = app.world_mut().spawn(Transform::default()).id();
            app.world_mut().entity_mut(owner).add_child(child);
            step(&mut app, 2);
            app.world_mut().entity_mut(owner).insert((
                pose,
                GlobalTransform::from(pose),
                Velocity::linear(Vec3::Z * 30.0),
                PoseHistory {
                    previous: pose,
                    current: pose,
                },
                BikeState {
                    position: far.0,
                    velocity: Vec3::Z * 30.0,
                    lean: 0.5,
                    was_riding: true,
                    ..default()
                },
            ));
            app.world_mut().resource_mut::<Race>().phase = phase;
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                if zero_tick {
                    std::time::Duration::ZERO
                } else {
                    std::time::Duration::from_secs_f64(1.0 / 60.0)
                },
            ));
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyR);
            app.update();
            let spawn = &app.world().resource::<Track>().definition.spawns[0];
            let (start, _) = app
                .world()
                .resource::<Track>()
                .sample(spawn.distance, spawn.lane);
            assert!(
                app.world()
                    .get::<Transform>(owner)
                    .unwrap()
                    .translation
                    .distance(start)
                    < 0.001,
                "retry left body halfway along the course"
            );
            assert!(
                app.world()
                    .get::<GlobalTransform>(owner)
                    .unwrap()
                    .translation()
                    .distance(start)
                    < 0.001
            );
            let backend_position = {
                let w = app.world_mut();
                let mut query = w.query::<&RapierRigidBodySet>();
                query
                    .iter(w)
                    .find_map(|set| {
                        set.entity2body()
                            .get(&owner)
                            .and_then(|h| set.bodies.get(*h))
                            .map(|body| body.translation())
                    })
                    .unwrap()
            };
            assert!(
                backend_position.distance(start) < 0.001,
                "backend retry pose was stale: {backend_position:?}"
            );
            let h = app.world().get::<PoseHistory>(owner).unwrap();
            assert_eq!(h.previous.translation, start);
            assert_eq!(h.current.translation, start);
            assert!(
                app.world().get::<Velocity>(owner).unwrap().linear.length() < 0.01,
                "retry retained travelling velocity"
            );
            assert!(!app.world().get::<BikeState>(owner).unwrap().was_riding);
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1.0 / 60.0),
            ));
            step(&mut app, 190);
            assert!(
                player(&mut app).progress < 10.0,
                "first physics tick restored old progress"
            );
        }
    }
    #[test]
    fn unseen_rear_crash_skips_bodies_waits_five_seconds_and_reset_cancels_it() {
        let mut app = simulation();
        let (front, fq, back, bq) = {
            let track = app.world().resource::<Track>();
            let (p, q) = track.sample(1000.0, 0.0);
            let (b, bq) = track.sample(900.0, 0.0);
            (p, q, b, bq)
        };
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        {
            let mut r = app.world_mut().get_mut::<Rider>(player).unwrap();
            r.progress = 1000.0;
            r.immunity = 1000.0;
        }
        *app.world_mut().get_mut::<Transform>(player).unwrap() =
            Transform::from_translation(front).with_rotation(fq);
        app.world_mut().spawn((
            Camera3d::default(),
            Transform::from_translation(front - fq * Vec3::Z * 6.0 + Vec3::Y * 3.0)
                .looking_at(front + fq * Vec3::Z * 30.0, Vec3::Y),
        ));
        let mut rider = Rider::new(1);
        rider.progress = 900.0;
        rider.lane = 0.0;
        rider.health = 0.0;
        let enemy = app
            .world_mut()
            .spawn((
                rider,
                Transform::from_translation(back).with_rotation(bq),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        step(&mut app, 1);
        assert!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .is_some()
        );
        assert!(app.world().get::<Recovery>(enemy).unwrap().parts.is_empty());
        assert!(app.world().get::<RigidBodyDisabled>(enemy).is_some());
        assert_eq!(
            app.world_mut()
                .query::<&recovery::OwnedBody>()
                .iter(app.world())
                .filter(|b| b.owner == enemy)
                .count(),
            0
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
        step(&mut app, 60);
        assert_eq!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .unwrap()
                .ticks,
            300
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        step(&mut app, 299);
        assert!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .is_some()
        );
        step(&mut app, 1);
        assert!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .is_none()
        );
        assert!(app.world().get::<RigidBodyDisabled>(enemy).is_none());
        let r = app.world().get::<Rider>(enemy).unwrap();
        assert!((r.progress - 900.0).abs() < 0.2 && r.lane.abs() < 0.1 && r.health == 100.0);
        app.world_mut().get_mut::<Rider>(enemy).unwrap().health = 0.0;
        step(&mut app, 1);
        assert!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .is_some()
        );
        app.world_mut()
            .resource_mut::<crate::controls::Controls>()
            .restart = true;
        step(&mut app, 1);
        assert!(
            app.world()
                .get::<Recovery>(enemy)
                .unwrap()
                .deferred
                .is_none()
        );
        assert!(app.world().get::<RigidBodyDisabled>(enemy).is_none());
    }
    #[test]
    fn collision_gap_wraps_at_finish() {
        assert_eq!(wrapped_gap(998.0, 1000.0), -2.0);
        assert_eq!(wrapped_gap(-998.0, 1000.0), 2.0);
        assert_eq!(wrapped_gap(12.0, 1000.0), 12.0);
    }
    #[test]
    fn grid_starts_before_timing_line() {
        for id in 0..NAMES.len() {
            let r = Rider::new(id);
            assert!(r.progress < 0.0);
            assert!(r.lane.abs() < ROAD_HALF);
        }
    }
    #[test]
    fn predictive_ai_field_queues_without_car_or_rear_end_impacts() {
        let mut outcomes = Vec::new();
        for straight_control in [true, false] {
            let mut app = simulation();
            let mut definition = app.world().resource::<Track>().definition.clone();
            for point in &mut definition.control_points {
                point.half_width = 3.0;
            }
            app.insert_resource(Track::from_definition(definition).unwrap());
            app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
            let mut owners = Vec::new();
            for id in 1..=4 {
                let mut rider = Rider::new(id);
                rider.progress = 35.0 - id as f32 * 15.0;
                rider.lane = 2.0;
                rider.speed = 35.0;
                let (p, q) = app
                    .world()
                    .resource::<Track>()
                    .sample(rider.progress, rider.lane);
                rider.motion_velocity = q * Vec3::Z * rider.speed;
                owners.push(
                    app.world_mut()
                        .spawn((
                            rider,
                            Transform::from_translation(p).with_rotation(q),
                            Visibility::Visible,
                            recovery::bike_body(),
                        ))
                        .id(),
                );
            }
            let (p, q) = app.world().resource::<Track>().sample(110.0, 2.0);
            app.world_mut().spawn((
                Traffic {
                    route: 0,
                    progress: 110.,
                    lane: 2.,
                    speed: 0.,
                },
                Transform::from_translation(p).with_rotation(q),
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::Y * 0.95,
                    Quat::IDENTITY,
                    Collider::cuboid(0.95, 0.9, 1.95),
                )]),
            ));
            // Both directions are sealed in this queue-yield control. A separate
            // physical test verifies borrowing an actually open opposite lane.
            let (p, q) = app.world().resource::<Track>().sample(110., -2.);
            app.world_mut().spawn((
                Traffic {
                    route: 0,
                    progress: 110.,
                    lane: -2.,
                    speed: 0.,
                },
                Transform::from_translation(p).with_rotation(q),
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::Y * 0.95,
                    Quat::IDENTITY,
                    Collider::cuboid(0.95, 0.9, 1.95),
                )]),
            ));
            if straight_control {
                // Counterfactual traffic-unaware intent only: the same solid contact,
                // chassis, crash and recovery systems remain enabled.
                app.add_systems(
                    FixedUpdate,
                    (|mut riders: Query<&mut Rider>| {
                        for mut rider in &mut riders {
                            if rider.id != 0 {
                                rider.drive_intent = rr_core::VehicleIntent {
                                    throttle: true,
                                    throttle_amount: 1.0,
                                    ..default()
                                };
                            }
                        }
                    })
                    .after(DriveSet::Complete)
                    .before(crate::vehicle::forces),
                );
            }
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut().resource_mut::<Race>().elapsed = 10.0;
            let mut struck = [false; 4];
            let mut nearest_pair = f32::MAX;
            for _ in 0..600 {
                app.update();
                for (i, owner) in owners.iter().enumerate() {
                    let r = app.world().get::<Rider>(*owner).unwrap();
                    struck[i] |= r.health < 100.0
                        || app.world().get::<Recovery>(*owner).unwrap().stage
                            != RecoveryStage::Riding;
                    for other in &owners[i + 1..] {
                        let a = app.world().get::<Transform>(*owner).unwrap().translation;
                        let b = app.world().get::<Transform>(*other).unwrap().translation;
                        nearest_pair = nearest_pair.min(a.xz().distance(b.xz()));
                    }
                }
            }
            let impacts = struck.iter().filter(|hit| **hit).count();
            println!(
                "AI field straight_control={straight_control} impacted_riders={impacts} minimum_pair_distance={nearest_pair}"
            );
            if !straight_control {
                assert_eq!(impacts, 0);
                assert!(nearest_pair > 2.2);
                for owner in owners {
                    let r = app.world().get::<Rider>(owner).unwrap();
                    assert!(
                        // The dynamic chassis may still creep while its
                        // zero-speed avoidance plan finishes braking.
                        r.progress < 106.0 && r.speed < 2.0,
                        "sealed queue rider {} reached progress={} lane={} speed={} plan={:?}",
                        r.id,
                        r.progress,
                        r.lane,
                        r.speed,
                        r.ai_plan
                    );
                }
            }
            outcomes.push(impacts);
        }
        assert!(
            outcomes[0] > outcomes[1],
            "traffic-unaware control must demonstrate the obstruction"
        );
    }
    #[test]
    fn predictive_ai_yields_to_moving_crossing_cars_and_resumes() {
        for metropolis_mover in [false, true] {
            let mut app = simulation();
            if metropolis_mover {
                app.insert_resource(Track::metropolis().unwrap());
            } else {
                let mut definition = app.world().resource::<Track>().definition.clone();
                for point in &mut definition.control_points {
                    point.half_width = 3.0;
                }
                app.insert_resource(Track::from_definition(definition).unwrap());
            }
            let lane = if metropolis_mover { -2.0 } else { 2.0 };
            app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
            let (p, q) = app.world().resource::<Track>().sample(20.0, lane);
            if metropolis_mover {
                // Local flat physical support isolates the drive adapter; use the real
                // Metropolis path, offsets, markings and crossing mover above it.
                app.world_mut().spawn((
                    RigidBody::Fixed,
                    world::Ground,
                    Collider::cuboid(650., 0.5, 650.),
                    Transform::from_translation(p - Vec3::Y * 0.6),
                ));
            }
            let mut rider = Rider::new(1);
            rider.progress = 20.0;
            rider.lane = lane;
            rider.speed = 20.0;
            rider.motion_velocity = q * Vec3::Z * 20.0;
            let owner = app
                .world_mut()
                .spawn((
                    rider,
                    Transform::from_translation(p).with_rotation(q),
                    Visibility::Visible,
                    recovery::bike_body(),
                ))
                .id();
            let (junction, q) = app.world().resource::<Track>().sample(65.0, 0.0);
            let axis = q * Vec3::NEG_X;
            let rotation = Quat::from_rotation_y(axis.x.atan2(axis.z));
            let center = junction + axis * (lane - 2.1);
            let car = app
                .world_mut()
                .spawn((
                    crate::environment::CrossTraffic,
                    crate::environment::Patrol {
                        center,
                        axis,
                        extent: 70.,
                        speed: 6.,
                        phase: 1.0 - 11.9 / 70.0 - 10.0 * 6.0 / 70.0,
                        one_way: true,
                    },
                    Transform::from_translation(center - axis * 11.9).with_rotation(rotation),
                    Velocity::linear(axis * 6.0),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                    crate::world::Obstacle,
                    ActiveEvents::COLLISION_EVENTS,
                    Ccd::enabled(),
                ))
                .id();
            if metropolis_mover {
                app.world_mut()
                    .entity_mut(car)
                    .insert(crate::world_gen::metropolis::Crossing {
                        distance: -11.9,
                        junction,
                    });
            }
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut().resource_mut::<Race>().elapsed = 10.0;
            let mut braking = false;
            let mut resumed = false;
            let mut minimum = f32::MAX;
            let mut lowest_speed = 20.0_f32;
            for _ in 0..420 {
                app.update();
                let r = app.world().get::<Rider>(owner).unwrap();
                braking |= r.drive_intent.brake_amount > 0.9;
                lowest_speed = lowest_speed.min(r.speed);
                let a = app.world().get::<Transform>(owner).unwrap().translation;
                let b = app.world().get::<Transform>(car).unwrap().translation;
                minimum = minimum.min(a.xz().distance(b.xz()));
                let cleared = (b - junction).dot(axis) > lane + 3.5;
                resumed |=
                    braking && cleared && r.drive_intent.throttle && r.speed > lowest_speed + 3.0;
                assert_eq!(
                    app.world().get::<Recovery>(owner).unwrap().stage,
                    RecoveryStage::Riding,
                    "crossing mover={metropolis_mover} impact at {}",
                    r.progress
                );
                assert_eq!(r.health, 100.0);
            }
            let r = app.world().get::<Rider>(owner).unwrap();
            println!(
                "crossing mover={metropolis_mover} braking={braking} resumed={resumed} lowest_speed={lowest_speed} min_distance={minimum} progress={}",
                r.progress
            );
            assert!(minimum > 2.0 && r.progress > 90.0);
            assert!(!braking || resumed, "braked but did not resume");
        }
    }
    #[test]
    fn predictive_ai_traffic_uses_real_dynamic_braking_and_passing() {
        for (width, car_speed) in [(3.0, 0.0), (3.0, 12.0), (6.5, 0.0)] {
            let mut app = simulation();
            let mut definition = app.world().resource::<Track>().definition.clone();
            for point in &mut definition.control_points {
                point.half_width = width;
            }
            app.insert_resource(Track::from_definition(definition).unwrap());
            app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
            let (p, q) = app.world().resource::<Track>().sample(20.0, 2.0);
            let mut rider = Rider::new(1);
            rider.progress = 20.0;
            rider.lane = 2.0;
            rider.speed = 35.0;
            rider.motion_velocity = q * Vec3::Z * 35.0;
            let owner = app
                .world_mut()
                .spawn((
                    rider,
                    Transform::from_translation(p).with_rotation(q),
                    Visibility::Visible,
                    recovery::bike_body(),
                ))
                .id();
            let (p, q) = app.world().resource::<Track>().sample(110.0, 2.0);
            let car = app
                .world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        progress: 110.0,
                        lane: 2.0,
                        speed: car_speed,
                    },
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                ))
                .id();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut().resource_mut::<Race>().elapsed = 10.0;
            if width < 4. {
                // A sealed opposite lane remains a legitimate yield. Empty
                // opposite road is now separately covered as a safe pass case.
                let (p, q) = app.world().resource::<Track>().sample(110., -2.);
                app.world_mut().spawn((
                    Traffic {
                        route: 0,
                        progress: 110.,
                        lane: -2.,
                        speed: car_speed,
                    },
                    Transform::from_translation(p).with_rotation(q),
                    RigidBody::KinematicPositionBased,
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                ));
            }
            let mut braking = false;
            let mut minimum = f32::MAX;
            for _ in 0..600 {
                app.update();
                let r = app.world().get::<Rider>(owner).unwrap();
                braking |= r.drive_intent.brake_amount > 0.9;
                let a = app.world().get::<Transform>(owner).unwrap().translation;
                let b = app.world().get::<Transform>(car).unwrap().translation;
                minimum = minimum.min(a.xz().distance(b.xz()));
                assert_eq!(
                    app.world().get::<Recovery>(owner).unwrap().stage,
                    RecoveryStage::Riding,
                    "width {width}, speed {car_speed}: crashed at {}",
                    r.progress
                );
                assert_eq!(r.health, 100.0);
            }
            let r = app.world().get::<Rider>(owner).unwrap();
            let c = app.world().get::<Traffic>(car).unwrap();
            println!(
                "AI traffic width={width} car_speed={car_speed} rider_s={} car_s={} rider_speed={} min_distance={minimum} braking={braking}",
                r.progress, c.progress, r.speed
            );
            assert!(minimum > 2.0);
            if width < 4.0 {
                assert!(braking);
                assert!(r.progress < c.progress - 4.0);
                assert!(r.speed < car_speed + 2.0);
            } else {
                assert!(r.progress > c.progress + 10.0, "failed to pass");
            }
        }
    }
    #[test]
    fn crawling_rider_queue_passes_without_a_car_trigger() {
        for car_queue in [false, true] {
            let mut app = simulation();
            let mut definition = app.world().resource::<Track>().definition.clone();
            for point in &mut definition.control_points {
                point.half_width = 6.5;
            }
            app.insert_resource(Track::from_definition(definition).unwrap());
            app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
            // This control requires a sustained outer pass from every follower.
            // A real resident inner barrier makes that route necessary; without
            // it, a safe inner-road pass legitimately satisfies queue draining.
            for station in (15..=220).step_by(5) {
                let (p, q) = app.world().resource::<Track>().sample(station as f32, -1.5);
                app.world_mut().spawn((
                    RigidBody::Fixed,
                    Collider::cuboid(1.25, 1.5, 2.8),
                    Transform::from_translation(p + Vec3::Y * 1.3).with_rotation(q),
                ));
            }
            let mut owners = Vec::new();
            for id in 1..=4 {
                let mut rider = Rider::new(id);
                rider.progress = 25. + id as f32 * 12.;
                rider.lane = 2.;
                rider.speed = 2.;
                // This control isolates ordinary traffic clearance/health from
                // intentional melee alignment/damage. Active encounter-to-race
                // follow-through is covered by the real 20 m combat fixture.
                rider.attack = 1000.;
                rider.combat_mind.defer_combat(1000.);
                let (p, q) = app
                    .world()
                    .resource::<Track>()
                    .sample(rider.progress, rider.lane);
                rider.motion_velocity = q * Vec3::Z * rider.speed;
                owners.push(
                    app.world_mut()
                        .spawn((
                            rider,
                            Transform::from_translation(p).with_rotation(q),
                            Visibility::Visible,
                            recovery::bike_body(),
                        ))
                        .id(),
                );
            }
            let obstruction = if car_queue {
                let (p, q) = app.world().resource::<Track>().sample(95., 2.);
                app.world_mut()
                    .spawn((
                        Traffic {
                            route: 0,
                            progress: 95.,
                            lane: 2.,
                            speed: 2.,
                        },
                        Transform::from_translation(p).with_rotation(q),
                        RigidBody::KinematicPositionBased,
                        Collider::compound(vec![(
                            Vec3::Y * 0.95,
                            Quat::IDENTITY,
                            Collider::cuboid(0.95, 0.9, 1.95),
                        )]),
                    ))
                    .id()
            } else {
                // A real solid slow rider; only its intent is held at walking speed.
                app.add_systems(
                    FixedUpdate,
                    (|mut riders: Query<&mut Rider>| {
                        for mut r in &mut riders {
                            if r.id == 4 {
                                r.drive_intent = rr_core::VehicleIntent {
                                    throttle: r.speed < 2.,
                                    throttle_amount: 0.2,
                                    brake: r.speed > 2.2,
                                    brake_amount: 0.3,
                                    ..default()
                                };
                            }
                        }
                    })
                    .after(DriveSet::Complete)
                    .before(crate::vehicle::forces),
                );
                owners[3]
            };
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut().resource_mut::<Race>().elapsed = 10.;
            let mut nearest = f32::MAX;
            let mut nearest_detail = String::new();
            let mut entry_threshold = 0usize;
            let thresholds = [1.8, 1.4, 1.2, 1.0];
            let mut max_lane = 0_f32;
            let mut streak = [0usize; 4];
            let mut sustained = [0usize; 4];
            let mut nearest_obstruction = f32::MAX;
            for tick in 0..1800 {
                app.update();
                for (i, owner) in owners.iter().enumerate() {
                    let r = app.world().get::<Rider>(*owner).unwrap();
                    max_lane = max_lane.max(r.lane.abs());
                    streak[i] = if r.lane.abs() > 3.5 { streak[i] + 1 } else { 0 };
                    sustained[i] = sustained[i].max(streak[i]);
                    if *owner != obstruction {
                        let a = app.world().get::<Transform>(*owner).unwrap().translation;
                        let b = app
                            .world()
                            .get::<Transform>(obstruction)
                            .unwrap()
                            .translation;
                        nearest_obstruction = nearest_obstruction.min(a.xz().distance(b.xz()));
                    }
                    assert_eq!(
                        r.health, 100.,
                        "car_queue={car_queue} id={} progress={}",
                        r.id, r.progress
                    );
                    assert_eq!(
                        app.world().get::<Recovery>(*owner).unwrap().stage,
                        RecoveryStage::Riding
                    );
                    let bounds =
                        ai_free_bounds(app.world().resource::<Track>(), r.route, r.progress);
                    assert!(
                        r.lane > bounds.0 - 0.5 && r.lane < bounds.1 + 0.5,
                        "car_queue={car_queue} id={} outside usable corridor {} {bounds:?}",
                        r.id,
                        r.lane
                    );
                    for other in &owners[i + 1..] {
                        let a = app.world().get::<Transform>(*owner).unwrap().translation;
                        let b = app.world().get::<Transform>(*other).unwrap().translation;
                        let distance = a.xz().distance(b.xz());
                        if distance < nearest {
                            nearest = distance;
                            let other_rider = app.world().get::<Rider>(*other).unwrap();
                            nearest_detail = format!(
                                "tick={tick} ids={}/{} pos={a:?}/{b:?} v={:?}/{:?} lanes={}/{} targets={:?}/{:?} plans={:?}/{:?} steering={}/{}",
                                r.id,
                                other_rider.id,
                                r.motion_velocity,
                                other_rider.motion_velocity,
                                r.lane,
                                other_rider.lane,
                                r.combat_mind.target_id(),
                                other_rider.combat_mind.target_id(),
                                r.ai_plan,
                                other_rider.ai_plan,
                                r.steering.force,
                                other_rider.steering.force
                            );
                            if entry_threshold < thresholds.len()
                                && distance < thresholds[entry_threshold]
                            {
                                println!(
                                    "crawling entry threshold={} {nearest_detail}",
                                    thresholds[entry_threshold]
                                );
                                entry_threshold += 1;
                            }
                        }
                    }
                }
            }
            let lead = if car_queue {
                app.world().get::<Traffic>(obstruction).unwrap().progress
            } else {
                app.world().get::<Rider>(obstruction).unwrap().progress
            };
            let results: Vec<_> = owners
                .iter()
                .map(|e| {
                    let r = app.world().get::<Rider>(*e).unwrap();
                    (r.id, r.progress, r.speed, r.lane)
                })
                .collect();
            println!(
                "crawling queue car={car_queue} obstruction={lead} nearest={nearest} obstruction_clearance={nearest_obstruction} max_lane={max_lane} sustained_ticks={sustained:?} results={results:?}"
            );
            println!("crawling nearest detail: {nearest_detail}");
            for owner in &owners[..3] {
                let r = app.world().get::<Rider>(*owner).unwrap();
                assert!(
                    r.progress > lead + 8.,
                    "queue did not drain car={car_queue}: {results:?}"
                );
            }
            // A bike is 0.72m wide; its side-by-side distance need not
            // equal the conservative two-metre car clearance fixture.
            assert!(nearest > 1.2 && nearest_obstruction > if car_queue { 2. } else { 1.2 });
            assert!(max_lane > 4.);
            assert!(
                sustained[..3].iter().all(|ticks| *ticks >= 30),
                "no sustained physical pass: {sustained:?}"
            );
        }
    }
    #[test]
    fn only_the_first_three_finishers_trigger_the_podium_pose() {
        let mut race = Race {
            phase: Phase::Racing,
            elapsed: 45.,
            ..default()
        };
        let mut profile = Profile::default();
        for place in 1..=4 {
            let mut rider = Rider::new(place);
            rider.gates.completed_laps = LAPS;
            assert!(finish_rider(
                &mut rider,
                &mut race,
                &mut profile,
                false,
                place,
                false,
                true
            ));
            assert_eq!(rider.podium_finish, place <= 3);
            assert!(!finish_rider(
                &mut rider,
                &mut race,
                &mut profile,
                false,
                place,
                false,
                true
            ));
        }
    }

    #[test]
    fn rival_drives_around_player_braking_to_stop_when_next_lane_is_open() {
        let mut app = simulation();
        let mut definition = app.world().resource::<Track>().definition.clone();
        definition.closed = false;
        definition.checkpoints.last_mut().unwrap().fraction = 1.;
        for (index, point) in definition.control_points.iter_mut().enumerate() {
            point.position = [0., 0.1, index as f32 * 100.];
            point.half_width = 6.5;
        }
        app.insert_resource(Track::from_definition(definition).unwrap());
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
        app.update();
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        let mut rival = Rider::new(2);
        rival.route = 0;
        rival.progress = 24.;
        rival.lane = 1.;
        rival.speed = 45.;
        let rival = app
            .world_mut()
            .spawn((
                rival,
                Transform::default(),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.update();
        for (entity, station, speed) in [(player, 53., 45.), (rival, 24., 45.)] {
            let (point, heading) = app.world().resource::<Track>().sample(station, 1.);
            let motion = heading * Vec3::Z * speed;
            let mut body = app.world_mut().entity_mut(entity);
            body.insert((
                Transform::from_translation(point).with_rotation(heading),
                Velocity::linear(motion),
            ));
            let mut rider = body.get_mut::<Rider>().unwrap();
            rider.progress = station;
            rider.lane = 1.;
            rider.speed = speed;
            rider.motion_velocity = motion;
        }
        {
            let mut race = app.world_mut().resource_mut::<Race>();
            race.phase = Phase::Racing;
            race.elapsed = 12.;
            race.rival_difficulty = rr_core::pursuit::RivalDifficulty::Hard;
        }
        app.update();
        let decision = app.world().get::<Rider>(rival).unwrap().ai_plan.unwrap();
        assert!(
            decision.avoiding && (decision.lane - 1.).abs() > 1.7,
            "{decision:?}"
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyS);
        let mut lateral_clearance = 0.0_f32;
        let mut stopped = false;
        for _ in 0..480 {
            app.update();
            let lead = app.world().get::<Rider>(player).unwrap();
            let follower = app.world().get::<Rider>(rival).unwrap();
            for entity in [player, rival] {
                assert_eq!(
                    app.world().get::<Recovery>(entity).unwrap().stage,
                    RecoveryStage::Riding
                );
            }
            if (lead.progress - follower.progress).abs() < 4. {
                lateral_clearance = lateral_clearance.max((lead.lane - follower.lane).abs());
            }
            if !stopped && lead.speed < 0.5 {
                stopped = true;
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .release(KeyCode::KeyS);
            }
        }
        let lead = app.world().get::<Rider>(player).unwrap();
        let follower = app.world().get::<Rider>(rival).unwrap();
        assert!(
            stopped && lead.speed.abs() < 2.,
            "player did not slow: {}",
            lead.speed
        );
        assert!(
            follower.progress > lead.progress + 12. && follower.speed > 5.,
            "rival followed to a stop: player={}/{} rival={}/{}",
            lead.progress,
            lead.speed,
            follower.progress,
            follower.speed
        );
        assert!(
            lateral_clearance > 1.2,
            "rival passed within {lateral_clearance} m"
        );
    }

    pub(crate) fn simulation() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            crate::content::RoadContentPlugin,
            bevy::state::app::StatesPlugin,
            crate::runtime::RoadLifecyclePlugin,
            crate::runtime::RoadSimulationPlugin,
            crate::actors::ActorPresentationPlugin,
            crate::controls::RoadInputPlugin,
        ))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::sound::Muted>()
        .init_resource::<crate::ui::MenuAction>()
        .insert_resource(Persistence(false))
        .insert_resource(Art {
            props: None,
            models: None,
            cube: Handle::default(),
            sphere: Handle::default(),
            wheel: Handle::default(),
            dark: Handle::default(),
            metal: Handle::default(),
            white: Handle::default(),
            colors: vec![Handle::default(); 15],
            helmets: vec![Handle::default(); 15],
            bike_colors: vec![Handle::default(); 15],
        })
        .add_systems(Last, |mut keys: ResMut<ButtonInput<KeyCode>>| keys.clear());
        app.world_mut().spawn((
            Rider::new(0),
            Transform::default(),
            Visibility::default(),
            recovery::bike_body(),
        ));
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(650.0, 0.5, 650.0),
            world::Ground,
            Transform::from_xyz(0.0, -0.5, 0.0),
        ));
        app.update();
        app
    }
    fn step(app: &mut App, count: usize) {
        for _ in 0..count {
            app.update();
        }
    }
    fn player(app: &mut App) -> &Rider {
        app.world_mut()
            .query::<&Rider>()
            .iter(app.world())
            .find(|r| r.id == 0)
            .unwrap()
    }
    #[test]
    fn exhausted_bike_and_rider_each_end_the_race_and_reset_on_restart() {
        use rr_core::race::WasteCause;
        for cause in [WasteCause::Bike, WasteCause::Rider] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let mut query = app.world_mut().query::<(Entity, &Rider)>();
            let entity = query.iter(app.world()).find(|(_, r)| r.id == 0).unwrap().0;
            let mut rider = app.world_mut().get_mut::<Rider>(entity).unwrap();
            match cause {
                WasteCause::Bike => rider.race_health.damage(100., 0.),
                WasteCause::Rider => rider.race_health.damage(0., 100.),
                WasteCause::River | WasteCause::RecoveryBlocked => unreachable!(),
            }
            step(&mut app, 65);
            let race = app.world().resource::<Race>();
            assert_eq!(race.phase, Phase::Finished);
            assert_eq!(race.player_wasted.map(|(cause, _)| cause), Some(cause));
            assert_eq!(race.earned, 0);
            assert_eq!(player(&mut app).wasted, Some(cause));
            assert_eq!(
                app.world().get::<Recovery>(entity).unwrap().stage,
                RecoveryStage::Falling
            );
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyR);
            step(&mut app, 1);
            let rider = player(&mut app);
            assert_eq!(rider.wasted, None);
            assert_eq!(
                (rider.race_health.bike, rider.race_health.rider),
                (100., 100.)
            );
        }
    }

    #[test]
    fn countdown_throttle_nitro_and_pause() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
        step(&mut app, 220);
        assert!(app.world().resource::<Race>().phase == Phase::Racing);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        step(&mut app, 60);
        assert!(player(&mut app).speed > 9.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        step(&mut app, 60);
        assert_eq!(player(&mut app).nitro, 100.0);
        assert!(!player(&mut app).drive_intent.nitro);
        let progress = player(&mut app).progress;
        let elapsed = app.world().resource::<Race>().elapsed;
        app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
        step(&mut app, 60);
        assert_eq!(player(&mut app).progress, progress);
        assert_eq!(app.world().resource::<Race>().elapsed, elapsed);
    }
    #[test]
    fn crash_spawns_jointed_bodies_then_recovers() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let mut q = app.world_mut().query::<&mut Rider>();
            let mut rider = q.single_mut(app.world_mut()).unwrap();
            rider.health = 0.0;
            rider.speed = 35.0;
        }
        step(&mut app, 1);
        assert!(player(&mut app).crashed > 0.0);
        assert_eq!(
            app.world_mut()
                .query::<&ImpulseJoint>()
                .iter(app.world())
                .count(),
            10
        );
        assert_eq!(
            app.world_mut().query::<&Debris>().iter(app.world()).count(),
            12
        );
        step(&mut app, 120);
        for (t, _) in app
            .world_mut()
            .query::<(&Transform, &Debris)>()
            .iter(app.world())
        {
            assert!(t.translation.is_finite());
            assert!(
                t.translation.y > -0.5,
                "body tunneled below ground: {:?}",
                t.translation
            );
        }
        let mut saw_get_up = false;
        let mut saw_running = false;
        let mut saw_mounting = false;
        for _ in 0..1500 {
            step(&mut app, 1);
            let world = app.world_mut();
            let stage = world.query::<&Recovery>().iter(world).next().unwrap().stage;
            saw_get_up |= stage == RecoveryStage::GettingUp;
            saw_running |= stage == RecoveryStage::Running;
            saw_mounting |= stage == RecoveryStage::Mounting;
            if stage == RecoveryStage::Riding {
                break;
            }
        }
        assert!(
            saw_get_up && saw_running && saw_mounting,
            "recovery skipped a visible stage"
        );
        assert_eq!(player(&mut app).crashed, 0.0);
        assert_eq!(player(&mut app).health, 100.0);
        assert!(player(&mut app).immunity > 0.5);
        assert_eq!(
            app.world_mut().query::<&Debris>().iter(app.world()).count(),
            0
        );
    }
    #[test]
    fn directional_melee_damages_the_target_and_awards_one_takedown() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let mut rival = Rider::new(1);
        rival.lane = -4.0;
        rival.progress = -8.0;
        rival.immunity = 0.0;
        let rival_id = app
            .world_mut()
            .spawn((rival, Transform::default(), Visibility::default()))
            .id();
        for expected in [200.0 / 3.0, 100.0 / 3.0, 0.0] {
            {
                let mut q = app.world_mut().query::<&mut Rider>();
                for mut r in q.iter_mut(app.world_mut()) {
                    r.attack = 0.0;
                    r.progress = -8.0;
                    r.lane = if r.id == 0 { -2.0 } else { -2.97 };
                    r.speed = 0.0;
                }
            }
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyJ);
            keys.press(KeyCode::KeyJ);
            step(&mut app, 15);
            assert!((app.world().get::<Rider>(rival_id).unwrap().health - expected).abs() < 0.001);
            step(&mut app, 20);
        }
        assert!(app.world().get::<Rider>(rival_id).unwrap().crashed > 0.0);
        assert_eq!(app.world().resource::<Race>().takedowns, 1);
    }
    #[test]
    fn traffic_impact_crashes_and_restart_clears_debris() {
        let mut app = simulation();
        for _ in 0..3 {
            app.update();
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyR);
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let mut q = app.world_mut().query::<&mut Rider>();
            q.single_mut(app.world_mut()).unwrap().immunity = 0.0;
        }
        let progress = player(&mut app).progress + 3.5;
        let lane = player(&mut app).lane;
        let (car_position, car_heading) = app.world().resource::<Track>().sample(progress, lane);
        app.world_mut().spawn((
            Traffic {
                route: 0,
                progress,
                lane,
                speed: -13.0,
            },
            Transform::from_translation(car_position)
                .with_rotation(car_heading * Quat::from_rotation_y(std::f32::consts::PI)),
            RigidBody::KinematicPositionBased,
            Collider::compound(vec![(
                Vec3::Y,
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]),
            ActiveEvents::COLLISION_EVENTS,
            ActiveCollisionTypes::all(),
        ));
        step(&mut app, 8);
        assert!(player(&mut app).crashed > 0.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        step(&mut app, 1);
        assert!(app.world().resource::<Race>().phase == Phase::Countdown);
        assert_eq!(player(&mut app).health, 100.0);
        assert_eq!(player(&mut app).speed, 0.0);
        assert_eq!(
            app.world_mut().query::<&Debris>().iter(app.world()).count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query::<&ImpulseJoint>()
                .iter(app.world())
                .count(),
            0
        );
    }
    #[test]
    fn finish_awards_results_once_and_button_starts_next_race() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let finish = app.world().resource::<Track>().length * LAPS as f32;
        {
            let mut q = app.world_mut().query::<&mut Rider>();
            let mut r = q.single_mut(app.world_mut()).unwrap();
            r.progress = finish + 1.0;
            r.gates.completed_laps = LAPS;
        }
        step(&mut app, 1);
        assert!(app.world().resource::<Race>().phase == Phase::Finished);
        assert_eq!(app.world().resource::<Race>().place, 1);
        assert_eq!(app.world().resource::<Profile>().credits, 2000);
        step(&mut app, 5);
        assert_eq!(app.world().resource::<Profile>().races, 1);
        // RoadInputPlugin already wires the menu button before input.
        app.world_mut()
            .spawn((crate::ui::StartButton, bevy::ui::Pressed));
        step(&mut app, 1);
        assert!(app.world().resource::<Race>().phase == Phase::Countdown);
    }
    #[test]
    fn d_moves_right_and_a_moves_left_in_chase_camera_space() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let world = app.world_mut();
            world.query::<&mut Rider>().single_mut(world).unwrap().speed = 10.0;
        }
        let (_, q) = app.world().resource::<Track>().sample(-8.0, -2.0);
        let screen_right = (q * Vec3::Z).cross(Vec3::Y);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        step(&mut app, 12);
        let (d, lane) = {
            let r = player(&mut app);
            (r.progress, r.lane)
        };
        let right = app.world().resource::<Track>().sample(d, lane).0;
        let base = app.world().resource::<Track>().sample(d, -2.0).0;
        assert!((right - base).dot(screen_right) > 0.0, "D moved left");
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyD);
            keys.press(KeyCode::KeyA);
        }
        // Reference steering must unwind existing right force before turning left.
        step(&mut app, 45);
        assert!(
            player(&mut app).steering.force < 0.0,
            "A never countersteered left"
        );
        assert!(
            player(&mut app).lane < lane,
            "A moved right after countersteering"
        );
    }
    #[test]
    fn fast_rear_contact_ragdolls_victim_without_hopping_the_attacker() {
        for finish in [None, Some(4.)] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            {
                let mut q = app.world_mut().query::<&mut Rider>();
                q.single_mut(app.world_mut()).unwrap().speed = 22.0;
            }
            let mut victim = Rider::new(1);
            victim.progress = -6.0;
            victim.lane = -2.0;
            victim.finished = finish;
            let (p, q) = app
                .world()
                .resource::<Track>()
                .sample(victim.progress, victim.lane);
            let victim = app
                .world_mut()
                .spawn((
                    victim,
                    Transform::from_translation(p).with_rotation(q),
                    Visibility::default(),
                    recovery::bike_body(),
                ))
                .id();
            step(&mut app, 2);
            assert_eq!(
                app.world().get::<Recovery>(victim).unwrap().stage,
                RecoveryStage::Falling
            );
            assert_eq!(player(&mut app).hop_velocity, 0.0);
            assert_eq!(player(&mut app).crashed, 0.0);
            assert_eq!(app.world().get::<Rider>(victim).unwrap().finished, finish);
        }
    }

    #[test]
    fn crash_camera_tracks_the_moving_torso_instead_of_the_road_position() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let (p, q) = app.world().resource::<Track>().sample(-8.0, -2.0);
        let camera_entity = app
            .world_mut()
            .spawn((
                ChaseCamera,
                Transform::from_translation(p - q * Vec3::Z * 6.0 + Vec3::Y * 4.0),
                Projection::Perspective(default()),
            ))
            .id();
        app.add_systems(PostUpdate, camera);
        {
            let mut query = app.world_mut().query::<&mut Rider>();
            let mut r = query.single_mut(app.world_mut()).unwrap();
            r.health = 0.0;
            r.speed = 40.0;
        }
        step(&mut app, 60);
        let torso = app
            .world_mut()
            .query::<&Recovery>()
            .single(app.world())
            .unwrap()
            .torso
            .unwrap();
        let torso = app.world().get::<Transform>(torso).unwrap().translation;
        let camera = app
            .world()
            .get::<Transform>(camera_entity)
            .unwrap()
            .translation;
        assert!(torso.with_y(0.0).distance(p.with_y(0.0)) > 10.0);
        assert!(
            camera.with_y(0.0).distance(torso.with_y(0.0)) < 10.0,
            "camera failed to follow torso: {camera:?} vs {torso:?}"
        );
    }
    #[test]
    fn ragdoll_sized_bodies_collide_with_trees_cars_bikes_and_wrecks() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.4, 2.0, 0.4),
            Transform::from_xyz(-20.0, 1.0, 0.0),
            world::Obstacle,
        ));
        app.world_mut().spawn((
            RigidBody::KinematicPositionBased,
            Collider::compound(vec![(
                Vec3::Y,
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]),
            Transform::from_xyz(0.0, 0.0, 0.0),
            ActiveCollisionTypes::all(),
        ));
        app.world_mut()
            .spawn((recovery::bike_body(), Transform::from_xyz(20.0, 0.0, 0.0)));
        let wreck = app
            .world_mut()
            .spawn((
                RigidBody::Dynamic,
                Collider::cuboid(0.4, 0.8, 1.12),
                ColliderMassProperties::Mass(170.0),
                Transform::from_xyz(40.0, 0.85, 0.0),
                Ccd::enabled(),
            ))
            .id();
        let mut projectiles = Vec::new();
        for x in [-20.0, 0.0, 20.0, 40.0] {
            projectiles.push(
                app.world_mut()
                    .spawn((
                        RigidBody::Dynamic,
                        Collider::ball(0.22),
                        ColliderMassProperties::Mass(5.0),
                        Transform::from_xyz(x, 1.0, -5.0),
                        Velocity::linear(Vec3::Z * 25.0),
                        GravityScale(0.0),
                        Ccd::enabled(),
                        Restitution::coefficient(0.4),
                    ))
                    .id(),
            );
        }
        step(&mut app, 90);
        for projectile in projectiles {
            let p = app
                .world()
                .get::<Transform>(projectile)
                .unwrap()
                .translation;
            assert!(p.z < 2.0, "body tunneled through solid at {p:?}");
        }
        assert!(
            app.world().get::<Transform>(wreck).unwrap().translation.z > 0.05,
            "wreck did not react to impact"
        );
    }
    #[test]
    fn biker_can_knock_down_a_recovering_rider_again_without_duplicate_ragdolls() {
        for stage in [RecoveryStage::GettingUp, RecoveryStage::Running] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let owner = app
                .world_mut()
                .query::<(Entity, &Rider)>()
                .iter(app.world())
                .find(|(_, r)| r.id == 0)
                .unwrap()
                .0;
            let (p, q) = app.world().resource::<Track>().sample(-8.0, -2.0);
            let wreck = app
                .world_mut()
                .spawn((
                    RigidBody::Dynamic,
                    Collider::cuboid(0.4, 0.5, 1.1),
                    Transform::from_translation(p + q * Vec3::Z * 25.0 + Vec3::Y),
                    recovery::OwnedBody {
                        owner,
                        kind: recovery::BodyKind::Wreck,
                    },
                    Debris(f32::INFINITY),
                ))
                .id();
            let runner = app
                .world_mut()
                .spawn((
                    RigidBody::KinematicPositionBased,
                    Collider::capsule_y(0.65, 0.28),
                    KinematicCharacterController::default(),
                    Transform::from_translation(p + Vec3::Y * 0.95),
                    recovery::OwnedBody {
                        owner,
                        kind: recovery::BodyKind::Runner,
                    },
                    ActiveEvents::COLLISION_EVENTS,
                    ActiveCollisionTypes::all(),
                    Debris(f32::INFINITY),
                ))
                .id();
            app.world_mut().entity_mut(owner).insert(ColliderDisabled);
            {
                let mut r = app.world_mut().get_mut::<Recovery>(owner).unwrap();
                r.stage = stage;
                r.wreck = Some(wreck);
                r.runner = Some(runner);
            }
            {
                let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
                rider.crashed = 1.0;
                rider.motion_velocity = Vec3::X * 1000.0;
            }
            let mut attacker = Rider::new(1);
            attacker.progress = -9.5;
            attacker.lane = -2.0;
            attacker.speed = 25.0;
            let (p, q) = app
                .world()
                .resource::<Track>()
                .sample(attacker.progress, attacker.lane);
            let attacker = app
                .world_mut()
                .spawn((
                    attacker,
                    Transform::from_translation(p).with_rotation(q),
                    Visibility::default(),
                    recovery::bike_body(),
                ))
                .id();
            step(&mut app, 3);
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Falling
            );
            assert!(app.world().get::<Rider>(attacker).unwrap().hop_velocity > 0.0);
            assert_eq!(app.world().get::<Rider>(attacker).unwrap().crashed, 0.0);
            assert!(app.world().get_entity(runner).is_err());
            let torso = app.world().get::<Recovery>(owner).unwrap().torso.unwrap();
            assert!(
                app.world().get::<Velocity>(torso).unwrap().linear.length() < 100.0,
                "repeat knockdown inherited stale riding velocity"
            );
            step(&mut app, 5);
            let body_count = app
                .world_mut()
                .query::<&recovery::OwnedBody>()
                .iter(app.world())
                .filter(|b| b.owner == owner && b.kind == recovery::BodyKind::Ragdoll)
                .count();
            assert_eq!(body_count, 11);
        }
    }
    #[test]
    fn slow_sideways_steering_cannot_pass_through_a_solid_car() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let world = app.world_mut();
            world.query::<&mut Rider>().single_mut(world).unwrap().speed = 6.0;
        }
        let (p, q) = app.world().resource::<Track>().sample(-8.0, -0.5);
        app.world_mut().spawn((
            Traffic {
                route: 0,
                progress: -8.0,
                lane: -0.5,
                speed: 0.0,
            },
            Transform::from_translation(p).with_rotation(q),
            RigidBody::KinematicPositionBased,
            Collider::compound(vec![(
                Vec3::Y,
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]),
            ActiveCollisionTypes::all(),
            ActiveEvents::COLLISION_EVENTS,
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        step(&mut app, 60);
        let rider = player(&mut app);
        assert_eq!(rider.crashed, 0., "a slow scrape must stay mounted");
        assert!(
            rider.lane < -1.6,
            "bike passed through a solid car during a slow scrape: lane {}",
            rider.lane
        );
    }
    #[test]
    fn legacy_profile_is_upgraded_without_losing_progress() {
        let legacy = br#"{"races":5,"wins":2,"credits":1750,"best_seconds":65.25}"#;
        let profile = Profile::decode(legacy).unwrap();
        assert_eq!(profile.schema_version, 1);
        assert_eq!(profile.credits, 1750);
        let roundtrip = Profile::decode(&serde_json::to_vec(&profile).unwrap()).unwrap();
        assert_eq!(roundtrip.best_seconds, Some(65.25));
        assert!(
            Profile::decode(
                br#"{"schema_version":99,"races":5,"wins":2,"credits":1750,"best_seconds":null}"#
            )
            .is_err()
        );
        assert!(Profile::decode(b"{broken").is_err());
    }
    #[test]
    fn fixed_simulation_matches_at_30_60_and_120_render_fps() {
        let mut runs = Vec::new();
        for fps in [30u64, 60, 120] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyW);
            let frames = fps * 2;
            let nanos = 120 * app.world().resource::<Time<Fixed>>().timestep().as_nanos() as u64;
            for i in 0..frames {
                let dt = nanos / frames + u64::from(i < nanos % frames);
                app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                    std::time::Duration::from_nanos(dt),
                ));
                app.update();
            }
            let r = player(&mut app);
            let pose = (r.progress, r.lane, r.speed);
            let ticks = app
                .world()
                .resource::<crate::runtime::SimulationClock>()
                .ticks;
            assert_eq!(ticks, 120, "wrong fixed ticks at {fps} FPS");
            runs.push(pose);
        }
        for run in &runs[1..] {
            assert!((run.0 - runs[0].0).abs() < 0.001);
            assert!((run.1 - runs[0].1).abs() < 0.001);
            assert!((run.2 - runs[0].2).abs() < 0.001);
        }
    }
    #[test]
    fn attack_press_survives_a_render_frame_without_a_fixed_tick() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(1),
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyJ);
        step(&mut app, 1);
        assert_eq!(player(&mut app).attack, 0.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyJ);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(20),
        ));
        step(&mut app, 1);
        assert!(player(&mut app).attack > 0.6);
        assert_eq!(
            app.world_mut()
                .resource_mut::<Controls>()
                .buffer
                .take_attack(),
            None
        );
    }
    #[test]
    fn one_hundred_pause_resume_crash_reset_cycles_do_not_leak_state() {
        let mut app = simulation();
        let mut stable_count = None;
        for _ in 0..100 {
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            {
                let mut q = app.world_mut().query::<&mut Rider>();
                q.single_mut(app.world_mut()).unwrap().health = 0.0;
            }
            step(&mut app, 1);
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release(KeyCode::Escape);
                keys.press(KeyCode::Escape);
            }
            step(&mut app, 1);
            assert_eq!(app.world().resource::<Race>().phase, Phase::Paused);
            let snapshot: Vec<_> = app
                .world_mut()
                .query::<(Entity, &Transform, &Debris)>()
                .iter(app.world())
                .map(|(e, t, _)| (e, t.translation))
                .collect();
            step(&mut app, 3);
            for (e, p) in snapshot {
                assert_eq!(app.world().get::<Transform>(e).unwrap().translation, p);
            }
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release(KeyCode::Escape);
                keys.press(KeyCode::Escape);
            }
            step(&mut app, 1);
            assert_eq!(app.world().resource::<Race>().phase, Phase::Racing);
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release(KeyCode::KeyR);
                keys.press(KeyCode::KeyR);
            }
            step(&mut app, 1);
            assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
            assert_eq!(
                app.world_mut().query::<&Debris>().iter(app.world()).count(),
                0
            );
            assert_eq!(
                app.world_mut()
                    .query::<&ImpulseJoint>()
                    .iter(app.world())
                    .count(),
                0
            );
            assert_eq!(
                app.world_mut()
                    .query::<&ColliderDisabled>()
                    .iter(app.world())
                    .count(),
                0
            );
            let count = app.world().entities().count_spawned();
            if let Some(expected) = stable_count {
                assert_eq!(count, expected, "reset leaked entities");
            } else {
                stable_count = Some(count);
            }
        }
    }
    #[test]
    fn lifecycle_visits_loading_menu_race_and_results() {
        use crate::runtime::{AppScreen, RoadLifecyclePlugin};
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            crate::content::RoadContentPlugin,
            RoadLifecyclePlugin,
        ))
        .init_resource::<Race>();
        assert_eq!(
            *app.world().resource::<State<AppScreen>>().get(),
            AppScreen::Boot
        );
        step(&mut app, 1);
        assert_eq!(
            *app.world().resource::<State<AppScreen>>().get(),
            AppScreen::Loading
        );
        step(&mut app, 1);
        assert_eq!(
            *app.world().resource::<State<AppScreen>>().get(),
            AppScreen::MainMenu
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
        step(&mut app, 2);
        assert_eq!(
            *app.world().resource::<State<AppScreen>>().get(),
            AppScreen::Race
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Finished;
        step(&mut app, 2);
        assert_eq!(
            *app.world().resource::<State<AppScreen>>().get(),
            AppScreen::Results
        );
    }
    #[test]
    fn corrupt_and_future_profile_files_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!(
            "roaddash-save-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("profile.json");
        for original in [
            b"{broken".as_slice(),
            br#"{"schema_version":99,"races":5,"wins":2,"credits":1750,"best_seconds":null}"#
                .as_slice(),
        ] {
            std::fs::write(&file, original).unwrap();
            let mut profile = Profile::load_at(&file);
            profile.credits = 99999;
            profile.save_at(&file);
            assert_eq!(std::fs::read(&file).unwrap(), original);
        }
        std::fs::write(
            &file,
            br#"{"races":5,"wins":2,"credits":1750,"best_seconds":65.25}"#,
        )
        .unwrap();
        let profile = Profile::load_at(&file);
        profile.save_at(&file);
        assert_eq!(Profile::load_at(&file).credits, 1750);
        assert!(!file.with_extension("tmp").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn crash_separates_rider_and_preserves_momentum_without_an_upward_boost() {
        #[derive(Resource, Default)]
        struct Snapshot(Vec<(recovery::BodyKind, Vec3, Vec3)>);
        for momentum in [Vec3::ZERO, Vec3::new(8.0, -3.0, 31.0)] {
            let mut app = simulation();
            app.init_resource::<Snapshot>().add_systems(
                FixedUpdate,
                (|mut snapshot: ResMut<Snapshot>,
                  bodies: Query<(&recovery::OwnedBody, &Velocity, &Transform)>| {
                    if snapshot.0.is_empty() {
                        snapshot.0.extend(
                            bodies
                                .iter()
                                .map(|(body, v, t)| (body.kind, v.linear, t.translation)),
                        );
                    }
                })
                .after(crate::runtime::SimSet::Gameplay)
                .before(PhysicsSet::SyncBackend),
            );
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            {
                let mut query = app.world_mut().query::<&mut Rider>();
                let mut rider = query.single_mut(app.world_mut()).unwrap();
                rider.speed = 35.0;
                rider.motion_velocity = momentum;
                rider.health = 0.0;
            }
            step(&mut app, 1);
            let samples = &app.world().resource::<Snapshot>().0;
            assert_eq!(samples.len(), 12);
            let wreck = samples
                .iter()
                .find(|s| s.0 == recovery::BodyKind::Wreck)
                .unwrap();
            if momentum == Vec3::ZERO {
                assert!(wreck.1.length() > 34.0, "forward momentum was scaled away");
            } else {
                assert!(
                    wreck.1.distance(momentum) < 0.001,
                    "measured momentum was changed"
                );
            }
            for (_, velocity, _) in samples {
                assert!(
                    (velocity.y - momentum.y).abs() < 0.001,
                    "artificial upward velocity {velocity:?}"
                );
                assert!(velocity.distance(wreck.1) < 0.001);
            }
            let torso = samples
                .iter()
                .find(|s| s.0 == recovery::BodyKind::Ragdoll)
                .unwrap();
            assert!(
                torso.2.with_y(0.0).distance(wreck.2.with_y(0.0)) > 1.0,
                "rider stayed on the seat"
            );
            let (owner, recovery) = app
                .world_mut()
                .query::<(Entity, &Recovery)>()
                .iter(app.world())
                .next()
                .unwrap();
            assert_eq!(
                *app.world().get::<Visibility>(owner).unwrap(),
                Visibility::Hidden
            );
            let wreck = recovery.wreck.unwrap();
            let mut descendants = vec![wreck];
            while let Some(e) = descendants.pop() {
                assert!(
                    app.world().get::<world::SeatedRiderVisual>(e).is_none(),
                    "wreck still has a seated rider"
                );
                if let Some(children) = app.world().get::<Children>(e) {
                    descendants.extend(children.iter());
                }
            }
        }
    }
    #[test]
    fn remount_reaches_a_fallen_bike_in_sideways_upside_down_and_vertical_poses() {
        for rotation in [
            Quat::IDENTITY,
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
            Quat::from_rotation_z(std::f32::consts::PI),
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        ] {
            for side in [-1.0, 1.0] {
                let mut app = simulation();
                app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
                let owner = app
                    .world_mut()
                    .query::<(Entity, &Rider)>()
                    .iter(app.world())
                    .find(|(_, r)| r.id == 0)
                    .unwrap()
                    .0;
                let (p, yaw) = app.world().resource::<Track>().sample(-8.0, -2.0);
                let q = yaw * rotation;
                let extent = (q * Vec3::X * 0.38).y.abs()
                    + (q * Vec3::Y * 0.8).y.abs()
                    + (q * Vec3::Z * 1.12).y.abs();
                let height = extent - (q * Vec3::Y * 0.85).y + 0.02;
                let wreck_pose = Transform::from_translation(p.with_y(height)).with_rotation(q);
                let center = wreck_pose.translation + q * Vec3::Y * 0.85;
                let wreck = app
                    .world_mut()
                    .spawn((
                        RigidBody::Fixed,
                        Collider::compound(vec![(
                            Vec3::Y * 0.85,
                            Quat::IDENTITY,
                            Collider::cuboid(0.38, 0.8, 1.12),
                        )]),
                        wreck_pose,
                        recovery::OwnedBody {
                            owner,
                            kind: recovery::BodyKind::Wreck,
                        },
                        Debris(f32::INFINITY),
                    ))
                    .id();
                let runner = app
                    .world_mut()
                    .spawn((
                        RigidBody::KinematicPositionBased,
                        Collider::capsule_y(0.65, 0.28),
                        KinematicCharacterController {
                            apply_impulse_to_dynamic_bodies: false,
                            ..default()
                        },
                        Transform::from_translation(
                            (center + yaw * Vec3::X * side * 4.0).with_y(0.97),
                        ),
                        recovery::OwnedBody {
                            owner,
                            kind: recovery::BodyKind::Runner,
                        },
                        Debris(f32::INFINITY),
                    ))
                    .id();
                app.world_mut().entity_mut(owner).insert(ColliderDisabled);
                {
                    let mut state = app.world_mut().get_mut::<Recovery>(owner).unwrap();
                    state.stage = RecoveryStage::Running;
                    state.wreck = Some(wreck);
                    state.runner = Some(runner);
                }
                app.world_mut().get_mut::<Rider>(owner).unwrap().crashed = 1.0;
                for _ in 0..480 {
                    step(&mut app, 1);
                    if app.world().get::<Recovery>(owner).unwrap().stage == RecoveryStage::Riding {
                        break;
                    }
                }
                assert_eq!(
                    app.world().get::<Recovery>(owner).unwrap().stage,
                    RecoveryStage::Riding,
                    "unreachable remount for {rotation:?} side {side}"
                );
                assert!(app.world().get_entity(wreck).is_err());
                assert!(app.world().get_entity(runner).is_err());
            }
        }
    }
    #[test]
    fn releasing_or_exhausting_boost_decelerates_instead_of_clamping_speed() {
        for exhausted in [false, true] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            {
                let mut q = app.world_mut().query::<&mut Rider>();
                let mut r = q.single_mut(app.world_mut()).unwrap();
                r.speed = 75.0;
                r.nitro = if exhausted { 0.0 } else { 50.0 };
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyW);
            if exhausted {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::ShiftLeft);
            }
            step(&mut app, 1);
            let speed = player(&mut app).speed;
            assert!(speed > 74.0 && speed < 75.0, "instant speed clamp: {speed}");
        }
    }
    #[test]
    fn grass_allows_forward_driving_without_damage_and_ai_returns_to_the_road() {
        for (id, lane) in [(0, 18.0), (1, 18.0), (3, -22.0), (5, 12.0)] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let (p, q) = app.world().resource::<Track>().sample(300.0, lane);
            {
                let mut query = app.world_mut().query::<(&mut Rider, &mut Transform)>();
                let (mut r, mut t) = query.single_mut(app.world_mut()).unwrap();
                r.id = id;
                r.progress = 300.0;
                r.lane = lane;
                r.immunity = 0.0;
                *t = Transform::from_translation(p).with_rotation(q);
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyW);
            step(&mut app, 600);
            let r = app
                .world_mut()
                .query::<&Rider>()
                .single(app.world())
                .unwrap();
            assert!(
                r.progress > 380.0,
                "grass stopped rider {id}: {}",
                r.progress
            );
            assert_eq!(r.health, 100.0);
            assert_eq!(r.crashed, 0.0);
            if id != 0 {
                assert!(r.lane.abs() < 6.5, "AI stayed in grass: {}", r.lane);
            }
        }
    }
    #[test]
    fn a_crashed_bike_slides_down_a_solid_slope() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let mut q = app.world_mut().query::<&mut Rider>();
            q.single_mut(app.world_mut()).unwrap().health = 0.0;
        }
        step(&mut app, 1);
        let wreck = app
            .world_mut()
            .query::<&Recovery>()
            .single(app.world())
            .unwrap()
            .wreck
            .unwrap();
        let tilt = Quat::from_rotation_z(30.0_f32.to_radians());
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(20.0, 0.3, 10.0),
            Transform::from_xyz(0.0, 10.0, 0.0).with_rotation(tilt),
            Friction::coefficient(0.9),
        ));
        // This test deliberately teleports the wreck up ten metres to isolate
        // slope friction; discard the old crash's ground-level energy envelope.
        app.world_mut()
            .entity_mut(wreck)
            .remove::<recovery::CrashEnvelope>();
        app.world_mut().entity_mut(wreck).insert((
            Transform::from_translation(Vec3::new(0.0, 10.5, 0.0)).with_rotation(tilt),
            Velocity::zero(),
        ));
        step(&mut app, 120);
        let p = app.world().get::<Transform>(wreck).unwrap().translation;
        assert!(p.x < -1.0 && p.y < 9.5, "wreck stuck on slope: {p:?}");
    }
    #[test]
    fn one_hundred_high_speed_drops_keep_joint_anchors_and_hinge_axes_stable() {
        let mut app = simulation();
        for cycle in 0..100 {
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            {
                let mut q = app.world_mut().query::<&mut Rider>();
                let mut r = q.single_mut(app.world_mut()).unwrap();
                r.health = 0.0;
                r.speed = 45.0;
            }
            step(&mut app, 61);
            let world = app.world_mut();
            for (t, v) in world.query::<(&Transform, &Velocity)>().iter(world) {
                assert!(
                    t.translation.is_finite() && t.rotation.is_finite() && v.linear.is_finite()
                );
                assert!(t.translation.y > -0.5, "terrain clipping in drop {cycle}");
            }
            for (t, j) in world.query::<(&Transform, &ImpulseJoint)>().iter(world) {
                let parent = world.get::<Transform>(j.parent).unwrap();
                let data: &GenericJoint = j.data.as_ref();
                assert!(
                    (parent.translation + parent.rotation * data.local_anchor1())
                        .distance(t.translation + t.rotation * data.local_anchor2())
                        < 0.3,
                    "joint separated in drop {cycle}"
                );
                if data
                    .locked_axes()
                    .contains(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
                {
                    assert!(
                        (parent.rotation * Vec3::X).dot(t.rotation * Vec3::X) > 0.95,
                        "hinge twisted in drop {cycle}"
                    );
                }
            }
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release(KeyCode::KeyR);
                keys.press(KeyCode::KeyR);
            }
            step(&mut app, 1);
        }
    }
    #[test]
    fn point_to_point_driving_crosses_timing_lines_and_awards_one_result() {
        let mut app = simulation();
        app.insert_resource(
            Track::from_json(include_str!("../content/tracks/valley.json")).unwrap(),
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let (p, q) = app.world().resource::<Track>().sample(-8.0, -2.0);
        {
            let mut query = app
                .world_mut()
                .query_filtered::<&mut Transform, With<Rider>>();
            *query.single_mut(app.world_mut()).unwrap() =
                Transform::from_translation(p).with_rotation(q);
        }
        // This is a timing/controller fixture, not a terrain/traffic scene. The
        // shared simulation's original 650m floor covered only the middle of
        // this long course; resident-support admission correctly stops at its
        // edge. Keep the same flat Ground and depth, with XZ support for the
        // complete selected track, grid and its authored 1km finish run-out.
        let (bounds, failed_site) = {
            let track = app.world().resource::<Track>();
            (
                track
                    .points
                    .iter()
                    .fold(track.bounds, |(lo, hi), p| (lo.min(*p), hi.max(*p))),
                track.sample(3991.0945, 0.37950945).0,
            )
        };
        assert!(
            failed_site.z.abs() > 650.,
            "actual prior failure sample {failed_site:?}"
        );
        let (owner, ground) = {
            let w = app.world_mut();
            (
                w.query_filtered::<Entity, With<Rider>>().single(w).unwrap(),
                w.query_filtered::<Entity, With<world::Ground>>()
                    .single(w)
                    .unwrap(),
            )
        };
        let collider = app.world().get::<Collider>(ground).unwrap();
        assert_eq!(
            collider.raw.as_cuboid().unwrap().half_extents,
            Vec3::new(650., 0.5, 650.)
        );
        let body_bounds = app
            .world()
            .get::<Collider>(owner)
            .unwrap()
            .raw
            .compute_local_aabb();
        let body_radius = body_bounds.mins.abs().max(body_bounds.maxs.abs()).length();
        let half_z = bounds.0.z.abs().max(bounds.1.z.abs()).max(p.z.abs()) + body_radius;
        assert!(bounds.0.x.abs().max(bounds.1.x.abs()) + body_radius < 650.);
        *app.world_mut().get_mut::<Collider>(ground).unwrap() = Collider::cuboid(650., 0.5, half_z);
        eprintln!(
            "TIMING_FIXTURE_ACTUAL_GROUND prior_half_z=650 prior_failure_sample={failed_site:?} selected_bounds={bounds:?} body_radius={body_radius} complete_half_z={half_z}"
        );
        assert!(
            app.world()
                .resource::<Track>()
                .points
                .iter()
                .all(|point| point.z.abs() + body_radius <= half_z)
        );
        // Follow the centerline through the real fixed controller without any
        // progress/finish teleport. Geometry/traffic are separate collision tests.
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
        let mut saw_runout = false;
        for _ in 0..10000 {
            let (d, lane, speed) = {
                let r = player(&mut app);
                (r.progress, r.lane, r.speed)
            };
            let curve = app.world().resource::<Track>().curvature(d);
            let steer = ((-lane * 2.0 - curve * speed * speed * 0.10) / (1.8 + speed * 0.108))
                .clamp(-1.0, 1.0);
            app.world_mut().resource_mut::<Controls>().buffer.held = rr_core::VehicleIntent {
                throttle: true,
                steer,
                ..default()
            };
            app.world_mut().run_schedule(FixedUpdate);
            if app
                .world()
                .resource::<Race>()
                .player_finish_runout
                .is_some()
            {
                saw_runout |= player(&mut app).speed > 2.;
            }
            if app.world().resource::<Race>().phase == Phase::Finished {
                break;
            }
        }
        let r = player(&mut app);
        let details = format!(
            "progress {} lane {} speed {} gates {:?}",
            r.progress, r.lane, r.speed, r.gates
        );
        assert_eq!(
            app.world().resource::<Race>().phase,
            Phase::Finished,
            "{details}"
        );
        assert!(saw_runout);
        assert!(player(&mut app).speed <= 0.5);
        assert_eq!(player(&mut app).gates.completed_laps, 1);
        assert_eq!(app.world().resource::<Profile>().races, 1);
        for _ in 0..60 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert_eq!(app.world().resource::<Profile>().races, 1);
    }
    #[test]
    fn offline_base_suit_swaps_grid_and_palettes_on_retry() {
        use crate::models::gear::Suit;
        let mut app = simulation();
        step(&mut app, 3);
        app.insert_resource(Track::metropolis().unwrap());
        app.world_mut().spawn((Rider::new(8), Transform::IDENTITY));
        for (suit, expected) in [
            (Suit::Axle, [(0, 8), (8, 0)]),
            (Suit::Player, [(0, 0), (8, 8)]),
        ] {
            app.world_mut()
                .resource_mut::<crate::settings::Preferences>()
                .file
                .gear
                .suit = suit;
            app.world_mut().resource_mut::<Race>().phase = Phase::Finished;
            app.world_mut().resource_mut::<crate::ui::MenuAction>().0 = true;
            step(&mut app, 1);
            assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
            let world = app.world_mut();
            let mut riders = world.query::<&Rider>();
            let track = world.resource::<Track>();
            for (controller, slot) in expected {
                let rider = riders
                    .iter(world)
                    .find(|rider| rider.id == controller)
                    .unwrap();
                let spawn = &track.definition.spawns[slot];
                assert_eq!(rider.roster_slot, slot);
                assert_eq!(rider.palette_index, slot);
                assert_eq!(rider.progress, track.grid_station(spawn.distance));
                assert_eq!(rider.lane, spawn.lane);
            }
        }
    }
    #[test]
    fn metropolis_retry_restores_shifted_grid_and_clears_finish_credit() {
        let mut app = simulation();
        // A retry is an in-game action; Boot/Loading intentionally suppress input.
        step(&mut app, 3);
        assert!(!matches!(
            app.world()
                .resource::<State<crate::runtime::AppScreen>>()
                .get(),
            crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
        ));
        app.insert_resource(Track::metropolis().unwrap());
        app.world_mut().resource_mut::<Race>().phase = Phase::Finished;
        {
            let mut q = app.world_mut().query::<&mut Rider>();
            let mut r = q.single_mut(app.world_mut()).unwrap();
            r.progress = 11500.;
            r.gates.completed_laps = 1;
            r.finished = Some(100.);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        step(&mut app, 1);
        assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
        let r = player(&mut app);
        assert_eq!(r.progress, 212.);
        assert_eq!(r.finished, None);
        assert_eq!(r.gates.next, 1);
        assert_eq!(r.gates.completed_laps, 0);
    }
    #[test]
    fn missing_the_start_stops_at_the_open_finish_without_payout_and_retry_resets_timing() {
        let mut app = simulation();
        let track = Track::from_json(include_str!("../content/tracks/valley.json")).unwrap();
        let finish = track.race_interval().finish;
        let (p, q) = track.sample(finish - 4.0, 0.0);
        app.insert_resource(track);
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        {
            let mut query = app.world_mut().query::<(&mut Rider, &mut Transform)>();
            let (mut r, mut t) = query.single_mut(app.world_mut()).unwrap();
            r.progress = finish - 4.0;
            r.lane = 0.0;
            r.speed = 20.0;
            *t = Transform::from_translation(p).with_rotation(q);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        step(&mut app, 120);
        assert_eq!(player(&mut app).progress, finish);
        assert_eq!(player(&mut app).finished, None);
        assert_eq!(app.world().resource::<Profile>().races, 0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        step(&mut app, 1);
        assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
        assert_eq!(player(&mut app).gates.next, 1);
        assert_eq!(player(&mut app).gates.completed_laps, 0);
    }
    #[test]
    fn original_contact_mode_applies_distinct_rider_and_wreck_results_then_recovers() {
        use crate::original_crash::{self as original, OriginalCrashes};
        for depleted in [false, true] {
            let mut app = simulation();
            app.insert_resource(OriginalCrashes(true));
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let (origin, frame) = app.world().resource::<Track>().sample(10.0, -2.0);
            let owner = app
                .world_mut()
                .query_filtered::<Entity, With<Rider>>()
                .single(app.world())
                .unwrap();
            let incoming = frame * Vec3::Z * (120.0 / 3.6);
            let other_velocity = frame * Vec3::Z * (-40.0 / 3.6);
            let car_origin = origin + frame * Vec3::Z * 2.0;
            let car = app
                .world_mut()
                .spawn((
                    Traffic {
                        route: 0,
                        speed: 40.0 / 3.6,
                        progress: 10.0,
                        lane: -2.0,
                    },
                    Transform::from_translation(car_origin)
                        .with_rotation(frame * Quat::from_rotation_y(std::f32::consts::PI)),
                ))
                .id();
            let condition = {
                let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
                rider.progress = 10.0;
                rider.lane = -2.0;
                rider.speed = 120.0 / 3.6;
                rider.motion_velocity = incoming;
                rider.immunity = 0.0;
                if depleted {
                    rider.original_condition.stamina = 1;
                }
                rider.original_condition
            };
            *app.world_mut().get_mut::<Transform>(owner).unwrap() =
                Transform::from_translation(origin).with_rotation(frame);
            if let Some(mut bike) = app.world_mut().get_mut::<crate::vehicle::BikeState>(owner) {
                bike.impact_velocity = incoming;
            }
            let (expected, reference_frame) = original::plan(
                incoming,
                other_velocity,
                frame,
                car_origin - origin,
                true,
                condition,
            );
            app.world_mut()
                .resource_mut::<Messages<recovery::SweptContact>>()
                .write(recovery::SweptContact(owner, car));
            use bevy::ecs::system::RunSystemOnce;
            app.world_mut().run_system_once(recovery::impacts).unwrap();
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Falling
            );
            let wreck = app.world().get::<Recovery>(owner).unwrap().wreck.unwrap();
            assert!(
                app.world()
                    .get::<Velocity>(wreck)
                    .unwrap()
                    .linear
                    .distance(original::velocity(expected.bike, reference_frame))
                    < 0.002
            );
            let state = app.world().get::<Recovery>(owner).unwrap();
            assert_eq!(state.parts.len(), 11, "physical rig changed");
            for part in &state.parts {
                assert!(
                    app.world()
                        .get::<Velocity>(*part)
                        .unwrap()
                        .linear
                        .distance(original::velocity(expected.rider.unwrap(), reference_frame))
                        < 0.002
                );
            }
            app.world_mut().despawn(car);
            for _ in 0..1800 {
                step(&mut app, 1);
                if app.world().get::<Recovery>(owner).unwrap().stage == RecoveryStage::Riding {
                    break;
                }
            }
            let state = app.world().get::<Recovery>(owner).unwrap();
            let runner_pose = state
                .runner
                .and_then(|e| app.world().get::<Transform>(e).map(|t| t.translation));
            let wreck_pose = state
                .wreck
                .and_then(|e| app.world().get::<Transform>(e).map(|t| t.translation));
            let wreck_speed = state
                .wreck
                .and_then(|e| app.world().get::<Velocity>(e).map(|v| v.linear.length()));
            let movement = state.runner.and_then(|e| {
                app.world()
                    .get::<KinematicCharacterControllerOutput>(e)
                    .map(|output| {
                        (
                            output.desired_translation,
                            output.effective_translation,
                            output.grounded,
                            output
                                .collisions
                                .iter()
                                .map(|c| {
                                    let entity = c.entity;
                                    (
                                        entity,
                                        app.world().get::<world::Ground>(entity).is_some(),
                                        app.world().get::<recovery::OwnedBody>(entity).map(|o| {
                                            (
                                                o.kind == recovery::BodyKind::Ragdoll,
                                                o.owner == owner,
                                            )
                                        }),
                                        app.world().get::<Transform>(entity).map(|t| t.translation),
                                    )
                                })
                                .collect::<Vec<_>>(),
                        )
                    })
            });
            let requested = state.runner.and_then(|e| {
                app.world()
                    .get::<KinematicCharacterController>(e)
                    .and_then(|c| c.translation)
            });
            assert!(
                state.stage == RecoveryStage::Riding,
                "depleted={depleted} stage={:?} elapsed={} runner={runner_pose:?} wreck={wreck_pose:?} speed={wreck_speed:?} path_len={} goal={:?} stationary={} walk_distance={} progress={} movement={movement:?} requested={requested:?}",
                state.stage,
                state.elapsed,
                state.walk_path.len(),
                state.walk_goal,
                state.walk_watch.stationary_seconds(),
                state.walk_distance,
                app.world().get::<Rider>(owner).unwrap().progress,
            );
            assert_eq!(
                app.world().get::<Rider>(owner).unwrap().original_condition,
                original::initial_condition()
            );
        }
    }

    #[test]
    fn matched_speed_contacts_and_small_side_taps_do_not_cause_wipeouts() {
        for (side, relative) in [(false, 0.0), (false, 3.0), (true, 1.5)] {
            let mut app = simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let (p, q) = app.world().resource::<Track>().sample(10.0, -2.0);
            let owner = app
                .world_mut()
                .query_filtered::<Entity, With<Rider>>()
                .single(app.world())
                .unwrap();
            let other = app
                .world_mut()
                .spawn((
                    Rider::new(1),
                    Recovery::default(),
                    Transform::from_translation(
                        p + q * if side { Vec3::X * 0.7 } else { Vec3::Z * 2.0 },
                    ),
                    Visibility::default(),
                ))
                .id();
            {
                let world = app.world_mut();
                let mut r = world.get_mut::<Rider>(owner).unwrap();
                r.speed = 25.0;
                r.motion_velocity = q
                    * (Vec3::Z * (25.0 + if side { 0.0 } else { relative })
                        + Vec3::X * if side { relative } else { 0.0 });
            }
            app.world_mut()
                .get_mut::<Transform>(owner)
                .unwrap()
                .translation = p;
            app.world_mut()
                .get_mut::<Rider>(other)
                .unwrap()
                .motion_velocity = q * Vec3::Z * 25.0;
            app.world_mut()
                .resource_mut::<Messages<recovery::SweptContact>>()
                .write(recovery::SweptContact(owner, other));
            app.world_mut().run_schedule(FixedUpdate);
            assert_eq!(
                app.world().get::<Recovery>(owner).unwrap().stage,
                RecoveryStage::Riding
            );
            assert_eq!(
                app.world().get::<Recovery>(other).unwrap().stage,
                RecoveryStage::Riding
            );
        }
    }
    #[test]
    fn crowded_grid_has_no_immediate_combat_knockout() {
        let mut app = simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        for id in 1..8 {
            let r = Rider::new(id);
            let (p, q) = app.world().resource::<Track>().sample(r.progress, r.lane);
            app.world_mut().spawn((
                r,
                Transform::from_translation(p).with_rotation(q),
                Visibility::default(),
                recovery::bike_body(),
            ));
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        step(&mut app, 120);
        assert!(
            app.world_mut()
                .query::<&Recovery>()
                .iter(app.world())
                .all(|r| r.stage == RecoveryStage::Riding)
        );
    }
    #[test]
    fn hills_heavy_traffic_follows_full_trailer_bounds_and_resets_after_pause() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = simulation();
        app.insert_resource(Track::hills().unwrap());
        let ids = app
            .world_mut()
            .run_system_once(|mut commands: Commands, art: Res<Art>, track: Res<Track>| {
                [
                    (crate::heavy_traffic::Kind::Semi, 6000., 12., 24),
                    (crate::heavy_traffic::Kind::Tractor, 6025., 6., 32),
                ]
                .map(|(kind, progress, speed, index)| {
                    let (p, q) = track.street_sample(0, progress, 3.1);
                    let entity = commands
                        .spawn((
                            Traffic {
                                route: 0,
                                progress,
                                lane: 3.1,
                                speed,
                            },
                            TrafficYield {
                                start_progress: Some(progress),
                                ..default()
                            },
                            Transform::from_translation(p).with_rotation(q),
                            Visibility::default(),
                            RigidBody::KinematicPositionBased,
                        ))
                        .id();
                    crate::heavy_traffic::spawn(&mut commands, &art, entity, kind, index);
                    entity
                })
            })
            .unwrap();
        // Preserve this following/pause fixture by making the opposing lane
        // legitimately unavailable; unobstructed overtakes have separate tests.
        let (p, q) = app
            .world()
            .resource::<Track>()
            .street_sample(0, 6150., -3.1);
        app.world_mut().spawn((
            Traffic {
                route: 0,
                progress: 6150.,
                lane: -3.1,
                speed: -18.,
            },
            TrafficYield {
                cruise: Some(-18.),
                ..default()
            },
            Transform::from_translation(p)
                .with_rotation(q * Quat::from_rotation_y(std::f32::consts::PI)),
            RigidBody::KinematicPositionBased,
            Collider::cuboid(0.95, 0.9, 1.95),
        ));
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let mut minimum_gap = f32::INFINITY;
        for _ in 0..360 {
            app.update();
            let follower = app.world().get::<Traffic>(ids[0]).unwrap();
            let leader = app.world().get::<Traffic>(ids[1]).unwrap();
            minimum_gap = minimum_gap.min(leader.progress - follower.progress);
        }
        assert!(
            minimum_gap > 10.,
            "full-size tractor/cab gap must remain physical: {minimum_gap}"
        );
        assert!(app.world().get::<Traffic>(ids[0]).unwrap().speed < 10.);
        let stopped = *app.world().get::<Transform>(ids[0]).unwrap();
        app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
        step(&mut app, 30);
        assert_eq!(*app.world().get::<Transform>(ids[0]).unwrap(), stopped);
        {
            let mut race = app.world_mut().resource_mut::<Race>();
            race.elapsed = 0.;
            race.phase = Phase::Countdown;
        }
        app.update();
        assert_eq!(app.world().get::<Traffic>(ids[0]).unwrap().progress, 6000.);
        assert_eq!(app.world().get::<Traffic>(ids[1]).unwrap().progress, 6025.);
    }
}

#[cfg(test)]
#[path = "camera_tests.rs"]
mod camera_tests;

#[cfg(test)]
#[path = "traffic_stall_tests.rs"]
mod traffic_stall_tests;

#[path = "traffic_stall_survey.rs"]
pub(crate) mod traffic_stall_survey;

#[cfg(test)]
#[path = "civilian_tests.rs"]
mod civilian_tests;
#[cfg(test)]
#[path = "hills_bridge_exit_tests.rs"]
mod hills_bridge_exit_tests;

#[cfg(test)]
#[path = "racer_ai_tests.rs"]
mod racer_ai_tests;

#[path = "racer_ai_survey.rs"]
pub(crate) mod racer_ai_survey;

#[path = "civilian_survey.rs"]
pub(crate) mod civilian_survey;

#[path = "native_acceptance.rs"]
pub(crate) mod native_acceptance;
#[path = "verge_acceptance.rs"]
pub(crate) mod verge_acceptance;
