//! Staggered racer acquisition, separate from live 60 Hz vehicle safety/control.
use super::*;

pub struct RacerPerceptionPlugin;
impl Plugin for RacerPerceptionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::ai_work::Cadence>()
            .add_systems(FixedUpdate, perceive.in_set(DriveSet::Perception));
    }
}

fn perceive(
    race: Res<Race>,
    frame: Res<racing::DriveFrame>,
    track: Res<Track>,
    clock: Res<crate::runtime::SimulationClock>,
    cadence: Res<crate::ai_work::Cadence>,
    mut riders: Query<(&mut Rider, &Recovery)>,
) {
    if !frame.active {
        return;
    }
    // Only identities cross the perception/controller boundary. Every control
    // tick reconstructs position, velocity, route and eligibility from live ECS.
    let observations: Vec<_> = riders
        .iter()
        .filter(|(r, _)| r.racing() && !r.police)
        .map(|(r, recovery)| {
            (
                rr_core::pursuit::Target {
                    id: r.id,
                    progress: r.progress,
                    lane: r.lane,
                    speed: r.speed,
                    downed: recovery.stage != RecoveryStage::Riding,
                },
                r.route,
            )
        })
        .collect();
    for (mut rider, recovery) in &mut riders {
        if rider.human_controlled()
            || rider.police
            || !rider.racing()
            || recovery.stage != RecoveryStage::Riding
        {
            continue;
        }
        let speed = rider.speed;
        rider.combat_mind.observe_motion(speed);
        let due = cadence.due(clock.ticks, rider.id);
        if !rider.combat_mind.needs_perception(due) {
            continue;
        }
        let me = rr_core::pursuit::Target {
            id: rider.id,
            progress: rider.progress,
            lane: rider.lane,
            speed: rider.speed,
            downed: false,
        };
        let mut eligible = [me; NAMES.len() + 1];
        let mut count = 0;
        for &(mut target, route) in &observations {
            if count == eligible.len()
                || !track.same_corridor(rider.route, rider.progress, route, target.progress)
            {
                continue;
            }
            target.lane += track.street_offset(rider.route, rider.progress)
                - track.street_offset(route, target.progress);
            if track.definition.closed {
                target.progress =
                    rider.progress + wrapped_gap(target.progress - rider.progress, track.length);
            }
            eligible[count] = target;
            count += 1;
        }
        let reach = rider.ai_profile.reach;
        let nearby = !rider.networked;
        rider
            .combat_mind
            .choose_sampled(race.elapsed, me, &eligible[..count], reach, nearby, due);
    }
}
