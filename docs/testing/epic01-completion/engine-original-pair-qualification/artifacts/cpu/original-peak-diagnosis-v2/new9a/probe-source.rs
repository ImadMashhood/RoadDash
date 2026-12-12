use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use road_dash::{biomechanics::{self, lab::{self, Scenario}, Segment}, recovery::OwnedBody};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn velocity_arrays(v: Velocity) -> ([f32;3],[f32;3]) {
    #[cfg(engine_pair_17)]
    { (v.linvel.to_array(),v.angvel.to_array()) }
    #[cfg(not(engine_pair_17))]
    { (v.linear.to_array(),v.angular.to_array()) }
}

fn snapshot(world: &mut World, order: &BTreeMap<u64, usize>, tick: usize) -> Value {
    let records: Vec<_> = world.query::<(Entity, &Transform, &Velocity, &OwnedBody, Option<&Segment>)>()
        .iter(world).map(|(e,t,v,o,s)| (e,*t,*v,o.owner,s.map(|s|s.part))).collect();
    let mut rows=Vec::new();
    for (e,t,v,owner,part) in records {
        let (linear,angular)=velocity_arrays(v);
        let mut row=json!({"entity_bits":e.to_bits(),"owner_bits":owner.to_bits(),"anatomical_part":part,
            "initial_entity_order_slot":order[&e.to_bits()],"translation":t.translation.to_array(),
            "rotation_xyzw":t.rotation.to_array(),"scale":t.scale.to_array(),
            "linear_velocity":linear,"angular_velocity":angular,
            "shape_type":world.get::<Collider>(e).map(|c|format!("{:?}",c.raw.shape_type())),
            "sleeping":world.get::<Sleeping>(e).map(|s|s.sleeping)});
        if let Some(j)=world.get::<ImpulseJoint>(e) {
            let parent=world.get::<Transform>(j.parent).unwrap();
            let raw:&GenericJoint=j.data.as_ref();
            let a=parent.transform_point(raw.local_anchor1());
            let b=t.transform_point(raw.local_anchor2());
            let relative=parent.rotation.inverse()*t.rotation;
            let angles=biomechanics::coordinates(relative);
            let axes=[JointAxis::AngX,JointAxis::AngY,JointAxis::AngZ];
            let limits:Vec<_>=axes.iter().map(|axis|raw.limits(*axis).map(|l|[l.min,l.max])).collect();
            row["joint"]=json!({"parent_bits":j.parent.to_bits(),"local_anchor1":raw.local_anchor1().to_array(),
                "local_anchor2":raw.local_anchor2().to_array(),"world_anchor1":a.to_array(),"world_anchor2":b.to_array(),
                "anchor_error_m":a.distance(b),"relative_rotation_xyzw":relative.to_array(),
                "authored_sine_half_coordinates":angles.to_array(),"limits":limits,"raw_joint_debug":format!("{:?}",j.data)});
        }
        rows.push(row);
    }
    rows.sort_by_key(|v|v["initial_entity_order_slot"].as_u64().unwrap());
    json!({"measurement_iteration_1based":tick,"fixed_elapsed_s":world.resource::<Time<Fixed>>().elapsed_secs_f64(),"bodies":rows})
}

fn main() {
    let output=std::env::args().nth(1).expect("output path");
    let mut modes=Vec::new();
    for enabled in [false,true] {
        let mut app=lab::fixture(enabled,Scenario::EjectionHigh);
        let mut ids:Vec<_>=app.world_mut().query::<(Entity,&OwnedBody)>().iter(app.world()).map(|(e,_)|e.to_bits()).collect();
        ids.sort_unstable();
        let order:BTreeMap<_,_>=ids.iter().enumerate().map(|(i,e)|(*e,i)).collect();
        let initial=snapshot(app.world_mut(),&order,0);
        let mut max_error=0.0f32;
        let mut peak=Value::Null;
        let mut first_threshold=Value::Null;
        let mut early=Vec::new();
        for tick in 1..=900 {
            app.update();
            let world=app.world_mut();
            let rows:Vec<_>=world.query::<(Entity,&Transform,&ImpulseJoint)>().iter(world).map(|(e,t,j)| {
                let raw:&GenericJoint=j.data.as_ref();
                let p=world.get::<Transform>(j.parent).unwrap();
                (e,p.transform_point(raw.local_anchor1()).distance(t.transform_point(raw.local_anchor2())))
            }).collect();
            let current=rows.iter().map(|(_,e)|*e).fold(0.0f32,f32::max);
            if tick<=2 {early.push(snapshot(world,&order,tick));}
            if first_threshold.is_null()&&current>=0.05 {first_threshold=snapshot(world,&order,tick);}
            if current>max_error {max_error=current;peak=snapshot(world,&order,tick);}
        }
        modes.push(json!({"mode":if enabled{"biomechanical"}else{"baseline"},"initial":initial,
            "early":early,"first_anchor_at_or_above_50mm":first_threshold,"max_anchor_error_m":max_error,
            "max_anchor_error_bits":max_error.to_bits(),"peak":peak}));
    }
    std::fs::write(output,serde_json::to_string_pretty(&json!({"scope":"read-only actual public EjectionHigh fixture,900ordinaryAppupdates; no gameplay writes, no performance claim",
        "baseline_slot_scope":"initial fullEntity sort ordinal, not an inferred semantic limb name","modes":modes})).unwrap()).unwrap();
}
