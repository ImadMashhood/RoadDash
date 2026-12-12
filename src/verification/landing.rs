//! Explicit native contact-entry fixture. Synthetic initial placement, real
//! production solver/admission; never a road-drop or user-feel certification.
use crate::{
    game::{Phase, Race, Rider},
    recovery::Recovery,
    vehicle::BikeState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

#[derive(Resource, Default)]
struct Landing {
    frames: u32,
    case: usize,
    owner: Option<Entity>,
    pad: Option<Entity>,
    start_tick: u64,
    active: bool,
    done: bool,
    solver_contact: bool,
    normals: Vec<[f32; 3]>,
    finite: bool,
    max_ragdoll_parts: usize,
    stages: Vec<String>,
    results: Vec<serde_json::Value>,
}
const DOWN: [f32; 3] = [0., 11., 20.];
const EPISODE_TICKS: u64 = 90;
const PAD_Y: f32 = 1000.;

pub(crate) fn install(app: &mut App) {
    app.init_resource::<Landing>()
        .add_systems(FixedUpdate, observe.after(PhysicsSet::Writeback))
        .add_systems(Update, review.after(crate::ui::update_ui));
}

#[allow(clippy::type_complexity)]
fn observe(
    mut state: ResMut<Landing>,
    context: ReadRapierContext,
    bodies: Query<(
        Entity,
        &Transform,
        &Velocity,
        Option<&crate::recovery::OwnedBody>,
    )>,
    recovery: Query<&Recovery>,
) {
    if !state.active {
        return;
    }
    let (Some(owner), Some(pad)) = (state.owner, state.pad) else {
        return;
    };
    if let Ok(context) = context.single()
        && let Some(pair) = context.contact_pair(owner, pad)
        && pair.has_any_active_contact()
    {
        state.solver_contact = true;
        for manifold in pair.manifolds().filter(|m| m.num_solver_contacts() > 0) {
            let normal = manifold.normal()
                * if pair.collider1() == Some(owner) {
                    -1.
                } else {
                    1.
                };
            if state.normals.len() < 16 {
                state.normals.push(normal.to_array());
            }
        }
    }
    for (entity, pose, velocity, owned) in &bodies {
        if entity == owner || owned.is_some_and(|body| body.owner == owner) {
            state.finite &= pose.translation.is_finite()
                && pose.rotation.is_finite()
                && velocity.linear.is_finite()
                && velocity.angular.is_finite();
        }
    }
    if let Ok(rec) = recovery.get(owner) {
        state.max_ragdoll_parts = state.max_ragdoll_parts.max(rec.parts.len());
        let stage = format!("{:?}", rec.stage);
        if state.stages.last() != Some(&stage) {
            state.stages.push(stage);
        }
    }
}

fn review(world: &mut World) {
    let mut state = world
        .remove_resource::<Landing>()
        .expect("landing fixture resource");
    if state.done {
        world.insert_resource(state);
        return;
    }
    if world
        .get_resource::<State<crate::runtime::AppScreen>>()
        .is_some_and(|s| {
            matches!(
                s.get(),
                crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
            )
        })
    {
        world.insert_resource(state);
        return;
    }
    state.frames += 1;
    if state.frames > 2400 {
        finish(
            world,
            &mut state,
            Some("native fixture timed out waiting for fixed simulation after readiness"),
        );
        world.insert_resource(state);
        return;
    }
    if !state.active {
        if state.owner.is_none() {
            let owners: Vec<_> = world
                .query::<(Entity, &Rider)>()
                .iter(world)
                .map(|(e, rider)| (e, rider.id))
                .collect();
            state.owner = owners.iter().find(|(_, id)| *id == 0).map(|(e, _)| *e);
            let Some(_) = state.owner else {
                world.insert_resource(state);
                return;
            };
            for (entity, id) in owners {
                if id != 0 {
                    world.despawn(entity);
                }
            }
            let art = world.resource::<crate::world::Art>();
            let (mesh, material) = (art.cube.clone(), art.dark.clone());
            state.pad = Some(
                world
                    .spawn((
                        Name::new("synthetic native landing contact pad"),
                        crate::world::Ground,
                        RigidBody::Fixed,
                        Collider::cuboid(100., 0.5, 100.),
                        Transform::from_xyz(0., PAD_Y - 0.5, 0.),
                        Visibility::default(),
                    ))
                    .with_children(|parent| {
                        parent.spawn((
                            Mesh3d(mesh),
                            MeshMaterial3d(material),
                            Transform::from_scale(Vec3::new(200., 1., 200.)),
                        ));
                    })
                    .id(),
            );
        }
        let owner = state.owner.unwrap();
        if world.get::<BikeState>(owner).is_none() {
            if *world.resource::<crate::vehicle::VehiclePhysicsAdapter>()
                != crate::vehicle::VehiclePhysicsAdapter::Dynamic
            {
                finish(
                    world,
                    &mut state,
                    Some("fixture requires the production dynamic vehicle adapter"),
                );
            }
            world.insert_resource(state);
            return;
        }
        let incoming = Vec3::NEG_Y * DOWN[state.case];
        let pose = Transform::from_xyz(0., PAD_Y - 0.48, 0.);
        // Exactly one initial placement and velocity per episode. The accepted
        // dynamic chassis bottom is root+.47:1cm shallow contact entry ensures
        // the zero-descent control also obtains a real solver contact.
        *world.get_mut::<Transform>(owner).unwrap() = pose;
        *world.get_mut::<Velocity>(owner).unwrap() = Velocity::linear(incoming);
        *world.get_mut::<Recovery>(owner).unwrap() = Recovery::default();
        {
            let mut rider = world.get_mut::<Rider>(owner).unwrap();
            rider.immunity = 0.;
            rider.speed = 0.;
            rider.motion_velocity = incoming;
            rider.drive_intent = default();
            rider.steering = default();
        }
        {
            let mut bike = world.get_mut::<BikeState>(owner).unwrap();
            bike.position = pose.translation;
            bike.velocity = incoming;
            bike.impact_velocity = incoming;
            bike.was_riding = true;
            bike.yaw = 0.;
            bike.lean = 0.;
        }
        world.get_mut::<ExternalForce>(owner).unwrap().force = Vec3::ZERO;
        world.get_mut::<ExternalForce>(owner).unwrap().torque = Vec3::ZERO;
        if let Some(mut history) = world.get_mut::<crate::runtime::PoseHistory>(owner) {
            history.previous = pose;
            history.current = pose;
        }
        world.resource_mut::<Race>().phase = Phase::Racing;
        crate::authority::begin_race(world);
        state.start_tick = world.resource::<crate::runtime::SimulationClock>().ticks;
        state.active = true;
        state.finite = true;
        state.solver_contact = false;
        state.max_ragdoll_parts = 0;
        state.normals.clear();
        state.stages.clear();
        println!(
            "Native landing contact entry: case={} initial_down_mps={} synthetic_overlap_m=0.01 pad_y={PAD_Y}; no further fixture forces/poses",
            state.case, DOWN[state.case]
        );
        world.insert_resource(state);
        return;
    }
    let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
    if tick - state.start_tick < EPISODE_TICKS {
        world.insert_resource(state);
        return;
    }
    let (epoch, events): (_, Vec<_>) = {
        let journal = &world.resource::<crate::authority::Authority>().journal;
        (
            journal.epoch(),
            journal
                .events()
                .filter_map(|event| match event {
                    rr_core::events::Event::CrashStarted(crash) if crash.racer.slot() == 0 => {
                        Some(*crash)
                    }
                    _ => None,
                })
                .collect(),
        )
    };
    let observations: Vec<_> = world
        .resource::<crate::recovery::CrashThresholds>()
        .observations()
        .filter(|o| o.racer == 0 && o.tick > state.start_tick)
        .copied()
        .collect();
    let extreme = state.case == 2;
    let expected_parts = if world.resource::<crate::biomechanics::Settings>().enabled {
        16
    } else {
        11
    };
    let measured_extreme = observations.iter().any(|o| {
        o.crash
            && o.downward_relative_mps >= 50. / 3.6
            && o.normal_closing_mps >= 50. / 3.6
            && o.support_normal[1] >= std::f32::consts::FRAC_1_SQRT_2
    });
    let pass = state.solver_contact
        && state.finite
        && events.len() == usize::from(extreme)
        && if extreme {
            measured_extreme && state.max_ragdoll_parts == expected_parts
        } else {
            observations.iter().all(|o| !o.crash) && state.max_ragdoll_parts == 0
        };
    state.results.push(serde_json::json!({"initial_down_mps":DOWN[state.case],"start_tick":state.start_tick,
        "end_tick":tick,"actual_solver_contact":state.solver_contact,"support_normals":state.normals,
        "raw_landing_observations":observations,"event_epoch":epoch,"crash_started":events,
        "crash_started_count":events.len(),"finite_owned_bodies":state.finite,
        "initialized_ragdoll_parts":state.max_ragdoll_parts,"expected_extreme_parts":expected_parts,
        "stages":state.stages,"passed":pass}));
    if !pass {
        finish(
            world,
            &mut state,
            Some("real contact/event/velocity/rig gate failed; inspect case observations"),
        );
    } else if extreme {
        finish(world, &mut state, None);
    } else {
        state.case += 1;
        state.active = false;
    }
    world.insert_resource(state);
}
fn finish(world: &mut World, state: &mut Landing, failure: Option<&str>) {
    state.done = true;
    let baseline = !world.resource::<crate::biomechanics::Settings>().enabled;
    let report = serde_json::json!({"schema_version":1,"passed":failure.is_none(),"failure":failure,
        "baseline":baseline,"fixture":"synthetic1cm initial chassis contact entry on isolated fixed pad; real production solver/policy; no post-setup fixture forces/poses",
        "episode_ticks":EPISODE_TICKS,"natural_recovery":"not certified by90tick episode; separate standard native recovery smoke remains required",
        "cases":state.results});
    let path = format!(
        "screenshots/extreme-landing-{}.json",
        if baseline { "baseline" } else { "default" }
    );
    std::fs::create_dir_all("screenshots").expect("native landing receipt directory");
    std::fs::write(&path, serde_json::to_vec_pretty(&report).unwrap())
        .expect("native landing receipt");
    println!(
        "Native landing verification passed={} report={path} failure={failure:?}",
        failure.is_none()
    );
    world.write_message(if failure.is_none() {
        AppExit::Success
    } else {
        AppExit::error()
    });
}
