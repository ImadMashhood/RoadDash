//! UNRUN controlled differential fixture: captured owned geometry, authored test
//! support/sidewalk. This is not an exact Metro native-scene reconstruction.
use super::*;
use bevy::ecs::system::RunSystemOnce;

struct Fixture {
    app: App,
    owner: Entity,
    torso: Vec3,
    rotation: Quat,
    parts: Vec<Entity>,
    wreck: Entity,
    pads: Vec<Entity>,
    sidewalk_top: f32,
}
fn vector(value: &serde_json::Value) -> Vec3 {
    Vec3::from_array(serde_json::from_value(value.clone()).unwrap())
}
fn quaternion(value: &serde_json::Value) -> Quat {
    Quat::from_array(serde_json::from_value(value.clone()).unwrap())
}
fn fixture(airborne: bool, original_floor: bool, shared_wall: bool) -> Fixture {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("metro_upright_snapshot.json")).unwrap();
    let mut app = scene(Track::metropolis().unwrap());
    let owner = owner(&mut app);
    let lift = if airborne { Vec3::Y } else { Vec3::ZERO };
    let torso = vector(&data["torso"]) + lift;
    let rotation = quaternion(&data["rotation"]);
    let yaw = Quat::from_rotation_y((rotation * Vec3::Z).x.atan2((rotation * Vec3::Z).z));
    let base = vector(&data["torso"]);
    let floor = data["floor"].as_f64().unwrap() as f32;
    let sidewalk_top = data["sidewalk"].as_f64().unwrap() as f32 + lift.y;
    if original_floor {
        // CONTROLLED horizontal replacement for uncaptured Metro trimesh.
        // Shared-wall control deliberately keeps floor+wall in ONE collider.
        let shape = if shared_wall {
            Collider::compound(vec![
                (Vec3::ZERO, Quat::IDENTITY, Collider::cuboid(15., 0.1, 15.)),
                (
                    Vec3::new(0.8, 2.6, 0.),
                    Quat::IDENTITY,
                    Collider::cuboid(0.1, 2.5, 12.),
                ),
            ])
        } else {
            Collider::cuboid(15., 0.1, 15.)
        };
        app.world_mut().spawn((
            RigidBody::Fixed,
            world::Ground,
            shape,
            Transform::from_xyz(base.x, floor - 0.1, base.z).with_rotation(yaw),
        ));
    }
    // CONTROLLED raised sidewalk, clear initial station and first .6m ring.
    app.world_mut().spawn((
        RigidBody::Fixed,
        world::Ground,
        Collider::cuboid(1.4, 0.05, 4.5),
        Transform::from_translation(
            Vec3::new(base.x, sidewalk_top - 0.05, base.z) + yaw * Vec3::X * 2.3,
        )
        .with_rotation(yaw),
    ));
    let mut parts = Vec::new();
    let mut pads = Vec::new();
    for part in data["parts"].as_array().unwrap() {
        let position = vector(&part["position"]);
        let q = quaternion(&part["rotation"]);
        let shape = if part["kind"] == "cuboid" {
            let half = vector(&part["half_extents"]);
            if original_floor && half == Vec3::new(0.1, 0.06, 0.16) {
                // CONTROLLED sole pads certify geometric limb support without
                // inventing contacts in the native capture. 1mm initial overlap
                // is fixture setup, not a production collision tolerance.
                let mut lowest = position;
                for (axis, extent) in [(Vec3::X, half.x), (Vec3::Y, half.y), (Vec3::Z, half.z)] {
                    let axis = q * axis;
                    lowest -= axis * extent * if axis.y >= 0. { 1. } else { -1. };
                }
                pads.push(
                    app.world_mut()
                        .spawn((
                            RigidBody::Fixed,
                            world::Ground,
                            Collider::cuboid(0.04, 0.025, 0.04),
                            Transform::from_translation(lowest - Vec3::Y * 0.024),
                        ))
                        .id(),
                );
            }
            Collider::cuboid(half.x, half.y, half.z)
        } else {
            Collider::capsule_y(
                part["half_segment"].as_f64().unwrap() as f32,
                part["radius"].as_f64().unwrap() as f32,
            )
        };
        parts.push(
            app.world_mut()
                .spawn((
                    RigidBody::Fixed,
                    Velocity::zero(),
                    shape,
                    Transform::from_translation(position + lift).with_rotation(q),
                    OwnedBody {
                        owner,
                        kind: BodyKind::Ragdoll,
                    },
                ))
                .id(),
        );
    }
    let wreck = app
        .world_mut()
        .spawn((
            RigidBody::Dynamic,
            GravityScale(0.),
            LockedAxes::all(),
            Collider::compound(vec![(
                Vec3::Y * 0.85,
                Quat::IDENTITY,
                Collider::cuboid(0.22, 0.65, 1.12),
            )]),
            Transform::from_translation(vector(&data["wreck"]["position"]) + lift)
                .with_rotation(quaternion(&data["wreck"]["rotation"])),
            OwnedBody {
                owner,
                kind: BodyKind::Wreck,
            },
        ))
        .id();
    app.world_mut().get_mut::<Recovery>(owner).unwrap().wreck = Some(wreck);
    sync(&mut app);
    Fixture {
        app,
        owner,
        torso,
        rotation,
        parts,
        wreck,
        pads,
        sidewalk_top,
    }
}
impl Fixture {
    fn place(&mut self) -> Option<Vec3> {
        let owner = self.owner;
        let torso = self.torso;
        let rotation = self.rotation;
        let wreck = self.wreck;
        let parts = self.parts.clone();
        let poses: Vec<_> = parts
            .iter()
            .chain(std::iter::once(&wreck))
            .map(|e| (*e, *self.app.world().get::<Transform>(*e).unwrap()))
            .collect();
        let result = self
            .app
            .world_mut()
            .run_system_once(move |ctx: ReadRapierContext, track: Res<Track>| {
                place(
                    &ctx.single().unwrap(),
                    &track,
                    torso,
                    rotation,
                    owner,
                    None,
                    |e| parts.contains(&e),
                    Some(wreck),
                )
            })
            .unwrap();
        for (e, before) in poses {
            assert_eq!(
                *self.app.world().get::<Transform>(e).unwrap(),
                before,
                "admission must not move physical geometry"
            );
        }
        result
    }
    fn validate_sole_support(&mut self, expected: bool) {
        let parts = self.parts.clone();
        let pads = self.pads.clone();
        assert_eq!(pads.len(), 2);
        self.app
            .world_mut()
            .run_system_once(
                move |ctx: ReadRapierContext, shapes: Query<(&Collider, &Transform)>| {
                    let ctx = ctx.single().unwrap();
                    let mut hits = Vec::new();
                    for part in &parts {
                        let (shape, pose) = shapes.get(*part).unwrap();
                        ctx.intersect_shape(
                            pose.translation,
                            pose.rotation,
                            shape.raw.as_ref(),
                            QueryFilter::default(),
                            |e, _| {
                                if pads.contains(&e) {
                                    hits.push(e);
                                }
                                true
                            },
                        );
                    }
                    hits.sort();
                    hits.dedup();
                    assert_eq!(
                        hits.len(),
                        if expected { 2 } else { 0 },
                        "actual captured sole shapes versus controlled fixed support pads"
                    );
                },
            )
            .unwrap();
    }
}
#[test]
fn support_order_captured_upright_owned_shapes_reach_clear_supported_neighbor() {
    let mut f = fixture(false, true, false);
    assert_eq!(f.parts.len(), 16);
    f.validate_sole_support(true);
    let torso = f.torso;
    let chosen = f.place().expect("old source must reject; reordered support may admit ONLY after all existing geometric rules pass");
    assert!(chosen.is_finite());
    assert!(Vec2::new(chosen.x - torso.x, chosen.z - torso.z).length() <= 3.001);
    assert!(torso.y - f.sidewalk_top < 1.6);
    assert!((chosen.y - (f.sidewalk_top + 0.03 + 0.95)).abs() < 0.001);
    // Independently verify returned standing capsule against all foreign/own
    // wreck solids. Captured owned limb shapes are excluded just as production.
    let parts = f.parts.clone();
    let owner = f.owner;
    let rotation = f.rotation;
    f.app
        .world_mut()
        .run_system_once(move |ctx: ReadRapierContext| {
            let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                e != owner && !parts.contains(&e)
            };
            let mut hits = Vec::new();
            ctx.single().unwrap().intersect_shape(
                chosen,
                rotation,
                Collider::capsule_y(0.65, 0.28).raw.as_ref(),
                QueryFilter::default()
                    .exclude_sensors()
                    .predicate(&predicate),
                |e, _| {
                    hits.push(e);
                    true
                },
            );
            assert!(
                hits.is_empty(),
                "actual standing volume must be collision clear: {hits:?}"
            );
        })
        .unwrap();
}
#[test]
fn support_order_airborne_with_eligible_raised_neighbor_must_remain_rejected() {
    let mut f = fixture(true, true, false);
    f.validate_sole_support(false);
    assert!(
        f.place().is_none(),
        "a distant downward ray must not substitute for actual start support; this hard negative may VETO the simple reorder"
    );
}
#[test]
fn support_order_no_original_support_must_remain_rejected() {
    let mut f = fixture(false, false, false);
    assert!(f.place().is_none());
}
#[test]
fn support_order_shared_floor_wall_must_remain_solid() {
    let mut f = fixture(false, true, true);
    assert!(
        f.place().is_none(),
        "retaining support cannot erase the shared wall or bypass actual owned-shape casts"
    );
}

#[test]
fn support_order_captured_deep_interlock_must_remain_blocked() {
    // Reuse the exact existing full Valley captured-shape negative, including
    // actual get-up timeout/no-rescue/no-pose-write assertions unchanged.
    super::captured_interlocked_valley_rig_is_blocked_without_teleport_or_rescue();
}

// Additive controls; all archived tests above are preserved verbatim.
mod grounding_tests;
