use bevy_rapier3d::rapier::{
    math::{Pose, Rotation, Vector},
    parry::{
        query::{
            self,
            sweep_toi::{sweep_time_of_impact, Sweep, ToiProxy},
        },
        shape::SharedShape,
    },
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
fn f(v: &Value) -> f32 {
    f32::from_bits(v["bits"].as_u64().unwrap() as u32)
}
fn vector(v: &Value) -> Vector {
    let a = v["bits"].as_array().unwrap();
    Vector::from_array([0, 1, 2].map(|i| f32::from_bits(a[i].as_u64().unwrap() as u32)))
}
fn rotation(v: &Value, key: &str) -> Rotation {
    let a = v[key].as_array().unwrap();
    Rotation::from_array([0, 1, 2, 3].map(|i| f32::from_bits(a[i].as_u64().unwrap() as u32)))
}
fn sweep(v: &Value) -> Sweep {
    Sweep {
        local_center: vector(&v["local_center"]),
        c1: vector(&v["c1"]),
        c2: vector(&v["c2"]),
        q1: rotation(v, "q1_bits"),
        q2: rotation(v, "q2_bits"),
    }
}
fn points(v: &Value) -> Vec<Vector> {
    assert!(v["complete"].as_bool().unwrap());
    v["points"].as_array().unwrap().iter().map(vector).collect()
}
fn shape(v: &Value) -> SharedShape {
    assert!(v["descriptor_complete"].as_bool().unwrap());
    match v["kind"].as_str().unwrap() {
        "Cuboid" => {
            let h = vector(&v["half_extents"]);
            SharedShape::cuboid(h.x, h.y, h.z)
        }
        "Capsule" => SharedShape::capsule(
            vector(&v["segment_a"]),
            vector(&v["segment_b"]),
            f(&v["radius"]),
        ),
        _ => panic!("unsupported primitive; no substitution"),
    }
}
fn pjson(p: &Pose) -> Value {
    json!({"translation":p.translation.to_array(),"translation_bits":p.translation.to_array().map(f32::to_bits),"rotation_xyzw":p.rotation.to_array(),"rotation_bits":p.rotation.to_array().map(f32::to_bits)})
}
fn floor_support(
    target: &SharedShape,
    fast: &SharedShape,
    target_pose: &Pose,
    fast_pose: &Pose,
) -> Value {
    let Some(floor) = target.as_cuboid() else {
        return json!({"supported":false,"reason":"not an actual cuboid target"});
    };
    let relative = target_pose.inv_mul(fast_pose);
    let mut vertices = Vec::new();
    let radius;
    if let Some(c) = fast.as_cuboid() {
        radius = 0.0;
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    vertices.push(relative.transform_point(Vector::new(
                        x * c.half_extents.x,
                        y * c.half_extents.y,
                        z * c.half_extents.z,
                    )));
                }
            }
        }
    } else if let Some(c) = fast.as_capsule() {
        radius = c.radius;
        vertices.push(relative.transform_point(c.segment.a));
        vertices.push(relative.transform_point(c.segment.b));
    } else {
        return json!({"supported":false,"reason":"not an actual capsule/cuboid moving shape"});
    }
    let min_y = vertices.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - radius;
    let max_y = vertices
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
        + radius;
    let xz_inside = vertices.iter().all(|p| {
        p.x.abs() + radius <= floor.half_extents.x && p.z.abs() + radius <= floor.half_extents.z
    });
    let gap = min_y - floor.half_extents.y;
    json!({"supported":true,"method":"actual full cuboid corners or full capsule endpoints plus radius, evaluated in target cuboid frame",
        "xz_footprint_inside_actual_target":xz_inside,"shape_above_floor_bottom":min_y>=-floor.half_extents.y,
        "shape_top_above_floor_top":max_y>=floor.half_extents.y,"target_half_extents":floor.half_extents.to_array(),
        "minimum_y":min_y,"maximum_y":max_y,"signed_top_face_gap_m":gap,"signed_top_face_gap_bits":gap.to_bits()})
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3);
    let raw: Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    assert_eq!(raw["dropped"].as_u64(), Some(0));
    assert_eq!(raw["poisoned_or_incomplete"].as_bool(), Some(false));
    let rows = raw["rows"].as_array().unwrap();
    let mut beginnings = BTreeMap::new();
    let mut accepted = BTreeMap::new();
    let mut selected_targets = BTreeMap::new();
    for row in rows {
        let e = &row["event"];
        match e["kind"].as_str().unwrap() {
            "pair_begin" => {
                beginnings.insert(e["id"].as_u64().unwrap(), e);
            }
            "pair_end" => {
                if !e["accepted_fraction"].is_null() {
                    accepted.insert(e["id"].as_u64().unwrap(), e);
                }
            }
            "pair_target_pose" => {
                selected_targets.insert(e["pair"].as_u64().unwrap(), &e["selected_target_pose"]);
            }
            _ => {}
        }
    }
    let mut results = Vec::new();
    for row in rows {
        let e = &row["event"];
        if e["kind"] != "proxy_query" {
            continue;
        }
        let id = e["pair"].as_u64().unwrap();
        if !accepted.contains_key(&id) {
            continue;
        }
        let input = beginnings[&id];
        let fast_shape = shape(&input["fast_shape"]);
        let target_shape = shape(&input["target_shape"]);
        let fast_points = points(&e["fast_proxy"]);
        let target_points = points(&e["target_proxy"]);
        let fast_proxy = ToiProxy::from_points(&fast_points, f(&e["fast_proxy"]["radius"]));
        let target_proxy = ToiProxy::from_points(&target_points, f(&e["target_proxy"]["radius"]));
        let fast_sweep = sweep(&e["fast_sweep"]);
        let target_sweep = sweep(&e["target_sweep"]);
        let bound = f(&e["max_fraction"]);
        let slop = f(&e["linear_slop"]);
        let replay = sweep_time_of_impact(
            &target_proxy,
            &target_sweep,
            &fast_proxy,
            &fast_sweep,
            bound,
            slop,
        );
        let original = &e["output"];
        let replay_exact = replay.fraction.to_bits() == f(&original["fraction"]).to_bits()
            && format!("{:?}", replay.status) == original["status"].as_str().unwrap()
            && replay.point.to_array().map(f32::to_bits)
                == vector(&original["world_point"])
                    .to_array()
                    .map(f32::to_bits)
            && replay.normal.to_array().map(f32::to_bits)
                == vector(&original["world_normal_target_to_fast"])
                    .to_array()
                    .map(f32::to_bits);
        let total_radius = target_proxy.radius + fast_proxy.radius;
        let core_target = slop.max(total_radius - slop);
        let tolerance = 0.25 * slop;
        let upper_full_gap = core_target + tolerance - total_radius;
        let mut poses = Vec::new();
        for (label, t) in [
            ("initial", 0.0),
            ("returned_fraction", replay.fraction),
            ("cast_bound", bound),
            ("full_endpoint", 1.0),
        ] {
            let target_pose = target_sweep.transform_at(t);
            let fast_pose = fast_sweep.transform_at(t);
            let aabb1 = target_shape.compute_aabb(&target_pose);
            let aabb2 = fast_shape.compute_aabb(&fast_pose);
            let range = (aabb1.center() - aabb2.center()).length()
                + aabb1.half_extents().length()
                + aabb2.half_extents().length();
            let contact = query::contact(
                &target_pose,
                target_shape.as_ref(),
                &fast_pose,
                fast_shape.as_ref(),
                range,
            );
            let contact_json = match contact {
                Ok(Some(c)) => {
                    json!({"result":"contact","signed_distance_m":c.dist,"signed_distance_bits":c.dist.to_bits(),"point1_world":c.point1.to_array(),"point2_world":c.point2.to_array(),"normal1_world":c.normal1.to_array(),"normal2_world":c.normal2.to_array()})
                }
                Ok(None) => json!({"result":"None_within_diagnostic_range"}),
                Err(_) => json!({"result":"Unsupported"}),
            };
            let distance = query::distance(
                &target_pose,
                target_shape.as_ref(),
                &fast_pose,
                fast_shape.as_ref(),
            )
            .map(|d|json!({"distance_m":d.distance,"distance_bits":d.distance.to_bits(),"subshape1":format!("{:?}",d.subshape1),"subshape2":format!("{:?}",d.subshape2)}))
            .ok();
            poses.push(json!({"label":label,"fraction":t,"fraction_bits":t.to_bits(),"moving_pose":pjson(&fast_pose),"target_pose":pjson(&target_pose),"contact_prediction_range_m":range,"prediction_scope":"offline only; actual AABB center separation plus both half-diagonal lengths, not an admission margin","contact":contact_json,"nonnegative_full_shape_distance_result":distance,"analytic_target_top_support":floor_support(&target_shape,&fast_shape,&target_pose,&fast_pose)}));
        }
        results.push(json!({"measurement_update":row["measurement_update"],"pair_id":id,"captured_input":input,"captured_selected_target_pose":selected_targets[&id],"captured_proxy_query":e,"captured_accepted_fraction":accepted[&id],
    "exact_replay_output_bits_match":replay_exact,"query_argument_order":["target","moving"],"source_contract":{"total_radius":total_radius,"linear_slop":slop,"core_target_max_slop_or_total_radius_minus_slop":core_target,"tolerance_quarter_slop":tolerance,"full_shape_signed_gap_upper_at_Hit_distance_test":upper_full_gap,"scope":"derived from actual installed source; not a formal floating-point certificate"},"pose_checks":poses}));
    }
    results.sort_by_key(|r| {
        let capsule = r["captured_input"]["fast_shape"]["kind"] == "Capsule";
        (
            !capsule,
            r["measurement_update"].as_u64().unwrap(),
            r["pair_id"].as_u64().unwrap(),
        )
    });
    std::fs::write(&args[2],serde_json::to_string_pretty(&json!({"scope":"read-only exact original proxy replay and independent actual full-shape contact/distance; no runtime query or predicate changed","accepted_results":results})).unwrap()).unwrap();
}
