//! Opt-in unteleported native race with periodic fixed-state decision receipts.
//! Slot zero uses the same racer controller; all traffic, combat and recovery stay live.
use super::*;
#[path = "racer_ai_survey/authority_digest.rs"]
mod authority_digest;
#[path = "racer_ai_survey/stop_observer.rs"]
mod stop_observer;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
#[derive(Resource, Default)]
struct Survey {
    frame: u32,
    rows: Vec<serde_json::Value>,
    timing: TimingProof,
}
#[derive(Default, serde::Serialize)]
struct TimingProof {
    start_frame: Option<u32>,
    finish_frame: Option<u32>,
    finish_seconds: Option<f32>,
    finish_place: Option<usize>,
    official_finish: Option<rr_core::events::RaceFinished>,
    runout_complete: bool,
    finish_retained: bool,
    solid_after_finish: bool,
    maximum_rescues: u32,
    route: Option<usize>,
}

impl TimingProof {
    fn observe(
        &mut self,
        frame: u32,
        rider: &Rider,
        recovery: &Recovery,
        track: &Track,
        official: Option<rr_core::events::RaceFinished>,
        contact: (bool, f32),
    ) {
        let (solid, speed) = contact;
        self.maximum_rescues = self.maximum_rescues.max(recovery.rescues);
        if rider.finished.is_none() && rider.gates.timing_armed(track) {
            self.start_frame.get_or_insert(frame);
        }
        if let Some(official) = official {
            self.official_finish.get_or_insert(official);
        }
        if let Some(finish) = rider.finished
            && let Some(official) = self.official_finish
        {
            let place = usize::from(official.place);
            if self.finish_frame.is_none() {
                self.finish_frame = Some(frame);
                self.finish_seconds = Some(finish);
                self.finish_place = Some(place);
                self.route = Some(rider.route);
                self.finish_retained = official.elapsed_seconds == finish && !official.on_foot;
                self.solid_after_finish = solid;
            }
            self.finish_retained &=
                self.finish_seconds == Some(finish) && self.finish_place == Some(place);
            self.solid_after_finish &= solid;
            self.runout_complete = self
                .start_frame
                .is_some_and(|start| start < self.finish_frame.unwrap_or(0))
                && frame > self.finish_frame.unwrap_or(frame).saturating_add(120)
                && self.finish_retained
                && self.solid_after_finish
                && self.maximum_rescues == 0
                && speed.is_finite()
                && speed <= 0.5
                && recovery.stage == RecoveryStage::Riding;
        }
    }
}
pub(crate) fn install(app: &mut App) {
    if std::env::var("ROADDASH_AI_STOP_OBSERVER").as_deref() == Ok("1") {
        stop_observer::install(app);
    }
    assert!(
        !(std::env::var("ROADDASH_AI_SURVEY_TIMING").as_deref() == Ok("1")
            && std::env::var("ROADDASH_AI_SURVEY_SEGMENT").as_deref() == Ok("1")),
        "timing acceptance requires an unteleported full race"
    );
    app.insert_resource(bevy::winit::WinitSettings::continuous())
        .init_resource::<Survey>()
        .add_systems(PostUpdate, run.after(super::camera));
    if let Some(ticks) = std::env::var("ROADDASH_AI_AUTHORITY_TICKS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|ticks| (180..=36000).contains(ticks))
    {
        app.insert_resource(authority_digest::Capture::new(ticks))
            .add_systems(FixedPreUpdate, authority_digest::baseline)
            .add_systems(FixedPostUpdate, authority_digest::observe);
    }
    if std::env::var("ROADDASH_AI_SURVEY_HOLD_W").as_deref() == Ok("1") {
        app.add_systems(
            FixedUpdate,
            hold_w
                .before(super::DriveSet::Clock)
                .after(crate::recovery::recover),
        );
    }
}
fn hold_w(mut controls: ResMut<crate::controls::Controls>, race: Res<Race>) {
    if race.phase == Phase::Racing {
        controls.buffer.held = rr_core::VehicleIntent {
            throttle: true,
            throttle_amount: 1.0,
            ..default()
        };
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run(
    mut commands: Commands,
    mut state: ResMut<Survey>,
    mut capture: Option<ResMut<authority_digest::Capture>>,
    stop_observations: Option<Res<stop_observer::Capture>>,
    screen: Res<State<crate::runtime::AppScreen>>,
    mut next: ResMut<NextState<crate::runtime::AppScreen>>,
    mut race: ResMut<Race>,
    authority: Res<crate::authority::Authority>,
    mut riders: Query<(Entity, &mut Rider, &Recovery)>,
    track: Res<Track>,
    mut bodies: Query<
        (
            &mut Transform,
            &mut Velocity,
            &mut crate::vehicle::BikeState,
        ),
        With<Rider>,
    >,
    colliders: Query<(Has<Collider>, Has<ColliderDisabled>), With<Rider>>,
    mut exit: MessageWriter<AppExit>,
) {
    if matches!(
        screen.get(),
        crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
    ) {
        return;
    }
    state.frame += 1;
    if let Some(capture) = capture.as_mut() {
        capture.arm();
    }
    // Opt-in, bounded diagnostic for the full-race stop reported around station
    // 3,040. The next fixed tick prints the actual proxies and static sweeps;
    // this does not alter decisions or the unteleported race state.
    if std::env::var_os("ROADDASH_AI_TRACE_3040").is_some() {
        for (_, mut rider, _) in &mut riders {
            if matches!(rider.id, 1 | 11 | 13) && (3010.0..=3180.0).contains(&rider.progress) {
                rider.ai_trace_next.get_or_insert(race.elapsed);
            } else if matches!(rider.id, 1 | 11 | 13) {
                rider.ai_trace_next = None;
            }
        }
    }
    if std::env::var_os("ROADDASH_AI_TRACE_OPENING").is_some() {
        for (_, mut rider, _) in &mut riders {
            if matches!(rider.id, 0 | 5 | 11) && (-200.0..=800.0).contains(&rider.progress) {
                rider.ai_trace_next.get_or_insert(race.elapsed);
            }
        }
    }
    if state.frame == 1 {
        for (_, mut rider, _) in &mut riders {
            if rider.id == 0 && std::env::var("ROADDASH_AI_SURVEY_HOLD_W").as_deref() != Ok("1") {
                rider.networked = true;
                rider.remote_human = false;
                if let Ok(route) = std::env::var("ROADDASH_AI_SURVEY_ROUTE") {
                    let route = route.parse::<usize>().expect("survey route must be 0 or 1");
                    assert!(
                        route <= 1
                            && (route == 0 || track.metropolis.is_some() || track.is_hills()),
                        "route unavailable on this course"
                    );
                    rider.route = route;
                }
            }
        }
        // Explicit synthetic diagnostic, separate from an unteleported race receipt.
        if std::env::var("ROADDASH_AI_SURVEY_SEGMENT").as_deref() == Ok("1") {
            race.elapsed = 408.;
            for (entity, mut rider, _) in &mut riders {
                if rider.id != 0 {
                    continue;
                }
                rider.progress = 11090.;
                rider.lane = -0.844;
                rider.speed = 20.;
                rider.ai_trace_next = Some(0.);
                if let Ok((mut pose, mut velocity, mut bike)) = bodies.get_mut(entity) {
                    let (p, q) = track.sample_route(rider.route, rider.progress, rider.lane);
                    *pose = Transform::from_translation(p + Vec3::Y * 0.5).with_rotation(q);
                    rider.motion_velocity = q * Vec3::Z * rider.speed;
                    *velocity = Velocity::linear(rider.motion_velocity);
                    bike.position = pose.translation;
                    bike.velocity = rider.motion_velocity;
                    bike.impact_velocity = rider.motion_velocity;
                    bike.yaw = q.to_euler(EulerRot::YXZ).0;
                    bike.grounded = [false; 2];
                    bike.was_riding = true;
                }
            }
        }
        race.phase = Phase::Countdown;
        race.countdown = 3.;
        if std::env::var("ROADDASH_AI_SURVEY_SEGMENT").as_deref() == Ok("1") {
            race.phase = Phase::Racing;
        }
        next.set(crate::runtime::AppScreen::Race);
    }
    let timing_required = std::env::var("ROADDASH_AI_SURVEY_TIMING").as_deref() == Ok("1");
    // A terminal authoritative WASTED cause cannot produce a later finish.
    // Capture waits for the actual phase stop; Falling alone stays recoverable.
    let terminal_cause = riders
        .iter()
        .find_map(|(_, rider, _)| (rider.id == 0).then_some(rider.wasted).flatten());
    let terminal_failure = terminal_cause.filter(|_| {
        timing_required
            || (!race.phase.simulating()
                && capture.as_ref().is_some_and(|capture| !capture.complete))
    });
    if terminal_failure.is_some()
        && let Some(capture) = capture.as_mut()
        && !capture.complete
    {
        capture.simulation_stopped = true;
    }
    if state.frame.is_multiple_of(180) || terminal_failure.is_some() {
        let rows: Vec<_> = riders.iter().map(|(_, r, recovery)| serde_json::json!({
            "frame":state.frame, "elapsed":race.elapsed, "id":r.id, "route":r.route,
            "progress":r.progress, "lane":r.lane, "speed":r.speed, "finished":r.finished,
            "decision":format!("{:?}", r.combat_mind.decision), "target":r.combat_mind.target_id(),
            "combat_desired_speed":r.combat_mind.desired_speed,
            "attack_serial":r.attack_serial, "hit_chain":r.hits.count,
            "confirmed_incidents":r.combat_mind.incident_count(),
            "plan":r.ai_plan.map(|p| serde_json::json!({"lane":p.lane,"speed":p.speed,"avoiding":p.avoiding})),
            "passing":r.ai_pass.active(), "recovery":format!("{:?}", recovery.stage),
            "wasted":r.wasted.map(|cause| format!("{cause:?}")),
            "throttle":r.drive_intent.throttle_amount, "brake":r.drive_intent.brake_amount,
            "throttle_held":r.drive_intent.throttle, "brake_held":r.drive_intent.brake,
            "effective_throttle":r.drive_intent.throttle_strength(),
            "effective_brake":r.drive_intent.brake_strength(),
            "escape_active":r.ai_escape.active(), "escape_reverse":r.ai_escape.reverse,
        })).collect();
        state.rows.extend(rows);
    }
    if state.frame.is_multiple_of(3600) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!(
                "screenshots/racer-ai-{}.png",
                state.frame
            )));
    }
    let limit = std::env::var("ROADDASH_AI_SURVEY_FRAMES")
        .ok()
        .and_then(|x| x.parse::<u32>().ok())
        .unwrap_or(21600)
        .clamp(180, 36000);
    let segment = std::env::var("ROADDASH_AI_SURVEY_SEGMENT").as_deref() == Ok("1");
    let segment_passed = segment
        && riders
            .iter()
            .any(|(_, r, _)| r.id == 0 && r.progress >= track.race_interval().finish);
    let completed = slot_zero_finished(riders.iter().map(|(_, r, _)| r));
    let official_finish = (completed && state.timing.official_finish.is_none())
        .then(|| {
            authority.journal.events().find_map(|event| match event {
                rr_core::events::Event::RaceFinished(result) if result.racer.slot() == 0 => {
                    Some(*result)
                }
                _ => None,
            })
        })
        .flatten();
    for (entity, rider, recovery) in &riders {
        if rider.id == 0 {
            let solid = colliders
                .get(entity)
                .is_ok_and(|(present, disabled)| present && !disabled);
            let speed = bodies
                .get_mut(entity)
                .map_or(rider.speed.abs(), |(_, velocity, _)| {
                    velocity.linear.length()
                });
            let frame = state.frame;
            state.timing.observe(
                frame,
                rider,
                recovery,
                &track,
                official_finish,
                (solid, speed),
            );
        }
    }
    let timing_complete = completed && state.timing.runout_complete;
    let exit_ready = terminal_failure.is_some()
        || capture.as_ref().map_or_else(
            || {
                (completed && (!timing_required || timing_complete))
                    || segment_passed
                    || state.frame >= limit
            },
            |capture| capture.complete || capture.simulation_stopped || state.frame >= 216000,
        );
    if exit_ready {
        let finished: Vec<_> = riders
            .iter()
            .filter(|(_, r, _)| r.finished.is_some())
            .map(|(_, r, _)| r.id)
            .collect();
        let report = serde_json::json!({"frames":state.frame, "elapsed":race.elapsed,"finished_ids":finished,
            "completed":completed,"samples":state.rows,"phase":format!("{:?}", race.phase),
            "authority_digest":capture.as_deref(),
            "passive_stop_observations":stop_observations.as_deref().map(stop_observer::Capture::report),
            "timing_required":timing_required, "timing_complete":timing_complete,"timing_proof":state.timing,
            "hold_w_player":std::env::var("ROADDASH_AI_SURVEY_HOLD_W").as_deref()==Ok("1"),
            "synthetic_segment":segment,"segment_passed":segment_passed,
            "limits":"Scripted native race; no human balance or broad hardware certification."});
        let (report, outcome) = finalize_receipt(report, terminal_failure);
        std::fs::write(
            "screenshots/racer-ai.json",
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
        println!(
            "Racer AI native race receipt: frames={} completed={}",
            state.frame, completed
        );
        exit.write(outcome);
    }
}

/// Keep the partial numeric receipt even when the required proof is impossible.
/// Ordinary bounded surveys retain their existing successful process exit.
fn finalize_receipt(
    mut report: serde_json::Value,
    terminal: Option<rr_core::race::WasteCause>,
) -> (serde_json::Value, AppExit) {
    report["exit_reason"] = terminal.map_or_else(
        || serde_json::json!("normal_survey_boundary"),
        |cause| serde_json::json!(format!("slot_zero_wasted:{cause:?}")),
    );
    report["required_proof_incomplete"] = serde_json::json!(terminal.is_some());
    let outcome = if terminal.is_some() {
        AppExit::error()
    } else {
        AppExit::Success
    };
    (report, outcome)
}

fn slot_zero_finished<'a>(mut riders: impl Iterator<Item = &'a Rider>) -> bool {
    riders.any(|r| r.id == 0 && r.finished.is_some())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ai_slot_finish_is_detected_without_offline_results_phase() {
        let mut rider = Rider::new(0);
        rider.networked = true;
        rider.remote_human = false;
        assert!(!slot_zero_finished(std::iter::once(&rider)));
        rider.finished = Some(300.);
        assert!(slot_zero_finished(std::iter::once(&rider)));
        rider.id = 1;
        assert!(!slot_zero_finished(std::iter::once(&rider)));
    }
    #[test]
    fn terminal_failure_serializes_partial_samples_and_capture_with_failure_exit() {
        let mut capture = authority_digest::Capture::new(24000);
        capture.simulation_stopped = true;
        let report = serde_json::json!({
            "frames":14940, "elapsed":251.099, "completed":false,
            "samples":[{"id":0,"progress":8884.14,"recovery":"Falling"}],
            "authority_digest":capture,
            "timing_required":true, "timing_complete":false,
        });
        let (receipt, exit) =
            finalize_receipt(report, Some(rr_core::race::WasteCause::RecoveryBlocked));
        let bytes = serde_json::to_vec_pretty(&receipt).unwrap();
        let decoded: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            decoded["samples"][0]["progress"],
            serde_json::json!(8884.14)
        );
        assert_eq!(decoded["authority_digest"]["requested_ticks"], 24000);
        assert_eq!(decoded["authority_digest"]["complete"], false);
        assert_eq!(decoded["authority_digest"]["simulation_stopped"], true);
        assert_eq!(decoded["exit_reason"], "slot_zero_wasted:RecoveryBlocked");
        assert_eq!(decoded["required_proof_incomplete"], true);
        assert!(matches!(exit, AppExit::Error(_)));
        let (ordinary, ordinary_exit) = finalize_receipt(decoded, None);
        assert_eq!(ordinary["exit_reason"], "normal_survey_boundary");
        assert!(matches!(ordinary_exit, AppExit::Success));
    }
}
