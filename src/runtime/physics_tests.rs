//! Adapter regression: idle presentation children cannot delay physical KCC input.
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

#[derive(Component)]
struct AnimatedChild;
fn animate(mut children: Query<&mut Transform, With<AnimatedChild>>) {
    for mut transform in &mut children {
        transform.translation.x += 0.001;
    }
}
fn kcc_trace(parented: bool, animated: bool) -> Vec<(Vec3, Vec3)> {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
    ))
    .insert_resource(Time::<Fixed>::from_hz(60.))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / 60.),
    ))
    .insert_resource(TimestepMode::Fixed {
        dt: 1. / 60.,
        substeps: 3,
    })
    .add_systems(Update, animate);
    app.world_mut().spawn((
        RigidBody::Fixed,
        Collider::cuboid(20., 0.5, 20.),
        Transform::from_xyz(0., -0.5, 0.),
    ));
    let root = app
        .world_mut()
        .spawn((
            RigidBody::KinematicPositionBased,
            Collider::capsule_y(0.65, 0.28),
            Transform::from_xyz(0., 0.95, 0.),
            KinematicCharacterController {
                translation: Some(Vec3::ZERO),
                custom_mass: Some(70.),
                apply_impulse_to_dynamic_bodies: false,
                offset: CharacterLength::Absolute(0.02),
                snap_to_ground: Some(CharacterLength::Absolute(0.3)),
                ..default()
            },
        ))
        .id();
    if parented {
        let mut child = app.world_mut().spawn(Transform::default());
        if animated {
            child.insert(AnimatedChild);
        }
        let child = child.id();
        app.world_mut().entity_mut(root).add_child(child);
    }
    for _ in 0..5 {
        app.update();
    }
    let mut trace = Vec::new();
    for tick in 0..12 {
        app.world_mut()
            .get_mut::<KinematicCharacterController>(root)
            .unwrap()
            .translation = Some(Vec3::X * 0.1);
        app.update();
        let transform = app.world().get::<Transform>(root).unwrap();
        let global = app
            .world()
            .get::<GlobalTransform>(root)
            .unwrap()
            .translation();
        let output = app
            .world()
            .get::<KinematicCharacterControllerOutput>(root)
            .unwrap();
        assert!(
            (output.effective_translation.x - 0.1).abs() < 1e-5,
            "fixture must produce real KCC motion"
        );
        assert!(
            (transform.translation.x - (tick + 1) as f32 * 0.1).abs() < 1e-5,
            "KCC writeback delayed by presentation hierarchy: parented={parented} animated={animated} tick={tick} local={transform:?} effective={:?}",
            output.effective_translation
        );
        assert!(transform.translation.distance(global) < 1e-6);
        trace.push((transform.translation, output.effective_translation));
    }
    trace
}
#[test]
fn idle_and_animated_children_preserve_immediate_fixed_kcc_writeback() {
    let bare = kcc_trace(false, false);
    let idle = kcc_trace(true, false);
    let animated = kcc_trace(true, true);
    for (tick, ((a, b), c)) in bare.iter().zip(&idle).zip(&animated).enumerate() {
        assert!(
            a.0.distance(b.0) < 1e-6 && a.0.distance(c.0) < 1e-6,
            "hierarchy changed physical motion at{tick}"
        );
        assert!(a.1.distance(b.1) < 1e-6 && a.1.distance(c.1) < 1e-6);
    }
}
