//! Authoritative race clock and ordered fractional finish adjudication.
//! This adapter has no client presentation or input resources.
use super::*;

/// One immutable pre-controller view is retained for subsequent traffic and
/// finish systems. Splitting systems must not change their observation tick.
#[derive(Resource, Default)]
pub struct DriveFrame {
    pub(crate) eligible: bool,
    pub(crate) active: bool,
    pub(crate) player_progress: f32,
    pub(crate) finished_before: usize,
    pub(crate) crossings: Vec<(f32, usize, Entity)>,
    pub(crate) traffic_targets: Vec<rr_core::pursuit::Target>,
    pub(crate) routes: std::collections::BTreeMap<usize, usize>,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveSet {
    Clock,
    Perception,
    Racers,
    Results,
    Traffic,
    Complete,
}

pub(crate) fn begin_step(
    time: Res<Time<Fixed>>,
    mut race: ResMut<Race>,
    mut frame: ResMut<DriveFrame>,
    mut physics: Query<&mut RapierConfiguration>,
) {
    for mut config in &mut physics {
        config.physics_pipeline_active =
            !matches!(race.phase, Phase::Paused | Phase::Garage | Phase::Finished);
    }
    frame.eligible = !matches!(race.phase, Phase::Paused | Phase::Finished);
    frame.active = false;
    frame.crossings.clear();
    frame.traffic_targets.clear();
    frame.routes.clear();
    if !frame.eligible {
        return;
    }
    let dt = time.delta_secs();
    if race.phase == Phase::Countdown {
        race.countdown -= dt;
        if race.countdown <= 0.0 {
            race.phase = Phase::Racing;
            race.message = "GO / MAKE IT COUNT".into();
            race.message_time = 2.0;
        }
    }
    frame.active = race.phase == Phase::Racing;
    if frame.active {
        race.elapsed += dt;
    }
    race.message_time = (race.message_time - dt).max(0.0);
    race.shake = (race.shake - dt * 2.0).max(0.0);
}

pub(crate) fn adjudicate(
    time: Res<Time<Fixed>>,
    track: Res<Track>,
    persistence: Res<Persistence>,
    mut race: ResMut<Race>,
    mut profile: ResMut<Profile>,
    mut frame: ResMut<DriveFrame>,
    mut riders: Query<&mut Rider>,
) {
    if !frame.eligible {
        return;
    }
    let dt = time.delta_secs();
    if !frame.crossings.is_empty() {
        frame
            .crossings
            .sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut place = 1 + frame.finished_before;
        for (fraction, _, entity) in frame.crossings.drain(..) {
            if let Ok(mut rider) = riders.get_mut(entity)
                && finish_rider(
                    &mut rider,
                    &mut race,
                    &mut profile,
                    persistence.0,
                    place,
                    false,
                    track.uses_timing_lines(),
                )
            {
                rider.finished = Some((race.elapsed - dt * (1. - fraction)).max(0.));
                place += 1;
            }
        }
    }
    if frame.active && race.phase == Phase::Finished {
        race.race_in_progress = riders.iter().any(|r| !r.police && r.id != 0 && r.racing());
    }
    if frame.active
        && race.phase != Phase::Finished
        && race.player_wasted.is_none()
        && race.player_finish_runout.is_none()
        && !race.continued
    {
        race.place = 1 + riders
            .iter()
            .filter(|r| {
                !r.police && r.id != 0 && r.wasted.is_none() && r.progress > frame.player_progress
            })
            .count();
    }
}

/// One racer-level completion path for bike and on-foot timing crossings.
pub(crate) fn finish_rider(
    rider: &mut Rider,
    race: &mut Race,
    profile: &mut Profile,
    persist: bool,
    place: usize,
    on_foot: bool,
    runout: bool,
) -> bool {
    if rider.police
        || (race.arrested && !rider.networked)
        || !rider.racing()
        || rider.gates.completed_laps < LAPS
    {
        return false;
    }
    rider.finished = Some(race.elapsed);
    rider.finished_on_foot = on_foot;
    rider.podium_finish = (1..=3).contains(&place);
    rider.drive_intent = rr_core::VehicleIntent {
        brake: true,
        brake_amount: 1.,
        ..default()
    };
    rider.side_velocity = 0.;
    rider.raw_steer = 0.;
    if rider.id == 0 {
        race.place = place;
    }
    if rider.id == 0 && !rider.networked {
        race.place = place;
        race.earned = rr_core::race_award(place, race.takedowns);
        profile.races += 1;
        profile.wins += u32::from(place == 1);
        profile.credits += race.earned;
        profile.best_seconds = Some(
            profile
                .best_seconds
                .map_or(race.elapsed, |b| b.min(race.elapsed)),
        );
        if persist {
            profile.save();
        }
        if runout && !on_foot {
            race.player_finish_runout = Some(race.elapsed + 8.);
        } else {
            race.phase = Phase::Finished;
        }
    }
    true
}
