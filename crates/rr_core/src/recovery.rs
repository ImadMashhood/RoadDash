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
        self.retry = 0.25;
    }
    pub fn exhausted(self) -> bool {
        self.blocked
            .is_some_and(|age| age + 1e-5 >= Self::GRACE_SECONDS)
    }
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
