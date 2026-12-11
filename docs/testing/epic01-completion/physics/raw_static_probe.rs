use rapier3d::prelude::*;
use rapier3d::math::Vector;
fn trace(explicit:bool)->Vec<(Vector, Vector)> {
 let mut bodies=RigidBodySet::new();let mut cols=ColliderSet::new();
 let floor=ColliderBuilder::trimesh(vec![Vector::new(-20.,0.,-20.),Vector::new(20.,0.,-20.),Vector::new(20.,0.,20.),Vector::new(-20.,0.,20.)],vec![[0,2,1],[0,3,2]]).unwrap().friction(0.8).build();
 let wall=ColliderBuilder::trimesh(vec![Vector::new(3.,0.,-10.),Vector::new(3.,5.,-10.),Vector::new(3.,5.,10.),Vector::new(3.,0.,10.)],vec![[0,1,2],[0,2,3]]).unwrap().friction(0.8).build();
 let parents=if explicit {Some([bodies.insert(RigidBodyBuilder::fixed()),bodies.insert(RigidBodyBuilder::fixed())])}else{None};
 let actor=bodies.insert(RigidBodyBuilder::dynamic().translation(Vector::new(0.,3.,0.)).linvel(Vector::new(7.,0.,1.)).ccd_enabled(true));
 let shapes=vec![(floor,parents.map(|p|p[0])),(wall,parents.map(|p|p[1])),(ColliderBuilder::capsule_y(0.45,0.2).build(),Some(actor))];
 let order=if std::env::var_os("MATCH_ORDER").is_some(){[0,1,2]}else if explicit {[2,1,0]}else{[1,0,2]};
 for i in order {let(c,b)=shapes[i].clone();if let Some(b)=b {cols.insert_with_parent(c,b,&mut bodies);}else{cols.insert(c);}}
 let mut islands=IslandManager::new();let mut broad=BroadPhaseBvh::new();let mut narrow=NarrowPhase::new();let mut impulse=ImpulseJointSet::new();let mut multi=MultibodyJointSet::new();let mut soft=SoftBodySet::new();let mut ccd=CCDSolver::new();let mut pipeline=PhysicsPipeline::new();
 let params=IntegrationParameters{dt:1./180.,..Default::default()};let mut states=vec![];
 for _ in 0..240 {for _ in 0..3 {pipeline.step(Vector::new(0.,-9.81,0.),&params,&mut islands,&mut broad,&mut narrow,&mut bodies,&mut cols,&mut impulse,&mut multi,&mut soft,&mut ccd,&(),&());}states.push((bodies[actor].translation(),bodies[actor].linvel()));}states
}
fn main(){let a=trace(true);let b=trace(false);for(i,(a,b))in a.iter().zip(&b).enumerate(){let d=a.0.distance(b.0);if d>1e-6{println!("first {i}: distance {d} with={a:?} without={b:?}");break;}}println!("max {}",a.iter().zip(&b).map(|(a,b)|a.0.distance(b.0)).fold(0f32,f32::max));}
