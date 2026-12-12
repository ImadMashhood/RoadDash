//! Fixture preparation only: let the ordinary Countdown clock enable one real
//! fixed physics step before asking the backend for preflight clearance.
//! No backend population/stepping, query retries, candidate motion or policy edits.
use crate::{
    game::{Phase, Race},
    runtime::SimulationClock,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

#[derive(Resource, Default, serde::Serialize)]
pub(crate) struct QueryWarmup {
    countdown_start_requests: u32,
    render_polls: u32,
    requested_sim_tick: Option<u64>,
    requested_fixed_elapsed: Option<f64>,
    initial_race_elapsed: Option<f32>,
    initial_countdown: Option<f32>,
    completed_sim_tick: Option<u64>,
    completed_fixed_elapsed: Option<f64>,
    completed_race_elapsed: Option<f32>,
    completed_countdown: Option<f32>,
    active_physics_contexts: usize,
    ready: bool,
    error: Option<String>,
}

pub(crate) fn install(app: &mut App) {
    if app.world().contains_resource::<QueryWarmup>() {
        return;
    }
    app.init_resource::<QueryWarmup>().add_systems(
        FixedPostUpdate,
        observe_completed_step.run_if(crate::online::simulates),
    );
}

/// Called before the single experiment setup. Render polls with no fixed step
/// never establish readiness and never restart/extend the ordinary Countdown.
pub(crate) fn ready(world: &mut World) -> Result<bool, String> {
    let mut state = world
        .remove_resource::<QueryWarmup>()
        .expect("fixture query warm-up installed");
    state.render_polls += 1;
    if state.requested_fixed_elapsed.is_none() {
        let elapsed = world.resource::<Time<Fixed>>().elapsed_secs_f64();
        let tick = world.resource::<SimulationClock>().ticks;
        let mut race = world.resource_mut::<Race>();
        state.initial_race_elapsed = Some(race.elapsed);
        state.initial_countdown = Some(race.countdown);
        state.requested_fixed_elapsed = Some(elapsed);
        state.requested_sim_tick = Some(tick);
        if !matches!(race.phase, Phase::Garage | Phase::Countdown) || race.elapsed != 0. {
            state.error = Some(
                "fixture preparation requires the original Garage/Countdown with race elapsed0"
                    .into(),
            );
        } else {
            race.phase = Phase::Countdown;
            state.countdown_start_requests = 1;
        }
    }
    let result = state.error.clone().map_or(Ok(state.ready), Err);
    world.insert_resource(state);
    result
}

// This schedule follows the full ordinary FixedUpdate, including clock,
// SyncBackend/StepSimulation/Writeback and authoritative readback. Time<Fixed>
// only advances on a genuine fixed iteration; it cannot be satisfied by a
// zero-fixed-tick render frame. Configuration is observed, never changed here.
fn observe_completed_step(
    mut state: ResMut<QueryWarmup>,
    fixed: Res<Time<Fixed>>,
    clock: Res<SimulationClock>,
    race: Res<Race>,
    configurations: Query<&RapierConfiguration>,
) {
    let Some(requested) = state.requested_fixed_elapsed else {
        return;
    };
    if state.ready || state.error.is_some() || fixed.elapsed_secs_f64() <= requested {
        return;
    }
    if race.phase != Phase::Countdown || race.elapsed != 0. {
        state.error = Some(
            "normal Countdown/race elapsed0 changed before query preparation completed".into(),
        );
        return;
    }
    let count = configurations.iter().count();
    if count == 0
        || configurations
            .iter()
            .any(|config| !config.physics_pipeline_active)
    {
        return;
    }
    state.active_physics_contexts = count;
    state.completed_sim_tick = Some(clock.ticks);
    state.completed_fixed_elapsed = Some(fixed.elapsed_secs_f64());
    state.completed_race_elapsed = Some(race.elapsed);
    state.completed_countdown = Some(race.countdown);
    state.ready = true;
}
