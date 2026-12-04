//! Offline footprint measurements and five explicit measured Hills curb repairs.
//! No other authored sites or physical specifications are modified; no height gate is added.
//! Inputs must come from actual factory bottom faces and final sidewalk triangles.
type Point = [f64; 2];
pub type Triangle = [[f64; 3]; 3];
#[derive(Debug)]
pub enum Error {
    InvalidFootprint,
    InvalidTriangle,
    TooManyFragments,
    Support(rr_core::foot_support::Error),
}
#[derive(Debug)]
pub struct BaseAudit {
    pub uncovered_projected_area: f64,
    pub maximum_signed_ground_deficit: Option<f64>,
    pub overlapping_floor_triangle_pairs: usize,
}
fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn signed_area(p: &[Point]) -> f64 {
    if p.len() < 3 {
        return 0.;
    }
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .take(p.len())
        .map(|(a, b)| cross(p[0], *a, *b))
        .sum::<f64>()
        * 0.5
}
// Endpoint bits identify the SAME original edge across opposite triangle
// windings. They are provenance keys, never a distance/area tolerance.
#[derive(Clone, Copy, PartialEq, Eq)]
struct EdgeKey([[u64; 2]; 2]);
impl EdgeKey {
    fn new(a: Point, b: Point) -> Self {
        let key = |p: Point| p.map(|v| if v == 0. { 0 } else { v.to_bits() });
        let mut endpoints = [key(a), key(b)];
        endpoints.sort_unstable();
        Self(endpoints)
    }
}
#[derive(Clone)]
struct Vertex {
    point: Point,
    // An intersection is known to lie on its clip edge even when the computed
    // coordinate has roundoff. Intersecting an existing boundary segment also
    // preserves the boundary shared by BOTH of its endpoints.
    edges: Vec<EdgeKey>,
}
impl Vertex {
    fn on_edge(mut self, edge: EdgeKey) -> Self {
        if !self.edges.contains(&edge) {
            self.edges.push(edge);
        }
        self
    }
}
fn vertices(p: &[Point]) -> Vec<Vertex> {
    p.iter()
        .enumerate()
        .map(|(i, &point)| Vertex {
            point,
            edges: vec![
                EdgeKey::new(p[(i + p.len() - 1) % p.len()], point),
                EdgeKey::new(point, p[(i + 1) % p.len()]),
            ],
        })
        .collect()
}
fn vertex_area(p: &[Vertex]) -> f64 {
    if p.len() < 3 {
        return 0.;
    }
    if p[0]
        .edges
        .iter()
        .any(|edge| p.iter().all(|v| v.edges.contains(edge)))
    {
        // Certified common-boundary polygon: its exact construction lies on ONE
        // source edge. Its projected area is zero, irrespective of FP residue.
        return 0.;
    }
    signed_area(&p.iter().map(|v| v.point).collect::<Vec<_>>()).abs()
}
fn clip(p: &[Vertex], a: Point, b: Point, inside: bool) -> Vec<Vertex> {
    let Some(mut previous) = p.last().cloned() else {
        return vec![];
    };
    let edge = EdgeKey::new(a, b);
    let sign = if inside { 1. } else { -1. };
    let side = |v: &Vertex| {
        if v.edges.contains(&edge) {
            0.
        } else {
            cross(a, b, v.point)
        }
    };
    let mut last = side(&previous) * sign;
    let mut out = Vec::new();
    for current in p {
        let value = side(current) * sign;
        if (last >= 0.) != (value >= 0.) {
            let t = last / (last - value);
            let intersection = if t == 0. {
                previous.clone()
            } else if t == 1. {
                current.clone()
            } else {
                Vertex {
                    point: [
                        previous.point[0] + (current.point[0] - previous.point[0]) * t,
                        previous.point[1] + (current.point[1] - previous.point[1]) * t,
                    ],
                    edges: previous
                        .edges
                        .iter()
                        .copied()
                        .filter(|line| current.edges.contains(line))
                        .collect(),
                }
            };
            out.push(intersection.on_edge(edge));
        }
        if value >= 0. {
            out.push(current.clone());
        }
        previous = current.clone();
        last = value;
    }
    out
}

fn polygon(p: &[Point]) -> Result<Vec<Point>, Error> {
    if p.len() < 3 || p.len() > 64 || p.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::InvalidFootprint);
    }
    let mut p = p.to_vec();
    let area = signed_area(&p);
    if area == 0. || !area.is_finite() {
        return Err(Error::InvalidFootprint);
    }
    if area < 0. {
        p.reverse();
    }
    if (0..p.len()).any(|i| cross(p[i], p[(i + 1) % p.len()], p[(i + 2) % p.len()]) < 0.) {
        return Err(Error::InvalidFootprint);
    }
    Ok(p)
}
/// Remaining area after subtracting the UNION of support triangles. Unlike
/// summed intersection areas, duplicated surfaces cannot hide an interior hole.
pub fn uncovered_area(base: &[Point], support: &[[Point; 3]]) -> Result<f64, Error> {
    let base = polygon(base)?;
    let origin = base[0];
    let local = |p: Point| [p[0] - origin[0], p[1] - origin[1]];
    // Validate every supplied triangle even if an earlier triangle fully covers
    // the base. Local coordinates avoid cancellation at large world origins.
    let triangles: Vec<_> = support
        .iter()
        .map(|triangle| polygon(&triangle.map(local)).map_err(|_| Error::InvalidTriangle))
        .collect::<Result<_, _>>()?;
    let mut fragments = vec![vertices(&base.into_iter().map(local).collect::<Vec<_>>())];
    for tri in triangles {
        let mut remaining = Vec::new();
        for mut part in fragments {
            for i in 0..3 {
                let outside = clip(&part, tri[i], tri[(i + 1) % 3], false);
                if vertex_area(&outside) > 0. {
                    remaining.push(outside);
                }
                part = clip(&part, tri[i], tri[(i + 1) % 3], true);
                if part.len() < 3 {
                    break;
                }
            }
            if remaining.len() > 4096 {
                return Err(Error::TooManyFragments);
            }
        }
        fragments = remaining;
        if fragments.is_empty() {
            break;
        }
    }
    let area = fragments.iter().map(|p| vertex_area(p)).sum::<f64>();
    if !area.is_finite() {
        return Err(Error::InvalidFootprint);
    }
    Ok(area)
}
pub fn projected_overlap_area(a: &[Point], b: &[Point]) -> Result<f64, Error> {
    let mut p = vertices(&polygon(a)?);
    let q = polygon(b)?;
    for i in 0..q.len() {
        p = clip(&p, q[i], q[(i + 1) % q.len()], true);
    }
    Ok(vertex_area(&p))
}
/// Actual cuboid bottom is two full triangles. For a cylinder an enclosing
/// square can establish positive coverage conservatively, but negative square
/// evidence must NEVER be attributed to the actual circular base.
pub fn audit_box_base(base: [[f64; 3]; 4], floor: &[Triangle]) -> Result<BaseAudit, Error> {
    if base.iter().flatten().any(|x| !x.is_finite()) {
        return Err(Error::InvalidFootprint);
    }
    let projected = base.map(|p| [p[0], p[2]]);
    let mut maximum: Option<f64> = None;
    let mut pairs = 0;
    for ground in floor {
        for foot in [[base[0], base[1], base[2]], [base[0], base[2], base[3]]] {
            if let Some(deficit) = rr_core::foot_support::support_lift_for_triangles(foot, *ground)
                .map_err(Error::Support)?
            {
                if !deficit.is_finite() {
                    return Err(Error::InvalidTriangle);
                }
                maximum = Some(maximum.map_or(deficit, |old| old.max(deficit)));
                pairs += 1;
            }
        }
    }
    Ok(BaseAudit {
        uncovered_projected_area: uncovered_area(
            &projected,
            &floor
                .iter()
                .map(|t| t.map(|p| [p[0], p[2]]))
                .collect::<Vec<_>>(),
        )?,
        maximum_signed_ground_deficit: maximum,
        overlapping_floor_triangle_pairs: pairs,
    })
}

/// Measured invalid Hills additions only; all source placements/order stay intact.
pub const HILLS_CITY_CURB_REPAIRS: [(&str, [f32; 2]); 5] = [
    ("hills-city-curb-20", [11.810353, -126.2512]),
    ("hills-city-curb-80", [-179.12466, 407.94113]),
    ("hills-city-curb-110", [-284.68134, 605.748]),
    ("hills-city-curb-130", [-385.69342, 769.21045]),
    ("hills-city-curb-170", [-31.828247, 17.563086]),
];
/// Called only by the imported Hills slice, never by Metropolis or Valley.
/// Dimensions/headings/model seeds/IDs are intentionally outside this operation.
pub fn repair_imported_hills_curbs(props: &mut [crate::metropolis::StreetProp]) -> usize {
    let mut matched = 0;
    for prop in props {
        if let Some((_, position)) = HILLS_CITY_CURB_REPAIRS
            .iter()
            .find(|(id, _)| *id == prop.id)
        {
            prop.position = *position;
            matched += 1;
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(x0: f64, z0: f64, x1: f64, z1: f64) -> [Point; 4] {
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
    }
    fn triangles(p: [Point; 4]) -> [[Point; 3]; 2] {
        [[p[0], p[1], p[2]], [p[0], p[2], p[3]]]
    }
    #[test]
    fn duplicated_floor_does_not_hide_interior_hole_from_full_base() {
        let base = rect(0., 0., 4., 4.);
        let mut floor = Vec::new();
        for strip in [
            rect(0., 0., 4., 1.),
            rect(0., 3., 4., 4.),
            rect(0., 1., 1., 3.),
            rect(3., 1., 4., 3.),
        ] {
            floor.extend(triangles(strip));
        }
        floor.extend(floor.clone());
        assert_eq!(uncovered_area(&base, &floor).unwrap(), 4.);
    }
    #[test]
    fn center_inside_does_not_make_overhanging_base_supported() {
        assert_eq!(
            uncovered_area(
                &rect(-1., -1., 1., 1.),
                &triangles(rect(-0.5, -0.5, 0.5, 0.5))
            )
            .unwrap(),
            3.
        );
        assert_eq!(
            uncovered_area(
                &rect(-0.25, -0.25, 0.25, 0.25),
                &triangles(rect(-0.5, -0.5, 0.5, 0.5))
            )
            .unwrap(),
            0.
        );
    }
    #[test]
    fn building_overlap_distinguished_from_prop_pair_clearance() {
        assert_eq!(
            projected_overlap_area(&rect(0., 0., 2., 2.), &rect(1., 1., 3., 3.)).unwrap(),
            1.
        );
        assert_eq!(
            projected_overlap_area(&rect(0., 0., 2., 2.), &rect(3., 1., 4., 3.)).unwrap(),
            0.
        );
    }
    #[test]
    fn full_triangle_floor_detects_interior_raised_ridge() {
        let base = rect(-1., -1., 1., 1.).map(|p| [p[0], 0., p[1]]);
        let floor = [
            [[0., 0.2, -1.], [1., 0., -1.], [0., 0.2, 1.]],
            [[0., 0.2, 1.], [-1., 0., 1.], [0., 0.2, -1.]],
        ];
        let audit = audit_box_base(base, &floor).unwrap();
        assert_eq!(audit.maximum_signed_ground_deficit, Some(0.2));
    }
    #[test]
    fn invalid_input_is_error_instead_of_clear_or_relocated() {
        assert!(uncovered_area(&[[f64::NAN, 0.], [1., 0.], [0., 1.]], &[]).is_err());
        assert!(uncovered_area(&rect(0., 0., 1., 1.), &[[[0., 0.]; 3]]).is_err());
        let mut complete_then_invalid = triangles(rect(0., 0., 1., 1.)).to_vec();
        complete_then_invalid.push([[f64::NAN, 0.]; 3]);
        assert!(uncovered_area(&rect(0., 0., 1., 1.), &complete_then_invalid).is_err());
    }
    #[test]
    fn measured_factory_overhangs_fail_before_and_full_base_coverage_passes_after() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("hills_furnishing_actual_fixture.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let before: Vec<Point> = serde_json::from_value(row["before_base"].clone()).unwrap();
            let after: Vec<Point> = serde_json::from_value(row["after_base"].clone()).unwrap();
            let floor: Vec<[Point; 3]> = row["actual_floor_triangles"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| serde_json::from_value(t["xz"].clone()).unwrap())
                .collect();
            assert!(
                uncovered_area(&before, &floor).unwrap() > 0.01,
                "actual negative {}",
                row["id"]
            );
            assert_eq!(
                uncovered_area(&after, &floor).unwrap(),
                0.,
                "proposed authoring coverage {}",
                row["id"]
            );
            let (_, target) = HILLS_CITY_CURB_REPAIRS
                .iter()
                .find(|(id, _)| Some(*id) == row["id"].as_str())
                .unwrap();
            assert_eq!(
                target.map(f32::to_bits),
                serde_json::from_value::<[f32; 2]>(row["after_root_xz"].clone())
                    .unwrap()
                    .map(f32::to_bits)
            );
        }
    }
    #[test]
    fn added_only_repair_preserves_originals_models_order_sizes_and_headings() {
        let item = |id: &str| crate::metropolis::StreetProp {
            id: id.into(),
            kind: "flower_planter".into(),
            position: [1., 2.],
            heading: 0.42,
            size: [1.15, 0.7, 0.65],
        };
        let mut props: Vec<_> = (0..196)
            .map(|i| item(&format!("metro-furniture-{i:04}")))
            .collect();
        props.extend(HILLS_CITY_CURB_REPAIRS.iter().map(|(id, _)| item(id)));
        for i in 0..5 {
            props.push(item(&format!("unmodified-added-{i}")));
        }
        let before = props.clone();
        assert_eq!(props.len(), 206);
        assert_eq!(repair_imported_hills_curbs(&mut props), 5);
        for (i, (a, b)) in before.iter().zip(&props).enumerate() {
            assert_eq!(a.id, b.id);
            assert_eq!(a.kind, b.kind);
            assert_eq!(a.heading.to_bits(), b.heading.to_bits());
            assert_eq!(a.size, b.size);
            if !(196..201).contains(&i) {
                assert_eq!(a.position, b.position);
            }
        }
        let once: Vec<_> = props.iter().map(|p| p.position).collect();
        repair_imported_hills_curbs(&mut props);
        assert_eq!(once, props.iter().map(|p| p.position).collect::<Vec<_>>());
    }
    #[test]
    fn known_shared_edge_roundoff_is_zero_but_real_tiny_gap_remains() {
        let edge = EdgeKey::new([0., 0.], [2., 0.]);
        let points = [[0., 0.], [1., f64::EPSILON], [2., 0.]];
        let certified: Vec<_> = points
            .into_iter()
            .map(|point| Vertex {
                point,
                edges: vec![edge],
            })
            .collect();
        assert!(signed_area(&points).abs() > 0.);
        assert_eq!(vertex_area(&certified), 0.);
        let genuine: Vec<_> = points
            .into_iter()
            .map(|point| Vertex {
                point,
                edges: vec![],
            })
            .collect();
        assert!(vertex_area(&genuine) > 0.);
        let gap = f64::EPSILON;
        let floor = triangles(rect(0., 0., 1. - gap, 1.));
        assert_eq!(uncovered_area(&rect(0., 0., 1., 1.), &floor).unwrap(), gap);
    }
}
