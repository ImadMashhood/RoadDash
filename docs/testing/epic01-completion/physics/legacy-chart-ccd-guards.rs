use rapier3d::{prelude::*, math::Vector};
use rapier3d::parry::query::contact;
fn guard(kind:&str, spin:Vector, moving_target:bool, single:bool)->serde_json::Value {
 let mut bodies=RigidBodySet::new(); let mut cols=ColliderSet::new(); let mut statics=vec![];
 for (p,half) in [(Vector::new(0.,-0.025,0.),Vector::new(20.,0.025,20.)),(Vector::new(0.,2.,2.),Vector::new(20.,2.,0.025)),(Vector::new(0.,2.225,0.),Vector::new(20.,0.025,20.)),(Vector::new(1.625,1.,0.),Vector::new(0.025,1.,20.))] {
  statics.push(cols.insert(ColliderBuilder::cuboid(half.x,half.y,half.z).translation(p).friction(0.).build()));
 }
 let mut dynamic=vec![];let count=if single {1}else{3};
 for i in 0..count {let offset=Vector::new(if single{0.}else{i as f32-1.},0.,0.);let p=Vector::new(0.,1.,0.)+offset;
  let h=bodies.insert(RigidBodyBuilder::dynamic().translation(p).linvel(Vector::new(0.,-10.,75.)+spin.cross(offset)).angvel(spin).ccd_enabled(true).can_sleep(false));
  let shape=if single{ColliderBuilder::cuboid(0.36,0.28,1.05)}else{ColliderBuilder::cuboid(0.45,0.18,0.18)};
  let c=cols.insert_with_parent(shape.friction(0.).restitution(0.).mass(1.).build(),h,&mut bodies);dynamic.push((h,c));
 }
 if moving_target {let h=bodies.insert(RigidBodyBuilder::dynamic().translation(Vector::new(0.,1.,1.35)).ccd_enabled(true).can_sleep(false));let c=cols.insert_with_parent(ColliderBuilder::ball(0.25).mass(3.).friction(0.).build(),h,&mut bodies);dynamic.push((h,c));}
 let mut impulse=ImpulseJointSet::new();
 for i in 1..count {impulse.insert(dynamic[i-1].0,dynamic[i].0,FixedJointBuilder::new().local_anchor1(Vector::X*0.5).local_anchor2(-Vector::X*0.5).contacts_enabled(false),true);}
 let mut islands=IslandManager::new();let mut broad=BroadPhaseBvh::new();let mut narrow=NarrowPhase::new();let mut multi=MultibodyJointSet::new();let mut soft=SoftBodySet::new();let mut ccd=CCDSolver::new();let mut pipeline=PhysicsPipeline::new();let params=IntegrationParameters{dt:1./240.,..Default::default()};
 let initial_energy:f32=dynamic.iter().map(|(h,_)|bodies[*h].kinetic_energy()).sum();let mut peak=initial_energy;
 let mut penetration=0f32;let mut sampled_sweep_penetration=0f32;let mut finite=true;
 for _ in 0..300 {
  let before:Vec<_>=dynamic.iter().map(|(h,_)|*bodies[*h].position()).collect();
  pipeline.step(Vector::ZERO,&params,&mut islands,&mut broad,&mut narrow,&mut bodies,&mut cols,&mut impulse,&mut multi,&mut soft,&mut ccd,&(),&());
  peak=peak.max(dynamic.iter().map(|(h,_)|bodies[*h].kinetic_energy()).sum());
  for (i,(h,c)) in dynamic.iter().enumerate(){let p=*bodies[*h].position();finite &=p.translation.is_finite()&&p.rotation.is_finite()&&bodies[*h].linvel().is_finite()&&bodies[*h].angvel().is_finite();
   for s in &statics {let other=&cols[*s]; if let Some(hit)=contact(&p,cols[*c].shape(),other.position(),other.shape(),0.).unwrap(){penetration=penetration.max(-hit.dist);}
    // Conservative sampled path guard, including a non-witness collider. A
    // miss between these32samples is still an explicit unresolved coverage gap.
    for k in 1..=32 {let intermediate=before[i].lerp(&p,k as f32/32.);if let Some(hit)=contact(&intermediate,cols[*c].shape(),other.position(),other.shape(),0.).unwrap(){sampled_sweep_penetration=sampled_sweep_penetration.max(-hit.dist);}}
   }
  }
 }
 serde_json::json!({"case":kind,"single_body":single,"moving_target":moving_target,"finite":finite,"peak_penetration_m":penetration,"sampled_sweep_penetration_m":sampled_sweep_penetration,"initial_energy_j":initial_energy,"peak_energy_j":peak,"energy_ratio":peak/initial_energy,"pass_sampled_geometry":finite&&penetration<=0.02&&sampled_sweep_penetration<=0.02,"pass_energy":peak<=initial_energy*1.02})
}
fn main(){for (kind,spin,target,single) in [("single_chassis",Vector::ZERO,false,true),("jointed_translation",Vector::ZERO,false,false),("jointed_spin_corner",Vector::new(40.,60.,0.),false,false),("jointed_dynamic_target",Vector::new(40.,60.,0.),true,false)]{println!("CCD_GUARD {}",guard(kind,spin,target,single));}}
