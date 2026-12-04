//! Reproducible real-backend fixtures. Reports observations, never fabricates acceptance.
use super::*;
use bevy::ecs::system::RunSystemOnce;
use serde::Serialize;
mod peak_snapshot;
#[derive(Clone, Copy)]
pub enum Scenario {
    Drop,
    LimbForce,
    TorsoPush,
    HingeStress,
    EjectionLow,
    EjectionHigh,
    Tumble,
    Wall,
    Pileup,
}
impl Scenario {
    pub const ALL: [Self; 9] = [
        Self::Drop,
        Self::LimbForce,
        Self::TorsoPush,
        Self::HingeStress,
        Self::EjectionLow,
        Self::EjectionHigh,
        Self::Tumble,
        Self::Wall,
        Self::Pileup,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Drop => "drop",
            Self::LimbForce => "limb_force",
            Self::TorsoPush => "torso_push",
            Self::HingeStress => "hinge_stress",
            Self::EjectionLow => "ejection_low",
            Self::EjectionHigh => "ejection_high",
            Self::Tumble => "road_tumble",
            Self::Wall => "static_wall",
            Self::Pileup => "fifteen_crashes",
        }
    }
}
#[derive(Clone, Serialize, Debug)]
pub struct Measurement {
    pub scenario: String,
    pub mode: String,
    pub fixed_executor: String,
    pub bodies: usize,
    pub simulated_seconds: f32,
    pub max_anchor_error_m: f32,
    pub final_anchor_error_m: f32,
    pub max_limit_excess_rad: f32,
    pub max_speed_mps: f32,
    pub peak_speed_part: usize,
    pub peak_angular_part: usize,
    pub peak_angular_radps: f32,
    pub max_elbow_flex_rad: f32,
    pub max_knee_flex_rad: f32,
    pub physics_substeps: usize,
    pub extra_solver_iterations: usize,
    pub final_max_speed_mps: f32,
    pub final_max_angular_radps: f32,
    pub sleeping_bodies: usize,
    pub resting_ragdolls: usize,
    pub finite: bool,
    pub initial_mass_kg: f32,
    pub initial_momentum_error: f32,
    pub peak_mechanical_energy_j: f64,
    pub initial_mechanical_energy_j: f64,
    pub headless_wall_ms: f64,
}
pub(super) fn art() -> crate::world::Art {
    crate::world::Art {
        models: None,
        props: None,
        cube: Handle::default(),
        sphere: Handle::default(),
        wheel: Handle::default(),
        dark: Handle::default(),
        metal: Handle::default(),
        white: Handle::default(),
        colors: vec![Handle::default(); 15],
        helmets: vec![Handle::default(); 15],
        bike_colors: vec![Handle::default(); 15],
    }
}
pub fn fixture(enabled: bool, scenario: Scenario) -> App {
    fixture_impl(enabled, scenario, true)
}
#[cfg(test)]
pub(super) fn physical_fixture(enabled: bool, scenario: Scenario) -> App {
    fixture_impl(enabled, scenario, false)
}
fn fixture_impl(enabled: bool, scenario: Scenario, presentation: bool) -> App {
    let mut app = App::new();
    let settings = Settings {
        enabled,
        ..Settings::selected().expect("validated lab settings")
    };
    let substeps = if enabled {
        settings.config.physics_substeps
    } else {
        3
    };
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        RapierPhysicsPlugin::<crate::crash_behavior::ReleaseHooks>::default().in_fixed_schedule(),
        BiomechanicsPlugin,
    ))
    .insert_resource(settings);
    if presentation {
        app.insert_resource(art());
    } else {
        // Resource entities are allocated before actors in both production paths.
        app.init_resource::<crate::actors::PendingHumans>();
    }
    app.insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(TimestepMode::Fixed {
            dt: 1.0 / 60.0,
            substeps,
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ))
        .configure_sets(
            FixedUpdate,
            crate::runtime::SimSet::Gameplay.before(PhysicsSet::SyncBackend),
        );
    app.add_systems(
        FixedUpdate,
        crate::recovery::constrain_crash_energy.after(PhysicsSet::Writeback),
    );
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(500.0, 0.5, 500.0),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
    if matches!(scenario, Scenario::Wall | Scenario::Tumble) {
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(8.0, 1.0, 0.6),
            Transform::from_xyz(0.0, 1.0, 9.0),
        ));
    }
    let count = if matches!(scenario, Scenario::Pileup) {
        15
    } else {
        1
    };
    app.world_mut()
        .run_system_once(
            move |mut commands: Commands, art: Option<Res<crate::world::Art>>| {
                for i in 0..count {
                    let velocity = match scenario {
                        Scenario::EjectionLow => Vec3::Z * 8.0,
                        Scenario::EjectionHigh => Vec3::Z * 75.0,
                        Scenario::Tumble | Scenario::Wall => Vec3::Z * 18.0,
                        _ => Vec3::ZERO,
                    };
                    let owner = commands
                        .spawn((
                            Velocity {
                                linear: velocity,
                                angular: if matches!(scenario, Scenario::Tumble) {
                                    Vec3::X * 2.0
                                } else {
                                    Vec3::ZERO
                                },
                            },
                            ImpactSeverity(0.4),
                        ))
                        .id();
                    let origin = Vec3::new((i % 5) as f32 * 1.6, 2.5, (i / 5) as f32 * 2.5);
                    if presentation {
                        crate::recovery::humanoid(
                            &mut commands,
                            art.as_ref().expect("presentation fixture Art"),
                            owner,
                            4,
                            origin,
                            Quat::IDENTITY,
                            velocity,
                        );
                    } else {
                        crate::recovery::humanoid_physical(
                            &mut commands,
                            owner,
                            4,
                            origin,
                            Quat::IDENTITY,
                            velocity,
                        );
                    }
                }
            },
        )
        .unwrap();
    let w = app.world_mut();
    let records: Vec<_> = w
        .query::<(Entity, &Transform, &Velocity, &OwnedBody)>()
        .iter(w)
        .map(|(e, t, v, _)| (e, *t, *v))
        .collect();
    for (e, t, v) in records {
        w.entity_mut(e)
            .insert((ReadMassProperties::default(), Sleeping::default()));
        if !matches!(
            scenario,
            Scenario::LimbForce | Scenario::TorsoPush | Scenario::HingeStress
        ) {
            w.entity_mut(e).insert(crate::recovery::CrashEnvelope::new(
                v.linear,
                t.translation,
                t.rotation,
                Vec3::Z,
            ));
        }
    }
    initialize(app.world_mut());
    let w = app.world_mut();
    let inertia: Vec<_> = w
        .query::<(Entity, &Collider, &ColliderMassProperties)>()
        .iter(w)
        .filter_map(|(e, c, m)| {
            let ColliderMassProperties::Mass(m) = m else {
                return None;
            };
            let p = c.raw.mass_properties(1.0);
            let i = p.principal_inertia() * (*m / p.mass());
            let q = p.principal_inertia_local_frame;
            Some((
                e,
                LabInertia {
                    principal: Vec3::new(i.x, i.y, i.z),
                    frame: q,
                },
            ))
        })
        .collect();
    for (e, i) in inertia {
        w.entity_mut(e).insert(i);
    }
    crate::configure_fixed_executor(&mut app);
    app
}
fn mass(world: &World, e: Entity) -> f32 {
    match world.get::<ColliderMassProperties>(e) {
        Some(ColliderMassProperties::Mass(m)) => *m,
        _ => 0.0,
    }
}
#[derive(Component)]
struct LabInertia {
    principal: Vec3,
    frame: Quat,
}
fn energy(world: &World, e: Entity, t: &Transform, v: &Velocity) -> f64 {
    let m = mass(world, e) as f64;
    let angular = world.get::<LabInertia>(e).map_or(0.0, |p| {
        let omega = (t.rotation * p.frame).inverse() * v.angular;
        (omega.as_dvec3() * omega.as_dvec3() * p.principal.as_dvec3()).element_sum() * 0.5
    });
    m * (0.5 * v.linear.length_squared() as f64 + 9.81 * t.translation.y as f64) + angular
}
pub fn measure(enabled: bool, scenario: Scenario, ticks: usize) -> Measurement {
    measure_app(
        fixture(enabled, scenario),
        enabled,
        scenario,
        ticks,
        |_, _, _| {},
    )
}
fn measure_app(
    mut app: App,
    enabled: bool,
    scenario: Scenario,
    ticks: usize,
    mut observe: impl FnMut(usize, &mut App, &Measurement),
) -> Measurement {
    let capture_anchor_peak = peak_snapshot::enabled();
    let mut anchor_peak = None;
    let config = app.world().resource::<Settings>().config.clone();
    let fixed_executor = if std::env::var("ROADDASH_FIXED_EXECUTOR").as_deref() == Ok("multi") {
        "MultiThreaded"
    } else {
        "SingleThreaded"
    }
    .to_string();
    let w = app.world_mut();
    let initial: Vec<_> = w
        .query::<(Entity, &Transform, &Velocity, &OwnedBody)>()
        .iter(w)
        .map(|(e, t, v, _)| (e, *t, *v))
        .collect();
    let mass_total = initial.iter().map(|(e, _, _)| mass(w, *e)).sum::<f32>();
    let momentum = initial
        .iter()
        .map(|(e, _, v)| v.linear * mass(w, *e))
        .sum::<Vec3>();
    let expected = initial
        .iter()
        .map(|(e, _, _)| {
            let o = w.get::<OwnedBody>(*e).unwrap();
            w.get::<Velocity>(o.owner).map_or(Vec3::ZERO, |v| v.linear) * mass(w, *e)
        })
        .sum::<Vec3>();
    let mut result = Measurement {
        scenario: scenario.name().into(),
        mode: if enabled { "biomechanical" } else { "baseline" }.into(),
        fixed_executor,
        bodies: initial.len(),
        simulated_seconds: ticks as f32 / 60.0,
        max_anchor_error_m: 0.0,
        final_anchor_error_m: 0.0,
        max_limit_excess_rad: 0.0,
        max_speed_mps: 0.0,
        peak_speed_part: 0,
        peak_angular_part: 0,
        peak_angular_radps: 0.0,
        max_elbow_flex_rad: 0.0,
        max_knee_flex_rad: 0.0,
        physics_substeps: if enabled { config.physics_substeps } else { 3 },
        extra_solver_iterations: if enabled {
            config.extra_solver_iterations
        } else {
            0
        },
        final_max_speed_mps: 0.0,
        final_max_angular_radps: 0.0,
        sleeping_bodies: 0,
        resting_ragdolls: 0,
        finite: true,
        initial_mass_kg: mass_total,
        initial_momentum_error: (momentum - expected).length(),
        peak_mechanical_energy_j: 0.0,
        initial_mechanical_energy_j: initial.iter().map(|(e, t, v)| energy(w, *e, t, v)).sum(),
        headless_wall_ms: 0.0,
    };
    let start = std::time::Instant::now();
    for tick in 0..ticks {
        if tick == 30 {
            let target = match scenario {
                Scenario::LimbForce => Some((4, Vec3::new(0.0, 0.0, 4.0), Vec3::X)),
                Scenario::HingeStress => Some((8, Vec3::ZERO, Vec3::new(-2.0, 1.0, 1.0))),
                Scenario::TorsoPush => Some((0, Vec3::Z * 45.0, Vec3::ZERO)),
                _ => None,
            };
            if let Some((part, impulse, torque_impulse)) = target {
                let w = app.world_mut();
                let e = w
                    .query::<(Entity, &Candidate)>()
                    .iter(w)
                    .find(|(_, c)| c.0 == part)
                    .map(|(e, _)| e)
                    .unwrap();
                w.entity_mut(e).insert(ExternalImpulse {
                    impulse,
                    torque_impulse,
                });
            }
        }
        app.update();
        let w = app.world_mut();
        let records: Vec<_> = w
            .query::<(Entity, &Transform, &Velocity, &OwnedBody)>()
            .iter(w)
            .map(|(e, t, v, _)| (e, *t, *v))
            .collect();
        let mut total = 0.0;
        result.final_anchor_error_m = 0.0;
        result.final_max_speed_mps = 0.0;
        result.final_max_angular_radps = 0.0;
        for (e, t, v) in records {
            result.finite &= t.translation.is_finite()
                && t.rotation.is_finite()
                && v.linear.is_finite()
                && v.angular.is_finite();
            if v.linear.length() > result.max_speed_mps {
                result.peak_speed_part = w
                    .get::<Segment>(e)
                    .map_or_else(|| w.get::<Candidate>(e).map_or(0, |c| c.0), |s| s.part);
            }
            if v.angular.length() > result.peak_angular_radps {
                result.peak_angular_part = w
                    .get::<Segment>(e)
                    .map_or_else(|| w.get::<Candidate>(e).map_or(0, |c| c.0), |s| s.part);
            }
            result.max_speed_mps = result.max_speed_mps.max(v.linear.length());
            result.peak_angular_radps = result.peak_angular_radps.max(v.angular.length());
            result.final_max_speed_mps = result.final_max_speed_mps.max(v.linear.length());
            result.final_max_angular_radps = result.final_max_angular_radps.max(v.angular.length());
            total += energy(w, e, &t, &v);
            if let Some(j) = w.get::<ImpulseJoint>(e) {
                let p = w.get::<Transform>(j.parent).unwrap();
                let raw: &GenericJoint = j.data.as_ref();
                let error = p
                    .transform_point(raw.local_anchor1())
                    .distance(t.transform_point(raw.local_anchor2()));
                if capture_anchor_peak && error > result.max_anchor_error_m {
                    anchor_peak = Some(peak_snapshot::capture(w, e, tick + 1, error));
                }
                result.max_anchor_error_m = result.max_anchor_error_m.max(error);
                result.final_anchor_error_m = result.final_anchor_error_m.max(error);
                let angles = coordinates(p.rotation.inverse() * t.rotation);
                if let Some(c) = w.get::<Candidate>(e) {
                    if matches!(c.0, 4 | 6) {
                        result.max_elbow_flex_rad = result.max_elbow_flex_rad.max(-angles.x);
                    }
                    if matches!(c.0, 8 | 10) {
                        result.max_knee_flex_rad = result.max_knee_flex_rad.max(angles.x);
                    }
                }
                for (i, axis) in AXES.into_iter().enumerate() {
                    if let Some(l) = raw.limits(axis) {
                        let excess = (l.min - angles[i]).max(angles[i] - l.max).max(0.0);
                        result.max_limit_excess_rad = result.max_limit_excess_rad.max(excess);
                    }
                }
            }
        }
        result.peak_mechanical_energy_j = result.peak_mechanical_energy_j.max(total);
        observe(tick + 1, &mut app, &result);
    }
    let w = app.world_mut();
    result.sleeping_bodies = w
        .query::<(&OwnedBody, &Sleeping)>()
        .iter(w)
        .filter(|(_, s)| s.sleeping)
        .count();
    result.resting_ragdolls = w
        .query::<&Brain>()
        .iter(w)
        .filter(|b| b.control.state == rr_core::biomechanics::State::Resting)
        .count();
    result.headless_wall_ms = start.elapsed().as_secs_f64() * 1000.0;
    #[cfg(test)]
    if enabled && matches!(scenario, Scenario::Pileup) && result.sleeping_bodies != result.bodies {
        // Observation only: keep every force, timestep, sleep threshold and assertion intact.
        let mut owners = std::collections::BTreeMap::<u64, (usize, usize, f32, f32)>::new();
        for (owned, velocity, sleeping) in w.query::<(&OwnedBody, &Velocity, &Sleeping)>().iter(w) {
            let row = owners.entry(owned.owner.to_bits()).or_default();
            row.0 += 1;
            row.1 += usize::from(sleeping.sleeping);
            row.2 = row.2.max(velocity.linear.length());
            row.3 = row.3.max(velocity.angular.length());
        }
        println!(
            "BIOMECH_PILEUP_PLATFORM ticks={ticks} os={} arch={} cpus={:?} parallel_physics={}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            std::thread::available_parallelism(),
            cfg!(feature = "parallel_physics")
        );
        for (owned, brain, pilot) in w.query::<(&OwnedBody, &Brain, &velocity::Pilot)>().iter(w) {
            println!(
                "BIOMECH_PILEUP_OWNER owner={} bodies_sleeping_max_linear_max_angular={:?} control={:?} supported={} pilot_supported={}",
                owned.owner.to_bits(),
                owners.get(&owned.owner.to_bits()),
                brain.control,
                brain.supported,
                pilot.supported
            );
        }
    }
    if capture_anchor_peak {
        peak_snapshot::emit(anchor_peak, &result);
    }
    #[cfg(test)]
    {
        let counts = w
            .query::<&RapierContextSimulation>()
            .single(w)
            .map(|context| context.ccd_solver.private_legacy_heap_coverage())
            .ok();
        eprintln!(
            "PRIVATE_LAB_COVERAGE {}",
            serde_json::json!({
                "scenario":result.scenario,"mode":result.mode,"counts_entered_committed_fallback_minprogress_nonfinite":counts,
                "observation_only_after_measurement":true
            })
        );
    }
    result
}
/// Keep the 15-second checkpoint and the eventual sleep deadline on one trajectory.
#[cfg(test)]
pub(super) fn pileup_settling(multithreaded: bool) -> (Measurement, Measurement, Option<usize>) {
    let mut app = fixture(true, Scenario::Pileup);
    use bevy::ecs::schedule::{MultiThreadedExecutor, SingleThreadedExecutor};
    app.edit_schedule(FixedUpdate, |schedule| {
        if multithreaded {
            schedule.set_executor(MultiThreadedExecutor::new());
        } else {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    });
    let mut checkpoint = None;
    let mut first_all_sleep = None;
    let start = std::time::Instant::now();
    let final_state = measure_app(
        app,
        true,
        Scenario::Pileup,
        1800,
        |tick, app, observation| {
            let w = app.world_mut();
            let sleeping = w
                .query::<(&OwnedBody, &Sleeping)>()
                .iter(w)
                .filter(|(_, s)| s.sleeping)
                .count();
            if sleeping == 240 && first_all_sleep.is_none() {
                first_all_sleep = Some(tick);
            }
            if tick == 900 {
                let mut snapshot = observation.clone();
                snapshot.simulated_seconds = tick as f32 / 60.;
                snapshot.sleeping_bodies = sleeping;
                snapshot.resting_ragdolls = w
                    .query::<&Brain>()
                    .iter(w)
                    .filter(|b| b.control.state == rr_core::biomechanics::State::Resting)
                    .count();
                snapshot.headless_wall_ms = start.elapsed().as_secs_f64() * 1000.;
                checkpoint = Some(snapshot);
            }
        },
    );
    (checkpoint.unwrap(), final_state, first_all_sleep)
}

pub fn run(path: &std::path::Path) -> Result<(), String> {
    let mut results = vec![];
    for scenario in Scenario::ALL {
        for enabled in [false, true] {
            let r = measure(enabled, scenario, 900);
            println!(
                "RAGDOLL_LAB {} {} finite={} anchor_max={:0.4} final_speed={:0.3} asleep={}",
                r.scenario,
                r.mode,
                r.finite,
                r.max_anchor_error_m,
                r.final_max_speed_mps,
                r.sleeping_bodies
            );
            results.push(r);
        }
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(&results).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    if results.iter().any(|r| !r.finite) {
        return Err("non-finite ragdoll state".into());
    }
    Ok(())
}
