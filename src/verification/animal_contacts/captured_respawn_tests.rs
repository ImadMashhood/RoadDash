//! Frozen geometry replay of real failed Cow standing-admission attempts.
//! This is a stationary query/lifecycle control, not a crash trajectory replay.
use super::*;

struct Captured {
    tick: u64,
    position: [u32; 3],
    rotation: [u32; 4],
    half: [u32; 3],
    offset: [u32; 3],
}
fn vector(bits: [u32; 3]) -> Vec3 {
    Vec3::from_array(bits.map(f32::from_bits))
}
fn standing_pose() -> Transform {
    Transform::from_translation(vector(SPAWN_POSITION))
        .with_rotation(Quat::from_array(SPAWN_ROTATION.map(f32::from_bits)))
}
fn standing_shape() -> Collider {
    Collider::compound(vec![(
        Vec3::new(0., 0.9, 0.),
        Quat::IDENTITY,
        Collider::cuboid(1.1, 0.7, 0.5),
    )])
}
fn blocker(case: &Captured) -> (Transform, Collider) {
    let half = vector(case.half);
    (
        Transform::from_translation(vector(case.position))
            .with_rotation(Quat::from_array(case.rotation.map(f32::from_bits))),
        Collider::compound(vec![(
            vector(case.offset),
            Quat::IDENTITY,
            Collider::cuboid(half.x, half.y, half.z),
        )]),
    )
}

// Actual first Wreck (1221) and last remounted player (2182) from QUERY_FACTS.
// Exact IEEE754 fields, with no quaternion normalization or easier pose search.
// Original capture SHA256: 44fe3b64d92ecdc4f96149b9a5a244335668cdb6683c404c7056832af0c82b09
const SPAWN_POSITION: [u32; 3] = [0xc3f34be5, 0x42bc3640, 0x45f1b88e];
const SPAWN_ROTATION: [u32; 4] = [0x00000000, 0x3de3dfc4, 0x00000000, 0x3f7e690e];
const CASES: [Captured; 2] = [
    Captured {
        tick: 1221,
        position: [0xc3f373ca, 0x42bc9268, 0x45f1b622],
        rotation: [0xbebba51b, 0x3ecd8964, 0x3f135240, 0xbf1c6c89],
        half: [0x3e6147ae, 0x3f266666, 0x3f8f5c29],
        offset: [0x00000000, 0x3f59999a, 0x00000000],
    },
    Captured {
        tick: 2182,
        position: [0xc3f372ca, 0x42bc218e, 0x45f1b66a],
        rotation: [0xbd053a21, 0x3ddf508f, 0x3b6ac3c0, 0x3f7e55ed],
        half: [0x3eb851ec, 0x3e8f5c29, 0x3f866666],
        offset: [0x00000000, 0x3f400000, 0x00000000],
    },
];

fn registered_pose(world: &mut World, entity: Entity) -> bevy_rapier3d::rapier::math::Pose {
    let mut state = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let context = state.get(world).unwrap();
    let context = context.single().unwrap();
    let handle = context.rigidbody_set.entity2body().get(&entity).unwrap();
    *context
        .rigidbody_set
        .bodies
        .get(*handle)
        .unwrap()
        .position()
}

#[derive(Resource)]
struct RestorationRequest {
    owner: Entity,
    requested: Option<Transform>,
}

fn record_restoration_request(
    mut request: ResMut<RestorationRequest>,
    actors: Query<(&Npc, &Transform)>,
) {
    if request.requested.is_none()
        && let Ok((npc, transform)) = actors.get(request.owner)
        && npc.active()
    {
        // Observe the actual production request before adapter synchronization.
        // This does not assign any actor or backend state.
        assert_eq!(*transform, npc.spawn);
        request.requested = Some(*transform);
    }
}

#[test]
fn actual_failed_standing_shapes_overlap_even_without_proxy_inflation() {
    let standing = standing_pose();
    let shape = standing_shape();
    for case in &CASES {
        let (other, collider) = blocker(case);
        let contact = bevy_rapier3d::parry::query::contact(
            &pose(&standing),
            shape.raw.as_ref(),
            &pose(&other),
            collider.raw.as_ref(),
            0.,
        )
        .expect("captured complete compound pair is supported")
        .expect("actual standing geometry is genuinely occupied");
        assert!(
            contact.dist < 0.,
            "captured tick {} was not a proxy-only obstruction",
            case.tick
        );
        assert!(
            bevy_rapier3d::parry::query::intersection_test(
                &pose(&standing),
                shape.raw.as_ref(),
                &pose(&other),
                collider.raw.as_ref()
            )
            .unwrap()
            .intersecting
        );
    }
}

#[test]
fn production_standing_gate_refuses_captured_blockers_then_recovers_after_absence() {
    for enabled in [false, true] {
        for case in &CASES {
            let mut app = crate::game::tests::simulation();
            app.insert_resource(crate::biomechanics::Settings {
                enabled,
                ..default()
            });
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let (blocker_pose, blocker_shape) = blocker(case);
            // Freeze the captured instantaneous obstacle in this replay. Its
            // original native Dynamic trajectory is not re-enacted or retuned.
            let obstacle = app
                .world_mut()
                .spawn((RigidBody::Fixed, blocker_shape, blocker_pose))
                .id();
            for _ in 0..3 {
                app.update();
            }
            // Registration passes the captured authoring quaternion through
            // the installed adapter. Freeze that observed registered state
            // before invoking the NPC gate; the gate must not move it.
            let registered_transform = *app.world().get::<Transform>(obstacle).unwrap();
            let registered_backend = registered_pose(app.world_mut(), obstacle);
            assert_eq!(registered_transform.translation, blocker_pose.translation);
            assert_eq!(registered_backend.translation, blocker_pose.translation);
            let spawn = standing_pose();
            let mut npc = Npc::new(crate::npc::NpcKind::Cow, spawn);
            npc.retired_awaiting_clear = true;
            npc.elapsed = 19.;
            let owner = app
                .world_mut()
                .spawn((
                    npc,
                    spawn,
                    Visibility::Hidden,
                    RigidBody::KinematicPositionBased,
                    standing_shape(),
                    ColliderDisabled,
                    RigidBodyDisabled,
                ))
                .id();
            app.insert_resource(crate::npc::RespawnProbe::new(owner))
                .insert_resource(RestorationRequest {
                    owner,
                    requested: None,
                })
                .add_systems(
                    FixedUpdate,
                    record_restoration_request
                        .after(crate::npc::knockdowns)
                        .before(PhysicsSet::SyncBackend),
                );
            for _ in 0..3 {
                app.update();
            }
            let npc = app.world().get::<Npc>(owner).unwrap();
            assert!(!npc.active() && npc.retired_awaiting_clear && npc.parts.is_empty());
            assert!(app.world().get::<ColliderDisabled>(owner).is_some());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_some());
            assert!(
                app.world()
                    .resource::<RestorationRequest>()
                    .requested
                    .is_none()
            );
            let rows = app.world().resource::<crate::npc::RespawnProbe>().rows();
            assert!(!rows.is_empty(), "must observe the actual production gate");
            assert_eq!(rows[0]["original_gate_occupied"], true);
            assert_eq!(
                rows[0]["original_first_blocker"]["entity"],
                obstacle.to_bits(),
                "the production callback must identify this captured obstacle"
            );
            assert_eq!(
                rows[0]["actual_root_vs_original_first_blocker"]["intersection"]["intersecting"],
                true,
                "production diagnostics must corroborate genuine complete-root overlap"
            );
            assert_eq!(
                *app.world().get::<Transform>(obstacle).unwrap(),
                registered_transform
            );
            assert_eq!(
                registered_pose(app.world_mut(), obstacle),
                registered_backend
            );
            // Removal is a clearly declared absence control, never a native
            // cleanup shortcut or an authority write in the production game.
            app.world_mut().entity_mut(obstacle).despawn();
            for _ in 0..60 {
                app.update();
                if app.world().get::<Npc>(owner).unwrap().active() {
                    break;
                }
            }
            let npc = app.world().get::<Npc>(owner).unwrap();
            assert!(npc.active() && !npc.retired_awaiting_clear && npc.parts.is_empty());
            assert_eq!(
                app.world().resource::<RestorationRequest>().requested,
                Some(spawn),
                "production must request the immutable original spawn before synchronization"
            );
            assert_eq!(app.world().get::<Npc>(owner).unwrap().spawn, spawn);
            let actual_backend = registered_pose(app.world_mut(), owner);
            assert_eq!(actual_backend.translation, spawn.translation);
            assert_eq!(
                *app.world().get::<Transform>(owner).unwrap(),
                bevy_rapier3d::utils::iso_to_transform(&actual_backend),
                "a parentless restored actor must match the installed adapter's exact writeback"
            );
            // The production teleport queues the direct Pose3/Rot3 conversion.
            // A changed GlobalTransform can also update the kinematic target
            // through compute_transform(), exactly as the installed adapter does.
            // Assert those two explicit conversion paths, never an angle tolerance.
            let direct = bevy_rapier3d::rapier::math::Pose3::from_parts(
                spawn.translation.to_array().into(),
                bevy_rapier3d::rapier::math::Rot3::from_xyzw(
                    spawn.rotation.x,
                    spawn.rotation.y,
                    spawn.rotation.z,
                    spawn.rotation.w,
                ),
            );
            let global = GlobalTransform::from(spawn).compute_transform();
            let projected =
                bevy_rapier3d::rapier::math::Pose::from_parts(global.translation, global.rotation);
            assert!(
                actual_backend.rotation == direct.rotation
                    || actual_backend.rotation == projected.rotation,
                "restored rotation must equal an exact installed-adapter path"
            );
            assert!(app.world().get::<ColliderDisabled>(owner).is_none());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_none());
            assert_eq!(
                app.world()
                    .resource::<crate::npc::RespawnProbe>()
                    .rows()
                    .last()
                    .unwrap()["original_gate_occupied"],
                false
            );
        }
    }
}
