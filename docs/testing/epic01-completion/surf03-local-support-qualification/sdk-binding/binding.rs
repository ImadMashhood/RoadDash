use bevy::{prelude::*,time::TimeUpdateStrategy,transform::TransformPlugin};
use bevy_rapier3d::prelude::*;
use serde_json::{json,Value};
use std::time::Duration;
fn bits(q:Quat)->[u32;4]{q.to_array().map(f32::to_bits)}
fn nominal()->Quat {Quat::from_array([-0.04910442978143692,0.22379492223262787,0.01129040215164423,0.9733330607414246])}
fn actual()->Quat {Quat::from_array([-0.04910443350672722,0.22379493713378906,0.011290403082966805,0.9733330011367798])}
#[derive(Resource,Default)] struct Rows(Vec<Value>);
fn capture(clock:Res<Time<Fixed>>,ctx:ReadRapierContext,q:Query<(Entity,&Transform,&GlobalTransform,&RapierRigidBodyHandle,Option<&ChildOf>)>,mut rows:ResMut<Rows>){
 let Ok(ctx)=ctx.single() else{return};
 for(e,t,g,h,parent) in &q {
 let b=&ctx.rigidbody_set.bodies[h.0];
 rows.0.push(json!({"fixed_elapsed":clock.elapsed_secs_f64(),"entity":e.to_bits(),"local_q":t.rotation.to_array(),"local_q_bits":bits(t.rotation),"global_decomposed_q":g.compute_transform().rotation.to_array(),"global_decomposed_bits":bits(g.compute_transform().rotation),"local_scale":t.scale.to_array(),"global_scale":g.compute_transform().scale.to_array(),"parent":parent.is_some(),"local_center_of_mass":b.local_center_of_mass().to_array(),"current_translation":b.position().translation.to_array(),"next_translation":b.next_position().translation.to_array(),"current_q":b.position().rotation.to_array(),"current_bits":bits(b.position().rotation),"next_q":b.next_position().rotation.to_array(),"next_bits":bits(b.next_position().rotation)}));
 }
}
#[test] fn installed_kinematic_binding(){
 let q=nominal(); let t=Transform::from_translation(Vec3::new(-379.0013122558594,104.17271423339844,9413.333984375)).with_rotation(q);
 let predicted=GlobalTransform::from(t).compute_transform();
 let twice=GlobalTransform::from(predicted).compute_transform();
 let mut app=App::new();
 app.add_plugins((MinimalPlugins,TransformPlugin,RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule()))
 .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1./60.)))
 .insert_resource(Time::<Fixed>::from_hz(60.))
 .insert_resource(TimestepMode::Fixed{dt:1./60.,substeps:3})
 .init_resource::<Rows>()
 .add_systems(FixedUpdate,capture.after(PhysicsSet::SyncBackend).before(PhysicsSet::StepSimulation));
 let e=app.world_mut().spawn((t,RigidBody::KinematicPositionBased,Collider::compound(vec![(Vec3::new(0.,1.,0.),Quat::IDENTITY,Collider::cuboid(0.38,0.96,1.12))]),ActiveEvents::COLLISION_EVENTS,ActiveCollisionTypes::all(),Friction::coefficient(0.7))).id();
 for _ in 0..5 {if app.world().resource::<Rows>().0.len()>=1{break} app.update();}
 let initial=app.world().resource::<Rows>().0.clone();
 let initial_clock=app.world().resource::<Time<Fixed>>().elapsed_secs_f64();
 let mut target=t;target.translation=Vec3::new(-379.00640869140625,104.1716537475586,9413.32421875);
 *app.world_mut().get_mut::<Transform>(e).unwrap()=target;
 let old=app.world().resource::<Rows>().0.len();
 for _ in 0..5 {if app.world().resource::<Rows>().0.len()>old{break} app.update();}
 let rows=app.world().resource::<Rows>().0.clone();
 let final_t=*app.world().get::<Transform>(e).unwrap();
 let final_g=*app.world().get::<GlobalTransform>(e).unwrap();
 let v=json!({"scope":"single no-gameplay no-Ground original Assisted shape; observations after SyncBackend before physics","dt":1./60.,"substeps":3,"requested_q":q.to_array(),"requested_bits":bits(q),"captured_actual_q":actual().to_array(),"captured_actual_bits":bits(actual()),"predicted_q":predicted.rotation.to_array(),"predicted_bits":bits(predicted.rotation),"predicted_scale":predicted.scale.to_array(),"second_projection_bits":bits(twice.rotation),"initial_rows":initial,"rows":rows,"initial_clock":initial_clock,"final_clock":app.world().resource::<Time<Fixed>>().elapsed_secs_f64(),"post_update_local_bits":bits(final_t.rotation),"post_update_global_bits":bits(final_g.compute_transform().rotation)});
 std::fs::write(std::env::var("BINDING_REPORT").unwrap(),serde_json::to_vec_pretty(&v).unwrap()).unwrap();
 assert_eq!(bits(predicted.rotation),bits(actual()),"pure adapter projection must match retained actual q");
 assert_eq!(rows.len(),2);
 assert_eq!(rows[0]["next_bits"],json!(bits(actual())));
 assert_eq!(rows[1]["current_bits"],json!(bits(actual())));
 assert_eq!(rows[1]["next_bits"],json!(bits(actual())));
 assert_eq!(rows[1]["parent"],false);
 assert_eq!(rows[1]["local_scale"],json!([1.,1.,1.]));
 assert!(app.world().resource::<Time<Fixed>>().elapsed_secs_f64()>initial_clock);
}
