//! Opt-in comparison of explicitly listed fixed-state fields, never a save/replay hash.
use crate::{
    game::{Phase, Race, Rider, Traffic},
    recovery::Recovery,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use serde::Serialize;

const MAX_RECORDS: usize = 4096;
const MANIFEST: &[&str] = &[
    "race: elapsed,countdown,phase,place,takedowns,arrested",
    "racer(id): route,progress,lane,speed,health,nitro,crashed,immunity,attack,attack_side,kicking,lean,finished,finished_on_foot,hop_height,hop_velocity,impact_cooldown,side_velocity,fight_stamina,attack_serial,drive_intent,motion_velocity,motion_angular_velocity,gates",
    "racer recovery: stage,elapsed,rescues,rescue_penalty_total,walk_distance,walk_velocity,walk_goal,walk_path",
    "racer root and recovery parts(array index),wreck,runner: authoritative local Transform,Velocity,presence of Collider/ColliderDisabled",
    "traffic(TrafficId): route,progress,lane,speed,authoritative root Transform,Velocity,Collider/ColliderDisabled",
    "bike: position,velocity,impact_velocity,yaw,lean,raw_steer,slip,slip_angle,yaw_rate,grounded,suspension,rpm,gear,damage,was_riding,intent",
];
#[derive(Serialize)]
pub(super) struct Tick {
    pub index: usize,
    pub tick: u64,
    pub epoch: u64,
    pub authority_sequence: u64,
    pub digest: String,
    pub records: usize,
}
#[derive(Resource, Serialize)]
pub(super) struct Capture {
    pub version: u32,
    pub ai_launch_configuration: crate::ai_work::Configuration,
    pub algorithm: &'static str,
    pub field_coverage: &'static [&'static str],
    pub exclusions: &'static str,
    pub requested_ticks: usize,
    pub ticks: Vec<Tick>,
    pub first_tick: Option<u64>,
    pub last_tick: Option<u64>,
    pub complete: bool,
    pub gaps: u64,
    pub duplicate_keys: u64,
    pub missing_ids_or_bodies: u64,
    pub nonfinite_fields: u64,
    pub truncated: bool,
    pub simulation_stopped: bool,
    pub work: crate::ai_work::Counters,
    pub work_observed_ticks: usize,
    #[serde(skip)]
    armed: bool,
    #[serde(skip)]
    before: Option<crate::ai_work::Counters>,
}
impl Capture {
    pub(super) fn new(requested_ticks: usize) -> Self {
        Self {
            version: 1,
            ai_launch_configuration: crate::ai_work::Configuration::default(),
            algorithm: "FNV-1a64; canonical little-endian u64 words; raw IEEE754 f32 bits; relative index; no security guarantee",
            field_coverage: MANIFEST,
            exclusions: "Not full state: excludes solver/manifolds/warm-start, RNG, hidden AI/perception/pass/escape memories, NPC/police/animal bodies, heavy-traffic trailers, inventory/strike internals, recovery watch/landing/deferred internals, event payloads, rendering/GPU. Absolute clock/authority epoch and sequence are metadata only. Same frozen binary only; no cross-platform determinism claim.",
            requested_ticks,
            ticks: Vec::with_capacity(requested_ticks),
            first_tick: None,
            last_tick: None,
            complete: false,
            gaps: 0,
            duplicate_keys: 0,
            missing_ids_or_bodies: 0,
            nonfinite_fields: 0,
            truncated: false,
            simulation_stopped: false,
            work: default(),
            work_observed_ticks: 0,
            armed: false,
            before: None,
        }
    }
    pub(super) fn arm(&mut self) {
        self.armed = true;
    }
}
#[derive(Default)]
struct Words {
    values: Vec<u64>,
    nonfinite: u64,
}
impl Words {
    fn u(&mut self, x: u64) {
        self.values.push(x);
    }
    fn f(&mut self, x: f32) {
        self.nonfinite += u64::from(!x.is_finite());
        self.u(u64::from(x.to_bits()));
    }
    fn b(&mut self, x: bool) {
        self.u(u64::from(x));
    }
    fn v(&mut self, x: Vec3) {
        for f in x.to_array() {
            self.f(f);
        }
    }
    fn intent(&mut self, x: rr_core::VehicleIntent) {
        self.b(x.throttle);
        self.b(x.brake);
        self.b(x.nitro);
        self.f(x.steer);
        self.f(x.throttle_amount);
        self.f(x.brake_amount);
    }
    fn optional_f(&mut self, x: Option<f32>) {
        self.b(x.is_some());
        if let Some(x) = x {
            self.f(x);
        }
    }
    fn optional_v(&mut self, x: Option<Vec3>) {
        self.b(x.is_some());
        if let Some(x) = x {
            self.v(x);
        }
    }
}
type Key = (u8, u64, u8, u64);
type Physical<'a> = (
    &'a Transform,
    Option<&'a Velocity>,
    Has<Collider>,
    Has<ColliderDisabled>,
);
fn body(words: &mut Words, data: (&Transform, Option<&Velocity>, bool, bool)) {
    let (pose, velocity, solid, disabled) = data;
    words.v(pose.translation);
    for x in pose.rotation.to_array() {
        words.f(x);
    }
    words.v(pose.scale);
    words.b(velocity.is_some());
    if let Some(velocity) = velocity {
        words.v(velocity.linear);
        words.v(velocity.angular);
    }
    words.b(solid);
    words.b(disabled);
}
fn digest(index: usize, records: &mut [(Key, Words)]) -> (String, u64, u64) {
    records.sort_by_key(|(key, _)| *key);
    let duplicate = records
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0)
        .count() as u64;
    let mut hash = 0xcbf29ce484222325_u64;
    let mut feed = |word: u64| {
        for byte in word.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    feed(1);
    feed(index as u64);
    feed(records.len() as u64);
    let mut invalid = 0;
    for ((category, owner, kind, part), words) in records {
        for x in [
            u64::from(*category),
            *owner,
            u64::from(*kind),
            *part,
            words.values.len() as u64,
        ] {
            feed(x);
        }
        for x in &words.values {
            feed(*x);
        }
        invalid += words.nonfinite;
    }
    (format!("{hash:016x}"), duplicate, invalid)
}
pub(super) fn baseline(
    mut capture: ResMut<Capture>,
    metrics: Option<Res<crate::diagnostics::Metrics>>,
) {
    capture.before = metrics.map(|metrics| metrics.ai_work);
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn observe(
    mut capture: ResMut<Capture>,
    race: Res<Race>,
    clock: Res<crate::runtime::SimulationClock>,
    authority: Res<crate::authority::Authority>,
    metrics: Option<Res<crate::diagnostics::Metrics>>,
    riders: Query<(
        Entity,
        &Rider,
        &Recovery,
        Option<&crate::vehicle::BikeState>,
    )>,
    traffic: Query<(Entity, &Traffic, Option<&crate::online::TrafficId>)>,
    physical: Query<Physical<'_>>,
) {
    if !capture.armed
        || capture.complete
        || (capture.ticks.is_empty() && race.phase != Phase::Racing)
    {
        return;
    }
    if !race.phase.simulating() {
        capture.simulation_stopped = true;
        return;
    }
    let mut records = Vec::new();
    let mut global = Words::default();
    global.f(race.elapsed);
    global.f(race.countdown);
    global.u(race.phase as u64);
    global.u(race.place as u64);
    global.u(u64::from(race.takedowns));
    global.b(race.arrested);
    records.push(((0, 0, 0, 0), global));
    for (entity, rider, recovery, bike) in &riders {
        let owner = rider.id as u64;
        let mut words = Words::default();
        words.u(rider.route as u64);
        for x in [
            rider.progress,
            rider.lane,
            rider.speed,
            rider.health,
            rider.nitro,
            rider.crashed,
            rider.immunity,
            rider.attack,
            rider.attack_side,
            rider.lean,
            rider.hop_height,
            rider.hop_velocity,
            rider.impact_cooldown,
            rider.side_velocity,
            rider.fight_stamina,
        ] {
            words.f(x);
        }
        words.b(rider.kicking);
        words.optional_f(rider.finished);
        words.b(rider.finished_on_foot);
        words.u(u64::from(rider.attack_serial));
        words.intent(rider.drive_intent);
        words.v(rider.motion_velocity);
        words.v(rider.motion_angular_velocity);
        words.u(rider.gates.next as u64);
        words.u(u64::from(rider.gates.completed_laps));
        words.u(recovery.stage as u64);
        words.f(recovery.elapsed);
        words.u(u64::from(recovery.rescues));
        words.f(recovery.rescue_penalty_total);
        words.f(recovery.walk_distance);
        words.v(recovery.walk_velocity);
        words.optional_v(recovery.walk_goal);
        words.u(recovery.walk_path.len() as u64);
        for point in &recovery.walk_path {
            words.v(*point);
        }
        records.push(((1, owner, 0, 0), words));
        if let Some(bike) = bike {
            let mut words = Words::default();
            words.v(bike.position);
            words.v(bike.velocity);
            words.v(bike.impact_velocity);
            for x in [
                bike.yaw,
                bike.lean,
                bike.raw_steer,
                bike.slip,
                bike.slip_angle,
                bike.yaw_rate,
                bike.rpm,
                bike.damage,
            ] {
                words.f(x);
            }
            for x in bike.grounded {
                words.b(x);
            }
            for x in bike.suspension {
                words.f(x);
            }
            words.u(bike.gear as u64);
            words.b(bike.was_riding);
            words.intent(bike.intent);
            records.push(((1, owner, 1, 0), words));
        }
        let owned = std::iter::once((0, 0, entity))
            .chain(
                recovery
                    .parts
                    .iter()
                    .enumerate()
                    .map(|(index, entity)| (1, index as u64, *entity)),
            )
            .chain(recovery.wreck.map(|entity| (2, 0, entity)))
            .chain(recovery.runner.map(|entity| (3, 0, entity)));
        for (kind, part, entity) in owned {
            if let Ok(data) = physical.get(entity) {
                let mut words = Words::default();
                body(&mut words, data);
                records.push(((2, owner, kind, part), words));
            } else {
                capture.missing_ids_or_bodies += 1;
            }
        }
    }
    for (entity, traffic, id) in &traffic {
        let Some(id) = id else {
            capture.missing_ids_or_bodies += 1;
            continue;
        };
        let mut words = Words::default();
        words.u(traffic.route as u64);
        for x in [traffic.progress, traffic.lane, traffic.speed] {
            words.f(x);
        }
        if let Ok(data) = physical.get(entity) {
            body(&mut words, data);
        } else {
            capture.missing_ids_or_bodies += 1;
        }
        records.push(((3, u64::from(id.0), 0, 0), words));
    }
    if records.len() > MAX_RECORDS {
        capture.truncated = true;
        records.truncate(MAX_RECORDS);
    }
    let index = capture.ticks.len();
    let (hash, duplicates, invalid) = digest(index, &mut records);
    capture.duplicate_keys += duplicates;
    capture.nonfinite_fields += invalid;
    if capture
        .last_tick
        .is_some_and(|previous| previous.checked_add(1) != Some(clock.ticks))
    {
        capture.gaps += 1;
    }
    capture.first_tick.get_or_insert(clock.ticks);
    capture.last_tick = Some(clock.ticks);
    capture.ticks.push(Tick {
        index,
        tick: clock.ticks,
        epoch: authority.journal.epoch(),
        authority_sequence: authority.journal.sequence(),
        digest: hash,
        records: records.len(),
    });
    if let (Some(before), Some(metrics)) = (capture.before, metrics) {
        let after = metrics.ai_work;
        let delta = crate::ai_work::Counters {
            drive_ms: after.drive_ms - before.drive_ms,
            static_ms: after.static_ms - before.static_ms,
            shared_scan_ms: after.shared_scan_ms - before.shared_scan_ms,
            static_requests: after.static_requests.saturating_sub(before.static_requests),
            static_cache_hits: after
                .static_cache_hits
                .saturating_sub(before.static_cache_hits),
            static_casts: after.static_casts.saturating_sub(before.static_casts),
            forecast_samples: after
                .forecast_samples
                .saturating_sub(before.forecast_samples),
            forecast_cache_hits: after
                .forecast_cache_hits
                .saturating_sub(before.forecast_cache_hits),
            static_blocked_cache_hits: after
                .static_blocked_cache_hits
                .saturating_sub(before.static_blocked_cache_hits),
            shared_scans: after.shared_scans.saturating_sub(before.shared_scans),
            shared_clear_segments: after
                .shared_clear_segments
                .saturating_sub(before.shared_clear_segments),
            preliminary_searches: after
                .preliminary_searches
                .saturating_sub(before.preliminary_searches),
            plan_searches: after.plan_searches.saturating_sub(before.plan_searches),
            plan_reuses: after.plan_reuses.saturating_sub(before.plan_reuses),
            immediate_replans: after
                .immediate_replans
                .saturating_sub(before.immediate_replans),
        };
        capture.work.merge(delta);
        capture.work_observed_ticks += 1;
    }
    capture.complete = capture.ticks.len() == capture.requested_ticks;
}
#[cfg(test)]
mod tests {
    use super::*;
    fn record(id: u64, pose: f32, throttle: bool) -> (Key, Words) {
        let mut words = Words::default();
        words.f(pose);
        words.b(throttle);
        ((1, id, 0, 0), words)
    }
    #[test]
    fn ordering_is_canonical_but_pose_and_input_changes_are_visible() {
        let reference = digest(0, &mut [record(7, 1., false), record(2, 2., true)]).0;
        assert_eq!(
            reference,
            digest(0, &mut [record(2, 2., true), record(7, 1., false)]).0
        );
        assert_ne!(
            reference,
            digest(0, &mut [record(7, 1.01, false), record(2, 2., true)]).0
        );
        assert_ne!(
            reference,
            digest(0, &mut [record(7, 1., true), record(2, 2., true)]).0
        );
        assert_ne!(
            reference,
            digest(1, &mut [record(7, 1., false), record(2, 2., true)]).0
        );
    }
    #[test]
    fn fixed_post_observer_reads_completed_tick_without_mutating_body() {
        let mut app = App::new();
        let mut capture = Capture::new(180);
        capture.arm();
        app.insert_resource(capture)
            .insert_resource(Race {
                phase: Phase::Racing,
                ..default()
            })
            .init_resource::<crate::runtime::SimulationClock>()
            .init_resource::<crate::authority::Authority>()
            .add_systems(
                FixedUpdate,
                |mut clock: ResMut<crate::runtime::SimulationClock>,
                 mut bodies: Query<&mut Transform>| {
                    clock.ticks += 1;
                    for mut body in &mut bodies {
                        body.translation.x += 1.;
                    }
                },
            )
            .add_systems(FixedPostUpdate, observe);
        let entity = app
            .world_mut()
            .spawn((
                Rider::new(7),
                Recovery::default(),
                Transform::default(),
                Velocity::default(),
            ))
            .id();
        for _ in 0..2 {
            app.world_mut().run_schedule(FixedUpdate);
            app.world_mut().run_schedule(FixedPostUpdate);
        }
        let capture = app.world().resource::<Capture>();
        assert_eq!(capture.ticks.len(), 2);
        assert_eq!(
            (capture.first_tick, capture.last_tick, capture.gaps),
            (Some(1), Some(2), 0)
        );
        assert_ne!(capture.ticks[0].digest, capture.ticks[1].digest);
        assert_eq!(
            app.world().get::<Transform>(entity).unwrap().translation.x,
            2.
        );
        assert_eq!(capture.missing_ids_or_bodies, 0);
    }
    #[test]
    fn duplicate_ids_and_nonfinite_fields_are_reported() {
        let (_, duplicate, invalid) =
            digest(0, &mut [record(7, f32::NAN, false), record(7, 1., false)]);
        assert_eq!((duplicate, invalid), (1, 1));
    }
}
