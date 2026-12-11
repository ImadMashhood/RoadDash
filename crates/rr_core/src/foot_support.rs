//! Original, standalone triangle support prototype. No external implementation.
//! Finite f64 clipping is a numerical computation, not a formal float certificate.
//! A caller must retain errors/unsupported geometry, not interpret them as clear.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NonFiniteInput,
    NonFiniteArithmetic,
    DegenerateGroundProjection,
    InvalidIntersection,
    ClipCapacity,
}

type Point = [f64; 3];
// A convex triangle clipped by three halfspaces has at most six distinct
// vertices. Extra slots accommodate repeated closed-boundary vertices; overflow
// remains explicit instead of truncating geometry.
const CAPACITY: usize = 16;

fn finite(value: f64) -> Result<f64, Error> {
    value
        .is_finite()
        .then_some(value)
        .ok_or(Error::NonFiniteArithmetic)
}
fn shifted(p: Point, origin: Point) -> Result<Point, Error> {
    Ok([
        finite(p[0] - origin[0])?,
        finite(p[1] - origin[1])?,
        finite(p[2] - origin[2])?,
    ])
}
fn cross_xz(a: Point, b: Point) -> Result<f64, Error> {
    let left = finite(a[0] * b[2])?;
    let right = finite(a[2] * b[0])?;
    finite(left - right)
}
fn edge_side(a: Point, b: Point, p: Point, orientation: f64) -> Result<f64, Error> {
    let edge = shifted(b, a)?;
    let relative = shifted(p, a)?;
    finite(cross_xz(edge, relative)? * orientation)
}
fn push(out: &mut [Point; CAPACITY], len: &mut usize, p: Point) -> Result<(), Error> {
    if *len == CAPACITY {
        return Err(Error::ClipCapacity);
    }
    out[*len] = p;
    *len += 1;
    Ok(())
}
fn intersection(a: Point, b: Point, da: f64, db: f64) -> Result<Point, Error> {
    let denominator = finite(da - db)?;
    if denominator == 0. {
        return Err(Error::InvalidIntersection);
    }
    let t = finite(da / denominator)?;
    if !(0. ..=1.).contains(&t) {
        return Err(Error::InvalidIntersection);
    }
    let delta = shifted(b, a)?;
    Ok([
        finite(a[0] + finite(delta[0] * t)?)?,
        finite(a[1] + finite(delta[1] * t)?)?,
        finite(a[2] + finite(delta[2] * t)?)?,
    ])
}

/// Maximum signed vertical deficit over the actual projected triangle overlap.
/// Positive means ground is above some foot geometry; negative means clearance.
/// None means no projected overlap. A projected line/point foot is supported;
/// a projected line/point ground has no unique height function and is an error.
/// No heap allocation, global state, footprint plane inversion or scene queries.
pub fn support_lift_for_triangles(
    foot: [Point; 3],
    ground: [Point; 3],
) -> Result<Option<f64>, Error> {
    if foot
        .iter()
        .chain(ground.iter())
        .flatten()
        .any(|x| !x.is_finite())
    {
        return Err(Error::NonFiniteInput);
    }
    // Shift XZ before all products (and Y before height subtraction), avoiding
    // unnecessary products of large absolute world coordinates.
    let origin = ground[0];
    let g = [
        shifted(ground[0], origin)?,
        shifted(ground[1], origin)?,
        shifted(ground[2], origin)?,
    ];
    let area = cross_xz(g[1], g[2])?;
    if area == 0. {
        return Err(Error::DegenerateGroundProjection);
    }
    let orientation = if area > 0. { 1. } else { -1. };
    let mut polygon = [[0.; 3]; CAPACITY];
    for (out, input) in polygon.iter_mut().zip(foot) {
        *out = shifted(input, origin)?;
    }
    let mut len = 3;
    for edge in 0..3 {
        let a = g[edge];
        let b = g[(edge + 1) % 3];
        let mut next = [[0.; 3]; CAPACITY];
        let mut next_len = 0;
        let mut previous = polygon[len - 1];
        let mut previous_side = edge_side(a, b, previous, orientation)?;
        for current in polygon.iter().copied().take(len) {
            let current_side = edge_side(a, b, current, orientation)?;
            // Closed halfspaces keep edge/vertex contact, including signed zero.
            if (previous_side >= 0.) != (current_side >= 0.) {
                push(
                    &mut next,
                    &mut next_len,
                    intersection(previous, current, previous_side, current_side)?,
                )?;
            }
            if current_side >= 0. {
                push(&mut next, &mut next_len, current)?;
            }
            previous = current;
            previous_side = current_side;
        }
        if next_len == 0 {
            return Ok(None);
        }
        polygon = next;
        len = next_len;
    }
    let mut maximum = f64::NEG_INFINITY;
    for point in polygon.iter().take(len) {
        // Ground height from its two edge vectors. The foot's interpolated Y
        // remains attached to each clipped 3D vertex, even for vertical feet.
        let u = finite(cross_xz(*point, g[2])? / area)?;
        let v = finite(cross_xz(g[1], *point)? / area)?;
        let height = finite(finite(u * g[1][1])? + finite(v * g[2][1])?)?;
        let deficit = finite(height - point[1])?;
        maximum = maximum.max(deficit);
    }
    Ok(Some(maximum))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(x: f32, y: f32, z: f32) -> Point {
        [x as f64, y as f64, z as f64]
    }
    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-10 * expected.abs().max(1.),
            "{actual} != {expected}"
        );
    }
    fn lift(a: [Point; 3], b: [Point; 3]) -> f64 {
        support_lift_for_triangles(a, b).unwrap().unwrap()
    }
    fn translate(mut tri: [Point; 3], d: Point) -> [Point; 3] {
        for p in &mut tri {
            for i in 0..3 {
                p[i] += d[i];
            }
        }
        tri
    }
    const FLOOR: [Point; 3] = [[-4., 0., -4.], [4., 0., -4.], [0., 0., 4.]];
    #[test]
    fn raised_triangle_inside_foot_corners_are_insufficient() {
        let foot = [f(-2., 0.2, -2.), f(2., 0.2, -2.), f(0., 0.2, 2.)];
        let ground = [f(-0.2, 0.4, -0.2), f(0.2, 0.4, -0.2), f(0., 0.4, 0.2)];
        // No foot corner is in the raised triangle, but its whole interior is.
        for p in foot {
            assert!(p[0].abs() > 0.2 || p[2].abs() > 0.2);
        }
        close(lift(foot, ground), 0.4_f32 as f64 - 0.2_f32 as f64);
    }
    #[test]
    fn affine_slopes_and_partial_overlap() {
        let foot = [f(-1., 0., -1.), f(1., 0., -1.), f(0., 0., 1.)];
        let ground = [f(-4., -4., -4.), f(4., 4., -4.), f(0., 0., 4.)]; // y=x
        close(lift(foot, ground), 1.);
        let shifted = translate(foot, [3., 0., 0.]);
        assert!(
            support_lift_for_triangles(shifted, FLOOR)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            support_lift_for_triangles(translate(foot, [100., 0., 0.]), FLOOR),
            Ok(None)
        );
        let same = translate(foot, [0., 2., 0.]);
        close(lift(same, FLOOR), -2.);
    }
    #[test]
    fn inclusive_edge_point_and_vertical_foot() {
        let ground = [[0., 0., 0.], [2., 0., 0.], [0., 0., 2.]];
        let edge = [[0., 1., 0.], [2., 1., 0.], [1., 2., -1.]];
        close(lift(edge, ground), -1.);
        let point = [[0., -0.5, 0.], [0., 2., 0.], [0., 1., 0.]];
        close(lift(point, ground), 0.5);
        let vertical = [[0.5, -1., 0.5], [0.5, 2., 0.5], [1., 1., 1.]];
        close(lift(vertical, ground), 1.);
        let only_vertex = [[-1., 1., 0.], [0., 1., 0.], [0., 1., -1.]];
        close(lift(only_vertex, ground), -1.);
    }
    #[test]
    fn both_windings_and_large_f32_world_coordinates() {
        let foot = [f(-1., 0.25, -1.), f(1., 0.25, -1.), f(0., 0.25, 1.)];
        for d in [[0., 0., 0.], [1_000_000., 100_000., -1_000_000.]] {
            let a = translate(foot, d);
            let b = translate(FLOOR, d);
            for x in [a, [a[2], a[1], a[0]]] {
                for y in [b, [b[2], b[1], b[0]]] {
                    close(lift(x, y), -0.25);
                }
            }
        }
    }
    #[test]
    fn explicit_unsupported_nonfinite_and_arithmetic_overflow() {
        let foot = [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]];
        assert_eq!(
            support_lift_for_triangles(foot, [[0., 0., 0.], [1., 1., 0.], [2., 2., 0.]]),
            Err(Error::DegenerateGroundProjection)
        );
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut x = foot;
            x[1][1] = bad;
            assert_eq!(
                support_lift_for_triangles(x, FLOOR),
                Err(Error::NonFiniteInput)
            );
            assert_eq!(
                support_lift_for_triangles(foot, x),
                Err(Error::NonFiniteInput)
            );
        }
        let huge = [[1e308, 0., 1e308], [-1e308, 0., 1e308], [0., 0., -1e308]];
        assert_eq!(
            support_lift_for_triangles(foot, huge),
            Err(Error::NonFiniteArithmetic)
        );
    }
    #[test]
    fn independent_dense_sample_is_a_lower_bound_and_analytic_maximum() {
        // Independent barycentric grid oracle; its membership/height uses the
        // known analytic Ground right triangle y=0.5*x+0.25*z, not clipping.
        let ground = [[0., 0., 0.], [2., 1., 0.], [0., 0.5, 2.]];
        let foot = [[-0.5, -0.2, -0.5], [2.5, 0.4, -0.5], [-0.5, 0.1, 2.5]];
        let maximum = lift(foot, ground);
        let mut oracle = f64::NEG_INFINITY;
        let n = 200;
        for i in 0..=n {
            for j in 0..=n - i {
                let u = i as f64 / n as f64;
                let v = j as f64 / n as f64;
                let p = std::array::from_fn::<_, 3, _>(|k| {
                    foot[0][k] + u * (foot[1][k] - foot[0][k]) + v * (foot[2][k] - foot[0][k])
                });
                if p[0] >= 0. && p[2] >= 0. && p[0] + p[2] <= 2. {
                    oracle = oracle.max(0.5 * p[0] + 0.25 * p[2] - p[1]);
                }
            }
        }
        assert!(maximum + 1e-12 >= oracle, "clip{maximum} < oracle{oracle}");
        // On overlap, deficit=.3*x+.15*z+.05, maximized at (2,0).
        close(maximum, 0.65);
    }
    // Actual original rendered-foot/final-road source fixture: Mounted5,
    // elapsed23.05, road0/6060..6140; f32 source bits below are unchanged.
    // Export uses GlobalTransform::from(root).mul_transform(upper)
    // .mul_transform(relative_lower).transform_point(mesh_vertex).
    // Fixture SHA256: 652d4235c74c094076af68493f18e23a4940afbba377c8fc5c2a71b51a66607c
    // Affine exporter snapshot SHA256: 59e7cc8acb5843482cdd4c9b54c2a673641268125c6f1a214d78a5bd725eb7ae
    // This is a source-geometry fixture, not full native/world coverage.
    #[test]
    fn actual_source_rendered_foot_and_rebased_asphalt() {
        let foot: [Point; 3] = [
            [
                f32::from_bits(0xc4099647) as f64,
                f32::from_bits(0x428be11d) as f64,
                f32::from_bits(0x459a32af) as f64,
            ],
            [
                f32::from_bits(0xc40998e8) as f64,
                f32::from_bits(0x428be386) as f64,
                f32::from_bits(0x459a3295) as f64,
            ],
            [
                f32::from_bits(0xc40995ee) as f64,
                f32::from_bits(0x428bdba9) as f64,
                f32::from_bits(0x459a3234) as f64,
            ],
        ];
        let ground: [Point; 3] = [
            [
                f32::from_bits(0xc4099348) as f64,
                f32::from_bits(0x428c0ccd) as f64,
                f32::from_bits(0x459a2fe8) as f64,
            ],
            [
                f32::from_bits(0xc40cce36) as f64,
                f32::from_bits(0x428c0ccd) as f64,
                f32::from_bits(0x459a2470) as f64,
            ],
            [
                f32::from_bits(0xc4099c27) as f64,
                f32::from_bits(0x428c0ccd) as f64,
                f32::from_bits(0x459a39e7) as f64,
            ],
        ];
        assert!(ground.iter().all(|p| p[1] == ground[0][1]));
        let lowest = foot
            .into_iter()
            .min_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        // Independent analytic maximum: lowest vertex is strictly inside
        // flat Ground; no convex clipped interpolation can have a lower Y.
        for i in 0..3 {
            let a = ground[i];
            let b = ground[(i + 1) % 3];
            let cross = (b[0] - a[0]) * (lowest[2] - a[2]) - (b[2] - a[2]) * (lowest[0] - a[0]);
            assert!(cross < 0.);
        }
        let expected = ground[0][1] - lowest[1];
        close(expected, 0.095977783203125);
        close(lift(foot, ground), expected);
        close(
            lift(
                [foot[2], foot[1], foot[0]],
                [ground[2], ground[1], ground[0]],
            ),
            expected,
        );
    }
}

/// Immutable original Ground intermediates. Queries execute the complete
/// original clipping sequence using cached inputs; delayed errors retain the
/// original observation order. No contained scan or original-kernel fallback.
#[derive(Clone)]
pub struct PreparedGround {
    prepared: Result<GroundIntermediates, Error>,
}
#[derive(Clone)]
struct GroundIntermediates {
    origin: Point,
    g: [Point; 3],
    area: f64,
    orientation: f64,
    edges: [Result<Point, Error>; 3],
}
#[derive(Clone, Copy, Default, Debug)]
pub struct PreparedWork {
    pub queries: u64,
    pub contained_hits: u64,
    pub clipped_queries: u64,
    pub side_tests: u64,
}
impl PreparedGround {
    pub fn new(ground: [Point; 3]) -> Self {
        let prepared = (|| {
            if ground.iter().flatten().any(|x| !x.is_finite()) {
                return Err(Error::NonFiniteInput);
            }
            let origin = ground[0];
            let g = [
                shifted(ground[0], origin)?,
                shifted(ground[1], origin)?,
                shifted(ground[2], origin)?,
            ];
            let area = cross_xz(g[1], g[2])?;
            if area == 0. {
                return Err(Error::DegenerateGroundProjection);
            }
            let orientation = if area > 0. { 1. } else { -1. };
            // The original evaluates edge differences only as each edge is
            // visited. Keep each result delayed; do not make an unused error
            // observable when an earlier edge would return empty.
            let edges = std::array::from_fn(|edge| shifted(g[(edge + 1) % 3], g[edge]));
            Ok(GroundIntermediates {
                origin,
                g,
                area,
                orientation,
                edges,
            })
        })();
        Self { prepared }
    }
    pub fn support(&self, foot: [Point; 3]) -> Result<Option<f64>, Error> {
        self.support_recorded(foot, &mut PreparedWork::default())
    }
    pub fn support_recorded(
        &self,
        foot: [Point; 3],
        work: &mut PreparedWork,
    ) -> Result<Option<f64>, Error> {
        work.queries += 1;
        // Input validation precedes prepared arithmetic errors, exactly as in
        // the original combined foot/Ground input validation.
        if foot.iter().flatten().any(|x| !x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        let data = self.prepared.as_ref().map_err(|error| *error)?;
        let mut polygon = [[0.; 3]; CAPACITY];
        for (out, input) in polygon.iter_mut().zip(foot) {
            *out = shifted(input, data.origin)?;
        }
        let mut len = 3;
        let mut contained = true;
        for edge in 0..3 {
            let a = data.g[edge];
            // Evaluate a delayed edge error only when this edge is reached.
            // Original empty clipping on an earlier edge returns first.
            let direction = data.edges[edge]?;
            let side = |point| {
                let relative = shifted(point, a)?;
                finite(cross_xz(direction, relative)? * data.orientation)
            };
            let mut next = [[0.; 3]; CAPACITY];
            let mut next_len = 0;
            let mut previous = polygon[len - 1];
            work.side_tests += 1;
            let last_side = side(previous)?;
            let mut previous_side = last_side;
            for (index, current) in polygon.iter().copied().take(len).enumerate() {
                // The last polygon point is unchanged during this pass. Its
                // exact side/error was already evaluated before the first point.
                let current_side = if index + 1 == len {
                    last_side
                } else {
                    work.side_tests += 1;
                    side(current)?
                };
                if (previous_side >= 0.) != (current_side >= 0.) {
                    push(
                        &mut next,
                        &mut next_len,
                        intersection(previous, current, previous_side, current_side)?,
                    )?;
                }
                if current_side >= 0. {
                    push(&mut next, &mut next_len, current)?;
                } else {
                    contained = false;
                }
                previous = current;
                previous_side = current_side;
            }
            if next_len == 0 {
                work.clipped_queries += 1;
                return Ok(None);
            }
            polygon = next;
            len = next_len;
        }
        let mut maximum = f64::NEG_INFINITY;
        for point in polygon.iter().take(len) {
            let u = finite(cross_xz(*point, data.g[2])? / data.area)?;
            let v = finite(cross_xz(data.g[1], *point)? / data.area)?;
            let height = finite(finite(u * data.g[1][1])? + finite(v * data.g[2][1])?)?;
            let deficit = finite(height - point[1])?;
            maximum = maximum.max(deficit);
        }
        if contained {
            work.contained_hits += 1;
        } else {
            work.clipped_queries += 1;
        }
        Ok(Some(maximum))
    }
}

#[cfg(test)]
mod prepared_tests;
