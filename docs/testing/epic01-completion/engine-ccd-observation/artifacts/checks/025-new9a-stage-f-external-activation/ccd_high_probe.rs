mod ccd_event_json;
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use bevy_rapier3d::rapier::dynamics::ccd_raw_probe as trace;
use road_dash::{
    biomechanics::{
        self,
        lab::{self, Scenario},
        Segment,
    },
    recovery::OwnedBody,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[cfg(engine_pair_17)]
fn pose_json(p: &bevy_rapier3d::rapier::na::Isometry3<f32>) -> Value {
    let q = p.rotation.quaternion();
    json!({"translation":[p.translation.x,p.translation.y,p.translation.z],"rotation_xyzw":[q.i,q.j,q.k,q.w]})
}
#[cfg(not(engine_pair_17))]
fn pose_json(p: &bevy_rapier3d::rapier::math::Pose) -> Value {
    json!({"translation":p.translation.to_array(),"rotation_xyzw":p.rotation.to_array()})
}

fn velocity_arrays(v: Velocity) -> ([f32; 3], [f32; 3]) {
    #[cfg(engine_pair_17)]
    {
        (v.linvel.to_array(), v.angvel.to_array())
    }
    #[cfg(not(engine_pair_17))]
    {
        (v.linear.to_array(), v.angular.to_array())
    }
}

fn snapshot(world: &mut World, order: &BTreeMap<u64, usize>, tick: usize) -> Value {
    let records: Vec<_> = world
        .query::<(Entity, &Transform, &Velocity, &OwnedBody, Option<&Segment>)>()
        .iter(world)
        .map(|(e, t, v, o, s)| (e, *t, *v, o.owner, s.map(|s| s.part)))
        .collect();
    let kcc_count = world
        .query_filtered::<Entity, With<KinematicCharacterController>>()
        .iter(world)
        .count();
    let mut context_query = world.query::<(
        &RapierContextSimulation,
        &RapierContextColliders,
        &RapierContextJoints,
        &RapierRigidBodySet,
    )>();
    let context =
        context_query
            .single(world)
            .ok()
            .map(
                |(simulation, colliders, joints, rigidbody_set)| RapierContext {
                    simulation,
                    colliders,
                    joints,
                    rigidbody_set,
                },
            );
    let mut rows = Vec::new();
    for (e, t, v, owner, part) in records {
        let (linear, angular) = velocity_arrays(v);
        let mut row = json!({"entity_bits":e.to_bits(),"owner_bits":owner.to_bits(),"anatomical_part":part,
            "initial_entity_order_slot":order[&e.to_bits()],"translation":t.translation.to_array(),
            "rotation_xyzw":t.rotation.to_array(),"scale":t.scale.to_array(),
            "linear_velocity":linear,"angular_velocity":angular,
            "shape_type":world.get::<Collider>(e).map(|c|format!("{:?}",c.raw.shape_type())),
            "mass_properties":world.get::<ColliderMassProperties>(e).map(|c|format!("{c:?}")),
            "damping":world.get::<Damping>(e).map(|c|format!("{c:?}")),
            "hard_ccd_enabled_component":world.get::<Ccd>(e).map(|c|c.enabled),
            "soft_ccd_prediction_component":world.get::<SoftCcd>(e).map(|c|c.prediction),
            "sleeping":world.get::<Sleeping>(e).map(|s|s.sleeping)});
        row["global_affine_columns"] = json!(world
            .get::<GlobalTransform>(e)
            .map(|g| g.affine().to_cols_array()));
        row["entity_index_debug"] = json!(format!("{:?}", e.index()));
        row["has_childof"] = json!(world.get::<ChildOf>(e).is_some());
        let human_tags:Vec<_>=world.get::<Children>(e).map(|kids|kids.to_vec().into_iter().filter_map(|child|world.get::<road_dash::human::HumanSegment>(child).map(|tag|json!({"child_entity_bits":child.to_bits(),"human_segment_index":tag.0}))).collect()).unwrap_or_default();
        row["direct_child_human_segment_tags"] = json!(human_tags);
        row["ecs_body_handle"] = json!(world
            .get::<RapierRigidBodyHandle>(e)
            .map(|h| format!("{:?}", h.0)));
        row["ecs_collider_handle"] = json!(world
            .get::<RapierColliderHandle>(e)
            .map(|h| format!("{:?}", h.0)));
        row["ecs_joint_handle"] = json!(world
            .get::<RapierImpulseJointHandle>(e)
            .map(|h| format!("{:?}", h.0)));
        if let Some(context) = &context {
            if let Some(body) = world
                .get::<RapierRigidBodyHandle>(e)
                .and_then(|h| context.rigidbody_set.bodies.get(h.0))
            {
                let lin = body.linvel();
                let ang = body.angvel();
                row["backend_body"] = json!({"pose":pose_json(body.position()),"next_pose":pose_json(body.next_position()),
                    "linear_velocity":[lin.x,lin.y,lin.z],"angular_velocity":[ang.x,ang.y,ang.z],"mass":body.mass(),
                    "type":format!("{:?}",body.body_type())});
            }
            if let Some(c) = world
                .get::<RapierColliderHandle>(e)
                .and_then(|h| context.colliders.colliders.get(h.0))
            {
                row["backend_collider"] = json!({"pose":pose_json(c.position()),"parent_pose":c.position_wrt_parent().map(pose_json),
                    "parent_body_handle":c.parent().map(|h|format!("{h:?}")),"shape_type":format!("{:?}",c.shape().shape_type()),
                    "cuboid_half_extents":c.shape().as_cuboid().map(|s|[s.half_extents.x,s.half_extents.y,s.half_extents.z])});
            }
            if let Some(j) = world
                .get::<RapierImpulseJointHandle>(e)
                .and_then(|h| context.joints.impulse_joints.get(h.0))
            {
                #[cfg(engine_pair_17)]
                let pair = (j.body1, j.body2);
                #[cfg(not(engine_pair_17))]
                let pair = (j.body1(), j.body2());
                row["backend_joint"] = json!({"body1":format!("{:?}",pair.0),"body2":format!("{:?}",pair.1),"data_debug":format!("{:?}",j.data)});
            }
            let contacts:Vec<_>=context.contact_pairs_with(e).take(32).map(|pair| {
                let other=if pair.collider1()==Some(e){pair.collider2()}else{pair.collider1()};
                let manifolds:Vec<_>=pair.manifolds().take(4).map(|m| {
                    let points:Vec<_>=m.solver_contacts().take(4).map(|p|json!({"point":p.point().to_array(),"signed_distance":p.dist()})).collect();
                    json!({"normal":m.normal().to_array(),"solver_contacts_total":m.num_solver_contacts(),"solver_contacts":points})
                }).collect();
                json!({"other_entity_bits":other.map(|e|e.to_bits()),"active":pair.has_any_active_contact(),
                    "other_shape":other.and_then(|e|world.get::<Collider>(e)).map(|c|format!("{:?}",c.raw.shape_type())),
                    "other_rigid_body":other.and_then(|e|world.get::<RigidBody>(e)).map(|b|format!("{b:?}")),"manifolds":manifolds})
            }).collect();
            row["backend_contact_pairs"] = json!(contacts);
            row["backend_context_captured"] = json!(true);
            if let Some(body) = world
                .get::<RapierRigidBodyHandle>(e)
                .and_then(|h| context.rigidbody_set.bodies.get(h.0))
            {
                row["backend_ccd"] = json!({"enabled_flag":body.is_ccd_enabled(),"motion_active_flag":body.is_ccd_active(),"soft_prediction":body.soft_ccd_prediction(),"active_flag_is_not_proof_hard_ccd_ran":true});
            }
        } else {
            row["backend_context_captured"] = json!(false);
        }
        if let Some(j) = world.get::<ImpulseJoint>(e) {
            let parent = world.get::<Transform>(j.parent).unwrap();
            let raw: &GenericJoint = j.data.as_ref();
            let a = parent.transform_point(raw.local_anchor1());
            let b = t.transform_point(raw.local_anchor2());
            let relative = parent.rotation.inverse() * t.rotation;
            let angles = biomechanics::coordinates(relative);
            let axes = [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ];
            let limits: Vec<_> = axes
                .iter()
                .map(|axis| raw.limits(*axis).map(|l| [l.min, l.max]))
                .collect();
            row["joint"] = json!({"parent_bits":j.parent.to_bits(),"local_anchor1":raw.local_anchor1().to_array(),
                "local_anchor2":raw.local_anchor2().to_array(),"world_anchor1":a.to_array(),"world_anchor2":b.to_array(),
                "anchor_error_m":a.distance(b),"relative_rotation_xyzw":relative.to_array(),
                "authored_sine_half_coordinates":angles.to_array(),"limits":limits,"raw_joint_debug":format!("{:?}",j.data)});
        }
        rows.push(row);
    }
    rows.sort_by_key(|v| v["initial_entity_order_slot"].as_u64().unwrap());
    let all_backend_bodies:Option<Vec<_>>=context.as_ref().map(|c|c.rigidbody_set.bodies.iter().map(|(h,b)|json!({"handle":format!("{h:?}"),"entity_bits":c.rigidbody_set.rigid_body_entity(h).map(|e|e.to_bits()),"body_type":format!("{:?}",b.body_type()),"pose":pose_json(b.position())})).collect());
    let all_backend_colliders:Option<Vec<_>>=context.as_ref().map(|c|c.colliders.colliders.iter().map(|(h,s)|json!({"handle":format!("{h:?}"),"entity_bits":c.colliders.collider_entity(h).map(|e|e.to_bits()),"parent_body_handle":s.parent().map(|h|format!("{h:?}")),"pose":pose_json(s.position()),"shape_type":format!("{:?}",s.shape().shape_type()),"sensor":s.is_sensor(),"collision_groups":format!("{:?}",s.collision_groups()),"solver_groups":format!("{:?}",s.solver_groups())})).collect());
    json!({"measurement_iteration_1based":tick,"fixed_elapsed_s":world.resource::<Time<Fixed>>().elapsed_secs_f64(),
        "kcc_entity_count":kcc_count,"all_backend_bodies":all_backend_bodies,"all_backend_colliders":all_backend_colliders,
        "integration_parameters_debug":context.as_ref().map(|c|format!("{:?}",c.simulation.integration_parameters)),"bodies":rows})
}

fn physical_bits(world: &mut World, tick: usize) -> Value {
    let mut bodies:Vec<_>=world.query::<(Entity,&Transform,&Velocity,&OwnedBody,Option<&Segment>)>().iter(world).map(|(e,t,v,o,s)| {
        let (linear,angular)=velocity_arrays(*v); let q=t.rotation.to_array();
        let bits=[t.translation.x,t.translation.y,t.translation.z,q[0],q[1],q[2],q[3],
            t.scale.x,t.scale.y,t.scale.z,linear[0],linear[1],linear[2],angular[0],angular[1],angular[2]].map(f32::to_bits);
        json!({"entity_bits":e.to_bits(),"owner_bits":o.owner.to_bits(),"anatomical_part":s.map(|s|s.part),"pose_scale_velocity_f32bits":bits})
    }).collect();
    bodies.sort_by_key(|b| b["entity_bits"].as_u64().unwrap());
    json!({"measurement_update":tick,"fixed_elapsed_f64bits":world.resource::<Time<Fixed>>().elapsed_secs_f64().to_bits(),"bodies":bodies})
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        4,
        "usage: high output.json baseline|anatomy enabled|disabled"
    );
    let output = args[1].clone();
    let anatomical = match args[2].as_str() {
        "baseline" => false,
        "anatomy" => true,
        _ => panic!("invalid rig"),
    };
    let recording = match args[3].as_str() {
        "enabled" => true,
        "disabled" => false,
        _ => panic!("invalid recording mode"),
    };
    let mut trajectory = Vec::with_capacity(900);
    let mut raw_capture = None;
    let mut modes = Vec::new();
    for enabled in [anatomical] {
        let mut app = lab::fixture(enabled, Scenario::EjectionHigh);
        let mut ids: Vec<_> = app
            .world_mut()
            .query::<(Entity, &OwnedBody)>()
            .iter(app.world())
            .map(|(e, _)| e.to_bits())
            .collect();
        ids.sort_unstable();
        let order: BTreeMap<_, _> = ids.iter().enumerate().map(|(i, e)| (*e, i)).collect();
        let initial = snapshot(app.world_mut(), &order, 0);
        let sync_capture: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
        let step_capture: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
        let sync = sync_capture.clone();
        let sync_order = order.clone();
        app.add_systems(
            FixedUpdate,
            (move |world: &mut World| {
                let mut captured = sync.lock().unwrap();
                if captured.is_none() {
                    let v = snapshot(world, &sync_order, 0);
                    if v["bodies"].as_array().is_some_and(|rows| {
                        !rows.is_empty()
                            && rows.iter().all(|b| {
                                b.get("backend_body").is_some()
                                    && b.get("backend_collider").is_some()
                            })
                    }) {
                        *captured = Some(v);
                    }
                }
            })
            .after(PhysicsSet::SyncBackend)
            .before(PhysicsSet::StepSimulation),
        );
        let step = step_capture.clone();
        let step_order = order.clone();
        app.add_systems(
            FixedUpdate,
            (move |world: &mut World| {
                let mut captured = step.lock().unwrap();
                if captured.is_none() {
                    let v = snapshot(world, &step_order, 0);
                    if v["bodies"].as_array().is_some_and(|rows| {
                        !rows.is_empty()
                            && rows.iter().all(|b| {
                                b.get("backend_body").is_some()
                                    && b.get("backend_collider").is_some()
                            })
                    }) {
                        *captured = Some(v);
                    }
                }
            })
            .after(PhysicsSet::StepSimulation)
            .before(PhysicsSet::Writeback),
        );
        let mut max_error = 0.0f32;
        let mut peak = Value::Null;
        let mut first_threshold = Value::Null;
        let mut early = Vec::new();
        if recording {
            trace::start(trace::MAX_ROWS).expect("bounded explicit capture start");
        }
        for tick in 1..=900 {
            if recording && tick <= 90 {
                trace::frame(tick as u64);
            }
            app.update();
            if recording && tick == 90 {
                raw_capture = Some(trace::finish().expect("bounded capture finish"));
            }
            let world = app.world_mut();
            trajectory.push(physical_bits(world, tick));
            let rows: Vec<_> = world
                .query::<(Entity, &Transform, &ImpulseJoint)>()
                .iter(world)
                .map(|(e, t, j)| {
                    let raw: &GenericJoint = j.data.as_ref();
                    let p = world.get::<Transform>(j.parent).unwrap();
                    (
                        e,
                        p.transform_point(raw.local_anchor1())
                            .distance(t.transform_point(raw.local_anchor2())),
                    )
                })
                .collect();
            let current = rows.iter().map(|(_, e)| *e).fold(0.0f32, f32::max);
            if tick <= 2 {
                early.push(snapshot(world, &order, tick));
            }
            if first_threshold.is_null() && current >= 0.05 {
                first_threshold = snapshot(world, &order, tick);
            }
            if current > max_error {
                max_error = current;
                peak = snapshot(world, &order, tick);
            }
        }
        modes.push(json!({"mode":if enabled{"biomechanical"}else{"baseline"},"initial":initial,
            "first_after_sync_before_simulation":sync_capture.lock().unwrap().clone(),
            "first_after_simulation_before_writeback":step_capture.lock().unwrap().clone(),
            "early":early,"first_anchor_at_or_above_50mm":first_threshold,"max_anchor_error_m":max_error,
            "max_anchor_error_bits":max_error.to_bits(),"peak":peak}));
    }
    std::fs::write(
        format!("{output}.trajectory.json"),
        serde_json::to_string(&trajectory).unwrap(),
    )
    .unwrap();
    if let Some(report) = raw_capture {
        std::fs::write(
            format!("{output}.ccd.json"),
            serde_json::to_string(&ccd_event_json::report_json(&report)).unwrap(),
        )
        .unwrap();
    }
    std::fs::write(output,serde_json::to_string_pretty(&json!({"tracing_enabled":recording,"capture_updates_if_enabled":[1,90],"trajectory_updates":900,"scope":"read-only public EjectionHigh fixture; external-only phase captures afterSync/beforeStep and afterStep/beforeWriteback;900ordinaryAppupdates; no physics writes; equivalence mustbechecked",
        "baseline_slot_scope":"initial fullEntity sort ordinal, not an inferred semantic limb name","modes":modes})).unwrap()).unwrap();
}
