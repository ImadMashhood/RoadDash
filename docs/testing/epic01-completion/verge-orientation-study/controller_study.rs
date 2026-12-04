// PRIVATE test-module proposal; uninstalled, uncompiled and unrun.
// Suggested child of verge_acceptance, so original fixture helpers can be
// reviewed/reused; this module deliberately does not alter production policy.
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
    radius: Option<f32>,
    base_yaw: f32,
    goal_delta: f32,
    last_position: Vec3,
    last_forward: Vec3,
    travelled: f32,
    initial_station: f32,
    rows: Vec<Value>,
    contact_seen: bool,
    overlap_seen: bool,
    finite: bool,
    healthy: bool,
    all_both_grounded: bool,
    bounded: bool,
    reached: bool,
    driver_contract: bool,
    setup_valid: bool,
    preflight: Value,
    preparation: Value,
}
fn drive(mut study: ResMut<Study>, mut riders: Query<(&Transform, &Velocity, &mut Rider)>) {
    let Ok((pose, velocity, mut rider)) = riders.get_mut(study.owner) else {
        return;
    };
    let delta = (pose.translation - study.last_position).with_y(0.);
    study.travelled += delta.dot(study.last_forward).max(0.);
    study.last_position = pose.translation;
    study.last_forward = (pose.rotation * Vec3::Z).with_y(0.).normalize_or_zero();
    let angle = study.radius.map_or(study.goal_delta, |radius| {
        (study.travelled / radius).min(study.goal_delta.abs()) * study.goal_delta.signum()
    });
    let yaw = study.base_yaw + angle;
    // Only intended AI inputs are written after setup. Existing production
    // vehicle yaw servo, forces, mass, suspension, recovery and readback run.
    rider.ai_escape.heading = Some([yaw.sin(), yaw.cos()]);
    let speed = velocity.linear.with_y(0.).length();
    rider.drive_intent = rr_core::VehicleIntent {
        throttle: speed <= 4.5,
        brake: speed > 4.5,
        steer: 0.,
        nitro: false,
        throttle_amount: ((4. - speed) * 0.4).clamp(0., 1.),
        brake_amount: if speed > 4.5 { 1. } else { 0. },
    };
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
    study.bounded &=
        rider.progress <= study.initial_station + 22. + rider.speed * time.delta_secs();
    study.reached |= rider.progress >= study.initial_station + 22.;
    study.driver_contract &= !rider.ai_drive.reversing() && !rider.ai_escape.reverse;
    if study.rows.len() < 2400 {
        let tick = study.rows.len();
        let travelled = study.travelled;
        study.rows.push(json!({"tick_since_setup":tick,"fixed_elapsed":time.elapsed_secs_f64(),"position":pose.translation.to_array(),"rotation":pose.rotation.to_array(),
            "velocity":velocity.linear.to_array(),"angular_velocity":velocity.angular.to_array(),"actual_collider_kind":format!("{:?}",shape.raw.shape_type()),
            "station":rider.progress,"lane":rider.lane,"speed":rider.speed,"health":rider.health,"stage":format!("{:?}",recovery.stage),"rescues":recovery.rescues,
            "both_wheels":bike.grounded,"suspension":bike.suspension,"intent":format!("{:?}",rider.drive_intent),"heading":rider.ai_escape.heading,
            "forward_travelled_m":travelled,"contacts":contacts,"actual_shape_overlaps":overlaps,"unexpected_reverse":rider.ai_drive.reversing()}));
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
fn prepare(captured: &Value, radius: Option<f32>) -> App {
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
    let diagnostic_sample = captured["samples"].as_array().unwrap().last().unwrap();
    let diagnostic_pose =
        Transform::from_translation(vector(&diagnostic_sample["backend_position"]))
            .with_rotation(rotation(&diagnostic_sample["backend_rotation"]));
    let before_warmup = query_snapshot(&mut app, diagnostic_pose);
    crate::verification::query_warmup::install(&mut app);
    assert!(
        !crate::verification::query_warmup::ready(app.world_mut())
            .expect("ordinary Countdown request")
    );
    // One actual fixed update. The production clock enables physics; this
    // fixture never writes RapierConfiguration or manually steps the backend.
    app.update();
    let warmup_ready = crate::verification::query_warmup::ready(app.world_mut())
        .expect("ordinary fixed-step warmup");
    let after_warmup = query_snapshot(&mut app, diagnostic_pose);
    let preparation = json!({"before":before_warmup,"after":after_warmup,"ready":warmup_ready,
        "ordinary_query_warmup":serde_json::to_value(app.world().resource::<crate::verification::query_warmup::QueryWarmup>()).unwrap()});
    assert_eq!(
        app.world_mut().query::<&Rider>().iter(app.world()).count(),
        0,
        "explicit Rider4 required, no inherited player0"
    );
    let sample = captured["samples"].as_array().unwrap().last().unwrap();
    assert_eq!(sample["tick"].as_u64(), Some(731));
    let position = vector(&sample["backend_position"]);
    let q = rotation(&sample["backend_rotation"]);
    let velocity = vector(&sample["backend_velocity"]);
    let angular = vector(&sample["backend_angular_velocity"]);
    let mut rider = Rider::new(4);
    rider.route = 0;
    rider.progress = sample["progress"].as_f64().unwrap() as f32;
    rider.lane = sample["lane"].as_f64().unwrap() as f32;
    rider.speed = velocity.with_y(0.).length();
    rider.motion_velocity = velocity;
    rider.motion_angular_velocity = angular;
    let initial_station = rider.progress;
    let base_yaw = (q * Vec3::Z).x.atan2((q * Vec3::Z).z);
    let owner = app
        .world_mut()
        .spawn((
            rider,
            Recovery::default(),
            Transform::from_translation(position).with_rotation(q),
            Visibility::Visible,
            crate::recovery::bike_body(),
        ))
        .id();
    app.world_mut()
        .run_system_once(crate::vehicle::attach)
        .unwrap();
    {
        let mut state = app
            .world_mut()
            .get_mut::<BikeState>(owner)
            .expect("production Rider4 dynamic attach");
        state.position = position;
        state.yaw = base_yaw;
        state.was_riding = true;
    }
    *app.world_mut().get_mut::<Velocity>(owner).unwrap() = Velocity {
        linear: velocity,
        angular,
    };
    let actual = app.world().get::<Collider>(owner).unwrap().clone();
    let candidate = Transform::from_translation(position).with_rotation(q);
    let preflight = super::preflight(app.world_mut(), owner, candidate, wall, &actual);
    let (setup_valid, preflight) = match preflight {
        Ok(value) => (true, value),
        Err((error, value)) => (false, json!({"error":error,"details":value})),
    };
    let goal = &captured["actual_escape_goals"][0]["actual_goal"];
    let goal_yaw = (goal[0].as_f64().unwrap() as f32 - position.x)
        .atan2(goal[1].as_f64().unwrap() as f32 - position.z);
    let goal_delta = (goal_yaw - base_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    app.insert_resource(Study {
        owner,
        radius,
        base_yaw,
        goal_delta,
        last_position: position,
        last_forward: (q * Vec3::Z).with_y(0.).normalize(),
        travelled: 0.,
        initial_station,
        rows: Vec::new(),
        contact_seen: false,
        overlap_seen: false,
        finite: true,
        healthy: true,
        all_both_grounded: true,
        bounded: true,
        reached: false,
        driver_contract: true,
        setup_valid: setup_valid && warmup_ready,
        preflight,
        preparation,
    });
    app.add_systems(
        FixedUpdate,
        drive
            .after(crate::game::DriveSet::Complete)
            .before(crate::vehicle::forces),
    );
    app.add_systems(FixedUpdate, observe.after(crate::vehicle::readback));
    {
        let mut race = app.world_mut().resource_mut::<Race>();
        race.phase = Phase::Racing;
        race.elapsed = captured["setup"]["initial_race_elapsed"].as_f64().unwrap() as f32
            + sample["since_setup"].as_u64().unwrap() as f32 / 60.;
    }
    app
}
#[test]
fn report_real_vehicle_direct_and_three_progress_arc_controllers() {
    let input = std::env::var_os("ROADDASH_VERGE_CAPTURE_INPUT").expect("explicit capture file");
    let captured: Value = serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
    let mut results = Vec::new();
    for radius in [None, Some(8.), Some(16.), Some(32.)] {
        let mut app = prepare(&captured, radius);
        for _ in 0..2400 {
            if !app.world().resource::<Study>().setup_valid {
                break;
            }
            app.update();
            let s = app.world().resource::<Study>();
            if s.contact_seen || s.overlap_seen || !s.finite || !s.healthy || s.reached {
                break;
            }
        }
        let s = app.world().resource::<Study>();
        let original_static_contact = s.rows.iter().any(|row| {
            row["contacts"].as_array().is_some_and(|contacts| {
                contacts
                    .iter()
                    .any(|c| c["name"].as_str() == Some("Metro solid -2 2 / role 0"))
            })
        });
        results.push(json!({"radius":radius,"direct_control":radius.is_none(),"setup_valid":s.setup_valid,"preflight":s.preflight,"preparation":s.preparation,"original_static_contact":original_static_contact,"contact":s.contact_seen,"overlap":s.overlap_seen,"finite":s.finite,"healthy_norescue":s.healthy,
            "both_supported_all":s.all_both_grounded,"bound":s.bounded,"driver_contract":s.driver_contract,"reached22m":s.reached,"rows":s.rows,
            "scope":"actual production vehicle and Hills factory, aftersetup intent/heading writes only; not native replay/performance/human proof"}));
    }
    std::fs::write(
        std::env::var_os("ROADDASH_VERGE_CONTROLLER_OUT").expect("unique explicit report"),
        serde_json::to_vec_pretty(&results).unwrap(),
    )
    .unwrap();
    // Outcome qualification AFTER all four cases. Candidate outcomes unknown;
    // retain data before any eventual acceptance assertion is reviewed.
    assert!(
        results[0]["original_static_contact"].as_bool() == Some(true),
        "original direct-heading physical contact must reproduce"
    );
}
