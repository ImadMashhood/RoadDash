use super::*;
use bevy::ecs::system::RunSystemOnce;

fn scene() -> (App, Entity, Entity) {
    let mut app = crate::game::tests::simulation();
    app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
    app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Assisted);
    for _ in 0..3 {
        app.update();
    }
    let w = app.world_mut();
    let owner = w.query_filtered::<Entity, With<Rider>>().single(w).unwrap();
    let floor = w
        .query_filtered::<Entity, With<world::Ground>>()
        .single(w)
        .unwrap();
    (app, owner, floor)
}
fn record(name: &str, value: &serde_json::Value) {
    let out = std::path::PathBuf::from(std::env::var_os("ROADDASH_SURF03_STAGE_A_OUT").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let p = out.join(format!("{name}.json"));
    assert!(!p.exists());
    std::fs::write(p, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
#[test]
fn surf08_static_clipped_max_and_moving_ground_are_fresh() {
    let (mut app, owner, floor) = scene();
    let observe = |world: &mut World, anchor_y: Option<f32>| {
        world
            .run_system_once(
                move |ctx: ReadRapierContext,
                      ground: Query<(), With<world::Ground>>,
                      shapes: Query<&Collider>| {
                    let ctx = ctx.single().unwrap();
                    let body = ctx
                        .rigidbody_set
                        .bodies
                        .get(*ctx.rigidbody_set.entity2body().get(&owner).unwrap())
                        .unwrap();
                    let from = Transform::from_translation(body.position().translation)
                        .with_rotation(body.position().rotation);
                    let shape = shapes.get(owner).unwrap();
                    let origin = anchor_y
                        .unwrap_or(from.translation.y + rr_core::contact::ASSISTED_LOCAL_MAX_RISE);
                    let maximum = rr_core::contact::assisted_anchored_query_range(
                        from.translation.y,
                        origin,
                        (from.rotation * Vec3::Y * shape.raw.compute_local_aabb().mins.y).y,
                    )
                    .unwrap();
                    let is_ground =
                        |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                    let original = assisted_ground_plane(
                        &ctx,
                        owner,
                        from,
                        shape,
                        &is_ground,
                        Some(AssistedQueryWindow {
                            root_start_y: origin,
                            maximum: 1.2,
                        }),
                        "test-full",
                    );
                    let clipped = assisted_ground_plane(
                        &ctx,
                        owner,
                        from,
                        shape,
                        &is_ground,
                        Some(AssistedQueryWindow {
                            root_start_y: origin,
                            maximum,
                        }),
                        "test-clipped",
                    );
                    (origin, maximum, original, clipped, from.translation.y)
                },
            )
            .unwrap()
    };
    let before = observe(app.world_mut(), None);
    assert!(before.2.is_some());
    assert_eq!(
        before.2.map(f64::to_bits),
        before.3.map(f64::to_bits),
        "clipping changed installed hit"
    );
    // A real fixture Ground edit, then ordinary simulation sync: no manual backend step.
    app.world_mut()
        .get_mut::<Transform>(floor)
        .unwrap()
        .translation
        .y += 0.125;
    let tick = app
        .world()
        .resource::<crate::runtime::SimulationClock>()
        .ticks;
    app.update();
    assert_eq!(
        app.world()
            .resource::<crate::runtime::SimulationClock>()
            .ticks,
        tick + 1
    );
    let raised = observe(app.world_mut(), Some(before.0));
    record(
        "clipped-moving-ground",
        &serde_json::json!({"before":before,"raised":raised,"fixture_ground_translation":0.125,"query_calls_per_observation":2,"query_scope":"same actual shape/Ground filter, same origin and direction, original1.2vsclippedmax; old origin retained for fresh moved-Ground query"}),
    );
    assert!(raised.2.is_some());
    assert_eq!(
        raised.2.map(f64::to_bits),
        raised.3.map(f64::to_bits),
        "clipped movedGround hit differs"
    );
    assert!(
        raised.3.unwrap() > before.3.unwrap(),
        "fresh movedGround returned stale support"
    );
    assert_eq!(
        raised.0.to_bits(),
        before.0.to_bits(),
        "not testing old query-origin freshness"
    );
}
#[test]
fn surf08_anchor_lifecycle_keys_cannot_reuse_old_query_origin() {
    let owner = Entity::from_bits(4294967200);
    let from = Transform::from_xyz(12., 100., -4.);
    let target = from;
    let meta = AssistedAnchorContext {
        racer: 0,
        route: 0,
        tick: 10,
        context: 8,
        collider_version: 3,
        track_version: 4,
        adapter_version: 5,
    };
    let (_, anchor, rejected) = assisted_anchor_plan(
        owner,
        from,
        target,
        target,
        true,
        (2, 1),
        Some(meta),
        None,
        0.04,
    );
    assert!(!rejected);
    let mut old = anchor.unwrap();
    // Use a distinguishable legal old origin; reuse is identifiable without a collision cache.
    old.root_start_y = from.translation.y + 0.2;
    let next_meta = AssistedAnchorContext { tick: 11, ..meta };
    let (window, _, reject) = assisted_anchor_plan(
        owner,
        from,
        target,
        target,
        true,
        (2, 1),
        Some(next_meta),
        Some(old),
        0.04,
    );
    assert!(!reject);
    assert_eq!(window.unwrap().root_start_y, old.root_start_y);
    let variants = [
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                racer: 1,
                ..next_meta
            },
            "racer",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                route: 1,
                ..next_meta
            },
            "route",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                context: 9,
                ..next_meta
            },
            "context",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                collider_version: 6,
                ..next_meta
            },
            "shape",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                track_version: 6,
                ..next_meta
            },
            "track",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                adapter_version: 6,
                ..next_meta
            },
            "adapter",
        ),
        (
            owner,
            (2, 1),
            AssistedAnchorContext {
                tick: 12,
                ..next_meta
            },
            "clockgap",
        ),
        (owner, (2, 2), next_meta, "bodygeneration"),
        (Entity::from_bits(4294967199), (2, 1), next_meta, "owner"),
    ];
    let mut rows = Vec::new();
    for (e, h, m, label) in variants {
        let (w, _, reject) =
            assisted_anchor_plan(e, from, target, target, true, h, Some(m), Some(old), 0.04);
        assert!(!reject, "{label}");
        let origin = w.unwrap().root_start_y;
        assert_eq!(
            origin,
            (from.translation.y + rr_core::contact::ASSISTED_LOCAL_MAX_RISE),
            "{label} reused stale origin"
        );
        rows.push(serde_json::json!({"case":label,"reacquired_origin":origin}));
    }
    for (request, synced, label) in [
        (Transform::from_xyz(12.1, 100., -4.), true, "movement"),
        (
            Transform {
                rotation: Quat::from_rotation_y(0.1),
                ..target
            },
            true,
            "rotation",
        ),
        (target, false, "unsyncedteleport"),
    ] {
        let (w, a, reject) = assisted_anchor_plan(
            owner,
            from,
            request,
            request,
            synced,
            (2, 1),
            Some(next_meta),
            Some(old),
            0.04,
        );
        assert!(w.is_none() && a.is_none() && !reject, "{label}");
        rows.push(serde_json::json!({"case":label,"anchor_none":true}));
    }
    record(
        "anchor-lifecycle",
        &serde_json::json!({"rows":rows,"geometry_queries":0,"scope":"pure exact anchor validation; actual hop/recovery resource lifecycle still requires broad controls"}),
    );
}
