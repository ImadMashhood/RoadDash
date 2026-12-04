//! Conservative whole-sweep certificate for supported solid CCD buffer hits.
//! Ideal Bernstein positivity is followed by outward-rounded native-operation intervals;
//! uncertainty retains the original hit. Geometry and backend bindings are checked by the caller.
#[derive(Clone, Copy, Debug)]
struct I {
    lo: f64,
    hi: f64,
}
type P = [I; 4];
impl I {
    fn point(x: f32) -> Self {
        Self {
            lo: x as f64,
            hi: x as f64,
        }
    }
    fn hull(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
    // One outward f32 neighbour absorbs f64 operation error AND conversion rounding.
    // Nonfinite range => fail closed; zero/subnormal ranges include flushed zero.
    fn out(lo: f64, hi: f64) -> Option<Self> {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return None;
        }
        let l = (lo as f32).next_down();
        let h = (hi as f32).next_up();
        if !l.is_finite() || !h.is_finite() {
            return None;
        }
        let mut r = Self {
            lo: l as f64,
            hi: h as f64,
        };
        let m = f32::MIN_POSITIVE as f64;
        if r.lo < m && r.hi > -m {
            r.lo = r.lo.min(0.);
            r.hi = r.hi.max(0.);
        }
        Some(r)
    }
    fn add(self, b: Self) -> Option<Self> {
        Self::out(self.lo + b.lo, self.hi + b.hi)
    }
    fn neg(self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
    fn sub(self, b: Self) -> Option<Self> {
        self.add(b.neg())
    }
    fn mul(self, b: Self) -> Option<Self> {
        let a = [
            self.lo * b.lo,
            self.lo * b.hi,
            self.hi * b.lo,
            self.hi * b.hi,
        ];
        Self::out(
            a.iter().copied().fold(f64::INFINITY, f64::min),
            a.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    fn div(self, b: Self) -> Option<Self> {
        if b.lo <= 0. && b.hi >= 0. {
            return None;
        }
        let a = [
            self.lo / b.lo,
            self.lo / b.hi,
            self.hi / b.lo,
            self.hi / b.hi,
        ];
        Self::out(
            a.iter().copied().fold(f64::INFINITY, f64::min),
            a.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    fn sqrt(self) -> Option<Self> {
        if self.lo < 0. {
            None
        } else {
            Self::out(self.lo.sqrt(), self.hi.sqrt())
        }
    }
}
fn z() -> I {
    I::point(0.)
}
fn one() -> I {
    I::point(1.)
}
fn sum3(a: I, b: I, c: I) -> Option<I> {
    Some(
        a.add(b)?
            .add(c)?
            .hull(a.add(b.add(c)?)?)
            .hull(a.add(c)?.add(b)?),
    )
}
fn dot3(a: [I; 3], b: [I; 3]) -> Option<I> {
    sum3(a[0].mul(b[0])?, a[1].mul(b[1])?, a[2].mul(b[2])?)
}
fn dot4pair(a: [I; 4], b: [I; 4]) -> Option<I> {
    let v = [
        a[0].mul(b[0])?,
        a[1].mul(b[1])?,
        a[2].mul(b[2])?,
        a[3].mul(b[3])?,
    ];
    v[0].add(v[2])?.add(v[1].add(v[3])?)
}
fn dot4(a: [I; 4]) -> Option<I> {
    let v = [
        a[0].mul(a[0])?,
        a[1].mul(a[1])?,
        a[2].mul(a[2])?,
        a[3].mul(a[3])?,
    ];
    // Audited SSE2 grouping (x+z)+(y+w), plus scalar grouping.
    Some(
        v[0].add(v[2])?
            .add(v[1].add(v[3])?)?
            .hull(v[0].add(v[1])?.add(v[2])?.add(v[3])?),
    )
}
fn rotate(q: [I; 4], v: [I; 3]) -> Option<[I; 3]> {
    let b = [q[0], q[1], q[2]];
    let two = I::point(2.);
    let scale = q[3].mul(q[3])?.sub(dot3(b, b)?)?;
    let d = dot3(v, b)?.mul(two)?;
    let w = q[3].mul(two)?;
    let cross = [
        b[1].mul(v[2])?.sub(b[2].mul(v[1])?)?,
        b[2].mul(v[0])?.sub(b[0].mul(v[2])?)?,
        b[0].mul(v[1])?.sub(b[1].mul(v[0])?)?,
    ];
    let mut r = [z(); 3];
    for j in 0..3 {
        r[j] = v[j].mul(scale)?.add(b[j].mul(d)?)?.add(cross[j].mul(w)?)?;
    }
    Some(r)
}
#[derive(Clone, Copy)]
pub(super) struct Input {
    pub c1: [f32; 3],
    pub c2: [f32; 3],
    pub q1: [f32; 4],
    pub q2: [f32; 4],
    pub moving_half: [f32; 3],
    pub fixed_center: [f32; 3],
    pub fixed_half: [f32; 3],
    pub incoming_fraction: f32,
}
fn pose_corner(i: &Input, v: [I; 3], t: I, final_pose: bool) -> Option<[I; 3]> {
    let mut q = i.q1.map(I::point);
    if final_pose {
        q = i.q2.map(I::point);
    } else {
        // The sign branch must match actual native dot, not an ideal dot guess.
        let dot = dot4pair(i.q1.map(I::point), i.q2.map(I::point))?;
        if dot.lo < 0. && dot.hi >= 0. {
            return None;
        }
        if dot.hi < 0. {
            q = q.map(I::neg);
        }
        let s = one().sub(t)?;
        for j in 0..4 {
            q[j] = q[j].mul(s)?.add(I::point(i.q2[j]).mul(t)?)?;
        }
        let len = dot4(q)?.sqrt()?;
        for x in &mut q {
            *x = x.div(len)?;
        }
    }
    // Sweep::transform_at has an explicit local-center subtraction even at zero.
    let shift = rotate(q, [z(); 3])?;
    let r = rotate(q, v)?;
    let mut p = [z(); 3];
    for j in 0..3 {
        let c = if final_pose {
            I::point(i.c2[j])
        } else {
            I::point(i.c1[j])
                .mul(one().sub(t)?)?
                .add(I::point(i.c2[j]).mul(t)?)?
        };
        p[j] = c.sub(shift[j])?.add(r[j])?;
    }
    Some(p)
}
// Polynomial operations use outward intervals too; they enclose IDEAL coefficients.
fn padd(a: P, b: P) -> Option<P> {
    let mut r = [z(); 4];
    for j in 0..4 {
        r[j] = a[j].add(b[j])?;
    }
    Some(r)
}
fn pneg(a: P) -> P {
    a.map(I::neg)
}
fn pmul(a: P, b: P) -> Option<P> {
    let mut r = [z(); 4];
    for j in 0..4 {
        for k in 0..4 - j {
            r[j + k] = r[j + k].add(a[j].mul(b[k])?)?;
        }
    }
    Some(r)
}
fn pscale(a: P, b: I) -> Option<P> {
    let mut r = a;
    for x in &mut r {
        *x = x.mul(b)?;
    }
    Some(r)
}
fn bernstein_positive(
    i: &Input,
    corner: [f32; 3],
    axis: usize,
    side: f32,
    plane: I,
) -> Option<bool> {
    let mut q1 = i.q1;
    let dot = dot4pair(q1.map(I::point), i.q2.map(I::point))?;
    if dot.lo < 0. && dot.hi >= 0. {
        return None;
    }
    if dot.hi < 0. {
        q1 = q1.map(|v| -v);
    }
    let mut q = [[z(); 4]; 4];
    for j in 0..4 {
        q[j][0] = I::point(q1[j]);
        q[j][1] = I::point(i.q2[j]).sub(q[j][0])?;
    }
    let mut d = [z(); 4];
    for x in q {
        d = padd(d, pmul(x, x)?)?;
    }
    let mut b2 = [z(); 4];
    for x in &q[..3] {
        b2 = padd(b2, pmul(*x, *x)?)?;
    }
    let mut vd = [z(); 4];
    for j in 0..3 {
        vd = padd(vd, pscale(q[j], I::point(corner[j]))?)?;
    }
    let (j, k) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    let cross = padd(
        pscale(q[j], I::point(corner[k]))?,
        pneg(pscale(q[k], I::point(corner[j]))?),
    )?;
    let rot = padd(
        padd(
            pscale(padd(pmul(q[3], q[3])?, pneg(b2))?, I::point(corner[axis]))?,
            pscale(pmul(q[axis], vd)?, I::point(2.))?,
        )?,
        pscale(pmul(cross, q[3])?, I::point(2.))?,
    )?;
    let c = [
        I::point(i.c1[axis]).sub(plane)?,
        I::point(i.c2[axis]).sub(I::point(i.c1[axis]))?,
        z(),
        z(),
    ];
    let p = pscale(padd(pmul(c, d)?, rot)?, I::point(side))?;
    // Change variable t=incoming_fraction*u; power -> degree-three Bernstein.
    let mut a = p;
    let mut power = one();
    for j in 0..4 {
        a[j] = a[j].mul(power)?;
        power = power.mul(I::point(i.incoming_fraction))?;
    }
    let third = I::point(1.).div(I::point(3.))?;
    let coeff = [
        a[0],
        a[0].add(a[1].mul(third)?)?,
        a[0].add(a[1].mul(I::point(2.))?.mul(third)?)?
            .add(a[2].mul(third)?)?,
        a[0].add(a[1])?.add(a[2])?.add(a[3])?,
    ];
    let good = coeff.iter().all(|v| v.lo > 0.);
    Some(good)
}
// Algorithm resource limits only. Unknown preserves Modern; no geometric tolerance.
const MAX_NODES_PER_CORNER: usize = 16_384;
const MAX_DYADIC_DEPTH: u32 = 24;
fn native_adaptive(
    i: &Input,
    corner: [I; 3],
    axis: usize,
    side: f32,
    plane: I,
    t: I,
    depth: u32,
    nodes: &mut usize,
    max_depth: &mut u32,
    lower: &mut f64,
) -> bool {
    if *nodes >= MAX_NODES_PER_CORNER {
        return false;
    }
    *nodes += 1;
    *max_depth = (*max_depth).max(depth);
    if let Some(distance) = pose_corner(i, corner, t, false)
        .and_then(|p| p[axis].sub(plane))
        .and_then(|p| p.mul(I::point(side)))
    {
        if distance.lo > 0. {
            *lower = (*lower).min(distance.lo);
            return true;
        }
        // A wholly nonpositive range is a definite veto for this plane.
        if distance.hi <= 0. {
            return false;
        }
    }
    if depth >= MAX_DYADIC_DEPTH {
        return false;
    }
    let mid = (t.lo + t.hi) * 0.5;
    if mid <= t.lo || mid >= t.hi {
        return false;
    }
    native_adaptive(
        i,
        corner,
        axis,
        side,
        plane,
        I { lo: t.lo, hi: mid },
        depth + 1,
        nodes,
        max_depth,
        lower,
    ) && native_adaptive(
        i,
        corner,
        axis,
        side,
        plane,
        I { lo: mid, hi: t.hi },
        depth + 1,
        nodes,
        max_depth,
        lower,
    )
}
/// Proposal only. Some(plane) certifies the specifically audited native graph;
/// None means RETAIN the original Modern hit. No queries, poses, events or state writes.
pub(super) fn certify(i: Input) -> Option<(usize, f32)> {
    if !(i.incoming_fraction > 0. && i.incoming_fraction <= 1.) {
        return None;
    }
    for x in
        i.c1.into_iter()
            .chain(i.c2)
            .chain(i.q1)
            .chain(i.q2)
            .chain(i.moving_half)
            .chain(i.fixed_center)
            .chain(i.fixed_half)
    {
        if !x.is_finite() || x.is_subnormal() {
            return None;
        }
    }
    if i.moving_half
        .iter()
        .chain(i.fixed_half.iter())
        .any(|v| *v <= 0.)
    {
        return None;
    }
    for axis in 0..3 {
        for side in [-1., 1.] {
            let plane = if side > 0. {
                I::point(i.fixed_center[axis]).add(I::point(i.fixed_half[axis]))?
            } else {
                I::point(i.fixed_center[axis]).sub(I::point(i.fixed_half[axis]))?
            };
            let mut okay = true;
            for mask in 0..8 {
                let corner = std::array::from_fn(|j| {
                    if mask & (1 << j) == 0 {
                        -i.moving_half[j]
                    } else {
                        i.moving_half[j]
                    }
                });
                if !bernstein_positive(&i, corner, axis, side, plane)? {
                    okay = false;
                    break;
                }
                let mut nodes = 0usize;
                let mut max_depth = 0u32;
                let mut certified_lower = f64::INFINITY;
                okay = native_adaptive(
                    &i,
                    corner.map(I::point),
                    axis,
                    side,
                    plane,
                    I {
                        lo: 0.,
                        hi: i.incoming_fraction as f64,
                    },
                    0,
                    &mut nodes,
                    &mut max_depth,
                    &mut certified_lower,
                );
                // final_transform uses raw q2 instead of normalized q2; include explicitly
                // only if full incoming interval reaches t=1.
                if okay && i.incoming_fraction == 1. {
                    let p = pose_corner(&i, corner.map(I::point), one(), true)?;
                    if p[axis].sub(plane)?.mul(I::point(side))?.lo <= 0. {
                        okay = false;
                    }
                }
                if !okay {
                    break;
                }
            }
            if okay {
                return Some((axis, side));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Input {
        Input {
            c1: [0., 2., 0.],
            c2: [1., 2., 0.],
            q1: [0., 0., 0., 1.],
            q2: [0., 0., 0., 1.],
            moving_half: [0.1; 3],
            fixed_center: [0., -0.5, 0.],
            fixed_half: [10., 0.5, 10.],
            incoming_fraction: 1.,
        }
    }
    #[test]
    fn obvious_clear_translation() {
        assert!(certify(scene()).is_some());
    }
    #[test]
    fn physical_floor_crossing_keeps_hit() {
        let mut i = scene();
        i.c2[1] = -1.;
        assert!(certify(i).is_none());
    }
    #[test]
    fn rotating_bar_endpoint_clear_is_not_enough() {
        let mut i = scene();
        i.c1 = [0., 0.8, 0.];
        i.c2 = i.c1;
        i.moving_half = [1., 0.1, 0.1];
        i.q1 = [0., 0., 0.38268343, 0.9238795];
        i.q2 = [0., 0., 0.9238795, 0.38268343];
        assert!(certify(i).is_none());
    }
    #[test]
    fn unsupported_is_fail_closed() {
        let mut i = scene();
        i.incoming_fraction = 0.0;
        assert!(certify(i).is_none());
        i = scene();
        i.c1[0] = f32::NAN;
        assert!(certify(i).is_none());
    }
}

#[cfg(test)]
mod captured_probe {
    use super::*;
    #[test]
    fn captured_ankle_reports_certificate_or_unknown() {
        assert_eq!(
            core::any::type_name::<crate::math::Rotation>(),
            "glam::f32::sse2::quat::Quat"
        );
        assert_eq!(core::mem::align_of::<crate::math::Rotation>(), 16);
        let i = Input {
            c1: [0.17871533, 0.17747663, 75.68757],
            c2: [0.17267178, 0.16657566, 75.96262],
            q1: [0.6907167, 0.023951333, 0.036108244, 0.7218262],
            q2: [0.66158956, -0.0052461955, 0.003680192, 0.74983877],
            moving_half: [0.1, 0.06, 0.16],
            fixed_center: [0.0, -0.5, 0.0],
            fixed_half: [500.0, 0.5, 500.0],
            incoming_fraction: 1.0,
        };
        std::println!("CAPTURED_ANKLE_CERTIFICATE {:?}", certify(i));
    }
}

#[cfg(test)]
mod finite_edges {
    use super::*;
    fn input() -> Input {
        Input {
            c1: [0., 2., 0.],
            c2: [1., 2., 0.],
            q1: [0., 0., 0., 1.],
            q2: [0., 0., 0., 1.],
            moving_half: [0.1; 3],
            fixed_center: [0., -0.5, 0.],
            fixed_half: [10., 0.5, 10.],
            incoming_fraction: 1.,
        }
    }
    #[test]
    fn subnormal_and_infinite_input_retain_hit() {
        let mut i = input();
        i.c1[0] = f32::from_bits(1);
        assert!(certify(i).is_none());
        i = input();
        i.q2[0] = f32::INFINITY;
        assert!(certify(i).is_none());
    }
    #[test]
    fn degenerate_normalization_retain_hit() {
        let mut i = input();
        i.q1 = [0.; 4];
        i.q2 = [0.; 4];
        assert!(certify(i).is_none());
    }
    #[test]
    fn touching_floor_retains_hit() {
        let mut i = input();
        i.moving_half = [0.125; 3];
        i.c1[1] = 0.125;
        i.c2[1] = 0.125;
        assert!(certify(i).is_none());
    }
}
