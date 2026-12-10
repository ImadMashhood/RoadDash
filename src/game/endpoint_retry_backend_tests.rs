//! Static backend/planner integration, not vehicle path-following or native replay.
use super::*;
use bevy::ecs::system::RunSystemOnce;
use std::cell::Cell;
const START: [f32; 2] = [0., 0.];
const GOALS: [[f32; 2]; 3] = [[18., 0.], [0., 18.], [0., -18.]];
const WALLS: [[f32; 4]; 4] = [
    [14., -5., 15., 5.],
    [21., -5., 22., 5.],
    [14., -5., 22., -4.],
    [14., 4., 22., 5.],
];
#[derive(Clone, Copy, Debug)]
enum Layout {
    PreferredRoom,
    AllRooms,
    Clear,
}
fn exercise(layout: Layout) {
    let mut app = super::tests::simulation();
    let owner = app
        .world_mut()
        .query_filtered::<Entity, With<Rider>>()
        .single(app.world())
        .unwrap();
    let mut walls = Vec::new();
    let room_goals: Vec<_> = match layout {
        Layout::PreferredRoom => vec![GOALS[0]],
        Layout::AllRooms => GOALS.to_vec(),
        Layout::Clear => vec![],
    };
    for (room, goal) in room_goals.into_iter().enumerate() {
        for (part, r) in WALLS.into_iter().enumerate() {
            let x0 = r[0] - 18. + goal[0];
            let x1 = r[2] - 18. + goal[0];
            let z0 = r[1] + goal[1];
            let z1 = r[3] + goal[1];
            walls.push(
                app.world_mut()
                    .spawn((
                        Name::new(format!("retry-room-{room}-wall-{part}")),
                        RigidBody::Fixed,
                        Collider::cuboid((x1 - x0) * 0.5, 1000., (z1 - z0) * 0.5),
                        Transform::from_xyz((x0 + x1) * 0.5, 0., (z0 + z1) * 0.5),
                    ))
                    .id(),
            );
        }
    }
    // Select the ordinary active lifecycle before backend-producing updates.
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    // Ordinary backend-producing updates; never fake query readiness.
    app.update();
    app.update();
    app.world_mut()
        .run_system_once(
            move |read: ReadRapierContext,
                  track: Res<Track>,
                  ground: Query<Entity, With<world::Ground>>,
                  owned: Query<&recovery::OwnedBody>,
                  race: Res<Race>,
                  configurations: Query<&RapierConfiguration>,
                  transforms: Query<(&Transform, &GlobalTransform)>| {
                let ctx = read.single().unwrap();
                assert_eq!(race.phase,Phase::Racing);
                assert!(configurations.iter().count()>0&&configurations.iter().all(|c|c.physics_pipeline_active),"ordinary physics must be active");
                assert!(!ctx.bvh().is_empty(),"normal fixed steps must prepare the real query BVH");
                eprintln!("ENDPOINT_DIAGNOSTIC_HEADER {}",serde_json::json!({"layout":format!("{layout:?}"),"phase":format!("{:?}",race.phase),"pipeline_active":configurations.iter().map(|c|c.physics_pipeline_active).collect::<Vec<_>>(),"bvh_empty":ctx.bvh().is_empty(),"bvh_leaves":ctx.bvh().leaf_count(),"wall_count":walls.len()}));
                assert!(
                    ground
                        .iter()
                        .any(|e| ctx.colliders.entity2collider().contains_key(&e)),
                    "actual Ground must remain registered"
                );
                for entity in &walls {
                    let h = ctx
                        .colliders
                        .entity2collider()
                        .get(entity)
                        .expect("wall missing from actual backend");
                    let c = ctx.colliders.colliders.get(*h).unwrap();
                    let (requested,global)=transforms.get(*entity).unwrap();
                    assert_eq!(requested.translation,global.translation());
                    assert_eq!(requested.rotation,global.compute_transform().rotation);
                    assert_eq!(c.position().translation,requested.translation);
                    assert_eq!(c.position().rotation,requested.rotation);
                    let actual_body=c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).expect("authored wall body missing");
                    assert!(actual_body.is_fixed()&&actual_body.is_enabled());
                    assert_eq!(actual_body.position().translation,requested.translation);
                    assert_eq!(actual_body.position().rotation,requested.rotation);
                    assert!(!ground.contains(*entity));
                    assert!(!owned.get(*entity).is_ok_and(|part|part.owner==owner));
                    assert_ne!(c.parent(),ctx.rigidbody_set.entity2body().get(&owner).copied());
                    let aabb=c.compute_aabb();
                    let candidates:Vec<_>=ctx.bvh().intersect_aabb(&aabb).take(16).collect();
                    let owner_handle=ctx.rigidbody_set.entity2body().get(&owner).copied();
                    let body=c.parent().and_then(|p|ctx.rigidbody_set.bodies.get(p));
                    let mut diagnostic_interior_hits=Vec::new();
                    ctx.intersect_shape(c.position().translation,c.position().rotation,&Collider::ball(1.1),QueryFilter::default(),|e,_|{if diagnostic_interior_hits.len()<16 {diagnostic_interior_hits.push(format!("{e:?}"));}true});
                    let direct_interior=bevy_rapier3d::parry::query::intersection_test(c.position(),c.shape(),c.position(),Collider::ball(1.1).raw.as_ref());
                    eprintln!("ENDPOINT_DIAGNOSTIC_WALL {}",serde_json::json!({"layout":format!("{layout:?}"),"entity":format!("{entity:?}"),"handle":format!("{h:?}"),"requested_transform":format!("{requested:?}"),"global_transform":format!("{global:?}"),"raw_collider_pose":format!("{:?}",c.position()),"world_aabb":format!("{aabb:?}"),"shape_cuboid_half_extents":c.shape().as_cuboid().map(|shape|shape.half_extents.to_array()),"raw_body":body.map(|b|serde_json::json!({"pose":format!("{:?}",b.position()),"enabled":b.is_enabled(),"type":format!("{:?}",b.body_type())})),"collider_enabled":c.is_enabled(),"sensor":c.is_sensor(),"groups":format!("{:?}",c.collision_groups()),"is_ground":ground.contains(*entity),"own_part":owned.get(*entity).is_ok_and(|p|p.owner==owner),"excluded_owner_body":c.parent().is_some()&&c.parent()==owner_handle,"bvh_aabb_candidates_diagnostic":candidates,"extra_unfiltered_interior_query_diagnostic":diagnostic_interior_hits,"direct_primitive_interior_diagnostic":format!("{direct_interior:?}"),"extra_queries_not_decision_budget":true}));
                    assert!(
                        c.is_enabled() && !c.is_sensor() && c.shape().as_cuboid().is_some(),
                        "wall {entity:?}/{h:?}: {c:?}"
                    );
                }
                // Same original production filter: own body/parts and Ground excluded;
                // no new sensor exclusion or safety margin.
                let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    !ground.contains(e) && owned.get(e).map_or(true, |p| p.owner != owner)
                };
                let point = |p: [f32; 2]| {
                    let y = track.terrain_height(p[0], p[1]) + 0.85;
                    assert!(
                        y.abs() < 999.,
                        "test walls must cover actual production query datum: {p:?}, y={y}"
                    );
                    Vec3::new(p[0], y, p[1])
                };
                let endpoints = Cell::new(0);
                let casts = Cell::new(0);
                let endpoint_clear = |p: [f32; 2]| {
                    endpoints.set(endpoints.get() + 1);
                    let mut free = true;
                    ctx.intersect_shape(
                        point(p),
                        Quat::IDENTITY,
                        &Collider::ball(1.1),
                        QueryFilter::default()
                            .exclude_rigid_body(owner)
                            .predicate(&predicate),
                        |_, _| {
                            free = false;
                            false
                        },
                    );
                    free
                };
                let first_cast=Cell::new(true);
                let clear = |a: [f32; 2], b: [f32; 2]| {
                    casts.set(casts.get() + 1);
                    let from = point(a);
                    let delta = point(b) - from;
                    let result=ctx.cast_shape(
                        from,
                        Quat::IDENTITY,
                        delta.normalize_or_zero(),
                        Collider::ball(1.1).raw.as_ref(),
                        ShapeCastOptions {
                            max_time_of_impact: delta.length(),
                            stop_at_penetration: false,
                            ..default()
                        },
                        QueryFilter::default()
                            .exclude_rigid_body(owner)
                            .predicate(&predicate),
                    );
                    if first_cast.replace(false) {
                        eprintln!("ENDPOINT_DIAGNOSTIC_FIRST_EXISTING_CAST {}",serde_json::json!({"layout":format!("{layout:?}"),"from":from.to_array(),"to":(from+delta).to_array(),"direction":delta.normalize_or_zero().to_array(),"max_toi":delta.length(),"radius":1.1,"stop_at_penetration":false,"result":result.as_ref().map(|(e,h)|serde_json::json!({"entity":format!("{e:?}"),"toi":h.time_of_impact})),"query_executed_once":true}));
                    }
                    result.is_none()
                };
                assert!(
                    GOALS.into_iter().all(endpoint_clear),
                    "real endpoint volume blocked in layout"
                );
                match layout {
                    Layout::Clear => {
                        assert!(rr_core::escape::route(START, GOALS[0], clear).is_some())
                    }
                    Layout::PreferredRoom | Layout::AllRooms => assert!(
                        rr_core::escape::route(START, GOALS[0], clear).is_none(),
                        "sealed preferred unexpectedly reachable"
                    ),
                }
                if matches!(layout, Layout::PreferredRoom) {
                    assert!(rr_core::escape::route(START, GOALS[1], clear).is_some());
                    assert!(rr_core::escape::route(START, GOALS[2], clear).is_some());
                }
                let mut memory = rr_core::escape::Memory::default();
                let mut attempts = 0;
                let mut retry_ticks = Vec::new();
                for tick in 1..=700 {
                    endpoints.set(0);
                    casts.set(0);
                    let mut budget = 1;
                    let command = memory.tick_with_goals(
                        1. / 60.,
                        START,
                        0.,
                        [0., 1.],
                        || GOALS,
                        true,
                        &mut budget,
                        endpoint_clear,
                        clear,
                    );
                    if budget == 0 {
                        attempts += 1;
                        retry_ticks.push(tick);
                        assert!(endpoints.get() <= 3);
                        match layout {
                            Layout::PreferredRoom if attempts == 1 => assert!(command.is_none()),
                            Layout::PreferredRoom => {
                                assert_eq!(tick, 302);
                                assert_eq!(command, Some((true, true)));
                                assert_eq!(memory.current_goal(), Some(GOALS[2]));
                                assert_eq!(casts.get(), 2);
                                break;
                            }
                            Layout::Clear => {
                                assert_eq!(tick, 181);
                                assert_eq!(command, Some((false, false)));
                                assert_eq!(memory.current_goal(), Some(GOALS[0]));
                                assert_eq!(endpoints.get(), 1);
                                assert_eq!(casts.get(), 2);
                                break;
                            }
                            Layout::AllRooms => {
                                assert!(command.is_none());
                                if attempts == 5 {
                                    break;
                                }
                            }
                        }
                    } else {
                        assert_eq!(endpoints.get(), 0);
                        assert_eq!(casts.get(), 0);
                    }
                }
                assert_eq!(
                    attempts,
                    match layout {
                        Layout::Clear => 1,
                        Layout::PreferredRoom => 2,
                        Layout::AllRooms => 5,
                    }
                );
                assert!(retry_ticks.windows(2).all(|w| w[1] - w[0] == 121));
            },
        )
        .unwrap();
}
#[test]
fn actual_backend_closed_preferred_retries_reachable_alternative() {
    exercise(Layout::PreferredRoom)
}
#[test]
fn actual_backend_clear_preferred_preserves_first_attempt() {
    exercise(Layout::Clear)
}
#[test]
fn actual_backend_all_sealed_remains_blocked_with_bounded_retries() {
    exercise(Layout::AllRooms)
}
