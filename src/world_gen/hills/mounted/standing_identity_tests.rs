use super::*;
use bevy::{
    ecs::world::CommandQueue,
    mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
};
fn fixture() -> (World, Entity, Handle<Mesh>, Mesh) {
    let mut world = World::new();
    let original = body(5).mesh();
    let mut meshes = Assets::default();
    let mesh = meshes.add(original.clone());
    world.insert_resource(meshes);
    world.insert_resource(Assets::<SkinnedMeshInverseBindposes>::default());
    let pose = Transform::from_xyz(5000., 12., -3000.).with_rotation(Quat::from_euler(
        EulerRot::XYZ,
        0.1,
        1.2,
        -0.2,
    ));
    let root = world
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d::<StandardMaterial>(Handle::default()),
            pose,
            GlobalTransform::from(pose),
            RigidBody::KinematicPositionBased,
            Collider::cuboid(0.4, 1., 1.),
        ))
        .id();
    (world, root, mesh, original)
}
#[test]
fn visible_identity_skin_preserves_every_old_attribute_handle_entity_and_physical_field() {
    let (mut world, root, handle, original) = fixture();
    let entities = world.entities().len();
    let mesh_count = world.resource::<Assets<Mesh>>().len();
    let before = (
        world.get::<Transform>(root).copied(),
        format!("{:?}", world.get::<RigidBody>(root)),
        format!("{:?}", world.get::<Collider>(root)),
        world
            .get::<MeshMaterial3d<StandardMaterial>>(root)
            .unwrap()
            .0
            .id(),
    );
    assert!(apply_standing_identity_skin(&mut world, &[root]));
    assert_eq!(world.entities().len(), entities);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), mesh_count);
    assert_eq!(
        world
            .resource::<Assets<SkinnedMeshInverseBindposes>>()
            .len(),
        1
    );
    assert_eq!(
        before,
        (
            world.get::<Transform>(root).copied(),
            format!("{:?}", world.get::<RigidBody>(root)),
            format!("{:?}", world.get::<Collider>(root)),
            world
                .get::<MeshMaterial3d<StandardMaterial>>(root)
                .unwrap()
                .0
                .id()
        )
    );
    assert_eq!(world.get::<Mesh3d>(root).unwrap().0.id(), handle.id());
    assert!(world.get::<ChildOf>(root).is_none());
    assert!(
        world
            .get::<bevy::camera::visibility::NoFrustumCulling>(root)
            .is_none()
    );
    let skin = world.get::<SkinnedMesh>(root).unwrap();
    assert_eq!(skin.joints, vec![root]);
    let inverse = world
        .resource::<Assets<SkinnedMeshInverseBindposes>>()
        .get(&skin.inverse_bindposes)
        .unwrap();
    assert_eq!(inverse.len(), 1);
    assert_eq!(inverse[0], Mat4::IDENTITY);
    let current = world.resource::<Assets<Mesh>>().get(&handle).unwrap();
    for attribute in [
        Mesh::ATTRIBUTE_POSITION,
        Mesh::ATTRIBUTE_NORMAL,
        Mesh::ATTRIBUTE_UV_0,
        Mesh::ATTRIBUTE_COLOR,
    ] {
        assert_eq!(current.attribute(attribute), original.attribute(attribute));
    }
    assert_eq!(
        format!("{:?}", current.indices()),
        format!("{:?}", original.indices())
    );
    let Some(VertexAttributeValues::Uint16x4(indices)) =
        current.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        panic!("actual joint attributes")
    };
    assert!(indices.iter().all(|j| *j == [0; 4]));
    let Some(VertexAttributeValues::Float32x4(weights)) =
        current.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        panic!("actual weights")
    };
    assert!(weights.iter().all(|w| *w == [1., 0., 0., 0.]));
    // An accidental second invocation must not allocate or reconfigure anything.
    assert!(!apply_standing_identity_skin(&mut world, &[root]));
    assert_eq!(
        world
            .resource::<Assets<SkinnedMeshInverseBindposes>>()
            .len(),
        1
    );
}
#[test]
fn same_root_world_skin_transforms_vertices_once_and_preserves_rigid_bounds() {
    let (mut world, root, handle, original) = fixture();
    assert!(apply_standing_identity_skin(&mut world, &[root]));
    let Some(VertexAttributeValues::Float32x3(points)) =
        original.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("original positions")
    };
    for yaw in [0., 0.7, std::f32::consts::PI] {
        let global = GlobalTransform::from(
            Transform::from_xyz(5000., 12., -3000.).with_rotation(Quat::from_rotation_y(yaw)),
        );
        *world.get_mut::<GlobalTransform>(root).unwrap() = global;
        let skin = world.get::<SkinnedMesh>(root).unwrap();
        let inverse = world
            .resource::<Assets<SkinnedMeshInverseBindposes>>()
            .get(&skin.inverse_bindposes)
            .unwrap();
        let actual_joint = world
            .get::<GlobalTransform>(skin.joints[0])
            .unwrap()
            .to_matrix();
        let matrix = actual_joint * inverse[0];
        let expected = global.to_matrix();
        let mut old_min = Vec3::splat(f32::INFINITY);
        let mut old_max = Vec3::splat(f32::NEG_INFINITY);
        let mut new_min = old_min;
        let mut new_max = old_max;
        for point in points {
            let p = Vec3::from_array(*point);
            let old = expected.transform_point3(p);
            let new = matrix.transform_point3(p);
            assert_eq!(old, new);
            old_min = old_min.min(old);
            old_max = old_max.max(old);
            new_min = new_min.min(new);
            new_max = new_max.max(new);
        }
        assert_eq!((old_min, old_max), (new_min, new_max));
        assert_eq!(world.get::<Mesh3d>(root).unwrap().0.id(), handle.id());
    }
}
#[test]
fn preflight_invalid_second_handle_does_not_half_configure_first_root_or_allocate_bind() {
    let (mut world, first, handle, _) = fixture();
    let second = world
        .spawn((Mesh3d(Handle::default()), Transform::IDENTITY))
        .id();
    assert!(!apply_standing_identity_skin(&mut world, &[first, second]));
    assert_eq!(
        world
            .resource::<Assets<SkinnedMeshInverseBindposes>>()
            .len(),
        0
    );
    assert!(world.get::<SkinnedMesh>(first).is_none());
    assert!(world.get::<SkinnedMesh>(second).is_none());
    let mesh = world.resource::<Assets<Mesh>>().get(&handle).unwrap();
    assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX));
    assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT));
}
#[test]
fn actual_pure_factory_without_render_asset_resources_keeps_original_plain_path() {
    let mut world = World::new();
    let mut queue = CommandQueue::default();
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::default();
    let track = Track::hills().unwrap();
    let support = super::tests::support_for_tests();
    spawn(
        &mut Commands::new(&mut queue, &world),
        &mut meshes,
        &mut materials,
        &track,
        support,
    );
    let count = meshes.len();
    queue.apply(&mut world);
    assert_eq!(world.query::<&Mounted>().iter(&world).count(), COUNT);
    assert_eq!(meshes.len(), count);
    assert_eq!(world.query::<&SkinnedMesh>().iter(&world).count(), 0);
    assert!(!world.contains_resource::<Assets<SkinnedMeshInverseBindposes>>());
    for mesh in world
        .query_filtered::<&Mesh3d, With<Mounted>>()
        .iter(&world)
    {
        let mesh = meshes.get(&mesh.0).unwrap();
        assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX));
        assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT));
    }
}
