use super::*;
use bevy::ecs::world::CommandQueue;
fn positions(mesh: &Mesh) -> &[[f32; 3]] {
    let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("actual positions required")
    };
    values
}
fn evaluated(mesh: &Mesh, body: &[Mat4], inverse: &[Mat4]) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Uint16x4(indices)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        panic!("actual skin indices required")
    };
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        panic!("actual weights required")
    };
    positions(mesh)
        .iter()
        .zip(indices)
        .zip(weights)
        .map(|((p, j), w)| {
            assert!(w.iter().all(|v| v.is_finite() && *v >= 0.));
            assert!((w.iter().sum::<f32>() - 1.).abs() <= f32::EPSILON);
            (0..4)
                .map(|k| {
                    (body[j[k] as usize] * inverse[j[k] as usize])
                        .transform_point3(Vec3::from_array(*p))
                        * w[k]
                })
                .sum()
        })
        .collect()
}
#[test]
fn original_standing_geometry_and_colors_remain_exact_and_fall_has_no_cowboy() {
    for index in 0..2 {
        let old = legacy_body(index).mesh();
        let new = super::super::body(index).mesh();
        assert_eq!(
            old.attribute(Mesh::ATTRIBUTE_POSITION),
            new.attribute(Mesh::ATTRIBUTE_POSITION)
        );
        assert_eq!(
            old.attribute(Mesh::ATTRIBUTE_COLOR),
            new.attribute(Mesh::ATTRIBUTE_COLOR)
        );
        assert_eq!(
            format!("{:?}", old.indices()),
            format!("{:?}", new.indices())
        );
        let horse = super::super::horse_surface(index).0.mesh();
        assert!(horse.count_vertices() < old.count_vertices());
        // No seated head/hat at y2.8+: horse ears end2.56, copied exact geometry.
        assert!(positions(&horse).iter().all(|p| p[1] < 2.8));
    }
}
#[test]
fn current_stride_neutral_skin_matches_original_authored_world_vertices() {
    let mut meshes = Assets::default();
    let library = prebuild(&mut meshes, Handle::default());
    let origin = Transform::from_xyz(50., 12., -80.).with_rotation(Quat::from_rotation_y(0.7));
    let physical = physical_bind(origin);
    for phase in [0., 0.37, 1.91, 4.8] {
        let limbs = std::array::from_fn(|leg| super::super::leg_bind(5, leg, phase));
        let pieces = piece_bind(origin, &limbs);
        for (mesh, piece) in library.palettes[1].iter().zip(pieces) {
            let mesh = meshes.get(mesh).unwrap();
            let result = evaluated(mesh, &physical, &inverse_binds(&physical, piece));
            for (p, actual) in positions(mesh).iter().zip(result) {
                let expected = piece.transform_point3(Vec3::from_array(*p));
                // Matrix f32 operations only: no geometry/physics tolerance.
                assert!(actual.abs_diff_eq(
                    expected,
                    64. * f32::EPSILON * expected.abs().max_element().max(1.)
                ));
            }
        }
    }
}
#[test]
fn semantic_caps_share_exact_joint_transform_under_relative_body_rotations() {
    let origin = Transform::IDENTITY;
    let rest = physical_bind(origin);
    for leg in 0..4 {
        let (upper, lower) = leg_bodies(leg);
        let (a, b) = super::super::leg_bind(5, leg, 0.73);
        let a = a.to_matrix();
        let b = a * b.to_matrix();
        let mut moved = rest.clone();
        moved[0] *= Mat4::from_rotation_z(0.8);
        moved[upper] *= Mat4::from_rotation_x(-0.7);
        moved[lower] *= Mat4::from_rotation_z(0.9);
        let shared = a.transform_point3(-Vec3::Y * 0.48);
        assert!(shared.abs_diff_eq(b.transform_point3(Vec3::ZERO), f32::EPSILON));
        let (_, w) = upper_weights(-0.48, upper, lower);
        assert_eq!(w, [0., 1., 0., 0.]);
        let knee = (moved[lower] * rest[lower].inverse()).transform_point3(shared);
        let upper_end =
            (moved[lower] * inverse_binds(&rest, a)[lower]).transform_point3(-Vec3::Y * 0.48);
        let lower_start =
            (moved[lower] * inverse_binds(&rest, b)[lower]).transform_point3(Vec3::ZERO);
        assert!(knee.abs_diff_eq(upper_end, 8. * f32::EPSILON));
        assert!(upper_end.abs_diff_eq(lower_start, 8. * f32::EPSILON));
        let (_, proximal) = upper_weights(0., upper, lower);
        assert_eq!(proximal, [1., 0., 0., 0.]);
    }
}
fn physical_snapshot(world: &mut World, owner: Entity) -> Vec<String> {
    let mut rows = world
        .query::<(
            Entity,
            &crate::recovery::OwnedBody,
            &Transform,
            &RigidBody,
            &Collider,
            &ColliderMassProperties,
            &Velocity,
            &Damping,
            Option<&ImpulseJoint>,
            Option<&Friction>, Option<&Restitution>, Option<&Ccd>,
        )>()
        .iter(world)
        .filter(|(_, b, ..)| b.owner == owner)
        .map(|(e, b, t, r, c, m, v, d, j, friction, restitution, ccd)| {
            format!(
                "{e:?}:owner{:?}:ragdoll{}:{t:?}:{r:?}:{c:?}:{m:?}:{v:?}:{d:?}:{j:?}:{friction:?}:{restitution:?}:{ccd:?}",
                b.owner,
                b.kind == crate::recovery::BodyKind::Ragdoll
            )
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows
}
#[test]
fn presentation_preserves_actual_physical_batches_and_cleans_retired_generations_both_rigs() {
    for anatomical in [false, true] {
        let mut app = crate::game::tests::simulation();
        app.world_mut()
            .resource_mut::<crate::biomechanics::Settings>()
            .enabled = anatomical;
        let origin = Transform::from_xyz(0., 8., 0.);
        let owner = app
            .world_mut()
            .spawn((
                crate::npc::Npc::new(crate::npc::NpcKind::Cow, origin),
                origin,
                Mounted {
                    index: 5,
                    last_elapsed: 0.,
                    phase_delay: 0.,
                    cowboy_parts: Vec::new(),
                    support: super::super::tests::support_for_tests(),
                },
            ))
            .id();
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, app.world());
        let horse =
            crate::npc::cow_ragdoll_physical(&mut commands, owner, &origin, Vec3::X * 8., None);
        let rider = crate::recovery::humanoid_with_prop_physical(
            &mut commands,
            owner,
            4,
            origin.translation + Vec3::Y * 0.53,
            origin.rotation,
            Vec3::X * 8.,
            None,
        );
        queue.apply(app.world_mut());
        app.world_mut()
            .get_mut::<crate::npc::Npc>(owner)
            .unwrap()
            .parts = horse.clone();
        app.world_mut()
            .get_mut::<Mounted>(owner)
            .unwrap()
            .cowboy_parts = rider;
        crate::biomechanics::initialize(app.world_mut());
        let before = physical_snapshot(app.world_mut(), owner);
        assert_eq!(before.len(), 10 + if anatomical { 16 } else { 11 });
        let mut meshes = Assets::default();
        let library = prebuild(&mut meshes, Handle::default());
        let mut binds = Assets::default();
        let mut queue = CommandQueue::default();
        assert!(attach(
            &mut Commands::new(&mut queue, app.world()),
            &library,
            &mut binds,
            owner,
            &horse,
            origin,
            5,
            &std::array::from_fn(|leg| super::super::leg_bind(5, leg, 0.73))
        ));
        queue.apply(app.world_mut());
        assert_eq!(before, physical_snapshot(app.world_mut(), owner));
        assert_eq!(
            app.world_mut()
                .query_filtered::<&HorseFallSkin, With<bevy::camera::visibility::NoFrustumCulling>>(
                )
                .iter(app.world())
                .count(),
            9
        );
        assert_eq!(
            app.world_mut()
                .query::<&HorseFallSkin>()
                .iter(app.world())
                .count(),
            9
        );
        let parts = app
            .world_mut()
            .query::<(Entity, &crate::recovery::OwnedBody)>()
            .iter(app.world())
            .filter_map(|(e, b)| (b.owner == owner).then_some(e))
            .collect::<Vec<_>>();
        for e in parts {
            app.world_mut().entity_mut(e).despawn();
        }
        assert_eq!(
            app.world_mut()
                .query::<&HorseFallSkin>()
                .iter(app.world())
                .count(),
            0
        );
        // Reused entity indices must not resurrect stale visual joints/skins.
        for _ in 0..64 {
            app.world_mut().spawn_empty();
        }
        assert_eq!(
            app.world_mut()
                .query::<&HorseFallSkin>()
                .iter(app.world())
                .count(),
            0
        );
    }
}

// Frozen original body factory: byte-for-byte source control except function name.
fn legacy_body(index: usize) -> Model {
    let mut m = Model::default();
    let hide = if index.is_multiple_of(2) {
        [0.35, 0.16, 0.075]
    } else {
        [0.64, 0.45, 0.25]
    };
    let dark = [0.085, 0.055, 0.035];
    let leather = [0.20, 0.095, 0.04];
    m.ellipsoid(Vec3::new(0., 1.35, 0.), Vec3::new(0.42, 0.46, 1.), hide, 0.);
    m.rod(
        Vec3::new(0., 1.45, 0.55),
        Vec3::new(0., 2.08, 0.85),
        0.27,
        hide,
    );
    m.ellipsoid(
        Vec3::new(0., 2.1, 1.08),
        Vec3::new(0.23, 0.24, 0.48),
        hide,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 1.98, 1.46),
        Vec3::new(0.23, 0.17, 0.20),
        dark,
        0.,
    );
    for side in [-1., 1.] {
        m.rod(
            Vec3::new(side * 0.15, 2.25, 0.85),
            Vec3::new(side * 0.19, 2.56, 0.82),
            0.065,
            hide,
        );
        m.ellipsoid(
            Vec3::new(side * 0.218, 2.18, 1.1),
            Vec3::splat(0.035),
            [0.025, 0.02, 0.018],
            0.,
        );
    }
    m.rod(
        Vec3::new(0., 1.95, 0.67),
        Vec3::new(0., 1.45, 0.30),
        0.12,
        dark,
    );
    m.rod(
        Vec3::new(0., 1.55, -0.95),
        Vec3::new(0., 0.55, -1.2),
        0.10,
        dark,
    );
    m.ellipsoid(
        Vec3::new(0., 1.76, -0.10),
        Vec3::new(0.48, 0.14, 0.48),
        leather,
        0.,
    );
    // Seated cowboy silhouette: bent thighs around saddle, boots in stirrups,
    // upright shirt, bent elbows to reins, head and unmistakable broad brim.
    let shirt = if index.is_multiple_of(2) {
        [0.62, 0.19, 0.10]
    } else {
        [0.18, 0.36, 0.46]
    };
    let skin = [0.66, 0.43, 0.28];
    m.ellipsoid(
        Vec3::new(0., 2.08, -0.13),
        Vec3::new(0.29, 0.36, 0.19),
        shirt,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.62, -0.08),
        Vec3::new(0.15, 0.20, 0.15),
        skin,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.82, -0.08),
        Vec3::new(0.37, 0.045, 0.29),
        [0.72, 0.56, 0.32],
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.91, -0.08),
        Vec3::new(0.18, 0.12, 0.16),
        [0.72, 0.56, 0.32],
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.62, 0.075),
        Vec3::new(0.035, 0.05, 0.045),
        skin,
        0.,
    );
    for side in [-1., 1.] {
        m.ellipsoid(
            Vec3::new(side * 0.055, 2.68, 0.053),
            Vec3::new(0.018, 0.014, 0.014),
            dark,
            0.,
        );
    }
    for side in [-1., 1.] {
        m.rod(
            Vec3::new(side * 0.27, 2.31, -0.1),
            Vec3::new(side * 0.33, 2.08, 0.15),
            0.085,
            shirt,
        );
        m.rod(
            Vec3::new(side * 0.33, 2.08, 0.15),
            Vec3::new(side * 0.17, 2.01, 0.48),
            0.065,
            shirt,
        );
        m.ellipsoid(
            Vec3::new(side * 0.17, 2.01, 0.48),
            Vec3::splat(0.075),
            skin,
            0.,
        );
        m.rod(
            Vec3::new(side * 0.17, 2.01, 0.48),
            Vec3::new(side * 0.24, 2.02, 1.32),
            0.016,
            leather,
        );
    }
    m
}

#[derive(Resource)]
struct Selected(Entity);
fn read_actual(selected: Res<Selected>, limbs: LimbLocals) -> Option<[(Transform, Transform); 4]> {
    current_bindings(selected.0, 5, &limbs)
}
#[test]
fn actual_producer_inactive_stride_is_read_without_recomputing_attach_phase() {
    use bevy::ecs::system::RunSystemOnce;
    let mut app = crate::game::tests::simulation();
    app.insert_resource(crate::track::Track::hills().unwrap());
    app.world_mut().resource_mut::<crate::game::Race>().elapsed = 1.;
    let owner = app
        .world_mut()
        .spawn((
            Mounted {
                index: 5,
                last_elapsed: 0.,
                phase_delay: 0.,
                cowboy_parts: Vec::new(),
                support: super::super::tests::support_for_tests(),
            },
            crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
            Transform::IDENTITY,
        ))
        .id();
    for leg in 0..4 {
        let (a, b) = super::super::leg_bind(5, leg, 1.);
        let upper = app
            .world_mut()
            .spawn((
                MountedLimb {
                    index: 5,
                    leg,
                    lower: false,
                },
                a,
                ChildOf(owner),
            ))
            .id();
        app.world_mut().spawn((
            MountedLimb {
                index: 5,
                leg,
                lower: true,
            },
            b,
            ChildOf(upper),
        ));
    }
    app.insert_resource(Selected(owner));
    app.world_mut()
        .run_system_once(super::super::update)
        .unwrap();
    let before = app
        .world_mut()
        .run_system_once(read_actual)
        .unwrap()
        .unwrap();
    let part = app.world_mut().spawn(Transform::IDENTITY).id();
    app.world_mut()
        .get_mut::<crate::npc::Npc>(owner)
        .unwrap()
        .parts = vec![part];
    app.world_mut().resource_mut::<crate::game::Race>().elapsed = 1.5;
    app.world_mut()
        .run_system_once(super::super::update)
        .unwrap();
    assert_eq!(
        before,
        app.world_mut()
            .run_system_once(read_actual)
            .unwrap()
            .unwrap()
    );
    // Same index cannot steal another actor's current binding hierarchy.
    let wrong = app.world_mut().spawn_empty().id();
    app.insert_resource(Selected(wrong));
    assert!(
        app.world_mut()
            .run_system_once(read_actual)
            .unwrap()
            .is_none()
    );
}
#[test]
fn invalid_empty_registry_creates_no_skin_or_bind_assets() {
    let mut world = World::new();
    let owner = world.spawn_empty().id();
    let mut meshes = Assets::default();
    let library = prebuild(&mut meshes, Handle::default());
    let mut binds = Assets::default();
    let mut queue = CommandQueue::default();
    let limbs = std::array::from_fn(|leg| super::super::leg_bind(5, leg, 0.73));
    assert!(!attach(
        &mut Commands::new(&mut queue, &world),
        &library,
        &mut binds,
        owner,
        &[],
        Transform::IDENTITY,
        5,
        &limbs
    ));
    queue.apply(&mut world);
    assert!(binds.is_empty());
    assert_eq!(world.query::<&HorseFallSkin>().iter(&world).count(), 0);
}
