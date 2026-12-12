//! Explicit pre-physics subsystem ownership. These ordered phases retain the
//! established fixed-step chain while allowing adapters to be installed and
//! inspected independently of the client renderer and input capture.
use super::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Recovery,
    Inventory,
    Driving,
    Combat,
    Knockdowns,
    Police,
    Environment,
    Cleanup,
    Vehicle,
}

pub(super) fn install(app: &mut App) {
    app.configure_sets(
        FixedUpdate,
        (
            Step::Recovery,
            Step::Inventory,
            Step::Driving,
            Step::Combat,
            Step::Knockdowns,
            Step::Police,
            Step::Environment,
            Step::Cleanup,
            Step::Vehicle,
        )
            .chain()
            .in_set(SimSet::Gameplay),
    )
    .configure_sets(
        FixedUpdate,
        (
            game::DriveSet::Clock,
            game::DriveSet::Perception,
            game::DriveSet::Racers,
            game::DriveSet::Results,
            game::DriveSet::Traffic,
            game::DriveSet::Complete,
        )
            .chain_weak()
            .in_set(Step::Driving),
    )
    .add_systems(
        FixedUpdate,
        bevy::ecs::schedule::ApplyDeferred.in_set(game::DriveSet::Complete),
    )
    .add_plugins((
        RecoverySimulationPlugin,
        CombatSimulationPlugin,
        RacerTrafficSimulationPlugin,
        game::RacerPerceptionPlugin,
        RaceSimulationPlugin,
        TrafficSimulationPlugin,
        NpcSimulationPlugin,
        PoliceSimulationPlugin,
        VehicleSimulationPlugin,
    ));
}

pub struct RecoverySimulationPlugin;
impl Plugin for RecoverySimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                crate::offscreen_crash::classify,
                recovery::impacts,
                recovery::race_outcomes,
                recovery::recover,
            )
                .chain()
                .in_set(Step::Recovery),
        )
        .add_systems(
            FixedUpdate,
            (
                game::debris_cleanup,
                recovery::slope_friction,
                crate::crash_behavior::stagger,
            )
                .chain()
                .in_set(Step::Cleanup),
        );
    }
}

pub struct CombatSimulationPlugin;
impl Plugin for CombatSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            crate::weapons::inventory.in_set(Step::Inventory),
        )
        .add_systems(
            FixedUpdate,
            (crate::combat::schedule, crate::combat::melee)
                .chain()
                .in_set(Step::Combat),
        );
    }
}

pub struct RacerTrafficSimulationPlugin;
impl Plugin for RacerTrafficSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, game::drive.in_set(game::DriveSet::Racers));
    }
}

pub struct RaceSimulationPlugin;
impl Plugin for RaceSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<game::DriveFrame>()
            .add_systems(
                FixedUpdate,
                game::begin_drive_step.in_set(game::DriveSet::Clock),
            )
            .add_systems(
                FixedUpdate,
                game::adjudicate_race.in_set(game::DriveSet::Results),
            );
    }
}

pub struct TrafficSimulationPlugin;
impl Plugin for TrafficSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            game::drive_traffic.in_set(game::DriveSet::Traffic),
        );
    }
}

pub struct NpcSimulationPlugin;
impl Plugin for NpcSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                crate::npc::knockdowns,
                crate::world_gen::hills::mounted::sync_cowboy_ragdolls,
            )
                .chain()
                .in_set(Step::Knockdowns),
        )
        .add_systems(
            FixedUpdate,
            (
                crate::environment::patrol,
                crate::world_gen::metropolis::pedestrians::update,
                crate::world_gen::metropolis::crossing_traffic,
            )
                .chain()
                .in_set(Step::Environment),
        );
    }
}

pub struct PoliceSimulationPlugin;
impl Plugin for PoliceSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (crate::police::think, crate::police::dismount)
                .chain()
                .in_set(Step::Police),
        );
    }
}

pub struct VehicleSimulationPlugin;
impl Plugin for VehicleSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (crate::vehicle::forces, recovery::remember_owned_motion)
                .chain()
                .in_set(Step::Vehicle),
        );
    }
}
