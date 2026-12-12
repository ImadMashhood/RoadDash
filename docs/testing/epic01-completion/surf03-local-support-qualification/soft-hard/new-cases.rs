
#[test]
fn surf08_soft_deferral_preserves_hard_wall_safety() {
    use crate::recovery::{BodyKind, OwnedBody};
    use bevy::ecs::{message::{MessageCursor,Messages},system::RunSystemOnce};
    let output=std::path::PathBuf::from(std::env::var_os("ROADDASH_SURF03_STAGE_A_OUT").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let file=output.join("targeted-forearm.json");assert!(!file.exists());
    let mut report=serde_json::json!({"scope":"ONE new synthetic production-shaped passive part, notfullrig/native/historicalreplay","status":"preparing","post_setup_rider_part_mutations":"ordinary heldW only; no Y/force/hop/speed/bodykind writes","rows":[]});
    let persist=|value:&serde_json::Value|std::fs::write(&file,serde_json::to_vec_pretty(value).unwrap()).unwrap();
    persist(&report);
    let mut app=app(1,60);
    app.insert_resource(VehiclePhysicsAdapter::Assisted);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
    for _ in 0..120 {app.update();}
    let owner={let w=app.world_mut();w.query_filtered::<Entity,With<Rider>>().single(w).unwrap()};
    let pose=*app.world().get::<Transform>(owner).unwrap();
    let rider=app.world().get::<Rider>(owner).unwrap();
    let initial_health=rider.health;
    let velocity=app.world().get::<Velocity>(owner).map_or(rider.motion_velocity,|v|v.linear);
    let forward=velocity.with_y(0.).normalize_or_zero();
    let speed=velocity.dot(forward);
    let before_riding=app.world().get::<Recovery>(owner).unwrap().stage==RecoveryStage::Riding;
    let before_hop=(rider.hop_height,rider.hop_velocity);
    let chassis=app.world().get::<Collider>(owner).unwrap().clone();
    let (dt,substeps)=match *app.world().resource::<TimestepMode>() {
        TimestepMode::Fixed{dt,substeps}=>(dt,substeps),_=>panic!("actual fixed timestep required")
    };
    let gravity={let w=app.world_mut();w.query::<&RapierConfiguration>().single(w).unwrap().gravity};
    let (mass,linear_damping,angular_damping)={
        let settings=app.world().resource::<crate::biomechanics::Settings>();
        (settings.config.masses[4],settings.config.linear_damping,settings.config.angular_damping)
    };
    let spec=crate::biomechanics::specs()[4];
    let part_shape=crate::biomechanics::shape(spec);
    let heading=Quat::from_rotation_arc(Vec3::Z,forward);
    let requested_part_q=heading*Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let physical_part_q=GlobalTransform::from(Transform::from_rotation(requested_part_q)).compute_transform().rotation;
    let zero=bevy_rapier3d::rapier::math::Pose::from_parts;
    let part_world_box=part_shape.raw.compute_aabb(&zero(Vec3::ZERO,physical_part_q));
    let chassis_world_box=chassis.raw.compute_aabb(&zero(pose.translation,pose.rotation));
    let chassis_heading_box=chassis.raw.compute_aabb(&zero(Vec3::ZERO,heading.inverse()*pose.rotation));
    let part_heading_box=part_shape.raw.compute_aabb(&zero(Vec3::ZERO,heading.inverse()*physical_part_q));
    let probe=Collider::cuboid(0.63,0.65,1.37);
    let probe_box=probe.raw.compute_aabb(&zero(pose.translation+Vec3::Y*0.65,pose.rotation));
    let h=dt/substeps as f32;
    let mut vertical_velocity=0f32;
    let mut fall=0f32;
    let mut d2=None;let mut d3=None;
    // Source-pinned freefall authoring prediction, NOT an admission oracle.
    // Actual observed timing/reaction below remains decisive.
    for n in 1..=substeps*3 {
        vertical_velocity+=gravity.y*h;
        fall-=vertical_velocity*h;
        vertical_velocity*=1./(1.+h*linear_damping);
        if n==substeps*2 {d2=Some(fall);}
        if n==substeps*3 {d3=Some(fall);}
    }
    let d2=d2.unwrap();let d3=d3.unwrap();
    let delta=(d2+d3)*0.5;
    let bottom=probe_box.maxs.y+delta;
    let centre_y=bottom-part_world_box.mins.y;
    let combined_extent=chassis_heading_box.maxs.z-part_heading_box.mins.z;
    let travel=speed*dt;
    let gap=combined_extent+1.5*travel;
    let ahead_at_d3=combined_extent-1.5*travel;
    let point=(pose.translation+forward*gap).with_y(centre_y);
    let authored_box=part_shape.raw.compute_aabb(&zero(point,physical_part_q));
    let up=pose.rotation*Vec3::Y;
    let preflight=before_riding && before_hop==(0.,0.) && initial_health==100.
        && speed.is_finite() && speed>0.75 && dt>0. && substeps>0
        && gravity.x==0. && gravity.y<0. && gravity.z==0.
        && d2.is_finite() && d3>d2 && ahead_at_d3>0.
        && centre_y<pose.translation.y+1.5
        && authored_box.mins.y>probe_box.maxs.y
        && authored_box.mins.y<chassis_world_box.maxs.y
        && authored_box.maxs.y>chassis_world_box.mins.y;
    report["preflight"]=serde_json::json!({
        "pass":preflight,"owner":owner.to_bits(),"position":pose.translation.to_array(),
        "q":pose.rotation.to_array(),"up":up.to_array(),"pitch_roll_not_assumed_flat":true,
        "probe_world_min":probe_box.mins.to_array(),"probe_world_max":probe_box.maxs.to_array(),
        "probe_top_relative_to_root":probe_box.maxs.y-pose.translation.y,
        "chassis_world_min":chassis_world_box.mins.to_array(),"chassis_world_max":chassis_world_box.maxs.to_array(),
        "velocity":velocity.to_array(),"forward":forward.to_array(),"normal_speed":speed,
        "fixed_dt":dt,"substeps":substeps,"gravity":gravity.to_array(),
        "part_index":4,"part_size":spec.size.to_array(),"part_mass":mass,
        "linear_damping":linear_damping,"angular_damping":angular_damping,
        "requested_part_q":requested_part_q.to_array(),"SDK_part_q":physical_part_q.to_array(),
        "part_local_shape":format!("{:?}",part_shape.raw.shape_type()),
        "forearm_world_bounds_at_authoring":{"min":authored_box.mins.to_array(),"max":authored_box.maxs.to_array()},
        "predicted_D2":d2,"predicted_D3":d3,"prediction_limit":"source gravity/damping semiimplicit estimate, actual solver timing notasserted identical",
        "derived_bottom_delta":delta,"combined_forward_extents":combined_extent,
        "normal_fixed_travel":travel,"gap":gap,"ahead_at_D3_predicted":ahead_at_d3,
        "centre_cutoff":pose.translation.y+1.5,"authored_position":point.to_array(),
        "W_held":app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyW),
    });
    report["status"]=serde_json::json!("preflight_recorded_before_single_authored_target");
    persist(&report);
    assert!(preflight,"predeclared forearm premises fail; STOP no alternative geometry");
    let foreign=app.world_mut().spawn_empty().id();
    let hard_pose = Transform::from_translation((point+forward*0.5).with_y(pose.translation.y+1.5)).with_rotation(heading);
    let hard=app.world_mut().spawn((RigidBody::Fixed,Collider::cuboid(4.,3.,0.1),hard_pose)).id();
    report["hard"]=serde_json::json!({"entity":hard.to_bits(),"kind":"wall","position":hard_pose.translation.to_array(),"q":hard_pose.rotation.to_array(),"initial_setup_only":true});
    let target=app.world_mut().spawn((
        crate::biomechanics::Segment{part:4},OwnedBody{owner:foreign,kind:BodyKind::Ragdoll},
        Transform::from_translation(point).with_rotation(requested_part_q),
        RigidBody::Dynamic,part_shape,ColliderMassProperties::Mass(mass),Velocity::zero(),
        Damping{linear_damping,angular_damping},Sleeping::default(),Friction::coefficient(0.8),
        Restitution::coefficient(0.02),ReadMassProperties::default(),crate::game::Debris(f32::INFINITY),
        ActiveEvents::COLLISION_EVENTS|ActiveEvents::CONTACT_FORCE_EVENTS,
    )).id();
    app.world_mut().entity_mut(target).insert((
        bevy_rapier3d::prelude::SoftCcd{prediction:0.35,compatibility:bevy_rapier3d::prelude::CcdCompatibility::CertifiedBufferSeparation},
        ContactForceEventThreshold(100.),
        crate::recovery::CrashEnvelope::new(Vec3::ZERO,point,requested_part_q,forward),
    ));
    report["target"]=serde_json::json!(target.to_bits());persist(&report);
    let mut collisions=MessageCursor::<CollisionEvent>::default();
    let mut swept=MessageCursor::<crate::recovery::SweptContact>::default();
    let mut audio=MessageCursor::<crate::sound::AudioCue>::default();
    let tick0=app.world().resource::<crate::runtime::SimulationClock>().ticks;
    let mut rows=Vec::new();let mut hopped=false;let mut peak=pose.translation.y;
    let mut hard_starts=0usize;let mut hard_swept=0usize;let mut enabled_checks=0usize;let mut starts=0usize;let mut swept_count=0usize;let mut runovers=0usize;
    for index in 0..24 {
        let before=app.world().get::<Rider>(owner).unwrap().motion_velocity;
        app.update();
        let tick=app.world().resource::<crate::runtime::SimulationClock>().ticks;
        let mut natural=Vec::new();
        for event in collisions.read(app.world().resource::<Messages<CollisionEvent>>()) {
            if let CollisionEvent::Started(a,b,_) = event
                && ((*a==owner&&*b==hard)||(*a==hard&&*b==owner)) {
                    hard_starts+=1;natural.push(serde_json::json!({"kind":"HARD_CollisionStarted","a":a.to_bits(),"b":b.to_bits()}));
                }
            if let CollisionEvent::Started(a,b,_) = event
                && ((*a==owner&&*b==target)||(*a==target&&*b==owner))
            {starts+=1;natural.push(serde_json::json!({"kind":"CollisionStarted","a":a.to_bits(),"b":b.to_bits()}));}
        }
        for event in swept.read(app.world().resource::<Messages<crate::recovery::SweptContact>>()) {
            if (event.0==owner&&event.1==hard)||(event.0==hard&&event.1==owner) {
                hard_swept+=1;natural.push(serde_json::json!({"kind":"HARD_SweptContact","a":event.0.to_bits(),"b":event.1.to_bits()}));
            }
            if (event.0==owner&&event.1==target)||(event.0==target&&event.1==owner)
            {swept_count+=1;natural.push(serde_json::json!({"kind":"SweptContact","a":event.0.to_bits(),"b":event.1.to_bits()}));}
        }
        for event in audio.read(app.world().resource::<Messages<crate::sound::AudioCue>>()) {
            if matches!(event.kind,crate::sound::Cue::Runover) {
                runovers+=1;natural.push(serde_json::json!({"kind":"RunoverCue","position":event.position.to_array()}));
            }
        }
        let backend=app.world_mut().run_system_once(move |ctx:ReadRapierContext| {
            let ctx=ctx.single().unwrap();
            [owner,target].map(|e| {
                ctx.rigidbody_set.entity2body().get(&e).and_then(|h|ctx.rigidbody_set.bodies.get(*h)).map(|body| {
                    let pose=body.position();
                    serde_json::json!({"entity":e.to_bits(),"position":pose.translation.to_array(),"q":pose.rotation.to_array(),"linear":body.linvel().to_array(),"angular":body.angvel().to_array(),"mass":body.mass()})
                })
            })
        }).unwrap();
        let hard_check=app.world_mut().run_system_once(move |ctx:ReadRapierContext,shapes:Query<&Collider>,disabled:Query<(),Or<(With<ColliderDisabled>,With<RigidBodyDisabled>)>>| {
            let ctx=ctx.single().unwrap();
            let body=ctx.rigidbody_set.entity2body().get(&owner).and_then(|h|ctx.rigidbody_set.bodies.get(*h));
            let enabled=body.is_some_and(|b|b.is_enabled())&&!disabled.contains(owner);
            let mut overlaps=false;
            if enabled {
                let body=body.unwrap();
                let only_hard=|e,_:&bevy_rapier3d::rapier::geometry::Collider|e==hard;
                ctx.intersect_shape(body.position().translation,body.position().rotation,shapes.get(owner).unwrap().raw.as_ref(),QueryFilter::default().exclude_rigid_body(owner).exclude_sensors().predicate(&only_hard),|_,_|{overlaps=true;false;});
            }
            (enabled,overlaps)
        }).unwrap();
        if hard_check.0 {enabled_checks+=1;}
        let r=app.world().get::<Rider>(owner).unwrap();
        let t=*app.world().get::<Transform>(owner).unwrap();
        let part=*app.world().get::<Transform>(target).unwrap();
        let recovery=app.world().get::<Recovery>(owner).unwrap().stage;
        peak=peak.max(t.translation.y);
        let first_hop=r.hop_velocity>0.&&!hopped;
        let momentum_ok=!first_hop||r.motion_velocity.dot(forward)>=before.dot(forward)-0.3;
        if first_hop {hopped=true;}
        let valid=tick==tick0+index+1&&!hard_check.1;
        let part_bounds=app.world().get::<Collider>(target).unwrap().raw.compute_aabb(&zero(part.translation,part.rotation));
        let row=serde_json::json!({"index":index,"tick":tick,"valid":valid,
            "owner_position":t.translation.to_array(),"owner_q":t.rotation.to_array(),
            "part_position":part.translation.to_array(),"part_q":part.rotation.to_array(),
            "part_bottom":part_bounds.mins.y,"part_ahead":(part.translation-t.translation).dot(forward),
            "health":r.health,"hop_velocity":r.hop_velocity,"hop_height":r.hop_height,
            "motion":r.motion_velocity.to_array(),"first_hop":first_hop,"momentum_ok":momentum_ok,
            "backend":backend,"hard_enabled_body_check":hard_check,"fixture_diagnostic_queries":usize::from(hard_check.0),"natural_events":natural,"recovery":format!("{recovery:?}")});
        rows.push(row);
        if !valid {
            report["rows"]=serde_json::json!(rows);report["status"]=serde_json::json!("FAIL_actual_ordinary_case_guard");persist(&report);
            panic!("targeted forearm ordinary guard failed at{index}; no retry");
        }
    }
    let after=app.world().get::<Transform>(owner).unwrap().translation;
    let part_after=app.world().get::<Transform>(target).unwrap().translation;
    let passed=enabled_checks>0&&(hard_starts+hard_swept)>0;
    report["rows"]=serde_json::json!(rows);
    report["outcome"]=serde_json::json!({"passed":passed,"hopped":hopped,"peak_delta":peak-pose.translation.y,
        "past_target":(after-point).dot(forward),"part_displacement":(part_after-point).dot(forward),
        "hard_collision_starts":hard_starts,"hard_swept_contacts":hard_swept,"enabled_body_checks":enabled_checks,"collision_starts":starts,"swept_contacts":swept_count,"runover_cues":runovers,
        "pair_filter_limit":"ReleaseHooksrejectssolver/CCD; acceptedmarginreactionmayemitnocollisionevent"});
    report["status"]=serde_json::json!(if passed{"PASS_soft_hard_enabled_body_safety_ack_still_outer_checked"}else{"FAIL_hard_response_missing"});
    persist(&report);
    assert!(passed,"targeted forearm reaction/progress failed; retain source and no geometry retry");
}

#[test]
fn surf08_soft_deferral_preserves_hard_ceiling_safety() {
    use crate::recovery::{BodyKind, OwnedBody};
    use bevy::ecs::{message::{MessageCursor,Messages},system::RunSystemOnce};
    let output=std::path::PathBuf::from(std::env::var_os("ROADDASH_SURF03_STAGE_A_OUT").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let file=output.join("targeted-forearm.json");assert!(!file.exists());
    let mut report=serde_json::json!({"scope":"ONE new synthetic production-shaped passive part, notfullrig/native/historicalreplay","status":"preparing","post_setup_rider_part_mutations":"ordinary heldW only; no Y/force/hop/speed/bodykind writes","rows":[]});
    let persist=|value:&serde_json::Value|std::fs::write(&file,serde_json::to_vec_pretty(value).unwrap()).unwrap();
    persist(&report);
    let mut app=app(1,60);
    app.insert_resource(VehiclePhysicsAdapter::Assisted);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyW);
    for _ in 0..120 {app.update();}
    let owner={let w=app.world_mut();w.query_filtered::<Entity,With<Rider>>().single(w).unwrap()};
    let pose=*app.world().get::<Transform>(owner).unwrap();
    let rider=app.world().get::<Rider>(owner).unwrap();
    let initial_health=rider.health;
    let velocity=app.world().get::<Velocity>(owner).map_or(rider.motion_velocity,|v|v.linear);
    let forward=velocity.with_y(0.).normalize_or_zero();
    let speed=velocity.dot(forward);
    let before_riding=app.world().get::<Recovery>(owner).unwrap().stage==RecoveryStage::Riding;
    let before_hop=(rider.hop_height,rider.hop_velocity);
    let chassis=app.world().get::<Collider>(owner).unwrap().clone();
    let (dt,substeps)=match *app.world().resource::<TimestepMode>() {
        TimestepMode::Fixed{dt,substeps}=>(dt,substeps),_=>panic!("actual fixed timestep required")
    };
    let gravity={let w=app.world_mut();w.query::<&RapierConfiguration>().single(w).unwrap().gravity};
    let (mass,linear_damping,angular_damping)={
        let settings=app.world().resource::<crate::biomechanics::Settings>();
        (settings.config.masses[4],settings.config.linear_damping,settings.config.angular_damping)
    };
    let spec=crate::biomechanics::specs()[4];
    let part_shape=crate::biomechanics::shape(spec);
    let heading=Quat::from_rotation_arc(Vec3::Z,forward);
    let requested_part_q=heading*Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let physical_part_q=GlobalTransform::from(Transform::from_rotation(requested_part_q)).compute_transform().rotation;
    let zero=bevy_rapier3d::rapier::math::Pose::from_parts;
    let part_world_box=part_shape.raw.compute_aabb(&zero(Vec3::ZERO,physical_part_q));
    let chassis_world_box=chassis.raw.compute_aabb(&zero(pose.translation,pose.rotation));
    let chassis_heading_box=chassis.raw.compute_aabb(&zero(Vec3::ZERO,heading.inverse()*pose.rotation));
    let part_heading_box=part_shape.raw.compute_aabb(&zero(Vec3::ZERO,heading.inverse()*physical_part_q));
    let probe=Collider::cuboid(0.63,0.65,1.37);
    let probe_box=probe.raw.compute_aabb(&zero(pose.translation+Vec3::Y*0.65,pose.rotation));
    let h=dt/substeps as f32;
    let mut vertical_velocity=0f32;
    let mut fall=0f32;
    let mut d2=None;let mut d3=None;
    // Source-pinned freefall authoring prediction, NOT an admission oracle.
    // Actual observed timing/reaction below remains decisive.
    for n in 1..=substeps*3 {
        vertical_velocity+=gravity.y*h;
        fall-=vertical_velocity*h;
        vertical_velocity*=1./(1.+h*linear_damping);
        if n==substeps*2 {d2=Some(fall);}
        if n==substeps*3 {d3=Some(fall);}
    }
    let d2=d2.unwrap();let d3=d3.unwrap();
    let delta=(d2+d3)*0.5;
    let bottom=probe_box.maxs.y+delta;
    let centre_y=bottom-part_world_box.mins.y;
    let combined_extent=chassis_heading_box.maxs.z-part_heading_box.mins.z;
    let travel=speed*dt;
    let gap=combined_extent+1.5*travel;
    let ahead_at_d3=combined_extent-1.5*travel;
    let point=(pose.translation+forward*gap).with_y(centre_y);
    let authored_box=part_shape.raw.compute_aabb(&zero(point,physical_part_q));
    let up=pose.rotation*Vec3::Y;
    let preflight=before_riding && before_hop==(0.,0.) && initial_health==100.
        && speed.is_finite() && speed>0.75 && dt>0. && substeps>0
        && gravity.x==0. && gravity.y<0. && gravity.z==0.
        && d2.is_finite() && d3>d2 && ahead_at_d3>0.
        && centre_y<pose.translation.y+1.5
        && authored_box.mins.y>probe_box.maxs.y
        && authored_box.mins.y<chassis_world_box.maxs.y
        && authored_box.maxs.y>chassis_world_box.mins.y;
    report["preflight"]=serde_json::json!({
        "pass":preflight,"owner":owner.to_bits(),"position":pose.translation.to_array(),
        "q":pose.rotation.to_array(),"up":up.to_array(),"pitch_roll_not_assumed_flat":true,
        "probe_world_min":probe_box.mins.to_array(),"probe_world_max":probe_box.maxs.to_array(),
        "probe_top_relative_to_root":probe_box.maxs.y-pose.translation.y,
        "chassis_world_min":chassis_world_box.mins.to_array(),"chassis_world_max":chassis_world_box.maxs.to_array(),
        "velocity":velocity.to_array(),"forward":forward.to_array(),"normal_speed":speed,
        "fixed_dt":dt,"substeps":substeps,"gravity":gravity.to_array(),
        "part_index":4,"part_size":spec.size.to_array(),"part_mass":mass,
        "linear_damping":linear_damping,"angular_damping":angular_damping,
        "requested_part_q":requested_part_q.to_array(),"SDK_part_q":physical_part_q.to_array(),
        "part_local_shape":format!("{:?}",part_shape.raw.shape_type()),
        "forearm_world_bounds_at_authoring":{"min":authored_box.mins.to_array(),"max":authored_box.maxs.to_array()},
        "predicted_D2":d2,"predicted_D3":d3,"prediction_limit":"source gravity/damping semiimplicit estimate, actual solver timing notasserted identical",
        "derived_bottom_delta":delta,"combined_forward_extents":combined_extent,
        "normal_fixed_travel":travel,"gap":gap,"ahead_at_D3_predicted":ahead_at_d3,
        "centre_cutoff":pose.translation.y+1.5,"authored_position":point.to_array(),
        "W_held":app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyW),
    });
    report["status"]=serde_json::json!("preflight_recorded_before_single_authored_target");
    persist(&report);
    assert!(preflight,"predeclared forearm premises fail; STOP no alternative geometry");
    let foreign=app.world_mut().spawn_empty().id();
    let hard_pose = Transform::from_translation((pose.translation+forward*2.5).with_y(chassis_world_box.maxs.y+0.2+0.1)).with_rotation(heading);
    let hard=app.world_mut().spawn((RigidBody::Fixed,Collider::cuboid(4.,0.1,6.),hard_pose)).id();
    report["hard"]=serde_json::json!({"entity":hard.to_bits(),"kind":"ceiling","position":hard_pose.translation.to_array(),"q":hard_pose.rotation.to_array(),"initial_setup_only":true});
    let target=app.world_mut().spawn((
        crate::biomechanics::Segment{part:4},OwnedBody{owner:foreign,kind:BodyKind::Ragdoll},
        Transform::from_translation(point).with_rotation(requested_part_q),
        RigidBody::Dynamic,part_shape,ColliderMassProperties::Mass(mass),Velocity::zero(),
        Damping{linear_damping,angular_damping},Sleeping::default(),Friction::coefficient(0.8),
        Restitution::coefficient(0.02),ReadMassProperties::default(),crate::game::Debris(f32::INFINITY),
        ActiveEvents::COLLISION_EVENTS|ActiveEvents::CONTACT_FORCE_EVENTS,
    )).id();
    app.world_mut().entity_mut(target).insert((
        bevy_rapier3d::prelude::SoftCcd{prediction:0.35,compatibility:bevy_rapier3d::prelude::CcdCompatibility::CertifiedBufferSeparation},
        ContactForceEventThreshold(100.),
        crate::recovery::CrashEnvelope::new(Vec3::ZERO,point,requested_part_q,forward),
    ));
    report["target"]=serde_json::json!(target.to_bits());persist(&report);
    let mut collisions=MessageCursor::<CollisionEvent>::default();
    let mut swept=MessageCursor::<crate::recovery::SweptContact>::default();
    let mut audio=MessageCursor::<crate::sound::AudioCue>::default();
    let tick0=app.world().resource::<crate::runtime::SimulationClock>().ticks;
    let mut rows=Vec::new();let mut hopped=false;let mut peak=pose.translation.y;
    let mut hard_starts=0usize;let mut hard_swept=0usize;let mut enabled_checks=0usize;let mut starts=0usize;let mut swept_count=0usize;let mut runovers=0usize;
    for index in 0..24 {
        let before=app.world().get::<Rider>(owner).unwrap().motion_velocity;
        app.update();
        let tick=app.world().resource::<crate::runtime::SimulationClock>().ticks;
        let mut natural=Vec::new();
        for event in collisions.read(app.world().resource::<Messages<CollisionEvent>>()) {
            if let CollisionEvent::Started(a,b,_) = event
                && ((*a==owner&&*b==hard)||(*a==hard&&*b==owner)) {
                    hard_starts+=1;natural.push(serde_json::json!({"kind":"HARD_CollisionStarted","a":a.to_bits(),"b":b.to_bits()}));
                }
            if let CollisionEvent::Started(a,b,_) = event
                && ((*a==owner&&*b==target)||(*a==target&&*b==owner))
            {starts+=1;natural.push(serde_json::json!({"kind":"CollisionStarted","a":a.to_bits(),"b":b.to_bits()}));}
        }
        for event in swept.read(app.world().resource::<Messages<crate::recovery::SweptContact>>()) {
            if (event.0==owner&&event.1==hard)||(event.0==hard&&event.1==owner) {
                hard_swept+=1;natural.push(serde_json::json!({"kind":"HARD_SweptContact","a":event.0.to_bits(),"b":event.1.to_bits()}));
            }
            if (event.0==owner&&event.1==target)||(event.0==target&&event.1==owner)
            {swept_count+=1;natural.push(serde_json::json!({"kind":"SweptContact","a":event.0.to_bits(),"b":event.1.to_bits()}));}
        }
        for event in audio.read(app.world().resource::<Messages<crate::sound::AudioCue>>()) {
            if matches!(event.kind,crate::sound::Cue::Runover) {
                runovers+=1;natural.push(serde_json::json!({"kind":"RunoverCue","position":event.position.to_array()}));
            }
        }
        let backend=app.world_mut().run_system_once(move |ctx:ReadRapierContext| {
            let ctx=ctx.single().unwrap();
            [owner,target].map(|e| {
                ctx.rigidbody_set.entity2body().get(&e).and_then(|h|ctx.rigidbody_set.bodies.get(*h)).map(|body| {
                    let pose=body.position();
                    serde_json::json!({"entity":e.to_bits(),"position":pose.translation.to_array(),"q":pose.rotation.to_array(),"linear":body.linvel().to_array(),"angular":body.angvel().to_array(),"mass":body.mass()})
                })
            })
        }).unwrap();
        let hard_check=app.world_mut().run_system_once(move |ctx:ReadRapierContext,shapes:Query<&Collider>,disabled:Query<(),Or<(With<ColliderDisabled>,With<RigidBodyDisabled>)>>| {
            let ctx=ctx.single().unwrap();
            let body=ctx.rigidbody_set.entity2body().get(&owner).and_then(|h|ctx.rigidbody_set.bodies.get(*h));
            let enabled=body.is_some_and(|b|b.is_enabled())&&!disabled.contains(owner);
            let mut overlaps=false;
            if enabled {
                let body=body.unwrap();
                let only_hard=|e,_:&bevy_rapier3d::rapier::geometry::Collider|e==hard;
                ctx.intersect_shape(body.position().translation,body.position().rotation,shapes.get(owner).unwrap().raw.as_ref(),QueryFilter::default().exclude_rigid_body(owner).exclude_sensors().predicate(&only_hard),|_,_|{overlaps=true;false;});
            }
            (enabled,overlaps)
        }).unwrap();
        if hard_check.0 {enabled_checks+=1;}
        let r=app.world().get::<Rider>(owner).unwrap();
        let t=*app.world().get::<Transform>(owner).unwrap();
        let part=*app.world().get::<Transform>(target).unwrap();
        let recovery=app.world().get::<Recovery>(owner).unwrap().stage;
        peak=peak.max(t.translation.y);
        let first_hop=r.hop_velocity>0.&&!hopped;
        let momentum_ok=!first_hop||r.motion_velocity.dot(forward)>=before.dot(forward)-0.3;
        if first_hop {hopped=true;}
        let valid=tick==tick0+index+1&&!hard_check.1;
        let part_bounds=app.world().get::<Collider>(target).unwrap().raw.compute_aabb(&zero(part.translation,part.rotation));
        let row=serde_json::json!({"index":index,"tick":tick,"valid":valid,
            "owner_position":t.translation.to_array(),"owner_q":t.rotation.to_array(),
            "part_position":part.translation.to_array(),"part_q":part.rotation.to_array(),
            "part_bottom":part_bounds.mins.y,"part_ahead":(part.translation-t.translation).dot(forward),
            "health":r.health,"hop_velocity":r.hop_velocity,"hop_height":r.hop_height,
            "motion":r.motion_velocity.to_array(),"first_hop":first_hop,"momentum_ok":momentum_ok,
            "backend":backend,"hard_enabled_body_check":hard_check,"fixture_diagnostic_queries":usize::from(hard_check.0),"natural_events":natural,"recovery":format!("{recovery:?}")});
        rows.push(row);
        if !valid {
            report["rows"]=serde_json::json!(rows);report["status"]=serde_json::json!("FAIL_actual_ordinary_case_guard");persist(&report);
            panic!("targeted forearm ordinary guard failed at{index}; no retry");
        }
    }
    let after=app.world().get::<Transform>(owner).unwrap().translation;
    let part_after=app.world().get::<Transform>(target).unwrap().translation;
    let passed=enabled_checks>0&&(hard_starts+hard_swept)>0;
    report["rows"]=serde_json::json!(rows);
    report["outcome"]=serde_json::json!({"passed":passed,"hopped":hopped,"peak_delta":peak-pose.translation.y,
        "past_target":(after-point).dot(forward),"part_displacement":(part_after-point).dot(forward),
        "hard_collision_starts":hard_starts,"hard_swept_contacts":hard_swept,"enabled_body_checks":enabled_checks,"collision_starts":starts,"swept_contacts":swept_count,"runover_cues":runovers,
        "pair_filter_limit":"ReleaseHooksrejectssolver/CCD; acceptedmarginreactionmayemitnocollisionevent"});
    report["status"]=serde_json::json!(if passed{"PASS_soft_hard_enabled_body_safety_ack_still_outer_checked"}else{"FAIL_hard_response_missing"});
    persist(&report);
    assert!(passed,"targeted forearm reaction/progress failed; retain source and no geometry retry");
}
