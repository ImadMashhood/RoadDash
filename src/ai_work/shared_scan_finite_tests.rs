use super::*;
use bevy_rapier3d::parry::{
    query::{DefaultQueryDispatcher, ShapeCastOptions},
    shape::Ball,
};
use bevy_rapier3d::rapier::prelude::{
    BroadPhaseBvh, ColliderBuilder, ColliderSet, IntegrationParameters, QueryFilter, RigidBodySet,
};

fn bounds() -> Aabb3d {
    Aabb3d {
        min: Vec3::splat(-32.).into(),
        max: Vec3::splat(32.).into(),
    }
}

#[test]
fn invalid_queries_and_layouts_fail_closed_without_panicking() {
    let mut occupancy = StaticOccupancy::default();
    assert!(occupancy.reset(bounds()));
    assert!(occupancy.clear(Vec3::ZERO, Vec3::X));
    for bad in [
        f32::NAN,
        f32::from_bits(0xffc00001),
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
        -f32::MAX,
    ] {
        for axis in 0..3 {
            let mut invalid = Vec3::ZERO;
            invalid[axis] = bad;
            assert!(!occupancy.clear(invalid, Vec3::ZERO));
            assert!(!occupancy.clear(Vec3::ZERO, invalid));
        }
        let b = Aabb3d {
            min: Vec3::splat(-bad).into(),
            max: Vec3::splat(bad).into(),
        };
        assert!(StaticOccupancy::layout(b).is_none());
    }
    for axis in 0..3 {
        let mut b = bounds();
        b.min[axis] = 33.;
        assert!(StaticOccupancy::layout(b).is_none());
    }
    assert!(!occupancy.clear(Vec3::splat(31.9), Vec3::splat(31.9)));
}

// Literal pre-guard clear implementation. Used only for finite-input comparison.
fn original_clear(occupancy: &StaticOccupancy, from: Vec3, to: Vec3) -> bool {
    let Some(bounds) = occupancy.bounds else {
        return false;
    };
    let min = from.min(to) - Vec3::splat(SWEEP_PADDING);
    let max = from.max(to) + Vec3::splat(SWEEP_PADDING);
    if min.cmplt(bounds.min.into()).any() || max.cmpgt(bounds.max.into()).any() {
        return false;
    }
    let lo = StaticOccupancy::cell(min) - occupancy.base;
    let hi = StaticOccupancy::cell(max) - occupancy.base;
    for z in lo.y..=hi.y {
        let row = z as usize * occupancy.width;
        for x in lo.x..=hi.x {
            let [bottom, top] = occupancy.heights[row + x as usize];
            if max.y >= bottom && min.y <= top {
                return false;
            }
        }
    }
    true
}

#[test]
fn finite_queries_preserve_original_certificates() {
    let mut occupancy = StaticOccupancy::default();
    assert!(occupancy.reset(bounds()));
    occupancy.mark(Vec3::new(-4., 0., -4.), Vec3::new(-2., 3., 4.));
    occupancy.mark(Vec3::new(2., 8., -4.), Vec3::new(4., 10., 4.));
    let mut checked = 0;
    for x in -65..=65 {
        for z in -16..=16 {
            for y in [-0.0, 0., 1., 3., 7., 8., 11.] {
                let from = Vec3::new(x as f32 * 0.5, y, z as f32 * 0.5);
                for offset in [Vec3::ZERO, Vec3::new(0., 0., 3.), Vec3::new(1., 1., -2.)] {
                    let to = from + offset;
                    assert_eq!(
                        occupancy.clear(from, to),
                        original_clear(&occupancy, from, to)
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 90783);
}

fn refresh(occupancy: &mut StaticOccupancy, colliders: &ColliderSet, entity: Entity) {
    assert!(occupancy.refresh(bounds(), colliders.iter().map(|(_, c)| (entity, c))));
}
fn sdk_hit(
    bodies: &RigidBodySet,
    colliders: &ColliderSet,
    bvh: &BroadPhaseBvh,
    from: Vec3,
    to: Vec3,
) -> bool {
    let query = bvh.as_query_pipeline(
        &DefaultQueryDispatcher,
        bodies,
        colliders,
        QueryFilter::default(),
    );
    let delta = to - from;
    query
        .cast_shape(
            &Pose::translation(from.x, from.y, from.z),
            delta.normalize_or_zero(),
            &Ball::new(0.65),
            ShapeCastOptions {
                max_time_of_impact: delta.length(),
                ..Default::default()
            },
        )
        .is_some()
}
fn update(bodies: &RigidBodySet, colliders: &ColliderSet, bvh: &mut BroadPhaseBvh) {
    let modified: Vec<_> = colliders.iter().map(|(h, _)| h).collect();
    bvh.update(
        &IntegrationParameters::default(),
        colliders,
        bodies,
        &modified,
        &[],
        &mut Vec::new(),
    );
}

#[test]
fn exact_sdk_ball_casts_validate_certificates_and_moved_replaced_solids() {
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    let bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let mut bvh = BroadPhaseBvh::new();
    let handle = colliders.insert(
        ColliderBuilder::cuboid(1., 2., 2.)
            .translation(Vec3::new(-6., 1., 0.))
            .build(),
    );
    colliders.insert(
        ColliderBuilder::trimesh(
            vec![
                Vec3::new(5., 0., -2.),
                Vec3::new(5., 4., -2.),
                Vec3::new(5., 0., 2.),
            ],
            vec![[0, 1, 2]],
        )
        .unwrap()
        .build(),
    );
    colliders.insert(
        ColliderBuilder::compound(vec![
            (
                Pose::translation(-4., 8., 0.),
                SharedShape::cuboid(1., 1., 1.),
            ),
            (
                Pose::translation(4., 8., 0.),
                SharedShape::cuboid(1., 1., 1.),
            ),
        ])
        .build(),
    );
    update(&bodies, &colliders, &mut bvh);
    let mut occupancy = StaticOccupancy::default();
    refresh(&mut occupancy, &colliders, entity);
    let mut certified = 0;
    let mut positive = 0;
    for x in -24..=24 {
        for y in [0., 1., 3., 8., 12.] {
            let from = Vec3::new(x as f32 * 0.5, y, -5.);
            let to = Vec3::new(from.x, y, 5.);
            let hit = sdk_hit(&bodies, &colliders, &bvh, from, to);
            positive += usize::from(hit);
            if occupancy.clear(from, to) {
                certified += 1;
                assert!(!hit, "false certificate at {from:?}");
            }
        }
    }
    assert!(certified > 0 && positive > 0);
    let from = Vec3::new(0., 1., -4.);
    let to = Vec3::new(0., 1., 4.);
    assert!(occupancy.clear(from, to));
    assert!(!sdk_hit(&bodies, &colliders, &bvh, from, to));
    colliders[handle].set_position(Pose::translation(0., 1., 0.));
    update(&bodies, &colliders, &mut bvh);
    refresh(&mut occupancy, &colliders, entity);
    assert!(!occupancy.clear(from, to));
    assert!(sdk_hit(&bodies, &colliders, &bvh, from, to));
    colliders[handle].set_position(Pose::translation(-6., 1., 0.));
    colliders[handle].set_shape(SharedShape::cuboid(8., 2., 2.));
    update(&bodies, &colliders, &mut bvh);
    refresh(&mut occupancy, &colliders, entity);
    assert!(!occupancy.clear(from, to));
    assert!(sdk_hit(&bodies, &colliders, &bvh, from, to));
}

#[test]
fn sdk_filters_cover_ground_sensors_dynamic_kinematic_and_owned_static() {
    use bevy_rapier3d::rapier::prelude::{QueryFilterFlags, RigidBodyBuilder};
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    for kind in [
        "ground",
        "sensor",
        "dynamic",
        "kinematic",
        "owned",
        "eligible",
    ] {
        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let mut bvh = BroadPhaseBvh::new();
        let builder = ColliderBuilder::cuboid(1., 1., 1.)
            .sensor(kind == "sensor")
            .user_data(if kind == "ground" {
                100
            } else if kind == "owned" {
                101
            } else {
                0
            });
        if kind == "dynamic" || kind == "kinematic" {
            let body = bodies.insert(
                if kind == "dynamic" {
                    RigidBodyBuilder::dynamic()
                } else {
                    RigidBodyBuilder::kinematic_position_based()
                }
                .build(),
            );
            colliders.insert_with_parent(builder.build(), body, &mut bodies);
        } else {
            colliders.insert(builder.build());
        }
        update(&bodies, &colliders, &mut bvh);
        let from = Vec3::new(0., 0., -4.);
        let to = Vec3::new(0., 0., 4.);
        assert!(
            sdk_hit(&bodies, &colliders, &bvh, from, to),
            "positive unfiltered SDK control {kind}"
        );
        let shared_predicate = |_, c: &Collider| c.user_data != 100;
        let shared = QueryFilter {
            flags: QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_KINEMATIC,
            ..Default::default()
        }
        .exclude_sensors()
        .predicate(&shared_predicate);
        let mut occupancy = StaticOccupancy::default();
        let eligible: Vec<_> = colliders
            .iter()
            .filter(|(h, c)| shared.test(&bodies, *h, c))
            .collect();
        assert_eq!(
            eligible.len(),
            usize::from(kind == "owned" || kind == "eligible")
        );
        assert!(occupancy.refresh(bounds(), eligible.into_iter().map(|(_, c)| (entity, c))));
        let narrow_predicate = |_, c: &Collider| c.user_data != 100 && c.user_data != 101;
        let narrow = QueryFilter {
            flags: QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_KINEMATIC,
            ..Default::default()
        }
        .exclude_sensors()
        .predicate(&narrow_predicate);
        let query = bvh.as_query_pipeline(&DefaultQueryDispatcher, &bodies, &colliders, narrow);
        let delta = to - from;
        let hit = query
            .cast_shape(
                &Pose::translation(from.x, from.y, from.z),
                delta.normalize_or_zero(),
                &Ball::new(0.65),
                ShapeCastOptions {
                    max_time_of_impact: delta.length(),
                    ..Default::default()
                },
            )
            .is_some();
        assert_eq!(hit, kind == "eligible", "filtered SDK control {kind}");
        if occupancy.clear(from, to) {
            assert!(!hit, "certificate bypassed eligible SDK geometry {kind}");
        }
        if kind == "owned" {
            assert!(
                !occupancy.clear(from, to),
                "shared broad phase conservatively retains owned static shapes"
            );
        }
    }
}
