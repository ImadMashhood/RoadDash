use bevy_rapier3d::rapier::{
    dynamics::ccd_raw_probe as trace,
    math::{Pose, Vector},
    parry::{
        query::sweep_toi::{Sweep, SweepToiOutput},
        query::{NonlinearRigidMotion, ShapeCastHit},
        shape::SharedShape,
    },
};
use serde_json::{json, Value};
fn scalar(x: f32) -> Value {
    json!({"f32":x,"bits":x.to_bits(),"finite":x.is_finite()})
}
fn vector(x: Vector) -> Value {
    json!({"f32":x.to_array(),"bits":x.to_array().map(f32::to_bits),"finite":x.is_finite()})
}
fn pose(p: &Pose) -> Value {
    json!({"translation":vector(p.translation),"rotation_xyzw":p.rotation.to_array(),"rotation_bits":p.rotation.to_array().map(f32::to_bits),"finite":p.translation.is_finite()&&p.rotation.is_finite()})
}
fn sweep(s: &Sweep) -> Value {
    json!({"local_center":vector(s.local_center),"c1":vector(s.c1),"c2":vector(s.c2),"q1":s.q1.to_array(),"q1_bits":s.q1.to_array().map(f32::to_bits),"q2":s.q2.to_array(),"q2_bits":s.q2.to_array().map(f32::to_bits)})
}
fn proxy(p: &trace::Proxy) -> Value {
    json!({"count":p.count,"radius":scalar(p.radius),"complete":p.complete,"points":p.points.iter().take(p.count.min(8)).map(|p|vector(*p)).collect::<Vec<_>>()})
}
fn output(o: &SweepToiOutput) -> Value {
    json!({"status":format!("{:?}",o.status),"fraction":scalar(o.fraction),"world_point":vector(o.point),"world_normal_target_to_fast":vector(o.normal),"witness_scope":"point/normal meaningful only for actual Hit/Failed status"})
}
fn motion(m: &NonlinearRigidMotion) -> Value {
    json!({"start":pose(&m.start),"local_center":vector(m.local_center),"linear_velocity":vector(m.linvel),"angular_velocity":vector(m.angvel)})
}
fn nonlinear(h: &ShapeCastHit) -> Value {
    json!({"time_of_impact":scalar(h.time_of_impact),"status":format!("{:?}",h.status),"witness1_local":vector(h.witness1),"witness2_local":vector(h.witness2),"normal1_local":vector(h.normal1),"normal2_local":vector(h.normal2),"subshape1":format!("{:?}",h.subshape1),"subshape2":format!("{:?}",h.subshape2)})
}
fn shape(s: &SharedShape) -> Value {
    if let Some(c) = s.as_cuboid() {
        json!({"kind":"Cuboid","half_extents":vector(c.half_extents),"descriptor_complete":true})
    } else if let Some(c) = s.as_capsule() {
        json!({"kind":"Capsule","segment_a":vector(c.segment.a),"segment_b":vector(c.segment.b),"radius":scalar(c.radius),"descriptor_complete":true})
    } else {
        json!({"kind":format!("{:?}",s.shape_type()),"descriptor_complete":false,"reason":"primitive replay limited to actual Capsule/Cuboid; actual SharedShape retained in in-memory report"})
    }
}
pub fn report_json(report: &trace::Report) -> Value {
    use trace::Event::*;
    let rows:Vec<_>=report.rows.iter().map(|r|{
        let e=match &r.event {
            Frame=>json!({"kind":"frame"}),
            BodyBegin{id,body,start,end,dt,slop,record_pseudo}=>json!({"kind":"body_begin","id":id,"body":format!("{body:?}"),"start":pose(start),"end":pose(end),"dt":scalar(*dt),"linear_slop":scalar(*slop),"phase":if *record_pseudo{"continuous_record"}else{"prediction_ignore_pseudo"}}),
            BodyEnd{id,fraction,pseudo_hits}=>json!({"kind":"body_end","id":id,"fraction":scalar(*fraction),"pseudo_hits":pseudo_hits}),
            NeverSwept{body,collider}=>json!({"kind":"never_swept","body_call_id":body,"collider":format!("{collider:?}")}),
            PairBegin{id,body,fast,target,fast_body,target_body,fast_user_data,target_user_data,fast_shape,target_shape,fast_start,fast_end,target_current_pose,max_fraction,dt,slop,pseudo}=>json!({"kind":"pair_begin","id":id,"body_call_id":body,"fast_collider":format!("{fast:?}"),"target_collider":format!("{target:?}"),"fast_body":format!("{fast_body:?}"),"target_body":target_body.map(|b|format!("{b:?}")),"fast_user_data_hex":format!("{fast_user_data:032x}"),"target_user_data_hex":format!("{target_user_data:032x}"),"fast_shape":shape(fast_shape),"target_shape":shape(target_shape),"fast_start":pose(fast_start),"fast_end":pose(fast_end),"target_current_pose":pose(target_current_pose),"max_fraction":scalar(*max_fraction),"dt":scalar(*dt),"linear_slop":scalar(*slop),"pseudo":pseudo}),
            PairTargetPose{pair,pose:p}=>json!({"kind":"pair_target_pose","pair":pair,"selected_target_pose":pose(p)}),
            PairEnd{id,accepted_fraction}=>json!({"kind":"pair_end","id":id,"accepted_fraction":accepted_fraction.map(scalar)}),
            Proxy{pair,fast,target,fast_sweep,target_sweep,max_fraction,slop,output:o}=>json!({"kind":"proxy_query","pair":pair,"query_argument_order":["stationary_target","moving_fast"],"fast_proxy":proxy(fast),"target_proxy":proxy(target),"fast_sweep":sweep(fast_sweep),"target_sweep":sweep(target_sweep),"max_fraction":scalar(*max_fraction),"linear_slop":scalar(*slop),"output":output(o)}),
            Composite{pair,fast,sweep:s,target_pose,local_centroid,min_extent,one_sided,pseudo,max_fraction,slop,output:o}=>json!({"kind":"composite_query","pair":pair,"fast_proxy":proxy(fast),"fast_sweep":sweep(s),"target_pose":pose(target_pose),"local_centroid":vector(*local_centroid),"min_extent":scalar(*min_extent),"one_sided":one_sided,"pseudo":pseudo,"max_fraction":scalar(*max_fraction),"linear_slop":scalar(*slop),"output":o.as_ref().map(output)}),
            Nonlinear{pair,fast_motion,target_motion,start_time,end_time,stop_at_penetration,result}=>json!({"kind":"nonlinear_query","pair":pair,"fast_motion":motion(fast_motion),"target_motion":motion(target_motion),"start_time":scalar(*start_time),"end_time":scalar(*end_time),"stop_at_penetration":stop_at_penetration,"dispatcher_unsupported":result.is_err(),"result":result.as_ref().ok().and_then(|r|r.as_ref()).map(nonlinear)}),
            NonlinearZeroDt{pair}=>json!({"kind":"nonlinear_zero_dt_no_query","pair":pair}),
        };json!({"measurement_update":r.frame,"event":e})
    }).collect();
    json!({"rows":rows,"dropped":report.dropped,"event_counters":report.counts,"poisoned_or_incomplete":report.poisoned_or_incomplete,"scope":"actual raw CCD inputs/results; no claim buffered failure until replay/independent signed distance"})
}
