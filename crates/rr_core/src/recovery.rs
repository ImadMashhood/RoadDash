//! On-foot authority and neutral-delay policy; independent of presentation/physics.
/// Gentle supported adhesion allows capsule edges to climb curbs; retain the
/// existing full downward speed while airborne. Units are metres per second.
pub fn foot_downward_speed(grounded: bool) -> f32 {
    if grounded { 0.5 } else { 5.0 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FootMode {
    #[default]
    AutoSeekBike,
    Manual,
    Finished,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct FootControl {
    pub mode: FootMode,
    neutral: f32,
}
impl FootControl {
    pub fn step(&mut self, active: bool, assist: bool, dt: f32, delay: f32) -> FootMode {
        if self.mode == FootMode::Finished {
            return self.mode;
        }
        if active {
            self.mode = FootMode::Manual;
            self.neutral = 0.0;
        } else if self.mode == FootMode::Manual {
            self.neutral += dt.max(0.0);
            if assist && self.neutral + 1e-6 >= delay {
                self.mode = FootMode::AutoSeekBike;
            }
        } else if !assist {
            self.mode = FootMode::Manual;
            self.neutral = 0.0;
        }
        self.mode
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manual_wins_and_assist_waits_for_continuous_neutral_input() {
        for hz in [30, 60, 120] {
            let dt = 1.0 / hz as f32;
            let mut c = FootControl::default();
            assert_eq!(c.step(true, true, dt, 0.35), FootMode::Manual);
            for _ in 0..(hz / 4) {
                assert_eq!(c.step(false, true, dt, 0.35), FootMode::Manual);
            }
            c.step(true, true, dt, 0.35);
            for _ in 0..hz {
                c.step(false, true, dt, 0.35);
            }
            assert_eq!(c.mode, FootMode::AutoSeekBike);
            c.step(true, false, dt, 0.35);
            for _ in 0..hz {
                assert_eq!(c.step(false, false, dt, 0.35), FootMode::Manual);
            }
            c.mode = FootMode::Finished;
            assert_eq!(c.step(true, true, dt, 0.35), FootMode::Finished);
        }
    }
}

/// A failed standing-volume check is retried for a bounded grace period. This
/// never authorizes teleporting through a wall or moving the rider's wreck.
#[derive(Clone, Copy, Debug, Default)]
pub struct StandUpWatch {
    blocked: Option<f32>,
    retry: f32,
}
impl StandUpWatch {
    pub const GRACE_SECONDS: f32 = 3.;
    pub const RETRY_SECONDS: f32 = 0.25;
    pub fn tick(&mut self, dt: f32, settled: bool) {
        self.retry = (self.retry - dt.max(0.)).max(0.);
        if let Some(age) = &mut self.blocked {
            if settled {
                *age += dt.max(0.);
            } else {
                *self = Self::default();
            }
        }
    }
    pub fn ready(self) -> bool {
        self.retry <= 0.
    }
    pub fn failed(&mut self) {
        self.blocked.get_or_insert(0.);
        self.retry = Self::RETRY_SECONDS;
    }
    pub fn exhausted(self) -> bool {
        self.blocked
            .is_some_and(|age| age + 1e-5 >= Self::GRACE_SECONDS)
    }
}

/// Existing physical NPC lifetime; equality still belongs to the active side.
/// The adapter retains its original strict `elapsed > lifetime` transition.
pub const NPC_PHYSICAL_LIFETIME_SECONDS: f32 = 18.;

/// One temporary obstruction may defer a terminal decision, never admission.
/// `now` is the existing Racing-only recovery elapsed clock, so pause cannot
/// age this rule. Later NPCs cannot refresh the first fixed deadline.
#[derive(Clone, Copy, Debug, Default)]
pub struct TemporaryStandUpGrace {
    deadline: Option<f32>,
    final_query_taken: bool,
}
impl TemporaryStandUpGrace {
    pub fn witness(&mut self, now: f32, remaining_physical_lifetime: f32) -> bool {
        if self.deadline.is_some()
            || !now.is_finite()
            || now < 0.
            || !remaining_physical_lifetime.is_finite()
            || !(0. ..=NPC_PHYSICAL_LIFETIME_SECONDS).contains(&remaining_physical_lifetime)
        {
            return false;
        }
        let deadline = now + remaining_physical_lifetime + StandUpWatch::RETRY_SECONDS;
        if !deadline.is_finite() || deadline <= now {
            return false;
        }
        self.deadline = Some(deadline);
        true
    }
    pub fn waiting(self, now: f32) -> bool {
        now.is_finite() && now >= 0. && self.deadline.is_some_and(|deadline| now < deadline)
    }
    /// Exactly one last full geometry query, even if ordinary retry cadence
    /// would not be ready at expiry. A negative result remains terminal.
    pub fn take_final_query(&mut self, now: f32) -> bool {
        if !self.final_query_taken
            && now.is_finite()
            && self.deadline.is_some_and(|deadline| now >= deadline)
        {
            self.final_query_taken = true;
            true
        } else {
            false
        }
    }
    pub fn deadline(self) -> Option<f32> {
        self.deadline
    }
}

/// Translate the captured articulated pose relative to its support, then raise
/// it only if needed. A standing capsule's centre is not an anatomical torso
/// height: lowering every original limb to that centre can drive feet into the
/// floor. This only describes a route; callers must query every original shape
/// along both legs and independently validate the final standing volume.
pub fn support_relative_standup_route(
    torso: [f32; 3],
    center: [f32; 3],
    original_floor: f32,
    destination_floor: f32,
) -> Option<[[f32; 3]; 2]> {
    if torso
        .into_iter()
        .chain(center)
        .chain([original_floor, destination_floor])
        .any(|value| !value.is_finite())
    {
        return None;
    }
    let ground_delta = destination_floor - original_floor;
    let translated_height = torso[1] + ground_delta;
    let remaining_raise = center[1] - translated_height;
    let travel = [center[0] - torso[0], ground_delta, center[2] - torso[2]];
    if travel
        .into_iter()
        .chain([translated_height, remaining_raise])
        .any(|value| !value.is_finite())
    {
        return None;
    }
    Some([travel, [0., remaining_raise.max(0.), 0.]])
}

/// Optional query route bounded by the independently validated standing
/// capsule's existing world-floor clearance. No body or budget is modified.
pub fn support_relative_standup_clearance_route(
    torso: [f32; 3],
    center: [f32; 3],
    original_floor: f32,
    destination_floor: f32,
    clearance: f32,
) -> Option<[[f32; 3]; 3]> {
    if !clearance.is_finite() || clearance < 0. {
        return None;
    }
    if clearance == 0. {
        let [travel, raise] =
            support_relative_standup_route(torso, center, original_floor, destination_floor)?;
        return Some([[0.; 3], travel, raise]);
    }
    let raised = [torso[0], torso[1] + clearance, torso[2]];
    let [travel, raise] =
        support_relative_standup_route(raised, center, original_floor, destination_floor)?;
    Some([[0., clearance, 0.], travel, raise])
}

/// Deterministic, local standing search. Every alternative is within three
/// metres, tested in increasing rings; the unchanged original is always first.
pub fn standup_offsets() -> impl Iterator<Item = [f32; 2]> {
    const DIRECTIONS: [[f32; 2]; 8] = [
        [1., 0.],
        [-1., 0.],
        [0., 1.],
        [0., -1.],
        [
            std::f32::consts::FRAC_1_SQRT_2,
            std::f32::consts::FRAC_1_SQRT_2,
        ],
        [
            -std::f32::consts::FRAC_1_SQRT_2,
            std::f32::consts::FRAC_1_SQRT_2,
        ],
        [
            std::f32::consts::FRAC_1_SQRT_2,
            -std::f32::consts::FRAC_1_SQRT_2,
        ],
        [
            -std::f32::consts::FRAC_1_SQRT_2,
            -std::f32::consts::FRAC_1_SQRT_2,
        ],
    ];
    std::iter::once([0., 0.]).chain(
        [0.6, 1.2, 2., 3.]
            .into_iter()
            .flat_map(|radius| DIRECTIONS.map(move |d| [d[0] * radius, d[1] * radius])),
    )
}

#[cfg(test)]
mod standup_tests {
    use super::*;
    #[test]
    fn support_relative_route_preserves_tall_pose_clearance_on_both_slopes() {
        for floor in [-0.3, 0., 0.3] {
            let [travel, raise] =
                support_relative_standup_route([0., 1.3, 0.], [2., floor + 0.98, 0.], 0., floor)
                    .unwrap();
            assert_eq!(travel, [2., floor, 0.]);
            assert_eq!(raise, [0.; 3]);
            assert!(((1.3 + travel[1]) - floor - 1.3).abs() < 1e-6);
        }
    }
    #[test]
    fn support_relative_route_raises_low_pose_and_rejects_nonfinite_arithmetic() {
        let [travel, raise] =
            support_relative_standup_route([0., 0.17, 0.], [2., 1.18, 0.], 0., 0.2).unwrap();
        assert_eq!(travel, [2., 0.2, 0.]);
        assert!((raise[1] - 0.81).abs() < 1e-6);
        for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(support_relative_standup_route([invalid, 0., 0.], [0.; 3], 0., 0.).is_none());
            assert!(support_relative_standup_route([0.; 3], [0., invalid, 0.], 0., 0.).is_none());
            assert!(support_relative_standup_route([0.; 3], [0.; 3], invalid, 0.).is_none());
            assert!(support_relative_standup_route([0.; 3], [0.; 3], 0., invalid).is_none());
        }
        assert!(support_relative_standup_route([0.; 3], [0.; 3], -f32::MAX, f32::MAX).is_none());
        assert!(
            support_relative_standup_route([-f32::MAX, 0., 0.], [f32::MAX, 0., 0.], 0., 0.)
                .is_none()
        );
    }
    #[test]
    fn blocked_standup_has_a_bounded_grace_and_airborne_motion_releases_it() {
        for hz in [30, 60, 120] {
            let mut watch = StandUpWatch::default();
            watch.failed();
            for _ in 0..hz * 2 {
                watch.tick(1. / hz as f32, true);
            }
            assert!(!watch.exhausted());
            assert!(watch.ready());
            for _ in 0..hz + 1 {
                watch.tick(1. / hz as f32, true);
            }
            assert!(watch.exhausted());
            watch.tick(1. / hz as f32, false);
            assert!(!watch.exhausted());
        }
    }
    #[test]
    fn standing_search_keeps_origin_first_and_never_exceeds_local_budget() {
        let offsets: Vec<_> = standup_offsets().collect();
        assert_eq!(offsets.len(), 33);
        assert_eq!(offsets[0], [0., 0.]);
        assert!(offsets.iter().all(|[x, z]| x * x + z * z <= 9.00001));
        for [x, z] in &offsets {
            assert!(offsets.contains(&[-x, -z]));
        }
    }
}

/// Odd/even authored rings preserve courtyard holes. This is volume admission
/// data, not an inference from model/detail visibility or texture pixels.
pub fn inside_closed_footprint(point: [f32; 2], rings: &[Vec<[f32; 2]>]) -> bool {
    let [x, z] = point;
    let mut inside = false;
    for ring in rings {
        for (a, b) in ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .take(ring.len())
        {
            if (a[1] > z) != (b[1] > z) && x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
        }
    }
    inside
}
#[cfg(test)]
mod footprint_tests {
    use super::*;
    #[test]
    fn enclosed_building_rings_preserve_open_courtyards() {
        let rings = vec![
            vec![[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]],
            vec![[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
        ];
        assert!(inside_closed_footprint([2., 0.], &rings));
        assert!(!inside_closed_footprint([0., 0.], &rings));
        assert!(!inside_closed_footprint([5., 0.], &rings));
    }
}

#[cfg(test)]
mod clearance_route_tests {
    use super::*;
    #[test]
    fn bounded_clearance_preserves_support_height_without_downward_final_leg() {
        for floor in [-0.2, 0., 0.2] {
            let [up, travel, raise] = support_relative_standup_clearance_route(
                [0., 1.3, 0.],
                [2., floor + 0.98, 0.],
                0.,
                floor,
                0.05,
            )
            .unwrap();
            assert_eq!(up, [0., 0.05, 0.]);
            assert_eq!(travel, [2., floor, 0.]);
            assert_eq!(raise, [0.; 3]);
        }
        for bad in [-0.01, f32::NAN, f32::INFINITY] {
            assert!(
                support_relative_standup_clearance_route([0.; 3], [0.; 3], 0., 0., bad).is_none()
            );
        }
        assert!(
            support_relative_standup_clearance_route([0., f32::MAX, 0.], [0.; 3], 0., 0., f32::MAX)
                .is_none()
        );
    }
}

#[cfg(test)]
mod temporary_standup_grace_tests {
    use super::*;
    #[test]
    fn only_first_observed_lifetime_can_extend_grace_and_final_query_is_once() {
        let mut wait = TemporaryStandUpGrace::default();
        assert!(wait.witness(2., 16.));
        assert_eq!(wait.deadline(), Some(18.25));
        assert!(!wait.witness(4., 18.));
        assert_eq!(wait.deadline(), Some(18.25));
        for _ in 0..1000 {
            assert!(wait.waiting(2.));
        } // paused recovery clock
        assert!(wait.waiting(18.));
        assert!(!wait.waiting(18.25));
        assert!(wait.take_final_query(18.25));
        assert!(!wait.take_final_query(19.));
        assert!(!wait.witness(19., 18.));
    }
    #[test]
    fn invalid_or_unknown_witness_never_changes_original_three_second_watch() {
        for remaining in [-1., 18.01, f32::NAN, f32::INFINITY] {
            let mut wait = TemporaryStandUpGrace::default();
            assert!(!wait.witness(2., remaining));
            assert!(!wait.waiting(3.));
            assert!(!wait.take_final_query(3.));
        }
        let mut watch = StandUpWatch::default();
        watch.failed();
        for _ in 0..180 {
            watch.tick(1. / 60., true);
        }
        assert!(watch.exhausted());
        assert_eq!(NPC_PHYSICAL_LIFETIME_SECONDS, 18.);
    }
}
