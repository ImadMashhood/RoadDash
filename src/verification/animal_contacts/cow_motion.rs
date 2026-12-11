//! Optional, read-only actual Cow driver/render-joint census. Not a trial verdict.
use super::{Species, Trial};
use bevy::{mesh::skinning::SkinnedMesh, prelude::*, world_serialization::WorldInstance};
use serde_json::{Value, json};
const MAX_ROWS: usize = 1024;
#[derive(Resource, Default)]
struct Motion {
    identity: Option<Value>,
    rows: Vec<Value>,
    start_elapsed: Option<f32>,
    period: Option<f32>,
    errors: Vec<String>,
    complete: bool,
}
pub(super) fn install(app: &mut App) {
    if std::env::var("ROADDASH_ANIMAL_COW_MOTION").as_deref() == Ok("1") {
        app.init_resource::<Motion>();
    }
}
fn transform(world: &World, entity: Entity) -> Result<Value, String> {
    let local = world
        .get::<Transform>(entity)
        .ok_or("missing actual local transform")?;
    if !local.is_finite() || !local.rotation.is_normalized() {
        return Err("actual local driver/joint has nonfinite or nonunit quaternion".into());
    }
    let angle = local.rotation.to_euler(EulerRot::XYZ).2;
    if !angle.is_finite() {
        return Err("actual local driver/joint Euler angle is nonfinite".into());
    }
    let global = world
        .get::<GlobalTransform>(entity)
        .ok_or("missing final propagated transform")?;
    let matrix = global.to_matrix().to_cols_array();
    if !local.is_finite() || matrix.iter().any(|x| !x.is_finite()) {
        return Err("nonfinite actual driver/joint transform".into());
    }
    Ok(
        json!({"entity":entity.to_bits(),"local_translation":local.translation.to_array(),
        "local_rotation":local.rotation.to_array(),"local_scale":local.scale.to_array(),
        "local_z_angle":angle,"final_matrix":matrix}),
    )
}
fn validate_role(slot: usize, role: Option<(usize, bool)>) -> Result<(), String> {
    let expected = (slot >= 2).then(|| ((slot - 2) / 2, (slot - 2) % 2 == 1));
    if role != expected {
        return Err(format!(
            "actual CowLeg role mismatch at driver slot{slot}: {role:?}"
        ));
    }
    Ok(())
}
pub(super) fn sample(world: &World, owner: Entity) -> Result<(Value, Value, f32), String> {
    use crate::{environment::Patrol, npc::Npc, props::ActorBinding};
    if !world.get::<Npc>(owner).is_some_and(Npc::active) {
        return Err("original selected Cow inactive; no reset attempted".into());
    }
    let speed = world
        .get::<Patrol>(owner)
        .ok_or("actual Cow Patrol absent")?
        .speed;
    if !speed.is_finite() || speed <= 0. {
        return Err("invalid actual gait speed".into());
    }
    // Production attach_visuals inserts a VisualRoot between owner and skin.
    let mut owner_stack = vec![owner];
    let mut owner_seen = std::collections::BTreeSet::new();
    let mut roots = Vec::new();
    while let Some(entity) = owner_stack.pop() {
        if !owner_seen.insert(entity) || owner_seen.len() > 4096 {
            return Err("original Cow ownership traversal bound/cycle".into());
        }
        if world.get::<ActorBinding>(entity).is_some() {
            roots.push(entity);
        }
        if let Some(children) = world.get::<Children>(entity) {
            owner_stack.extend(children.iter());
        }
    }
    if roots.len() != 1 {
        return Err("expected exactly one original standing Cow binding".into());
    }
    let root = roots[0];
    if !crate::props::cow_scene_ready(world, root) || !super::drawable(world, &[owner]) {
        return Err("actual original Cow scene/skin/material/tangent/visibility unready".into());
    }
    let (drivers, path) = world.get::<ActorBinding>(root).unwrap().snapshot();
    if drivers.len() != 10 {
        return Err("Cow binding must have ten actual drivers".into());
    }
    let mut distinct = std::collections::BTreeSet::new();
    for (slot, &driver) in drivers.iter().enumerate() {
        validate_role(
            slot,
            world
                .get::<crate::environment::CowLeg>(driver)
                .map(crate::environment::CowLeg::gait_role),
        )?;
        if !distinct.insert(driver)
            || world.get::<ChildOf>(driver).map(ChildOf::parent) != Some(owner)
            || world
                .get::<bevy_rapier3d::prelude::RigidBody>(driver)
                .is_some()
        {
            return Err("stale/foreign/physical Cow animation driver".into());
        }
    }
    let mut stack = vec![root];
    let mut visited = std::collections::BTreeSet::new();
    let mut meshes = Vec::new();
    let mut joints = Vec::new();
    while let Some(entity) = stack.pop() {
        if !visited.insert(entity) {
            return Err("duplicate Cow scene traversal".into());
        }
        if visited.len() > 4096 {
            return Err("Cow scene traversal bound".into());
        }
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter());
        }
        if let Some(mesh) = world.get::<Mesh3d>(entity) {
            let skin = world
                .get::<SkinnedMesh>(entity)
                .ok_or("actual Cow mesh is not skinned")?;
            if skin.joints.len() != 10 {
                return Err("actual Cow skin joint count changed".into());
            }
            if meshes.len() == 16 {
                return Err("actual Cow skin mesh export cap16".into());
            }
            meshes.push(
                json!({"entity":entity.to_bits(),"mesh":format!("{:?}",mesh.0.id()),
                "inverse_bindposes":format!("{:?}",skin.inverse_bindposes.id()),
                "joint_ids":skin.joints.iter().map(|e|e.to_bits()).collect::<Vec<_>>(),
                "actual_production_zip_mapping":drivers.iter().zip(&skin.joints).enumerate().map(|(slot,(&driver,&joint))|json!({
                    "binding_slot":slot,"driver":driver.to_bits(),"actual_CowLeg_role":world.get::<crate::environment::CowLeg>(driver).map(crate::environment::CowLeg::gait_role),
                    "scene_joint":joint.to_bits(),"scene_joint_name":world.get::<Name>(joint).map(Name::as_str),
                    "mapping_source":"props::drive_actor_skins zip(skin.joints,binding.drivers); actual CowLeg component supplies semantics, not GLTF source order"})).collect::<Vec<_>>()}),
            );
            joints.push(
                skin.joints[2..]
                    .iter()
                    .map(|&e| transform(world, e))
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
    }
    if meshes.is_empty() {
        return Err("no actual loaded Cow skin meshes".into());
    }
    let driver_rows = drivers[2..]
        .iter()
        .map(|&e| transform(world, e))
        .collect::<Result<Vec<_>, _>>()?;
    let identity = json!({"owner":owner.to_bits(),"root":root.to_bits(),"scene":format!("{:?}",world.get::<WorldAssetRoot>(root).unwrap().id()),
        "instance":format!("{:?}",**world.get::<WorldInstance>(root).unwrap()),"current_lod_path":path,
        "driver_ids":drivers.iter().map(|e|e.to_bits()).collect::<Vec<_>>(),"meshes":meshes});
    Ok((
        identity,
        json!({"actual_local_drivers_slots2_through9":driver_rows,"actual_final_skin_joints_slots2_through9":joints}),
        std::f32::consts::TAU / (speed * 2.2),
    ))
}
pub(super) fn observe(world: &mut World) {
    if !world.contains_resource::<Motion>() {
        return;
    }
    let trial = world.resource::<Trial>();
    if trial.done || trial.start.is_none() {
        return;
    }
    let Some(case) = trial.case.as_ref().ok() else {
        return;
    };
    if case.species != Species::Cow || !case.near {
        return;
    }
    let Some(target) = trial.target else {
        return;
    };
    let elapsed = world.resource::<crate::game::Race>().elapsed;
    let phase = world.resource::<crate::game::Race>().phase;
    let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
    let real_seconds = world.resource::<Time<Real>>().elapsed_secs_f64();
    world.resource_scope(|world, mut motion: Mut<Motion>| {
        if motion.complete || !motion.errors.is_empty() {
            return;
        }
        if !elapsed.is_finite() || !real_seconds.is_finite() {
            motion.errors.push("nonfinite captured scene time".into());
            return;
        }
        if phase != crate::game::Phase::Racing {
            motion
                .errors
                .push("natural scene left Racing during gait census".into());
            return;
        }
        if motion.rows.len() == MAX_ROWS {
            motion
                .errors
                .push("bounded render census full before two periods".into());
            return;
        }
        if !super::global_ready(world) {
            motion
                .errors
                .push("original global readiness lost; not bypassed".into());
            return;
        }
        match sample(world, target) {
            Err(reason) => motion.errors.push(reason),
            Ok((identity, mut row, period)) => {
                if let Some(old) = &motion.identity {
                    if *old != identity {
                        motion.errors.push(
                            "actual binding/instance/mesh identity changed during census".into(),
                        );
                        return;
                    }
                } else {
                    motion.identity = Some(identity);
                    motion.period = Some(period);
                }
                let start = *motion.start_elapsed.get_or_insert(elapsed);
                row["elapsed"] = json!(elapsed);
                row["tick"] = json!(tick);
                row["render_real_seconds"] = json!(real_seconds);
                motion.rows.push(row);
                motion.complete = elapsed - start >= 2. * period;
            }
        }
    });
}
fn metrics(rows: &[Value]) -> Value {
    let mut ranges = [[f64::INFINITY, f64::NEG_INFINITY]; 8];
    let mut upward_crossings: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::new());
    let mut previous: Option<[f64; 4]> = None;
    for row in rows {
        let mut upper = [0.; 4];
        for i in 0..8 {
            let Some(value) = row["actual_local_drivers_slots2_through9"][i]["local_z_angle"]
                .as_f64()
                .filter(|value| value.is_finite())
            else {
                return json!({"valid":false,"error":"captured angle missing/nonfinite","slot":i});
            };
            ranges[i][0] = ranges[i][0].min(value);
            ranges[i][1] = ranges[i][1].max(value);
            if i % 2 == 0 {
                upper[i / 2] = value;
            }
        }
        if let Some(old) = previous {
            for leg in 0..4 {
                if old[leg] <= 0. && upper[leg] > 0. {
                    let Some(time) = row["elapsed"].as_f64().filter(|time| time.is_finite()) else {
                        return json!({"valid":false,"error":"captured elapsed missing/nonfinite"});
                    };
                    upward_crossings[leg].push(time);
                }
            }
        }
        previous = Some(upper);
    }
    json!({"valid":true,"actual_slot_angle_min_max_rad":if rows.is_empty(){Value::Null}else{json!(ranges)},
        "actual_upper_negative_to_positive_sample_times":upward_crossings,
        "phase_interpretation":"actual four upper zero-crossing order and ranges; finite render-sampled metrics, no fresh sine forecast/continuous certificate"})
}
pub(super) fn report(world: &World) -> Option<Value> {
    let s = world.get_resource::<Motion>()?;
    Some(
        json!({"schema":"actual-standing-cow-driver-motion/v1","identity":s.identity,
        "rows":s.rows,"row_cap":MAX_ROWS,"rows_count":s.rows.len(),"two_periods_observed_ready":s.complete,
        "period_from_actual_patrol_speed":s.period,"actual_motion_metrics":metrics(&s.rows),"errors":s.errors,
        "native_original_trial_verdict_modified":false,"requirement_closures":[],"human_art_approval":false,
        "scope":"Last after actual Update animation, skin driving and final transform propagation; all render samples including repeated fixed ticks; no continuous/foot-Ground/performance proof"}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_component_nonunit_quaternion_is_incomplete_not_json_null_or_panic() {
        let mut world = World::new();
        let entity = world
            .spawn((Transform::IDENTITY, GlobalTransform::IDENTITY))
            .id();
        assert!(transform(&world, entity).is_ok());
        world.get_mut::<Transform>(entity).unwrap().rotation = Quat::from_xyzw(0., 0., 0., 2.);
        assert!(transform(&world, entity).unwrap_err().contains("nonunit"));
        world.get_mut::<Transform>(entity).unwrap().rotation =
            Quat::from_xyzw(f32::NAN, 0., 0., 1.);
        assert!(transform(&world, entity).is_err());
        assert_eq!(
            metrics(&[json!({"actual_local_drivers_slots2_through9":[{"local_z_angle":null}]})])["valid"],
            false
        );
    }
    #[test]
    fn semantic_driver_roles_reject_wrong_binding_even_with_eight_limb_slots() {
        assert!(validate_role(0, None).is_ok());
        assert!(validate_role(2, Some((0, false))).is_ok());
        assert!(validate_role(9, Some((3, true))).is_ok());
        assert!(validate_role(2, Some((3, false))).is_err());
        assert!(validate_role(3, Some((0, false))).is_err());
        assert!(validate_role(2, None).is_err());
        assert!(validate_role(0, Some((0, false))).is_err());
    }
    #[test]
    fn metrics_read_actual_values_and_keep_fractional_render_rows() {
        let row = |time, angles: [f32; 4]| json!({"elapsed":time,"tick":4,"actual_local_drivers_slots2_through9":angles.into_iter().flat_map(|a|[json!({"local_z_angle":a}),json!({"local_z_angle":0.})]).collect::<Vec<_>>()});
        let rows = [
            row(1., [-0.2, 0.2, -0.1, 0.1]),
            row(1.01, [0.1, -0.1, 0.2, -0.2]),
        ];
        let result = metrics(&rows);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            result["actual_upper_negative_to_positive_sample_times"][0],
            json!([1.01])
        );
        assert_eq!(
            result["actual_upper_negative_to_positive_sample_times"][1],
            json!([])
        );
        assert_eq!(
            result["actual_upper_negative_to_positive_sample_times"][2],
            json!([1.01])
        );
    }
}
