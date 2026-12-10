//! Actual backend support and lifecycle regressions; no output environment required.
use super::*;
use bevy::ecs::system::RunSystemOnce;
use serde_json::{Value, json};

fn save(label: &str, value: &Value) {
    eprintln!("ASSISTED_GROUND_CONTROL {label}: {value}");
}
fn fixture() -> (App, Entity) {
    let mut app = crate::game::tests::simulation();
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
    let owner = {
        let w = app.world_mut();
        w.query_filtered::<Entity, With<Rider>>().single(w).unwrap()
    };
    let (p, q) = app.world().resource::<Track>().sample(-8., -2.);
    let pose = Transform::from_translation(p).with_rotation(q);
    app.world_mut()
        .entity_mut(owner)
        .insert((pose, GlobalTransform::from(pose)));
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    for _ in 0..6 {
        app.update();
    }
    let initial = snapshot(&mut app, owner);
    save("latest-initial", &initial);
    assert!(
        initial["healthy_clear"].as_bool() == Some(true),
        "fixed six-frame preparation failed"
    );
    assert!(
        !initial["anchor"].is_null(),
        "six-frame anchor missing; do not add settling"
    );
    (app, owner)
}
fn snapshot(app: &mut App, owner: Entity) -> Value {
    let w = app.world();
    let rider = w.get::<Rider>(owner).unwrap();
    let pose = *w.get::<Transform>(owner).unwrap();
    let stage = w.get::<Recovery>(owner).unwrap().stage;
    let anchor=rider.assisted_query_anchor.map(|a|json!({"last_tick":a.last_tick,"origin":a.root_start_y,"expected_position":a.expected_position,"expected_q":a.expected_q,"owner":a.key.owner,"context":a.key.context,"body_index":a.key.body_index,"body_generation":a.key.body_generation,"collider_version":a.key.collider_version,"track_version":a.key.track_version,"adapter_version":a.key.adapter_version}));
    let ticks = w.resource::<crate::runtime::SimulationClock>();
    let clock = (ticks.ticks, ticks.active_ticks);
    let healthy = stage == RecoveryStage::Riding
        && rider.health == 100.
        && rider.crashed == 0.
        && rider.wasted.is_none();
    let backend=app.world_mut().run_system_once(move |context:ReadRapierContext,shapes:Query<&Collider>|{
        let ctx=context.single().unwrap();let handle=ctx.rigidbody_set.entity2body().get(&owner).copied();
        let body=handle.and_then(|h|ctx.rigidbody_set.bodies.get(h));
        let bpose=body.map(|b|Transform::from_translation(b.translation()).with_rotation(*b.rotation()));
        let clear=shapes.get(owner).ok().map(|shape|bpose.is_some_and(|b|!support_pose_overlap(&ctx,owner,b,shape)&&!support_pose_overlap(&ctx,owner,pose,shape)));
        json!({"handle":handle.map(|h|h.into_raw_parts()),"pose":bpose.map(|p|p.translation.to_array()),"q":bpose.map(|p|p.rotation.to_array()),"clear":clear,"enabled":body.map(|b|b.is_enabled()),"mass":body.map(|b|b.mass()),"linear":body.map(|b|b.linvel().to_array())})
    }).unwrap();
    json!({"anchor":anchor,"pose":pose.translation.to_array(),"q":pose.rotation.to_array(),"ticks":clock.0,"active_ticks":clock.1,"backend":backend,"healthy":healthy,"healthy_clear":healthy&&backend["clear"]==true})
}
fn assert_anchor_current(after: &Value) {
    assert_eq!(after["healthy_clear"], true);
    assert!(!after["anchor"].is_null());
    assert_eq!(
        after["anchor"]["last_tick"]
            .as_u64()
            .and_then(|t| t.checked_add(1)),
        after["ticks"].as_u64()
    );
}
#[test]
fn actual_pause_resource_versions_and_restart_invalidate_anchor() {
    let mut all = Vec::new();
    for mode in ["pause", "track", "adapter", "collider", "restart"] {
        let (mut app, owner) = fixture();
        let before = snapshot(&mut app, owner);
        match mode {
            "pause" => {
                app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
                for _ in 0..3 {
                    app.update();
                }
                let paused = snapshot(&mut app, owner);
                save("pause-intermediate", &paused);
                assert_eq!(paused["pose"], before["pose"]);
                assert_eq!(paused["active_ticks"], before["active_ticks"]);
                assert_eq!(
                    paused["ticks"].as_u64(),
                    before["ticks"].as_u64().map(|t| t + 3)
                );
                app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            }
            "track" => {
                let definition = app.world().resource::<Track>().definition.clone();
                app.insert_resource(Track::from_definition(definition).unwrap());
            }
            "adapter" => {
                app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
            }
            "collider" => {
                let shape = app.world().get::<Collider>(owner).unwrap().clone();
                app.world_mut().entity_mut(owner).insert(shape);
            }
            "restart" => {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::KeyR);
            }
            _ => unreachable!(),
        }
        app.update();
        let after = snapshot(&mut app, owner);
        let phase = app.world().resource::<Race>().phase;
        all.push(json!({"case":mode,"before":before,"after":after,"phase":format!("{phase:?}")}));
        save(
            "actual-resource-lifecycle",
            &json!({"status":"MEASURING","cases":all}),
        );
        if mode == "restart" {
            assert_eq!(phase, Phase::Countdown);
            assert!(after["anchor"].is_null());
            assert_eq!(after["healthy_clear"], true);
        } else {
            assert_anchor_current(&after);
            if mode != "pause" {
                let field = format!("{mode}_version");
                assert_ne!(before["anchor"][&field], after["anchor"][&field]);
            }
        }
        drop(app);
    }
    save(
        "actual-resource-lifecycle",
        &json!({"status":"PASS_actual_ECS_lifecycle_only","cases":all}),
    );
}
#[test]
fn actual_teleport_and_body_regeneration_discard_old_chain() {
    let (mut app, owner) = fixture();
    let before = snapshot(&mut app, owner);
    let target = {
        let w = app.world();
        let rider = w.get::<Rider>(owner).unwrap();
        let (p, q) =
            w.resource::<Track>()
                .sample_route(rider.route, rider.progress + 3., rider.lane);
        Transform::from_translation(p).with_rotation(q)
    };
    {
        let w = app.world_mut();
        w.get_mut::<Rider>(owner).unwrap().progress += 3.;
        w.entity_mut(owner)
            .insert((target, GlobalTransform::from(target)));
    }
    let pending = snapshot(&mut app, owner);
    app.update();
    let after = snapshot(&mut app, owner);
    save(
        "actual-teleport",
        &json!({"before":before,"authored_pending_backend_sync":pending,"after":after,"mutation":"one initial authored teleport only; no held Y/force/velocity"}),
    );
    assert_ne!(pending["pose"], pending["backend"]["pose"]);
    assert_eq!(after["healthy_clear"], true);
    assert!(
        after["anchor"].is_null(),
        "unsynced old backend cannot certify old anchor"
    );
    drop(app);
    let (mut app, owner) = fixture();
    let before = snapshot(&mut app, owner);
    let shape = app.world().get::<Collider>(owner).unwrap().clone();
    app.world_mut()
        .entity_mut(owner)
        .remove::<(RigidBody, Collider)>();
    app.update();
    let removed = snapshot(&mut app, owner);
    save(
        "actual-body-regeneration",
        &json!({"before":before,"removed":removed,"status":"MEASURING"}),
    );
    assert!(removed["backend"]["handle"].is_null());
    assert!(removed["anchor"].is_null());
    app.world_mut()
        .entity_mut(owner)
        .insert((RigidBody::KinematicPositionBased, shape));
    for _ in 0..2 {
        app.update();
    }
    let after = snapshot(&mut app, owner);
    save(
        "actual-body-regeneration",
        &json!({"before":before,"removed":removed,"after":after,"status":"MEASURING"}),
    );
    assert_anchor_current(&after);
    assert_ne!(before["backend"]["handle"], after["backend"]["handle"]);
    assert_eq!(before["backend"]["mass"], after["backend"]["mass"]);
    save(
        "actual-body-regeneration",
        &json!({"before":before,"removed":removed,"after":after,"status":"PASS_actual_regeneration_only"}),
    );
}
fn ground_entity(app: &mut App) -> Entity {
    let w = app.world_mut();
    w.query_filtered::<Entity, With<world::Ground>>()
        .single(w)
        .unwrap()
}
fn proposal(app: &mut App, owner: Entity, delta: Vec3) -> Value {
    let pose = *app.world().get::<Transform>(owner).unwrap();
    app.world_mut().run_system_once(move |context:ReadRapierContext,shapes:Query<&Collider>,ground:Query<(),With<world::Ground>>,soft:recovery::RideOverTargets|{
        let ctx=context.single().unwrap();let shape=shapes.get(owner).unwrap();let is_ground=|e,_:&bevy_rapier3d::rapier::geometry::Collider|ground.contains(e);
        let body=ctx.rigidbody_set.bodies.get(*ctx.rigidbody_set.entity2body().get(&owner).unwrap()).unwrap();
        let from=Transform::from_translation(body.translation()).with_rotation(*body.rotation());let requested=Transform{translation:from.translation+delta,..from};
        let endpoint_overlaps=support_pose_overlap(&ctx,owner,requested,shape);
        let plan=assisted_ground_plan(&ctx,owner,pose,requested,shape,&is_ground,false,None,None);
        let next=plan.and_then(|p|p.next);let current=plan.map(|p|p.current_plane);
        let result=plan.map(|p|match assisted_complete_ground_plan(&ctx,owner,p,requested,shape,&is_ground,&|target|soft.contains(owner,target)){LocalGroundStep::Existing=>"Existing",LocalGroundStep::Blocked=>"Blocked",LocalGroundStep::Supported(_)=>"Supported"});
        json!({"current_qualified":plan.is_some(),"current_plane":current,"next":next,"result":result,"unadjusted_requested_endpoint_overlap":endpoint_overlaps,"from":from.translation.to_array(),"requested":requested.translation.to_array(),"scope":"actual backend planner/guard calls only; no runtime pose/force writes"})
    }).unwrap()
}
#[test]
fn actual_missing_foreign_ground_and_next_gap_do_not_invent_support() {
    let mut cases = Vec::new();
    for mode in ["missing_current", "foreign_floor", "missing_next"] {
        let (mut app, owner) = fixture();
        let ground = ground_entity(&mut app);
        let p = app.world().get::<Transform>(owner).unwrap().translation;
        match mode {
            "missing_current" => {
                app.world_mut().despawn(ground);
            }
            "foreign_floor" => {
                app.world_mut().entity_mut(ground).remove::<world::Ground>();
            }
            "missing_next" => {
                app.world_mut().entity_mut(ground).insert((
                    Collider::cuboid(1.5, 0.5, 2.),
                    Transform::from_xyz(p.x, -0.5, p.z),
                ));
            }
            _ => unreachable!(),
        }
        app.update();
        let result = proposal(&mut app, owner, Vec3::X * 4.);
        cases.push(json!({"case":mode,"proposal":result}));
        save(
            "actual-missing-ground",
            &json!({"status":"MEASURING","cases":cases}),
        );
        if mode == "missing_next" {
            assert_eq!(result["current_qualified"], true);
            assert!(result["next"].is_null());
            assert_eq!(result["result"], "Blocked");
        } else {
            assert_eq!(result["current_qualified"], false);
            assert!(
                result["result"].is_null(),
                "no current Ground means no new support proposal; legacy ownership is preserved"
            );
        }
    }
    save(
        "actual-missing-ground",
        &json!({"status":"PASS_no_invented_Ground_proposal_only","cases":cases,"limit":"missing CURRENT retains legacy owner; this does not certify universal body freezing or unsupported recovery"}),
    );
}
#[test]
fn actual_roof_actor_own_wreck_and_thin_wall_block_novel_commit() {
    let mut cases = Vec::new();
    for mode in ["roof", "actor", "own_wreck", "thin_wall"] {
        let (mut app, owner) = fixture();
        let p = app.world().get::<Transform>(owner).unwrap().translation;
        let delta = if mode == "thin_wall" {
            Vec3::X * 4.
        } else {
            Vec3::X * 2.5
        };
        let (offset, shape) = if mode == "roof" {
            (Vec3::new(2.5, 2., 0.), Collider::cuboid(1.2, 0.1, 1.7))
        } else if mode == "thin_wall" {
            (Vec3::new(2., 1.5, 0.), Collider::cuboid(0.03, 1.5, 2.))
        } else {
            (Vec3::new(2.5, 1.5, 0.), Collider::cuboid(0.3, 1.5, 1.4))
        };
        let blocker = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                shape,
                Transform::from_translation(p + offset),
            ))
            .id();
        if mode == "own_wreck" {
            app.world_mut()
                .entity_mut(blocker)
                .insert(recovery::OwnedBody {
                    owner,
                    kind: recovery::BodyKind::Wreck,
                });
        } else if mode == "actor" {
            let actor_pose = *app.world().get::<Transform>(blocker).unwrap();
            app.world_mut()
                .entity_mut(blocker)
                .insert(crate::npc::Npc::new(
                    crate::npc::NpcKind::Pedestrian,
                    actor_pose,
                ));
        }
        app.update();
        let result = proposal(&mut app, owner, delta);
        cases.push(json!({"case":mode,"proposal":result}));
        save(
            "actual-hard-blockers",
            &json!({"status":"MEASURING","cases":cases}),
        );
        assert_eq!(result["current_qualified"], true);
        assert!(!result["next"].is_null());
        assert_eq!(result["result"], "Blocked");
        if mode == "thin_wall" {
            assert_eq!(
                result["unadjusted_requested_endpoint_overlap"], false,
                "thin obstacle must be between clear endpoints"
            );
        }
    }
    save(
        "actual-hard-blockers",
        &json!({"status":"PASS_actual_novel_commit_guards_only","cases":cases}),
    );
}
#[test]
fn actual_high_step_and_thin_ground_layers_preserve_height_bound_and_nearest_hit() {
    let mut cases = Vec::new();
    for mode in ["high_step", "thin_layers"] {
        let (mut app, owner) = fixture();
        let p = app.world().get::<Transform>(owner).unwrap().translation;
        let heights: Vec<f32> = if mode == "high_step" {
            vec![0.5]
        } else {
            vec![0.1, 0.3]
        };
        for top in heights {
            app.world_mut().spawn((
                RigidBody::Fixed,
                Collider::cuboid(0.5, 0.001, 2.),
                world::Ground,
                Transform::from_translation(p + Vec3::new(2.5, top - 0.001, 0.)),
            ));
        }
        app.update();
        let result = proposal(&mut app, owner, Vec3::X * 2.5);
        cases.push(json!({"case":mode,"proposal":result}));
        save(
            "actual-step-layers",
            &json!({"status":"MEASURING","cases":cases}),
        );
        assert_eq!(result["current_qualified"], true);
        if mode == "high_step" {
            assert!(result["next"].is_null());
            assert_eq!(result["result"], "Blocked");
        } else {
            assert!(
                result["next"].as_f64().is_some_and(
                    |v| v > 0.2 && v <= f64::from(rr_core::contact::ASSISTED_LOCAL_MAX_RISE)
                ),
                "nearest upper layer, no fallback to lower0.1layer"
            );
            assert_eq!(
                result["result"], "Blocked",
                "all-solid sweep must also reject intervening vertical edge"
            );
        }
    }
    save(
        "actual-step-layers",
        &json!({"status":"PASS_actual_layer_and_step_guards_only","cases":cases}),
    );
}
#[test]
fn actual_indexed_lowered_ground_updates_stationary_rider_without_cached_height() {
    let (mut app, owner) = fixture();
    let before = snapshot(&mut app, owner);
    let ground = ground_entity(&mut app);
    app.world_mut()
        .get_mut::<Transform>(ground)
        .unwrap()
        .translation
        .y -= 0.125;
    app.update();
    let indexed = snapshot(&mut app, owner);
    app.update();
    let after = snapshot(&mut app, owner);
    save(
        "actual-lowered-ground",
        &json!({"before":before,"after_first_fixed_sync":indexed,"after_second_drive":after,"scope":"one fixture Ground lowering; first sync publishes backend, second drive must freshly observe it; no force/held rider pose"}),
    );
    assert_eq!(after["healthy_clear"], true);
    assert!(after["pose"][1].as_f64().unwrap() < before["pose"][1].as_f64().unwrap());
    assert!(
        after["backend"]["pose"][1].as_f64().unwrap()
            < before["backend"]["pose"][1].as_f64().unwrap()
    );
    assert_eq!(
        after["ticks"].as_u64(),
        before["ticks"].as_u64().map(|t| t + 2)
    );
}

mod hills;
