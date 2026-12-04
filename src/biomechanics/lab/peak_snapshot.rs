//! Local, immutable diagnostic of the exact existing ECS anchor maximum.
//! No resources/entities/systems are added, and no physics state is written.
use super::*;
use serde_json::{Value, json};

const MAX_PAIRS_PER_ENDPOINT: usize = 32;
const MAX_MANIFOLDS: usize = 4;
const MAX_POINTS: usize = 4;

pub(super) fn enabled() -> bool {
    std::env::var_os("ROADDASH_CAPTURE_LAB_ANCHOR_PEAK").is_some_and(|value| value == "1")
}
fn entity(value: Entity) -> Value {
    json!({"id":format!("{value:?}"),"bits":value.to_bits()})
}
fn ecs_body(world: &World, body: Entity) -> Value {
    let part = world
        .get::<Segment>(body)
        .map(|s| s.part)
        .or_else(|| world.get::<Candidate>(body).map(|c| c.0));
    json!({"entity":entity(body),"part":part,"owner":world.get::<OwnedBody>(body).map(|b|entity(b.owner)),
        "transform":world.get::<Transform>(body).map(|t|json!({"translation":t.translation.to_array(),"rotation_xyzw":t.rotation.to_array(),"scale":t.scale.to_array(),
            "finite":t.translation.is_finite() && t.rotation.is_finite() && t.scale.is_finite()})),
        "velocity":world.get::<Velocity>(body).map(|v|json!({"linear":v.linear.to_array(),"angular":v.angular.to_array(),"finite":v.linear.is_finite() && v.angular.is_finite()})),
        "sleeping":world.get::<Sleeping>(body).map(|s|s.sleeping),
        "context_link":world.get::<RapierContextEntityLink>(body).map(|c|entity(c.0)),
        "body_handle":world.get::<RapierRigidBodyHandle>(body).map(|h|format!("{:?}",h.0))})
}
fn backend_body(
    context: &RapierContext<'_>,
    handle: bevy_rapier3d::rapier::dynamics::RigidBodyHandle,
) -> Value {
    let Some(b) = context.rigidbody_set.bodies.get(handle) else {
        return json!({"handle":format!("{handle:?}"),"missing":true});
    };
    json!({"handle":format!("{handle:?}"),"entity":context.rigidbody_set.rigid_body_entity(handle).map(entity),"type":format!("{:?}",b.body_type()),
        "pose":{"translation":b.position().translation.to_array(),"rotation_xyzw":b.position().rotation.to_array()},
        "next_pose":{"translation":b.next_position().translation.to_array(),"rotation_xyzw":b.next_position().rotation.to_array()},
        "velocity":{"linear":b.linvel().to_array(),"angular":b.angvel().to_array()},"sleeping":b.is_sleeping(),
        "ccd_enabled_flag":b.is_ccd_enabled(),"ccd_motion_active":b.is_ccd_active(),
        "ccd_activity_semantics":"raw is_ccd_active motion flag; not proof that the hard-CCD algorithm ran","soft_ccd_prediction":b.soft_ccd_prediction(),
        "finite":b.position().translation.is_finite() && b.position().rotation.is_finite() && b.linvel().is_finite() && b.angvel().is_finite()})
}
fn contacts(world: &World, context: &RapierContext<'_>, endpoint: Entity) -> Value {
    let mut total = 0usize;
    let mut rows = Vec::new();
    for pair in context.contact_pairs_with(endpoint) {
        total += 1;
        if rows.len() == MAX_PAIRS_PER_ENDPOINT {
            continue;
        }
        let first = pair.collider1() == Some(endpoint);
        let other = if first {
            pair.collider2()
        } else {
            pair.collider1()
        };
        let other_metadata = other.map(|e| {
            let handle=context.colliders.entity2collider().get(&e);
            let collider=handle.and_then(|h|context.colliders.colliders.get(*h));
            json!({"entity":entity(e),"owner":world.get::<OwnedBody>(e).map(|b|entity(b.owner)),
                "collider_handle":handle.map(|h|format!("{h:?}")),"sensor":collider.map(|c|c.is_sensor()),
                "shape_type":collider.map(|c|format!("{:?}",c.shape().shape_type())),
                "pose":collider.map(|c|json!({"translation":c.position().translation.to_array(),"rotation_xyzw":c.position().rotation.to_array()})),
                "parent":collider.and_then(|c|c.parent()).map(|h|backend_body(context,h))})
        });
        let manifolds:Vec<_> = pair.manifolds().take(MAX_MANIFOLDS).enumerate().map(|(index,m)| {
            let normal=if first {-m.normal()} else {m.normal()};
            let points:Vec<_>=m.solver_contacts().take(MAX_POINTS).map(|p| {
                let point=p.point();let distance=p.dist();
                json!({"id":p.contact_id(),"point":point.to_array(),"signed_distance":distance,
                    "world_point1":p.world_point1().to_array(),"world_point2":p.world_point2().to_array(),
                    "finite":point.is_finite() && distance.is_finite(),
                    "local_witness":m.point(p.contact_id() as usize).map(|c|json!({"p1":c.local_p1().to_array(),"p2":c.local_p2().to_array(),"feature1":c.fid1(),"feature2":c.fid2(),"signed_distance":c.dist()}))})
            }).collect();
            json!({"index":index,"normal_toward_endpoint":normal.to_array(),"normal_finite":normal.is_finite(),"subshape1":m.subshape1(),"subshape2":m.subshape2(),
                "solver_contacts_total":m.num_solver_contacts(),"solver_contacts_emitted":points.len(),"solver_contacts_truncated":m.num_solver_contacts().saturating_sub(points.len()),"solver_contacts":points})
        }).collect();
        rows.push(json!({"collider1":pair.collider1().map(entity),"collider2":pair.collider2().map(entity),"active":pair.has_any_active_contact(),"other":other_metadata,
            "manifolds_total":pair.manifolds_len(),"manifolds_emitted":manifolds.len(),"manifolds_truncated":pair.manifolds_len().saturating_sub(manifolds.len()),"manifolds":manifolds}));
    }
    json!({"endpoint":entity(endpoint),"pairs_total":total,"pairs_emitted":rows.len(),"pairs_truncated":total.saturating_sub(rows.len()),"pairs":rows})
}

pub(super) fn capture(
    world: &World,
    child: Entity,
    measurement_iteration: usize,
    error: f32,
) -> Value {
    let time = world.resource::<Time<Fixed>>();
    let mut out = json!({"error_m":error,"error_bits":error.to_bits(),"measurement_iteration_1based":measurement_iteration,
        "fixed_elapsed_ns":time.elapsed().as_nanos().to_string(),"fixed_elapsed_s":time.elapsed_secs_f64(),
        "fixed_timestep_ns":time.timestep().as_nanos().to_string(),
        "fixed_step_index_at_constant_fixture_timestep":time.elapsed().as_nanos().checked_div(time.timestep().as_nanos()).map(|v|v.to_string()),
        "observation_phase":"after the existing app.update; ECS velocities may include post-writeback CrashEnvelope correction; that system does not write poses; no substep state is observed",
        "child":ecs_body(world,child),"backend_complete":false});
    let Some(joint) = world.get::<ImpulseJoint>(child) else {
        return out;
    };
    let Some(parent) = world.get::<Transform>(joint.parent) else {
        return out;
    };
    let Some(child_pose) = world.get::<Transform>(child) else {
        return out;
    };
    let raw: &GenericJoint = joint.data.as_ref();
    let a = parent.transform_point(raw.local_anchor1());
    let b = child_pose.transform_point(raw.local_anchor2());
    out["ecs_joint"] = json!({"entity":entity(child),"parent":ecs_body(world,joint.parent),"local_anchor1":raw.local_anchor1().to_array(),"local_anchor2":raw.local_anchor2().to_array(),
        "world_anchor1":a.to_array(),"world_anchor2":b.to_array(),"world_anchor_error_m":a.distance(b),
        "angular_coordinate_chart":format!("{:?}",raw.raw.angular_coordinate_chart),
        "joint_handle_component":world.get::<RapierImpulseJointHandle>(child).map(|h|format!("{:?}",h.0))});
    let Some(link) = world.get::<RapierContextEntityLink>(child) else {
        return out;
    };
    let Some(simulation) = world.get::<RapierContextSimulation>(link.0) else {
        return out;
    };
    let Some(colliders) = world.get::<RapierContextColliders>(link.0) else {
        return out;
    };
    let Some(joints) = world.get::<RapierContextJoints>(link.0) else {
        return out;
    };
    let Some(rigidbody_set) = world.get::<RapierRigidBodySet>(link.0) else {
        return out;
    };
    let context = RapierContext {
        simulation,
        colliders,
        joints,
        rigidbody_set,
    };
    out["contacts"] = json!([
        contacts(world, &context, child),
        contacts(world, &context, joint.parent)
    ]);
    let Some(handle) = context.joints.entity2impulse_joint().get(&child) else {
        return out;
    };
    let Some(j) = context.joints.impulse_joints.get(*handle) else {
        return out;
    };
    let body1 = context.rigidbody_set.bodies.get(j.body1());
    let body2 = context.rigidbody_set.bodies.get(j.body2());
    let anchors = body1.zip(body2).map(|(p, c)| {
        let a = p.position().translation + p.position().rotation * j.data.local_anchor1();
        let b = c.position().translation + c.position().rotation * j.data.local_anchor2();
        json!({"world_anchor1":a.to_array(),"world_anchor2":b.to_array(),"error_m":a.distance(b)})
    });
    out["backend_joint"] = json!({"handle":format!("{handle:?}"),"body1":backend_body(&context,j.body1()),"body2":backend_body(&context,j.body2()),
        "local_anchor1":j.data.local_anchor1().to_array(),"local_anchor2":j.data.local_anchor2().to_array(),"anchors":anchors,
        "angular_coordinate_chart":format!("{:?}",j.data.angular_coordinate_chart)});
    out["backend_complete"] = json!(body1.is_some() && body2.is_some());
    out
}

pub(super) fn emit(peak: Option<Value>, result: &Measurement) {
    let matches = peak.as_ref().and_then(|p| p["error_bits"].as_u64())
        == Some(u64::from(result.max_anchor_error_m.to_bits()));
    eprintln!(
        "RAGDOLL_LAB_ANCHOR_PEAK {}",
        json!({"scenario":result.scenario,"mode":result.mode,"fixed_executor":result.fixed_executor,
        "reported_peak_error_m":result.max_anchor_error_m,"reported_peak_error_bits":result.max_anchor_error_m.to_bits(),
        "snapshot_matches_reported_peak":matches,"snapshot":peak,
        "limits":{"pairs_per_endpoint":MAX_PAIRS_PER_ENDPOINT,"manifolds_per_pair":MAX_MANIFOLDS,"points_per_manifold":MAX_POINTS},
        "status":"passive diagnostic only; no solver/CCD-substep attribution; no performance claim"})
    );
}
