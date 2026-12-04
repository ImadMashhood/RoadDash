//! Backend fixtures for the actual verifier helpers. Not native/art acceptance.
use super::*;
use bevy::ecs::system::SystemState;

struct Scene {
    app: App,
    foot: Entity,
    floor: Entity,
    foreign: Entity,
}
fn sync(app: &mut App) {
    for _ in 0..5 {
        app.update();
    }
}
fn scene() -> Scene {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
    ))
    .insert_resource(Time::<Fixed>::from_hz(60.))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / 60.),
    ));
    // Parent has ALL, actual child collider omits override. The real backend
    // child must be inspected; assuming inherited ALL would fail these tests.
    let root = app
        .world_mut()
        .spawn((
            RigidBody::KinematicPositionBased,
            ActiveCollisionTypes::all(),
            Transform::from_xyz(0., 0.04, 0.),
        ))
        .id();
    let authored = mounted::lower_leg_collider();
    let authored_hoof_pose = as_transform(&authored.raw.as_compound().unwrap().shapes()[1].0);
    let foot = app
        .world_mut()
        .spawn((
            authored,
            Transform::from_translation(-authored_hoof_pose.translation),
            ChildOf(root),
        ))
        .id();
    let floor = app
        .world_mut()
        .spawn((
            crate::world::Ground,
            RigidBody::Fixed,
            Collider::cuboid(4., 0.5, 4.),
            Transform::from_xyz(0., -0.5, 0.),
        ))
        .id();
    // An actual static foreign obstacle lies later along the same foot sweep.
    let foreign = app
        .world_mut()
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.1, 0.5, 0.5),
            Transform::from_xyz(1.5, 0.5, 0.),
        ))
        .id();
    sync(&mut app);
    Scene {
        app,
        foot,
        floor,
        foreign,
    }
}
fn inspect<T>(app: &mut App, f: impl FnOnce(&World, &RapierContext<'_>) -> T) -> T {
    let world = app.world_mut();
    let mut params = SystemState::<ReadRapierContext>::new(world);
    let read = params.get(world).unwrap();
    let ctx = read.single().unwrap();
    f(world, &ctx)
}
fn backend_leaf(ctx: &RapierContext<'_>, entity: Entity, path: usize) -> Leaf {
    let handle = ctx.colliders.entity2collider()[&entity];
    let c = ctx.colliders.colliders.get(handle).unwrap();
    let (child, shape) = &c
        .shape()
        .as_compound()
        .expect("actual production lower-leg compound")
        .shapes()[path];
    Leaf {
        entity,
        binding: Binding::Lower { leg: 0 },
        node_to_backend: Transform::IDENTITY,
        child: as_transform(child),
        shape: Collider::from(shape.clone()),
        path: vec![path],
        policy: json!({"fixture":"actual current backend collider"}),
    }
}
fn render_deficit() -> f64 {
    // Independent complete planar triangles verify genuine rendered clearance
    // for this synthetic policy fixture; not the production mounted mesh claim.
    let render = [[0., 0.02, -0.1], [0.1, 0.02, 0.1], [-0.1, 0.02, 0.1]];
    let floor = [[-4., 0., -4.], [4., 0., -4.], [0., 0., 4.]];
    let deficit = rr_core::foot_support::support_lift_for_triangles(render, floor)
        .unwrap()
        .unwrap();
    assert!(
        deficit < 0.,
        "fixture render triangle is actually above Ground"
    );
    deficit
}
#[test]
fn either_actual_backend_type_override_prevents_padding_classification() {
    for override_foot in [true, false] {
        let mut s = scene();
        let captured = BTreeSet::from([s.floor]);
        let deficit = render_deficit();
        inspect(&mut s.app, |world, ctx| {
            let leaf = backend_leaf(ctx, s.foot, 1);
            let (classified, pair) =
                classify_padding(world, ctx, &leaf, s.floor, &captured, &[deficit]).unwrap();
            assert!(
                classified,
                "real child defaults differ from parent ALL: {pair}"
            );
            assert_eq!(pair["both_sides_type_test_or"], false);
            let c = ctx
                .colliders
                .colliders
                .get(ctx.colliders.entity2collider()[&s.foot])
                .unwrap();
            assert_eq!(
                c.active_collision_types().bits(),
                bevy_rapier3d::rapier::geometry::ActiveCollisionTypes::default().bits()
            );
        });
        let changed = if override_foot { s.foot } else { s.floor };
        s.app
            .world_mut()
            .entity_mut(changed)
            .insert(ActiveCollisionTypes::all());
        sync(&mut s.app);
        inspect(&mut s.app, |world, ctx| {
            let (classified, pair) = classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.floor,
                &captured,
                &[deficit],
            )
            .unwrap();
            assert!(
                !classified,
                "EITHER enabled backend side must stay strict: {pair}"
            );
            assert_eq!(pair["both_sides_type_test_or"], true);
        });
    }
}
#[test]
fn shin_foreign_and_uncovered_ground_never_receive_padding_classification() {
    let mut s = scene();
    let deficit = render_deficit();
    let captured = BTreeSet::from([s.floor, s.foreign]);
    inspect(&mut s.app, |world, ctx| {
        assert!(
            classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.floor,
                &captured,
                &[deficit]
            )
            .unwrap()
            .0
        );
        assert!(
            !classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 0),
                s.floor,
                &captured,
                &[deficit]
            )
            .unwrap()
            .0,
            "shin/path0 remains strict"
        );
        assert!(
            !classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.foreign,
                &captured,
                &[deficit]
            )
            .unwrap()
            .0,
            "foreign nonGround remains strict even when listed"
        );
        assert!(
            !classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.floor,
                &BTreeSet::new(),
                &[deficit]
            )
            .unwrap()
            .0,
            "missing source coverage remains strict"
        );
        assert!(
            !classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.floor,
                &captured,
                &[0.002]
            )
            .unwrap()
            .0,
            "actual render penetration remains strict"
        );
        assert!(
            !classify_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.floor,
                &captured,
                &[f64::NAN]
            )
            .unwrap()
            .0,
            "nonfinite proof remains strict"
        );
    });
}
#[test]
fn classified_ground_first_hit_cannot_hide_later_foreign_full_volume_hit() {
    let mut s = scene();
    let captured = BTreeSet::from([s.floor]);
    let deficit = render_deficit();
    inspect(&mut s.app, |world, ctx| {
        let leaf = backend_leaf(ctx, s.foot, 1);
        let from = Transform::from_xyz(0., 0.04, 0.);
        let to = Transform::from_xyz(3., 0.04, 0.);
        let foreign = |e, _: &bevy_rapier3d::rapier::geometry::Collider| e != s.foot;
        let initial = sweep(
            ctx,
            &from,
            &to,
            &leaf.shape,
            QueryFilter::default().exclude_sensors().predicate(&foreign),
        )
        .expect("actual Ground initial hit");
        assert_eq!(
            initial.0, s.floor,
            "precondition: Ground masks later static volume"
        );
        assert!(
            classify_padding(world, ctx, &leaf, s.floor, &captured, &[deficit, deficit])
                .unwrap()
                .0
        );
        let second = strict_sweep_after_padding(world, ctx, &leaf, &from, &to, &captured, &foreign)
            .expect("retained foreign full box");
        assert_eq!(second.0, s.foreign);
        assert!(second.1.time_of_impact > 0. && second.1.time_of_impact < 1.);
        assert!(!retained_after_padding(
            world, ctx, &leaf, s.floor, &captured
        ));
        assert!(retained_after_padding(
            world, ctx, &leaf, s.foreign, &captured
        ));
        assert!(
            retained_after_padding(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 0),
                s.floor,
                &captured
            ),
            "shin still sees Ground"
        );
    });
}
#[test]
fn production_gait_changes_forecast_bindings_and_matches_actual_parent_propagation() {
    // Real TransformPlugin propagation of the SAME production pure bindings.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin));
    let root_pose = Transform::from_xyz(3., 5., 6000.).with_rotation(Quat::from_rotation_y(0.31));
    let root = app.world_mut().spawn(root_pose).id();
    let (upper0, lower0) = mounted::leg_bind(5, 2, 0.);
    let upper = app.world_mut().spawn((upper0, ChildOf(root))).id();
    let lower = app.world_mut().spawn((lower0, ChildOf(upper))).id();
    app.update();
    let at0 = *app.world().get::<GlobalTransform>(lower).unwrap();
    assert_eq!(
        at0.affine(),
        node_global(Binding::Lower { leg: 2 }, 5, 0., root_pose).affine()
    );
    let phase = 0.37;
    let (upper1, lower1) = mounted::leg_bind(5, 2, phase);
    *app.world_mut().get_mut::<Transform>(upper).unwrap() = upper1;
    *app.world_mut().get_mut::<Transform>(lower).unwrap() = lower1;
    app.update();
    let at1 = *app.world().get::<GlobalTransform>(lower).unwrap();
    assert_eq!(
        at1.affine(),
        node_global(Binding::Lower { leg: 2 }, 5, phase, root_pose).affine()
    );
    assert_ne!(
        at0.affine(),
        at1.affine(),
        "frozen initial binding must fail this phase"
    );
    let authored = mounted::lower_leg_collider();
    let (hoof_pose, hoof_shape) = &authored.raw.as_compound().unwrap().shapes()[1];
    let leaf = Leaf {
        entity: lower,
        binding: Binding::Lower { leg: 2 },
        node_to_backend: Transform::IDENTITY,
        child: as_transform(hoof_pose),
        shape: Collider::from(hoof_shape.clone()),
        path: vec![1],
        policy: json!({}),
    };
    let capture = Capture {
        target: root,
        index: 5,
        leaves: vec![],
        captured_phase: 0.,
        rows: vec![],
    };
    let actual_decomposed = at1.mul_transform(leaf.child).compute_transform();
    let actual = capture.leaf_pose(&leaf, root_pose, phase).unwrap();
    // Physical query pose keeps the actual parent-propagated position/rotation.
    // Decomposition scale is a numerical artifact, not an authored local scale.
    assert_eq!(actual.translation, actual_decomposed.translation);
    assert_eq!(actual.rotation, actual_decomposed.rotation);
    assert_eq!(actual.scale, Vec3::ONE);
    assert_ne!(capture.leaf_pose(&leaf, root_pose, 0.).unwrap(), actual);
}

#[test]
fn actual_backend_hoof_shape_or_local_pose_override_cannot_keep_padding_classification() {
    use bevy_rapier3d::parry::shape::SharedShape;
    for changed_field in ["half_extents", "child_pose", "shape_type"] {
        let mut s = scene();
        let captured = BTreeSet::from([s.floor]);
        let deficit = render_deficit();
        let original_leaf = inspect(&mut s.app, |world, ctx| {
            let leaf = backend_leaf(ctx, s.foot, 1);
            assert!(
                classify_padding(world, ctx, &leaf, s.floor, &captured, &[deficit])
                    .unwrap()
                    .0
            );
            leaf
        });
        let authored = mounted::lower_leg_collider();
        let mut children = authored.raw.as_compound().unwrap().shapes().to_vec();
        let half = children[1].1.as_cuboid().unwrap().half_extents;
        match changed_field {
            "half_extents" => children[1].1 = SharedShape::cuboid(half.x * 2., half.y, half.z),
            "child_pose" => children[1].0.translation.y += half.y,
            "shape_type" => children[1].1 = SharedShape::ball(half.max_element()),
            _ => unreachable!(),
        }
        s.app
            .world_mut()
            .entity_mut(s.foot)
            .insert(Collider::from(SharedShape::compound(children)));
        sync(&mut s.app);
        inspect(&mut s.app, |world, ctx| {
            let current = backend_leaf(ctx, s.foot, 1);
            assert!(
                !known_padding_leaf(&current),
                "actual {changed_field} differs from shared factory hoof"
            );
            assert!(
                !classify_padding(world, ctx, &current, s.floor, &captured, &[deficit])
                    .unwrap()
                    .0
            );
            assert!(
                !classify_padding(world, ctx, &original_leaf, s.floor, &captured, &[deficit])
                    .unwrap()
                    .0,
                "stale captured leaf must not hide current backend {changed_field} override"
            );
            assert!(retained_after_padding(
                world, ctx, &current, s.floor, &captured
            ));
            assert!(retained_after_padding(
                world,
                ctx,
                &original_leaf,
                s.floor,
                &captured
            ));
        });
    }
}

#[test]
fn exact_authored_scale_override_is_rejected_but_unscaled_affine_roundoff_is_not() {
    let mut world = World::new();
    let root_pose = Transform::from_xyz(3., 5., 6000.).with_rotation(Quat::from_rotation_y(0.31));
    let root = world.spawn(root_pose).id();
    let (upper_pose, lower_pose) = mounted::leg_bind(5, 2, 0.37);
    let upper = world.spawn((upper_pose, ChildOf(root))).id();
    let lower = world.spawn((lower_pose, ChildOf(upper))).id();
    assert!(check_authored_chain(&world, root, lower).is_ok());
    let derived = node_global(Binding::Lower { leg: 2 }, 5, 0.37, root_pose).compute_transform();
    let rigid = rigid_from_derived(derived).unwrap();
    assert_eq!(rigid.translation, derived.translation);
    assert_eq!(rigid.rotation, derived.rotation);
    assert_eq!(rigid.scale, Vec3::ONE);
    // No epsilon acceptance: even the next f32 above ONE is real authored scale.
    for entity in [root, upper, lower] {
        world.get_mut::<Transform>(entity).unwrap().scale.x = 1.0_f32.next_up();
        assert!(check_authored_chain(&world, root, lower).is_err());
        world.get_mut::<Transform>(entity).unwrap().scale = Vec3::ONE;
        assert!(check_authored_chain(&world, root, lower).is_ok());
    }
    let authored = mounted::lower_leg_collider();
    let (child, shape) = &authored.raw.as_compound().unwrap().shapes()[1];
    let leaf = Leaf {
        entity: lower,
        binding: Binding::Lower { leg: 2 },
        node_to_backend: Transform::IDENTITY,
        child: as_transform(child),
        shape: Collider::from(shape.clone()),
        path: vec![1],
        policy: json!({}),
    };
    let capture = Capture {
        target: root,
        index: 5,
        leaves: vec![],
        captured_phase: 0.,
        rows: vec![],
    };
    let mut scaled_root = root_pose;
    scaled_root.scale.z = 1.0_f32.next_up();
    assert!(capture.leaf_pose(&leaf, scaled_root, 0.37).is_err());
    let mut scaled_child = leaf;
    scaled_child.child.scale.z = 1.0_f32.next_up();
    assert!(capture.leaf_pose(&scaled_child, root_pose, 0.37).is_err());
}

#[test]
fn current_live_leaf_query_classifies_only_verified_disabled_hoof_padding() {
    let mut s = scene();
    s.app.init_resource::<SimulationClock>();
    let captured = BTreeSet::from([s.floor]);
    let deficit = render_deficit();
    inspect(&mut s.app, |world, ctx| {
        let mut rows = Vec::new();
        assert!(
            live_leaf_static_clear(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.foot,
                &captured,
                deficit,
                &mut rows
            )
            .is_ok()
        );
        assert!(
            !rows.is_empty(),
            "live raw padded hit must remain explicitly reported"
        );
        assert!(rows.iter().any(|row| row["full_box_overlap"] == true));
        assert!(
            live_leaf_static_clear(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.foot,
                &captured,
                0.001,
                &mut rows
            )
            .is_err(),
            "real render penetration stays RED"
        );
    });
    s.app
        .world_mut()
        .entity_mut(s.floor)
        .insert(ActiveCollisionTypes::all());
    sync(&mut s.app);
    inspect(&mut s.app, |world, ctx| {
        assert!(
            live_leaf_static_clear(
                world,
                ctx,
                &backend_leaf(ctx, s.foot, 1),
                s.foot,
                &captured,
                deficit,
                &mut Vec::new()
            )
            .is_err(),
            "enabled Ground pair stays strict during LIVE check too"
        );
    });
}
