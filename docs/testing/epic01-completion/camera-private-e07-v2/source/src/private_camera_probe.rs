//! PRIVATE P04-004 observation only. No authoritative or presentation transform writes.
use crate::{
    game::{ChaseCamera, Race, Rider},
    runtime::{PoseHistory, SimulationClock, VisualRoot},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use std::{collections::BTreeMap, time::Instant};
#[derive(Resource, Default)]
pub struct CameraDecision(pub(crate) Option<serde_json::Value>);
#[derive(Resource)]
struct Probe {
    rows: Vec<serde_json::Value>,
    before: BTreeMap<u64, Vec<u32>>,
    body_states: Vec<BTreeMap<u64, Vec<u32>>>,
    input_anchors: serde_json::Value,
    previous_tick: Option<u64>,
    started: Instant,
    last_wall: Instant,
    output: String,
    limit: usize,
    finished: bool,
    armed: bool,
}
#[derive(Resource, Default)]
pub(crate) struct CameraFrameStamp {
    pub frame: u64,
    pub tick: u64,
    pub active_tick: u64,
}
pub struct CameraProbe;
impl Plugin for CameraProbe {
    fn build(&self, app: &mut App) {
        let Ok(output) = std::env::var("ROADDASH_CAMERA_PROBE") else {
            return;
        };
        // Explicit functional render-clock control only. No physical refresh claim.
        if let Ok(rate) = std::env::var("ROADDASH_CAMERA_PROBE_CLOCK_HZ") {
            let rate: u32 = rate.parse().expect("clock must be120 or144");
            assert!([120, 144].contains(&rate));
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / f64::from(rate)),
            ));
        }
        app.init_resource::<CameraDecision>()
            .init_resource::<CameraFrameStamp>()
            .insert_resource(Probe {
                rows: vec![],
                before: BTreeMap::new(),
                body_states: vec![],
                input_anchors: serde_json::Value::Null,
                previous_tick: None,
                started: Instant::now(),
                last_wall: Instant::now(),
                output,
                limit: 6000,
                finished: false,
                armed: false,
            })
            .add_systems(PostUpdate, before_camera.before(crate::game::camera))
            .add_systems(Last, after_propagation);
    }
}
fn body_bits(world: &mut World) -> BTreeMap<u64, Vec<u32>> {
    let mut q = world.query::<(Entity, &RigidBody, &Transform, Option<&Velocity>)>();
    q.iter(world)
        .filter(|(_, b, _, _)| **b != RigidBody::Fixed)
        .map(|(e, _, t, v)| {
            let mut values = Vec::from(t.translation.to_array());
            values.extend(t.rotation.to_array());
            values.extend(t.scale.to_array());
            if let Some(v) = v {
                values.extend(v.linear.to_array());
                values.extend(v.angular.to_array());
            }
            (e.to_bits(), values.into_iter().map(f32::to_bits).collect())
        })
        .collect()
}
fn before_camera(world: &mut World) {
    if world.resource::<Probe>().finished {
        return;
    }
    if !world.resource::<Probe>().armed {
        if !std::path::Path::new(&format!("{}.start", world.resource::<Probe>().output)).is_file() {
            return;
        }
        let mut probe = world.resource_mut::<Probe>();
        probe.armed = true;
        probe.started = Instant::now();
        probe.last_wall = probe.started;
    }
    let anchors = camera_input_anchors(world);
    world.resource_mut::<Probe>().input_anchors = anchors;
    let before = body_bits(world);
    world.resource_mut::<Probe>().before = before;
    world.resource_mut::<CameraDecision>().0 = None;
}
pub(crate) fn after_propagation(world: &mut World) {
    if !world.resource::<Probe>().armed || world.resource::<Probe>().finished {
        return;
    }
    let after = body_bits(world);
    let decision = world.resource_mut::<CameraDecision>().0.take();
    let tick = world.resource::<SimulationClock>().ticks;
    let active_tick = world.resource::<SimulationClock>().active_ticks;
    let fixed = world.resource::<Time<Fixed>>();
    let alpha = fixed.overstep_fraction();
    let fixed_elapsed = fixed.elapsed_secs_f64();
    let virtual_delta = world.resource::<Time>().delta_secs_f64();
    let phase = format!("{:?}", world.resource::<Race>().phase);
    let mut camera_query =
        world.query_filtered::<(&Camera, &Transform, &GlobalTransform), With<ChaseCamera>>();
    let cameras: Vec<_> = camera_query.iter(world).collect();
    let camera = if cameras.len() == 1 {
        let (camera, local, global) = cameras[0];
        let focus = decision
            .as_ref()
            .and_then(|d| d.get("focus"))
            .and_then(|v| serde_json::from_value::<[f32; 3]>(v.clone()).ok())
            .map(Vec3::from_array);
        Some(
            serde_json::json!({"local_matrix":local.to_matrix().to_cols_array(),"final_propagated_matrix":global.to_matrix().to_cols_array(),"logical_viewport":camera.logical_viewport_size().map(|v|v.to_array()),"actual_focus_viewport_px":focus.and_then(|p|camera.world_to_viewport(global,p).ok()).map(|v|v.to_array())}),
        )
    } else {
        None
    };
    let camera_count = cameras.len();
    let followed = decision
        .as_ref()
        .and_then(|d| d["followed_entity"].as_u64());
    let mut rider_query = world.query::<(Entity, &Rider, &Transform, Option<&PoseHistory>)>();
    let riders:Vec<_>=rider_query.iter(world).filter(|(e,_,_,_)|Some(e.to_bits())==followed).map(|(e,r,t,h)|serde_json::json!({"entity":e.to_bits(),"id":r.id,"route":r.route,"progress":r.progress,"speed":r.speed,"authoritative_matrix":t.to_matrix().to_cols_array(),"history_previous":h.map(|h|h.previous.to_matrix().to_cols_array()),"history_current":h.map(|h|h.current.to_matrix().to_cols_array())})).collect();
    let mut visual_query = world.query::<(Entity, &VisualRoot, &Transform, &GlobalTransform)>();
    let shown:Vec<_>=visual_query.iter(world).filter(|(_,v,_,_)|Some(v.owner.to_bits())==followed).map(|(e,v,t,g)|serde_json::json!({"entity":e.to_bits(),"owner":v.owner.to_bits(),"actual_local_matrix":t.to_matrix().to_cols_array(),"actual_propagated_matrix":g.to_matrix().to_cols_array()})).collect();
    let mut recovery_query = world.query::<(Entity, &crate::recovery::Recovery)>();
    let recovery = recovery_query
        .iter(world)
        .find(|(e, _)| Some(e.to_bits()) == followed)
        .map(|(_, r)| (format!("{:?}", r.stage), r.torso, r.runner));
    let recovery_bodies:Vec<_> = recovery.as_ref().into_iter().flat_map(|(_,torso,runner)|[torso,runner]).filter_map(|e|*e).map(|e|serde_json::json!({"entity":e.to_bits(),"physical_matrix":world.get::<Transform>(e).map(|t|t.to_matrix().to_cols_array()),"final_propagated_matrix":world.get::<GlobalTransform>(e).map(|g|g.to_matrix().to_cols_array()),"previous":world.get::<PoseHistory>(e).map(|h|h.previous.to_matrix().to_cols_array()),"current":world.get::<PoseHistory>(e).map(|h|h.current.to_matrix().to_cols_array())})).collect();
    let frame_index = world.resource::<Probe>().rows.len() as u64;
    *world.resource_mut::<CameraFrameStamp>() = CameraFrameStamp {
        frame: frame_index,
        tick,
        active_tick,
    };
    let mut probe = world.resource_mut::<Probe>();
    let now = Instant::now();
    let wall_delta = now.duration_since(probe.last_wall).as_secs_f64();
    probe.last_wall = now;
    let delta = probe
        .previous_tick
        .map(|previous| tick.saturating_sub(previous));
    probe.previous_tick = Some(tick);
    let before_bits = probe.before.clone();
    let unchanged = before_bits == after;
    let before_id = intern_body_state(&mut probe.body_states, before_bits);
    let after_id = if unchanged {
        before_id
    } else {
        intern_body_state(&mut probe.body_states, after.clone())
    };
    let row = serde_json::json!({"frame":probe.rows.len(),"tick":tick,"active_tick":active_tick,"input_anchors_before_camera":probe.input_anchors,"fixed_tick_delta":delta,"fixed_overstep_fraction":alpha,"fixed_elapsed_s":fixed_elapsed,"virtual_render_delta_s":virtual_delta,"wall_delta_s":wall_delta,"wall_elapsed_s":now.duration_since(probe.started).as_secs_f64(),"phase":phase,"camera_count":camera_count,"camera":camera,"production_decision":decision,"actual_visual_roots":shown,"recovery":recovery.as_ref().map(|r|&r.0),"actual_recovery_bodies":recovery_bodies,"riders":riders,"authoritative_body_transform_velocity_unchanged_during_presentation":unchanged,"body_state_before":before_id,"body_state_after":after_id,"pre_body_count":probe.before.len(),"post_body_count":after.len()});
    probe.rows.push(row);
    // Flush ONLY on an explicit stop file or bounded completion. No quit/kill or per-frame I/O.
    if probe.rows.len() >= probe.limit
        || std::path::Path::new(&format!("{}.stop", probe.output)).is_file()
    {
        let report = serde_json::json!({"scope":"actual production camera and final propagated poses; functional software clock, NOT physical120/144Hz display or human readability proof","rows":probe.rows,"body_states_exact_u32_bits":probe.body_states});
        match serde_json::to_vec(&report)
            .map_err(|e| e.to_string())
            .and_then(|bytes| std::fs::write(&probe.output, bytes).map_err(|e| e.to_string()))
        {
            Ok(()) => probe.finished = true,
            Err(e) => error!("camera probe flush failed: {e}"),
        }
    }
}

fn intern_body_state(
    states: &mut Vec<BTreeMap<u64, Vec<u32>>>,
    bits: BTreeMap<u64, Vec<u32>>,
) -> usize {
    if states.last().is_some_and(|last| last == &bits) {
        return states.len() - 1;
    }
    let id = states.len();
    states.push(bits);
    id
}

#[cfg(test)]
pub(crate) fn install_test_observers(app: &mut App) {
    app.init_resource::<CameraDecision>()
        .init_resource::<CameraFrameStamp>()
        .insert_resource(Probe {
            rows: vec![],
            before: BTreeMap::new(),
            body_states: vec![],
            input_anchors: serde_json::Value::Null,
            previous_tick: None,
            started: Instant::now(),
            last_wall: Instant::now(),
            output: format!("/tmp/UNWRITTEN-camera-control-{}", std::process::id()),
            limit: 10000,
            finished: false,
            armed: true,
        })
        .add_systems(PostUpdate, before_camera.before(crate::game::camera))
        .add_systems(Last, after_propagation);
}
#[cfg(test)]
pub(crate) fn observed_test_report(world: &World) -> serde_json::Value {
    let probe = world.resource::<Probe>();
    serde_json::json!({"rows":probe.rows,"body_states_exact_u32_bits":probe.body_states})
}

fn camera_input_anchors(world: &mut World) -> serde_json::Value {
    let mut riders = world.query::<(Entity, &Rider, &crate::recovery::Recovery)>();
    let sources:Vec<_>=riders.iter(world).map(|(entity,rider,recovery)|{
        let recovering=recovery.stage!=crate::recovery::RecoveryStage::Riding;
        let source=if recovering{recovery.torso.or(recovery.runner)}else{Some(entity)};
        let pose=source.and_then(|e|world.get::<Transform>(e));
        let history=source.and_then(|e|world.get::<PoseHistory>(e));
        let (road,_)=world.resource::<crate::track::Track>().sample_route(rider.route,rider.progress,rider.lane);
        serde_json::json!({"rider_entity":entity.to_bits(),"rider_id":rider.id,"recovering":recovering,"stage":format!("{:?}",recovery.stage),"source_entity":source.map(Entity::to_bits),"source_translation":pose.map(|t|t.translation.to_array()),"source_rotation":pose.map(|t|t.rotation.to_array()),"previous_translation":history.map(|h|h.previous.translation.to_array()),"current_translation":history.map(|h|h.current.translation.to_array()),"previous_rotation":history.map(|h|h.previous.rotation.to_array()),"current_rotation":history.map(|h|h.current.rotation.to_array()),"actual_road_fallback":road.to_array()})
    }).collect();
    let fixed = world.resource::<Time<Fixed>>();
    serde_json::json!({"fixed_overstep_fraction":fixed.overstep_fraction(),"fixed_elapsed_s":fixed.elapsed_secs_f64(),"fixed_timestep_s":fixed.timestep().as_secs_f64(),"sources":sources})
}
