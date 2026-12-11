// SOURCE-ONLY / UNRUN. Separate phases; do not use this as a natural-recovery gate.
// Link the exact production Parry artifact only after CPU/source authorization.
use parry3d::{math::{Pose, Rotation, Vector}, query::{self, ShapeCastOptions}, shape::SharedShape};
use serde_json::Value;
fn v(a: &Value) -> Vector {
    Vector::new(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32)
}
fn pose(a: &Value) -> Pose {
    let q = &a["rotation_xyzw"];
    Pose::from_parts(v(&a["translation"]), Rotation::from_xyzw(q[0].as_f64().unwrap() as f32, q[1].as_f64().unwrap() as f32, q[2].as_f64().unwrap() as f32, q[3].as_f64().unwrap() as f32))
}
fn shape(a: &Value) -> SharedShape {
    match a["kind"].as_str().unwrap() {
        "cuboid" => { let h=v(&a["half_extents"]); SharedShape::cuboid(h.x,h.y,h.z) }
        "capsule" => SharedShape::capsule(v(&a["a"]),v(&a["b"]),a["radius"].as_f64().unwrap() as f32),
        "compound" => {
            assert_eq!(a["children_truncated"].as_u64().unwrap(),0);
            SharedShape::compound(a["children"].as_array().unwrap().iter().map(|c|(pose(&c["local_pose"]),shape(&c["shape"]))).collect())
        }
        other => panic!("uncaptured/unsupported {other}"),
    }
}
fn main() {
    for file in ["last-rejected-untimestamped-geometry.json", "terminal-tick1159-geometry.json"] {
        let data: Value=serde_json::from_str(&std::fs::read_to_string(format!("/tmp/epic01-city-frozen-replay/{file}")).unwrap()).unwrap();
        let owned=data["owned"].as_array().unwrap();
        let wreck=owned.iter().find(|p|p["ownership"]["kind"]=="wreck").unwrap();
        let wp=pose(&wreck["pose"]); let ws=shape(&wreck["shape"]);
        let child=&wreck["shape"]["children"][0];
        let child_pose=wp*pose(&child["local_pose"]); let child_shape=shape(&child["shape"]);
        println!("PHASE {file}: {}",data["rotation_provenance"]);
        for part in owned.iter().filter(|p|p["ownership"]["kind"]=="ragdoll") {
            let bp=pose(&part["pose"]); let bs=shape(&part["shape"]);
            for delta in [Vector::new(1.2,0.,0.),Vector::new(0.42426407,0.,0.4243164)] {
                // Production equivalence: normalized movement, max time = length.
                let velocity=delta.normalize(); let length=delta.length();
                for (label,target_pose,target_shape) in [("compound",wp,ws.as_ref()),("direct_child",child_pose,child_shape.as_ref())] {
                    let options=ShapeCastOptions{max_time_of_impact:length,stop_at_penetration:false,..Default::default()};
                    let hit=query::cast_shapes(&target_pose,Vector::ZERO,target_shape,&bp,velocity,bs.as_ref(),options);
                    println!("CAST {} {label} delta={delta:?} {hit:?}",part["entity"]);
                    let mut times=vec![0.,length*0.25,length*0.5,length*0.75,length];
                    if let Ok(Some(h))=&hit {times.push(h.time_of_impact);}
                    for t in times {
                        let mut at=bp; at.translation+=velocity*t;
                        println!("QUERY {} {label} time={t} contact={:?} distance={:?} intersection={:?}",part["entity"],
                            query::contact(&target_pose,target_shape,&at,bs.as_ref(),0.03),
                            query::distance(&target_pose,target_shape,&at,bs.as_ref()),
                            query::intersection_test(&target_pose,target_shape,&at,bs.as_ref()));
                    }
                }
            }
        }
    }
}
