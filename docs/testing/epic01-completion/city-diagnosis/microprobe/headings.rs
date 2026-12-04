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
use serde_json::json;
use parry3d::bounding_volume::{Aabb, BoundingVolume};
struct Solid { id:String, p:Pose, s:SharedShape, own_wreck:bool }
fn xyz(x:Vector)->[f32;3]{[x.x,x.y,x.z]}
// Exact production certificate, no new tolerances.
fn certified(b:&Aabb,d:Vector,support:(Vector,Vector),o:&Aabb)->bool{
 let (surface,normal)=support;let plane=surface.dot(normal);
 let minimum=((b.mins+b.maxs)*0.5).dot(normal)-((b.maxs-b.mins)*0.5).dot(normal.abs());
 let swept=minimum.min(minimum+d.dot(normal));let tol=f32::EPSILON*surface.length().max(1.);
 let maximum=((o.mins+o.maxs)*0.5).dot(normal)+((o.maxs-o.mins)*0.5).dot(normal.abs());
 d.is_finite()&&surface.is_finite()&&normal.is_finite()&&minimum.is_finite()&&tol.is_finite()&&tol<=0.03&&plane.is_finite()&&swept.is_finite()&&maximum.is_finite()&&swept>=plane-0.03+tol&&maximum<=plane+tol
}
fn overlapping(p:&Pose,s:&SharedShape,o:&Solid)->bool{if !s.compute_aabb(p).intersects(&o.s.compute_aabb(&o.p)){return false;} query::intersection_test(p,s.as_ref(),&o.p,o.s.as_ref()).unwrap().intersecting}
fn contacts(p:&Pose,s:&SharedShape,offset:Vector,movement:Option<Vector>,support:(Vector,Vector),first:bool,solids:&[Solid])->Vec<Value>{
 let mut failures=vec![];let mut at=*p;at.translation+=offset;
 for o in solids {
  if !overlapping(&at,s,o){continue;}
  if !o.own_wreck&&certified(&s.compute_aabb(&at),movement.unwrap_or(Vector::ZERO),support,&o.s.compute_aabb(&o.p)){continue;}
  let c=query::contact(&at,s.as_ref(),&o.p,o.s.as_ref(),0.03).unwrap();
  let Some(c)=c else {failures.push(json!({"kind":"no_contact","other":o.id}));continue;};
  if c.dist>0.{continue;}
  let floor=!o.own_wreck&&c.dist>=-0.03&&c.normal2.y>=std::f32::consts::FRAC_1_SQRT_2&&(c.point2-support.0).dot(support.1).abs()<=0.03;
  let separating=c.dist>=-0.03&&movement.is_some_and(|d|c.normal2.dot(d)>f32::EPSILON);
  let own_exit=o.own_wreck&&first&&offset==Vector::ZERO&&movement.is_some_and(|d|c.normal2.dot(d)>f32::EPSILON);
  if !floor&&!separating&&!own_exit{failures.push(json!({"kind":"contact","other":o.id,"distance":c.dist,"normal2":xyz(c.normal2),"separation_dot":movement.map(|d|c.normal2.dot(d))}));}
 }
 failures
}
fn sweeps(p:&Pose,s:&SharedShape,offset:Vector,d:Vector,support:(Vector,Vector),solids:&[Solid])->Vec<Value>{
 let mut failures=vec![];if d.length_squared()<=f32::EPSILON{return failures;}
 let mut at=*p;at.translation+=offset;let b=s.compute_aabb(&at);
 for o in solids {
  let mut end=at;end.translation+=d; if !b.merged(&s.compute_aabb(&end)).intersects(&o.s.compute_aabb(&o.p)){continue;}
  if !o.own_wreck&&overlapping(&at,s,o)&&certified(&b,d,support,&o.s.compute_aabb(&o.p)){continue;}
  if let Some(h)=query::cast_shapes(&o.p,Vector::ZERO,o.s.as_ref(),&at,d.normalize(),s.as_ref(),ShapeCastOptions{max_time_of_impact:d.length(),stop_at_penetration:false,..Default::default()}).unwrap(){failures.push(json!({"kind":"cast","other":o.id,"time":h.time_of_impact,"status":format!("{:?}",h.status)}));}
 }
 failures
}
fn support(point:Vector,solids:&[Solid])->Option<(Vector,Vector)>{
 let ray=query::Ray::new(point+Vector::Y*0.2,-Vector::Y);
 let hit=solids.iter().filter(|o|!o.own_wreck).filter_map(|o|o.s.cast_ray_and_get_normal(&o.p,&ray,4.,true)).min_by(|a,b|a.time_of_impact.total_cmp(&b.time_of_impact))?;
 if hit.normal.y<std::f32::consts::FRAC_1_SQRT_2{return None;}
 let floor=point.y+0.2-hit.time_of_impact;if point.y-floor>1.6{return None;}
 Some((Vector::new(point.x,floor,point.z),hit.normal))
}
fn main(){
 let offsets:Vec<_>=std::iter::once([0.,0.]).chain([0.6_f32,1.2,2.,3.].into_iter().flat_map(|r|(0..360).map(move|degree|{let a=(degree as f32).to_radians();[r*a.cos(),r*a.sin()]}))).collect();assert_eq!(offsets.len(),1441);
 let mut phases=vec![];
 for file in ["last-rejected-untimestamped-geometry.json","terminal-tick1159-geometry.json"] {
  let data:Value=serde_json::from_str(&std::fs::read_to_string(format!("/tmp/epic01-city-frozen-replay/{file}")).unwrap()).unwrap();
  let owned=data["owned"].as_array().unwrap();let torso=v(&data["torso"]);
  let solids:Vec<_>=owned.iter().filter(|b|b["ownership"]["kind"]=="wreck").chain(data["external"].as_array().unwrap()).map(|b|Solid{id:b["entity"].as_str().unwrap().into(),p:pose(&b["pose"]),s:shape(&b["shape"]),own_wreck:b["ownership"]["kind"]=="wreck"}).collect();
  let original=support(torso,&solids).unwrap();let standing=SharedShape::capsule(Vector::new(0.,-0.65,0.),Vector::new(0.,0.65,0.),0.28);
  let mut candidates=vec![];
  for (index,[x,z]) in offsets.iter().copied().enumerate(){
   let point=torso+Vector::new(x,0.,z);let dest=support(point,&solids).unwrap();let center=Vector::new(point.x,dest.0.y+0.03,point.z)+Vector::Y*0.95;
   let standing_pose=Pose::from_translation(center);let standing_hits:Vec<_>=solids.iter().filter(|o|overlapping(&standing_pose,&standing,o)).map(|o|o.id.clone()).collect();
   let lateral=Vector::new(center.x-torso.x,0.,center.z-torso.z);let rise=Vector::Y*(center.y-torso.y);
   let mut parts=vec![];
   for b in owned.iter().filter(|b|b["ownership"]["kind"]=="ragdoll") {
    let p=pose(&b["pose"]);let s=shape(&b["shape"]);let mut offset=Vector::ZERO;let mut legs=vec![];
    for (leg,(d,start,end)) in [(lateral,original,dest),(rise,dest,dest)].into_iter().enumerate(){
     let initial=contacts(&p,&s,offset,Some(d),start,leg==0,&solids);
     let cast=sweeps(&p,&s,offset,d,start,&solids);offset+=d;
     let endpoint=contacts(&p,&s,offset,None,end,false,&solids);
     legs.push(json!({"leg":leg,"movement":xyz(d),"initial":initial,"casts":cast,"endpoint":endpoint}));
    }
    let clear=legs.iter().all(|l|["initial","casts","endpoint"].iter().all(|k|l[k].as_array().unwrap().is_empty()));
    parts.push(json!({"entity":b["entity"],"clear":clear,"legs":legs}));
   }
   let actual_clear=parts.iter().all(|p|p["clear"]==true);
   let mut failure_counts=std::collections::BTreeMap::<String,usize>::new();
   let mut first_failure=None;
   for part in &parts {for leg in part["legs"].as_array().unwrap(){for stage in ["initial","casts","endpoint"]{for failure in leg[stage].as_array().unwrap(){
    *failure_counts.entry(failure["other"].as_str().unwrap().to_string()).or_default()+=1;
    if first_failure.is_none(){first_failure=Some(json!({"body":part["entity"],"leg":leg["leg"],"stage":stage,"failure":failure}));}
   }}}}
   let clear_parts=parts.iter().filter(|p|p["clear"]==true).count();
   candidates.push(json!({"index":index,"offset":[x,z],"center":xyz(center),"standing_hits":standing_hits,"actual_route_clear":actual_clear,"captured_geometry_standing_and_actual_clear":standing_hits.is_empty()&&actual_clear,"first_failure":first_failure,"failure_counts":failure_counts,"clear_parts":clear_parts}));
  }
  phases.push(json!({"phase":file,"rotation":"identity: old observed, terminal inherited not directly observed","candidates":candidates}));
 }
 println!("{}",serde_json::to_string_pretty(&json!({"scope":"UNTRIED 1-degree headings at ORIGINAL .6/1.2/2/3m radii plus origin / exact16 actual-body fallback criteria / captured solids only; no Track envelopes, no conservative prone-capsule branch, not production place replay or global infeasibility proof","phases":phases})).unwrap());
}
