//! Exact original road-query regression and independent geometric controls.
//! The fixture records production sampling/rebasing and the failed native poses;
//! no rendered mesh, proprietary media or altered physical settings are used.
use bevy_rapier3d::parry::{
    math::{Pose, Rotation, Vector},
    query::{self, ClosestPoints, NonlinearRigidMotion as Motion},
    shape::SharedShape,
};
use serde_json::Value;
fn vec(v: &Value) -> Vector {
    Vector::new(
        v[0].as_f64().unwrap() as f32,
        v[1].as_f64().unwrap() as f32,
        v[2].as_f64().unwrap() as f32,
    )
}
fn fixture() -> (Pose, SharedShape, SharedShape, Motion) {
    let capture: Value = serde_json::from_str(include_str!("query_fixture.json")).unwrap();
    let d = &capture["road"];
    let c = &capture["motion"];
    let pose = |k: &str| {
        let a = &c[k];
        let q = &a["rotation"];
        Pose::from_parts(
            vec(&a["position"]),
            Rotation::from_xyzw(
                q[0].as_f64().unwrap() as f32,
                q[1].as_f64().unwrap() as f32,
                q[2].as_f64().unwrap() as f32,
                q[3].as_f64().unwrap() as f32,
            ),
        )
    };
    let a = pose("from");
    let b = pose("to");
    let mut dq = b.rotation * a.rotation.inverse();
    if dq.w < 0. {
        dq = -dq;
    }
    let motion = Motion::new(
        a,
        Vector::ZERO,
        b.translation - a.translation,
        dq.to_scaled_axis(),
    );
    let v = d["vertices"]
        .as_array()
        .unwrap()
        .iter()
        .map(vec)
        .collect::<Vec<_>>();
    let ix = d["indices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            [
                a[0].as_u64().unwrap() as u32,
                a[1].as_u64().unwrap() as u32,
                a[2].as_u64().unwrap() as u32,
            ]
        })
        .collect();
    let mesh = SharedShape::trimesh(v, ix).unwrap();
    let shape = SharedShape::compound(vec![(
        Pose::translation(0., 0.75, 0.),
        SharedShape::cuboid(0.36, 0.28, 1.05),
    )]);
    (
        Pose::from_translation(vec(&d["origin"])),
        mesh,
        shape,
        motion,
    )
}
#[test]
fn captured_full_road_compound_clear() {
    let (p, road, bike, m) = fixture();
    for reverse in [false, true] {
        let fixed = Motion::constant_position(p);
        let h = if reverse {
            query::cast_shapes_nonlinear(&m, bike.as_ref(), &fixed, road.as_ref(), 0., 1., true)
        } else {
            query::cast_shapes_nonlinear(&fixed, road.as_ref(), &m, bike.as_ref(), 0., 1., true)
        }
        .unwrap();
        assert!(h.is_none(), "{h:?}");
    }
}
#[test]
fn captured_road_true_descent_is_retained() {
    let (p, road, bike, mut m) = fixture();
    m.linvel = Vector::new(0., -1., 0.);
    m.angvel = Vector::ZERO;
    let fixed = Motion::constant_position(p);
    for reverse in [false, true] {
        let h = if reverse {
            query::cast_shapes_nonlinear(&m, bike.as_ref(), &fixed, road.as_ref(), 0., 1., true)
        } else {
            query::cast_shapes_nonlinear(&fixed, road.as_ref(), &m, bike.as_ref(), 0., 1., true)
        }
        .unwrap()
        .expect("real descending hit");
        assert!((h.time_of_impact - 0.4449984).abs() < 0.001, "{h:?}");
    }
}
#[test]
fn captured_road_initial_overlap_is_retained() {
    let (p, road, bike, mut m) = fixture();
    m.start.translation.y -= 0.6;
    let h = query::cast_shapes_nonlinear(
        &Motion::constant_position(p),
        road.as_ref(),
        &m,
        bike.as_ref(),
        0.,
        1.,
        true,
    )
    .unwrap()
    .unwrap();
    assert_eq!(h.time_of_impact, 0.);
}
#[test]
fn rotating_corner_crossing_is_retained() {
    let floor = SharedShape::triangle(
        Vector::new(-10., 0., -10.),
        Vector::new(10., 0., -10.),
        Vector::new(0., 0., 10.),
    );
    let bar = SharedShape::cuboid(2., 0.1, 0.1);
    let m = Motion::new(
        Pose::translation(0., 1., 0.),
        Vector::ZERO,
        Vector::ZERO,
        Vector::Z * 1.5,
    );
    for rev in [false, true] {
        let h = if rev {
            query::cast_shapes_nonlinear(
                &m,
                bar.as_ref(),
                &Motion::identity(),
                floor.as_ref(),
                0.,
                1.,
                true,
            )
        } else {
            query::cast_shapes_nonlinear(
                &Motion::identity(),
                floor.as_ref(),
                &m,
                bar.as_ref(),
                0.,
                1.,
                true,
            )
        }
        .unwrap()
        .unwrap();
        assert!(h.time_of_impact > 0. && h.time_of_impact < 1., "{h:?}");
    }
}
#[test]
fn closest_points_face_edge_vertex_margin_and_symmetry() {
    let tri = SharedShape::triangle(
        Vector::new(-2., 0., -2.),
        Vector::new(2., 0., -2.),
        Vector::new(0., 0., 2.),
    );
    let b = SharedShape::cuboid(0.25, 0.25, 0.25);
    for pos in [
        Vector::new(0., 1., 0.),
        Vector::new(0., 1., -2.5),
        Vector::new(2.5, 1., -2.5),
        Vector::new(0., 0.25, 0.),
        Vector::new(0., 0.1, 0.),
    ] {
        let p = Pose::from_translation(pos);
        let distance = query::distance(&Pose::IDENTITY, tri.as_ref(), &p, b.as_ref())
            .unwrap()
            .distance;
        for margin in [0., 0.1, 100.] {
            let a = query::closest_points(&Pose::IDENTITY, tri.as_ref(), &p, b.as_ref(), margin)
                .unwrap();
            let r = query::closest_points(&p, b.as_ref(), &Pose::IDENTITY, tri.as_ref(), margin)
                .unwrap();
            assert_eq!(
                std::mem::discriminant(&a),
                std::mem::discriminant(&r),
                "pos{pos:?} margin{margin} {a:?} {r:?}"
            );
            if let ClosestPoints::WithinMargin(x, y) = a {
                assert!(
                    (x.distance(y) - distance).abs() < 0.0001,
                    "{a:?} distance{distance}"
                );
            }
            if distance > margin + 0.0001 {
                assert!(matches!(a, ClosestPoints::Disjoint));
            }
        }
    }
}
#[test]
fn captured_mesh_winding_small_angles_and_world_rebase() {
    let (p, road, bike, m) = fixture();
    let mesh = road.as_trimesh().unwrap();
    let reversed = SharedShape::trimesh(
        mesh.vertices().to_vec(),
        mesh.indices().iter().map(|x| [x[0], x[2], x[1]]).collect(),
    )
    .unwrap();
    for shape in [road.as_ref(), reversed.as_ref()] {
        for angle in [0., 1e-7, 2e-6, 0.000044, 0.001] {
            for shift in [Vector::ZERO, Vector::new(1e6, 0., -1e6), -p.translation] {
                let mut f = p;
                f.translation += shift;
                let mut n = m;
                n.start.translation += shift;
                n.angvel = Vector::Y * angle;
                let fixed = Motion::constant_position(f);
                for reverse in [false, true] {
                    let hit = if reverse {
                        query::cast_shapes_nonlinear(&n, bike.as_ref(), &fixed, shape, 0., 1., true)
                    } else {
                        query::cast_shapes_nonlinear(&fixed, shape, &n, bike.as_ref(), 0., 1., true)
                    }
                    .unwrap();
                    assert!(
                        hit.is_none(),
                        "angle{angle} shift{shift:?} reverse{reverse} {hit:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn thin_triangle_clear_and_true_contact_both_orders() {
    let cube = SharedShape::cuboid(0.36, 0.28, 1.05);
    for width in [1e-5, 0.001, 1.] {
        for reverse_winding in [false, true] {
            let a = Vector::new(-width, 0., -2.);
            let b = Vector::new(width, 0., -2.);
            let c = Vector::new(0., 0., 2.);
            let tri = if reverse_winding {
                SharedShape::triangle(a, c, b)
            } else {
                SharedShape::triangle(a, b, c)
            };
            for down in [false, true] {
                let m = Motion::new(
                    Pose::translation(0., 0.75, 0.),
                    Vector::ZERO,
                    if down { -Vector::Y } else { Vector::Z * 0.25 },
                    Vector::Y * 0.000044,
                );
                for reverse in [false, true] {
                    let hit = if reverse {
                        query::cast_shapes_nonlinear(
                            &m,
                            cube.as_ref(),
                            &Motion::identity(),
                            tri.as_ref(),
                            0.,
                            1.,
                            true,
                        )
                    } else {
                        query::cast_shapes_nonlinear(
                            &Motion::identity(),
                            tri.as_ref(),
                            &m,
                            cube.as_ref(),
                            0.,
                            1.,
                            true,
                        )
                    }
                    .unwrap();
                    assert_eq!(
                        hit.is_some(),
                        down,
                        "width{width} winding{reverse_winding} down{down} order{reverse} {hit:?}"
                    );
                    if let Some(h) = hit {
                        assert!((h.time_of_impact - 0.47).abs() < 0.001, "{h:?}");
                    }
                }
            }
        }
    }
}
