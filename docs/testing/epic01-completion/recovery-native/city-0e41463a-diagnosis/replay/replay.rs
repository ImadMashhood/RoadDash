#![allow(dead_code,unused_imports)]
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use serde_json::{json, Value};
pub use road_dash::{biomechanics,human,world_gen};
mod adapters {
    use super::*;
    use road_dash::{game::{Debris,Phase,Race,Rider,Traffic},track::Track,world::{self,Art,Obstacle},recovery::{Recovery,OwnedBody,BodyKind}};
    #[path="/home/imad/Documents/ChatGPT/RoadRash/output/testing/city-0e-placement-replay/standup_old.rs"] mod old;
    #[path="/home/imad/Documents/ChatGPT/RoadRash/output/testing/city-0e-placement-replay/standup_current.rs"] mod current;
    pub fn query(ctx:&RapierContext<'_>,track:&Track,torso:Vec3,rotation:Quat,owner:Entity,parts:&[Entity],wreck:Entity)->Value {
        let before=old::place(ctx,track,torso,rotation,owner,None,|e|parts.contains(&e),Some(wreck));
        let current=current::place(ctx,track,torso,rotation,owner,None,|e|parts.contains(&e),Some(wreck));
        let observed=self::current::place_observed(ctx,track,torso,rotation,owner,None,|e|parts.contains(&e),Some(wreck));
        json!({"old_before_grace_place":before.map(|v|v.to_array()),"current_option_wrapper":current.map(|v|v.to_array()),"current_observed":observed.center.map(|v|v.to_array()),"same_admission":before==current&&before==observed.center,"collector_reliable":observed.reliable,"actual_rejected_query_count":observed.rejected.len()})
    }
}
fn vec(v:&Value)->Vec3 {Vec3::new(v[0].as_f64().unwrap()as f32,v[1].as_f64().unwrap()as f32,v[2].as_f64().unwrap()as f32)}
fn quat(v:&Value)->Quat {Quat::from_xyzw(v[0].as_f64().unwrap()as f32,v[1].as_f64().unwrap()as f32,v[2].as_f64().unwrap()as f32,v[3].as_f64().unwrap()as f32)}
fn pose(v:&Value)->Transform {Transform::from_translation(vec(&v["translation"])).with_rotation(quat(&v["rotation_xyzw"]))}
fn shape(v:&Value)->Collider {
 match v["kind"].as_str().unwrap(){
 "cuboid"=>{let h=vec(&v["half_extents"]);Collider::cuboid(h.x,h.y,h.z)},
 "capsule"=>Collider::capsule(vec(&v["a"]),vec(&v["b"]),v["radius"].as_f64().unwrap()as f32),
 "compound"=>{assert_eq!(v["children_truncated"],0);Collider::compound(v["children"].as_array().unwrap().iter().map(|c|{let p=pose(&c["local_pose"]);(p.translation,p.rotation,shape(&c["shape"]))}).collect())},
 other=>panic!("unsupported {other}")}
}
fn main(){
 use bevy::ecs::system::RunSystemOnce;
 let mut results=Vec::new();
 for file in ["buffer.json","terminal.json"] {
  let d:Value=serde_json::from_str(&std::fs::read_to_string(format!("/home/imad/Documents/ChatGPT/RoadRash/output/testing/city-0e-placement-replay/{file}")).unwrap()).unwrap();
  let mut app=App::new();app.add_plugins((MinimalPlugins,TransformPlugin,RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule()))
   .insert_resource(Time::<Fixed>::from_hz(60.)).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1./60.)))
   .insert_resource(TimestepMode::Fixed{dt:1./60.,substeps:3})
   .add_systems(FixedUpdate,(|mut c:Query<&mut RapierConfiguration>|{for mut c in &mut c {c.simulation_mode=SimulationMode::CollisionOnly;}}).after(PhysicsSet::SyncBackend).before(PhysicsSet::StepSimulation));
  app.insert_resource(road_dash::track::Track::from_json(include_str!("/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-0e41463a/content/tracks/city5300.json")).unwrap());
  let owner=app.world_mut().spawn_empty().id();let mut parts=Vec::new();let mut wreck=None;
  for c in d["owned"].as_array().unwrap(){assert_eq!(c["enabled"],true);assert_eq!(c["sensor"],false);let kind=if c["ownership"]["kind"]=="wreck"{road_dash::recovery::BodyKind::Wreck}else{road_dash::recovery::BodyKind::Ragdoll};let e=app.world_mut().spawn((pose(&c["pose"]),shape(&c["shape"]),RigidBody::Dynamic,Velocity::zero(),road_dash::recovery::OwnedBody{owner,kind})).id();if kind==road_dash::recovery::BodyKind::Wreck{wreck=Some(e)}else{parts.push(e)}}
  for c in d["external"].as_array().unwrap(){assert_eq!(c["parent"]["body"]["type"],"Fixed");app.world_mut().spawn((pose(&c["pose"]),shape(&c["shape"]),RigidBody::Fixed));}
  for _ in 0..4{app.update();}
  let torso=vec(&d["torso"]);let rotation=quat(&d["rotation"]);let out=app.world_mut().run_system_once(move|ctx:ReadRapierContext,track:Res<road_dash::track::Track>|adapters::query(&ctx.single().unwrap(),&track,torso,rotation,owner,&parts,wreck.unwrap())).unwrap();
  results.push(json!({"fixture":d["label"],"fixed_tick":d["fixed_tick"],"owned_count":d["owned"].as_array().unwrap().len(),"external_captured_count":d["external"].as_array().unwrap().len(),"result":out}));
 }
 println!("{}",serde_json::to_string_pretty(&json!({"scope":"actual backend geometry; captured17+2slabs only; CollisionOnly, not natural physics/full world; untimestamped buffer distinct from terminal1163; terminal rotation inherited source identity not directly logged","fixtures":results})).unwrap());
}
