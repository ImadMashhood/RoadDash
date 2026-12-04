// PRIVATE production-planner physical regression overlay, not installed or run.
use crate::{
    game::{Phase, Race, Rider},
    recovery::{Recovery, RecoveryStage},
    vehicle::BikeState,
};
use bevy::{ecs::system::RunSystemOnce, prelude::*};
use bevy_rapier3d::prelude::*;
use serde_json::{Value, json};
#[derive(Resource)]
struct Study {
    owner: Entity,
    setup: Value,
    goal_station: f32,
    last_position: Vec3,
    last_forward: Vec3,
    travelled: f32,
    rows: Vec<Value>,
    contact_seen: bool,
    overlap_seen: bool,
    finite: bool,
    healthy: bool,
    all_both_grounded: bool,
    bounded: bool,
    reached: bool,
    driver_contract: bool,
}
fn observe(
    mut study: ResMut<Study>,
    read: ReadRapierContext,
    riders: Query<(
        &Rider,
        &Recovery,
        &Transform,
        &Velocity,
        &BikeState,
        &Collider,
    )>,
    ground: Query<(), With<crate::world::Ground>>,
    names: Query<&Name>,
    time: Res<Time<Fixed>>,
) {
    let Ok((rider, recovery, pose, velocity, bike, shape)) = riders.get(study.owner) else {
        study.finite = false;
        return;
    };
    let Ok(ctx) = read.single() else {
        study.finite = false;
        return;
    };
    let mut contacts = Vec::new();
    for pair in ctx.contact_pairs_with(study.owner) {
        if !pair.has_any_active_contact() {
            continue;
        }
        let other = if pair.collider1() == Some(study.owner) {
            pair.collider2()
        } else {
            pair.collider1()
        };
        if let Some(other) = other.filter(|e| !ground.contains(*e)) {
            let backend = ctx.colliders.entity2collider().get(&other)
                .and_then(|handle|ctx.colliders.colliders.get(*handle))
                .map(|c|json!({"translation":c.translation().to_array(),"rotation":c.rotation().to_array(),"shape_type":format!("{:?}",c.shape().shape_type())}));
            contacts.push(json!({"entity":other.to_bits(),"name":names.get(other).map(Name::as_str).ok(),"backend":backend,
                "manifolds":pair.manifolds().map(|m|json!({"normal":m.normal().to_array(),"solver":m.solver_contacts().map(|p|json!({"point":p.point().to_array(),"distance":p.dist()})).collect::<Vec<_>>()})).collect::<Vec<_>>() }));
        }
    }
    let mut overlaps = Vec::new();
    let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| e != study.owner;
    ctx.intersect_shape(pose.translation,pose.rotation,shape.raw.as_ref(),QueryFilter::default().exclude_rigid_body(study.owner).exclude_sensors().predicate(&predicate),|e,_|{
        overlaps.push(json!({"entity":e.to_bits(),"name":names.get(e).map(Name::as_str).ok(),"ground":ground.contains(e)}));true
    });
    let displacement = (pose.translation - study.last_position).with_y(0.);
    study.travelled += displacement.dot(study.last_forward).max(0.);
    study.last_position = pose.translation;
    study.last_forward = (pose.rotation * Vec3::Z).with_y(0.).normalize_or_zero();
    study.contact_seen |= !contacts.is_empty();
    study.overlap_seen |= !overlaps.is_empty();
    study.finite &= pose.translation.is_finite()
        && pose.rotation.is_finite()
        && velocity.linear.is_finite()
        && velocity.angular.is_finite();
    study.healthy &= rider.health == 100.
        && rider.wasted.is_none()
        && recovery.stage == RecoveryStage::Riding
        && recovery.rescues == 0;
    study.all_both_grounded &= bike.grounded.iter().all(|v| *v);
    study.bounded &= rider.progress <= study.goal_station + rider.speed * time.delta_secs();
    study.reached |= rider.progress >= study.goal_station;
    study.driver_contract &= !rider.ai_drive.reversing() && !rider.ai_escape.reverse;
    if study.rows.len() < 900 {
        let tick = study.rows.len();
        let travelled = study.travelled;
        study.rows.push(json!({"tick_since_setup":tick,"fixed_elapsed":time.elapsed_secs_f64(),"position":pose.translation.to_array(),"rotation":pose.rotation.to_array(),
            "velocity":velocity.linear.to_array(),"angular_velocity":velocity.angular.to_array(),"actual_collider_kind":format!("{:?}",shape.raw.shape_type()),
            "station":rider.progress,"lane":rider.lane,"speed":rider.speed,"health":rider.health,"stage":format!("{:?}",recovery.stage),"rescues":recovery.rescues,
            "both_wheels":bike.grounded,"suspension":bike.suspension,"intent":format!("{:?}",rider.drive_intent),"heading":rider.ai_escape.heading,
            "forward_travelled_m":travelled,"contacts":contacts,"actual_shape_overlaps":overlaps,"unexpected_reverse":rider.ai_drive.reversing(),"oriented_memory":format!("{:?}",rider.ai_escape.oriented),"integration_parameters":format!("{:?}",ctx.simulation.integration_parameters)}));
    }
}
fn vector(v: &Value) -> Vec3 {
    Vec3::new(
        v[0].as_f64().unwrap() as f32,
        v[1].as_f64().unwrap() as f32,
        v[2].as_f64().unwrap() as f32,
    )
}
fn rotation(v: &Value) -> Quat {
    Quat::from_xyzw(
        v[0].as_f64().unwrap() as f32,
        v[1].as_f64().unwrap() as f32,
        v[2].as_f64().unwrap() as f32,
        v[3].as_f64().unwrap() as f32,
    )
}
fn query_snapshot(app: &mut App, candidate: Transform) -> Value {
    app.world_mut().run_system_once(move |read:ReadRapierContext,
        ground:Query<(),With<crate::world::Ground>>, names:Query<&Name>,
        configs:Query<&RapierConfiguration>,race:Res<Race>,clock:Res<crate::runtime::SimulationClock>,fixed:Res<Time<Fixed>>| {
        let configurations:Vec<_>=configs.iter().map(|c|c.physics_pipeline_active).collect();
        let Ok(ctx)=read.single()else{return json!({"context_missing":true,"configurations_active":configurations});};
        let support=|e,_:&bevy_rapier3d::rapier::geometry::Collider|ground.contains(e);
        let wheel_rays:Vec<_>=[-0.78,0.78].into_iter().map(|z|{
            let origin=candidate.translation+candidate.rotation*Vec3::new(0.,0.9,z);
            ctx.cast_ray_and_get_normal(origin,Vec3::NEG_Y,1.35,true,
                QueryFilter::default().exclude_sensors().predicate(&support))
                .map(|(e,h)|json!({"entity":e.to_bits(),"name":names.get(e).map(Name::as_str).ok(),"origin":origin.to_array(),"toi":h.time_of_impact,"normal":h.normal.to_array(),
                    "accepted_original_vehicle_normal":(candidate.rotation*Vec3::Y).dot(h.normal)>=0.2}))
        }).collect();
        let registered_ground=ctx.colliders.entity2collider().keys().filter(|e|ground.contains(**e)).count();
        json!({"fixed_tick":clock.ticks,"fixed_elapsed":fixed.elapsed_secs_f64(),"race_elapsed":race.elapsed,"phase":format!("{:?}",race.phase),
            "configurations_active":configurations,"ecs_ground_count":ground.iter().count(),"registered_ground_handles":registered_ground,
            "registered_collider_handles":ctx.colliders.entity2collider().len(),"wheel_rays":wheel_rays,
            "scope":"same original wheel ray dimensions/filter before ego creation; observation only"})
    }).unwrap()
}

fn prepare(captured: &Value, owned: bool) -> App {
    let mut app = crate::game::tests::simulation();
    // Explicitly remove initial synthetic fixture ground and player0. Never
    // inherit its650mflat plane under the actual Hills resident geometry.
    let initial: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, Or<(With<Rider>, With<Collider>)>>()
        .iter(app.world())
        .collect();
    for e in initial {
        app.world_mut().despawn(e);
    }
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    app.insert_resource(crate::track::Track::hills().unwrap());
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
    app.world_mut().resource_mut::<crate::world::Art>().props = Some(crate::props::PropArt {
        catalog: rr_content::props::Catalog::from_json(crate::props::JSON).unwrap(),
        server: None,
    });
    app.world_mut()
        .run_system_once(
            |mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>,
             track: Res<crate::track::Track>,
             art: Res<crate::world::Art>| {
                crate::world_gen::hills::spawn(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &art,
                    &track,
                    None,
                );
                crate::world_gen::hills::city_slice::spawn(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    None,
                    None,
                    None,
                    None,
                    &art,
                    &track,
                );
            },
        )
        .unwrap();
    let wall = Transform::from_translation(vector(&captured["setup"]["obstruction"]["position"]));
    app.world_mut().spawn((
        Collider::ball(0.9),
        wall,
        Name::new("Original verge old-goal obstruction"),
    ));
    let sample = &captured["sample"];
    let position = vector(&sample["backend_position"]);
    let q = rotation(&sample["backend_rotation"]);
    let velocity = vector(&sample["backend_velocity"]);
    let angular = vector(&sample["backend_angular_velocity"]);
    let candidate = Transform::from_translation(position).with_rotation(q);
    crate::verification::query_warmup::install(&mut app);
    assert!(!crate::verification::query_warmup::ready(app.world_mut()).unwrap());
    app.update();
    let warmup_ready = crate::verification::query_warmup::ready(app.world_mut()).unwrap();
    let support = query_snapshot(&mut app, candidate);
    let output =
        std::path::PathBuf::from(std::env::var_os("ROADDASH_DIRECTION_PHYSICAL_OUT").unwrap());
    std::fs::write(
        output.with_extension(if owned {
            "owned-warmup.json"
        } else {
            "unowned-warmup.json"
        }),
        serde_json::to_vec_pretty(&json!({"ready":warmup_ready,"observations":support})).unwrap(),
    )
    .unwrap();
    assert!(warmup_ready);
    assert!(
        support["wheel_rays"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["accepted_original_vehicle_normal"] == true)
    );
    let mut rider = Rider::new(4);
    rider.route = 0;
    rider.progress = sample["progress"].as_f64().unwrap() as f32;
    rider.lane = sample["lane"].as_f64().unwrap() as f32;
    rider.speed = sample["speed"].as_f64().unwrap() as f32;
    rider.motion_velocity = velocity;
    rider.motion_angular_velocity = angular;
    let goal = [
        captured["goal"][0].as_f64().unwrap() as f32,
        captured["goal"][1].as_f64().unwrap() as f32,
    ];
    let goal_station = app
        .world()
        .resource::<crate::track::Track>()
        .project_route(0, Vec3::new(goal[0], position.y, goal[1]), rider.progress)
        .0;
    let owner = app
        .world_mut()
        .spawn((
            rider,
            Recovery::default(),
            candidate,
            Visibility::Visible,
            crate::recovery::bike_body(),
        ))
        .id();
    app.world_mut()
        .run_system_once(crate::vehicle::attach)
        .unwrap();
    {
        let mut state = app.world_mut().get_mut::<BikeState>(owner).unwrap();
        state.position = position;
        state.velocity = velocity;
        state.impact_velocity = velocity;
        state.yaw = (q * Vec3::Z).x.atan2((q * Vec3::Z).z);
        state.yaw_rate = angular.y;
        state.was_riding = true;
        state.grounded = [
            sample["grounded"][0].as_bool().unwrap(),
            sample["grounded"][1].as_bool().unwrap(),
        ];
        state.suspension = [
            sample["suspension"][0].as_f64().unwrap() as f32,
            sample["suspension"][1].as_f64().unwrap() as f32,
        ];
    }
    *app.world_mut().get_mut::<Velocity>(owner).unwrap() = Velocity {
        linear: velocity,
        angular,
    };
    let actual = app.world().get::<Collider>(owner).unwrap().clone();
    let initial_queries=app.world_mut().run_system_once(move |read:ReadRapierContext,
        ground:Query<(),With<crate::world::Ground>>,track:Res<crate::track::Track>| {
        let ctx=read.single().unwrap();let mut overlaps=0usize;
        ctx.intersect_shape(position,q,actual.raw.as_ref(),QueryFilter::default().exclude_rigid_body(owner).exclude_sensors(),|_,_|{overlaps+=1;true});
        let from=Vec3::new(position.x,track.terrain_height(position.x,position.z)+0.85,position.z);
        let direction=(Vec2::from_array(goal)-position.xz()).normalize();
        let target=position.xz()+direction*3.;
        let to=Vec3::new(target.x,track.terrain_height(target.x,target.y)+0.85,target.y);
        let delta=to-from;
        let predicate=|e,_:&bevy_rapier3d::rapier::geometry::Collider|!ground.contains(e);
        let hit=ctx.cast_shape(from,Quat::IDENTITY,delta.normalize_or_zero(),Collider::ball(1.1).raw.as_ref(),
            ShapeCastOptions{max_time_of_impact:delta.length(),stop_at_penetration:false,..default()},
            QueryFilter::default().exclude_rigid_body(owner).predicate(&predicate));
        json!({"initial_actual_shape_overlaps":overlaps,"original_proxy_clear":hit.is_none(),"original_proxy_hit":format!("{hit:?}")})
    }).unwrap();
    let setup = json!({"warmup_ready":warmup_ready,"support":support,"queries":initial_queries,
        "captured_body_pose_and_velocities":sample,"captured_memory":captured["memory"],"initial_owned_departure":owned,
        "one_initial_state_only":true,"production_planner_and_vehicle_after_setup":true,"world_scope":"actual Hills/city factory geometry, not original native full roster/solver replay"});
    std::fs::write(
        output.with_extension(if owned {
            "owned-setup.json"
        } else {
            "unowned-setup.json"
        }),
        serde_json::to_vec_pretty(&setup).unwrap(),
    )
    .unwrap();
    assert_eq!(initial_queries["initial_actual_shape_overlaps"], 0);
    assert_eq!(
        initial_queries["original_proxy_clear"], false,
        "captured blocked proxy premise required"
    );
    let memory = &captured["memory"];
    app.world_mut().get_mut::<Rider>(owner).unwrap().ai_escape =
        rr_core::escape::Memory::restore_verification_snapshot(
            rr_core::escape::VerificationSnapshot {
                best_progress: Some(memory["best_progress"].as_f64().unwrap() as f32),
                stalled: memory["stalled"].as_f64().unwrap() as f32,
                retry: memory["retry"].as_f64().unwrap() as f32,
                blocked: memory["blocked"].as_f64().unwrap() as f32,
                path: vec![goal],
                heading: Some([
                    memory["heading"][0].as_f64().unwrap() as f32,
                    memory["heading"][1].as_f64().unwrap() as f32,
                ]),
                reverse: false,
                backward: false,
                owner: owner.to_bits(),
                departing: owned,
            },
        );
    app.insert_resource(Study {
        owner,
        setup,
        goal_station,
        last_position: position,
        last_forward: (q * Vec3::Z).with_y(0.).normalize(),
        travelled: 0.,
        rows: vec![],
        contact_seen: false,
        overlap_seen: false,
        finite: true,
        healthy: true,
        all_both_grounded: true,
        bounded: true,
        reached: false,
        driver_contract: true,
    });
    app.add_systems(FixedUpdate, observe.after(crate::vehicle::readback));
    {
        let mut race = app.world_mut().resource_mut::<Race>();
        race.phase = Phase::Racing;
        race.elapsed = captured["matched_trace_row"]["race_elapsed"]
            .as_f64()
            .unwrap() as f32
            - 1. / 60.;
    }
    // All authoritative writes end here. Only the normal production planner,
    // feedback adapter, engine forces and readback run after this initial state.
    app
}
#[test]
fn captured_brake_production_planner_continuation_and_unowned_start_control() {
    let input = std::env::var_os("ROADDASH_DIRECTION_CAPTURE_INPUT")
        .expect("explicit immutable captured-brake JSON");
    let captured: Value = serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
    let mut results = Vec::new();
    for owned in [false, true] {
        let mut app = prepare(&captured, owned);
        for _ in 0..900 {
            app.update();
            let s = app.world().resource::<Study>();
            if s.contact_seen || s.overlap_seen || !s.finite || !s.healthy || s.reached {
                break;
            }
        }
        let s = app.world().resource::<Study>();
        results.push(json!({"initial_owned_departure":owned,"setup":s.setup,"reached_original_goal_station":s.reached,"contact":s.contact_seen,
            "overlap":s.overlap_seen,"finite":s.finite,"healthy_norescue":s.healthy,"both_supported_all":s.all_both_grounded,
            "bounded":s.bounded,"driver_contract":s.driver_contract,"physical_forward_distance":s.travelled,"rows":s.rows,
            "scope":"one initial captured post-brake pose/velocity and recorded Memory; production planner+controller thereafter; no exact solver/full native replay claim"}));
    }
    std::fs::write(
        std::env::var_os("ROADDASH_DIRECTION_PHYSICAL_OUT").unwrap(),
        serde_json::to_vec_pretty(&results).unwrap(),
    )
    .unwrap();
    assert!(
        results[0]["rows"][0]["intent"]
            .as_str()
            .unwrap()
            .contains("throttle: false"),
        "unowned false-original-go must not start unchecked movement"
    );
    for key in [
        "reached_original_goal_station",
        "finite",
        "healthy_norescue",
        "both_supported_all",
        "bounded",
        "driver_contract",
    ] {
        assert_eq!(results[1][key], true, "{key}");
    }
    assert_eq!(results[1]["contact"], false);
    assert_eq!(results[1]["overlap"], false);
}
