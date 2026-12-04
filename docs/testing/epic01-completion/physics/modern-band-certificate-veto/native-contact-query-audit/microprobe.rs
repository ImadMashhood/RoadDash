use rapier3d::math::{Pose,Vector,Rotation};
use rapier3d::parry::{query::{self,sat},shape::Cuboid};
use serde_json::{Value,json};
fn v(r:&Value,k:&str)->Vector{let a=r[k].as_array().unwrap();Vector::new(a[0].as_f64().unwrap()as f32,a[1].as_f64().unwrap()as f32,a[2].as_f64().unwrap()as f32)}
fn q(r:&Value,k:&str)->Rotation{let a=r[k].as_array().unwrap();Rotation::from_xyzw(a[0].as_f64().unwrap()as f32,a[1].as_f64().unwrap()as f32,a[2].as_f64().unwrap()as f32,a[3].as_f64().unwrap()as f32)}
fn pose(r:&Value,t:&str,rot:&str)->Pose{Pose::from_parts(v(r,t),q(r,rot))}
fn observe(label:&str,p1:Pose,p2:Pose,c1:&Cuboid,c2:&Cuboid)->Value{
 let pos12=p1.inv_mul(&p2);let pos21=pos12.inverse();
 eprintln!("POSE_QUERY_BEGIN label={label} api=contact");
 let ct=query::contact(&p1,c1,&p2,c2,0.0).unwrap();
 let contact=ct.map(|c|json!({"distance":c.dist,"point1":c.point1.to_array(),"point2":c.point2.to_array(),"normal1":c.normal1.to_array(),"normal2":c.normal2.to_array(),"signed_dot":(c.point2-c.point1).dot(c.normal1)}));
 eprintln!("POSE_QUERY_BEGIN label={label} api=distance");
 let distance=query::distance(&p1,c1,&p2,c2).unwrap();eprintln!("POSE_QUERY_BEGIN label={label} api=intersection");let intersection=query::intersection_test(&p1,c1,&p2,c2).unwrap();
 let face1=sat::cuboid_cuboid_find_local_separating_normal_oneway(c1,c2,&pos12);
 let face2=sat::cuboid_cuboid_find_local_separating_normal_oneway(c2,c1,&pos21);
 let edge=sat::cuboid_cuboid_find_local_separating_edge_twoway(c1,c2,&pos12);
 let mut axes=vec![];
 for i in 0..3{let a=Vector::AXES[i];let r=sat::cuboid_cuboid_compute_separation_wrt_local_line(c1,c2,&pos12,a);axes.push(json!({"kind":"moving_face","i":i,"separation":r.0,"local_axis":r.1.to_array()}));}
 for i in 0..3{let a=pos12.rotation*Vector::AXES[i];let r=sat::cuboid_cuboid_compute_separation_wrt_local_line(c1,c2,&pos12,a);axes.push(json!({"kind":"target_face","i":i,"separation":r.0,"local_axis":r.1.to_array()}));}
 for i in 0..3{for j in 0..3{let a=Vector::AXES[i].cross(pos12.rotation*Vector::AXES[j]);if let Some(a)=a.try_normalize(){let r=sat::cuboid_cuboid_compute_separation_wrt_local_line(c1,c2,&pos12,a);axes.push(json!({"kind":"edge_cross","i":i,"j":j,"separation":r.0,"local_axis":r.1.to_array()}));}}}
 let dir=pos12.translation.try_normalize().unwrap_or(Vector::X);let mut simplex=query::gjk::VoronoiSimplex::new();simplex.reset(query::gjk::CsoPoint::from_shapes(&pos12,c1,c2,dir));
 eprintln!("POSE_QUERY_BEGIN label={label} api=gjk_direct");
 let gjk=query::gjk::closest_points(&pos12,c1,c2,0.0,true,&mut simplex);
 eprintln!("POSE_QUERY_BEGIN label={label} api=contact_detail");
 let detailed=query::details::contact_support_map_support_map_with_params(&pos12,c1,c2,0.0,&mut query::gjk::VoronoiSimplex::new(),None);
 let mut corners=vec![];
 for mask in 0..8{let h=c1.half_extents;let x=Vector::new(if mask&1==0{-h.x}else{h.x},if mask&2==0{-h.y}else{h.y},if mask&4==0{-h.z}else{h.z});corners.push(p1.transform_point(x).to_array());}
 json!({"label":label,"p1_translation":p1.translation.to_array(),"p1_rotation":p1.rotation.to_array(),"p2_translation":p2.translation.to_array(),"p2_rotation":p2.rotation.to_array(),"contact":contact,"distance":distance.distance,"intersection":format!("{intersection:?}"),"sat_face1":{"separation":face1.0,"axis":face1.1.to_array()},"sat_face2":{"separation":face2.0,"axis":face2.1.to_array()},"sat_edge":{"separation":edge.0,"axis":edge.1.to_array()},"sat_all_axes":axes,"gjk_before_epa":format!("{gjk:?}"),"gjk_or_epa_result":format!("{detailed:?}"),"all8_native_corners":corners,"rotation_norm2":p1.rotation.length_squared()})
}
fn main(){let input=std::env::args().nth(1).unwrap();let r:Vec<Value>=serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();let r=r.iter().find(|r|r["case"]=="jointed_spin_corner").unwrap();let a=pose(r,"before_translation","before_rotation");let b=pose(r,"final_translation","final_rotation");let target=pose(r,"target_translation","target_rotation");let f=r["sample_fraction"].as_f64().unwrap()as f32;let c1=Cuboid::new(Vector::new(0.45,0.18,0.18));let c2=Cuboid::new(Vector::new(20.,0.025,20.));let s=a.lerp(&b,f);let n=query::sweep_toi::Sweep::from_poses(&a,&b,Vector::ZERO).transform_at(f);let saved=pose(r,"sample_translation","sample_rotation");let results=[observe("saved_actual_slerp",saved,target,&c1,&c2),observe("native_reconstructed_slerp",s,target,&c1,&c2),observe("native_reconstructed_nlerp",n,target,&c1,&c2)];println!("{}",serde_json::to_string_pretty(&json!({"type_name":core::any::type_name::<Rotation>(),"results":results,"scope":"exact saved first-excess poses; reconstructed completed-step endpoints not original pre-clamp Sweep; diagnostic queries only"})).unwrap());}
