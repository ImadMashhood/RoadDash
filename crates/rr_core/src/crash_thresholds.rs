//! Explicit condition/balance and contact admission rules. No forces, solver,
//! rendering or network state is owned here.
use crate::HitChain;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Policy {
    pub police_direct_hits: u8,
    pub bad_landing_enabled: bool,
    pub bad_landing_closing_mps: f32,
    pub support_normal_y: f32,
}
impl Policy {
    pub const ACCEPTED: Self = Self {
        police_direct_hits: 3,
        bad_landing_enabled: true,
        bad_landing_closing_mps: 50. / 3.6,
        support_normal_y: std::f32::consts::FRAC_1_SQRT_2,
    };
    pub fn direct_limit(self, police: bool) -> u8 {
        if police {
            self.police_direct_hits.clamp(1, 3)
        } else {
            3
        }
    }
    /// Preserve the accepted shared 3s chain and 250ms duplicate gate. Police
    /// admission is independently authored but cannot raise the 3-hit ceiling.
    pub fn direct_hit(self, chain: &mut HitChain, now: f32, police: bool) -> Option<BalanceHit> {
        if !now.is_finite() || chain.last.is_some_and(|last| now - last < 0.25) {
            return None;
        }
        chain.direct_hit(now);
        let required = self.direct_limit(police);
        let knocked_off = chain.count >= required;
        Some(BalanceHit {
            count: chain.count,
            required,
            knocked_off,
            balance: if knocked_off {
                0.
            } else {
                100. * (3 - chain.count) as f32 / 3.
            },
        })
    }
    /// A real support contact must oppose downward *relative* pre-solver
    /// velocity. Fast horizontal riding, walls, grazing and ordinary jump/hop
    /// returns do not become bad landings merely because world speed is high.
    pub fn landing_closing(
        self,
        incoming: [f32; 3],
        support: [f32; 3],
        normal: [f32; 3],
        active: bool,
    ) -> Option<f32> {
        if !active
            || incoming
                .iter()
                .chain(support.iter())
                .chain(normal.iter())
                .any(|v| !v.is_finite())
        {
            return None;
        }
        let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
        if length <= f32::EPSILON {
            return None;
        }
        let up = normal.map(|n| n / length);
        if up[1] < self.support_normal_y {
            return None;
        }
        Some(
            ((support[0] - incoming[0]) * up[0]
                + (support[1] - incoming[1]) * up[1]
                + (support[2] - incoming[2]) * up[2])
                .max(0.),
        )
    }
    /// Require severe downward motion as well as impact-normal closing. This
    /// prevents an ordinary fast uphill ramp approach with tiny gravity descent
    /// from being reclassified as a vertical bad landing.
    pub fn bad_landing(self, closing: f32, downward_relative: f32) -> bool {
        self.bad_landing_enabled
            && closing.is_finite()
            && downward_relative.is_finite()
            && closing >= self.bad_landing_closing_mps
            && downward_relative >= self.bad_landing_closing_mps
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceHit {
    pub count: u8,
    pub required: u8,
    pub knocked_off: bool,
    pub balance: f32,
}
/// Read-only condition contract. Legacy `Rider.health` represents temporary
/// balance; permanent injury, bike condition and fight stamina are independent.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Conditions {
    pub balance: f32,
    pub fight_stamina: f32,
    pub bike_durability: f32,
    pub rider_condition: f32,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_and_default_police_keep_exact_three_hit_chain_without_duplicates() {
        for police in [false, true] {
            let mut chain = HitChain::default();
            for (i, now) in [0., 2., 4.].into_iter().enumerate() {
                let hit = Policy::ACCEPTED
                    .direct_hit(&mut chain, now, police)
                    .unwrap();
                assert_eq!(hit.count, i as u8 + 1);
                assert_eq!(hit.knocked_off, i == 2);
                assert!(
                    Policy::ACCEPTED
                        .direct_hit(&mut chain, now, police)
                        .is_none()
                );
                assert_eq!(chain.count, i as u8 + 1);
            }
        }
        let mut chain = HitChain::default();
        Policy::ACCEPTED.direct_hit(&mut chain, 0., false);
        let next = Policy::ACCEPTED
            .direct_hit(&mut chain, 3.01, false)
            .unwrap();
        assert_eq!(next.count, 1);
        assert!(!next.knocked_off);
    }
    #[test]
    fn police_policy_is_independent_but_never_changes_the_ordinary_three_hit_rule() {
        let policy = Policy {
            police_direct_hits: 2,
            ..Policy::ACCEPTED
        };
        let mut chain = HitChain::default();
        assert!(
            !policy
                .direct_hit(&mut chain, 0., false)
                .unwrap()
                .knocked_off
        );
        assert!(policy.direct_hit(&mut chain, 1., true).unwrap().knocked_off);
        let mut ordinary = HitChain::default();
        assert!(
            !policy
                .direct_hit(&mut ordinary, 0., false)
                .unwrap()
                .knocked_off
        );
        assert!(
            !policy
                .direct_hit(&mut ordinary, 1., false)
                .unwrap()
                .knocked_off
        );
        assert!(
            policy
                .direct_hit(&mut ordinary, 2., false)
                .unwrap()
                .knocked_off
        );
    }
    #[test]
    fn landings_use_relative_normal_closing_and_preserve_normal_jumps() {
        let p = Policy::ACCEPTED;
        for down in [0., 0.2, 4., 8., 11., 13.8] {
            let closing = p
                .landing_closing([70., -down, 20.], [0.; 3], [0., 1., 0.], true)
                .unwrap();
            assert!(!p.bad_landing(closing, down));
        }
        assert!(
            p.bad_landing(
                p.landing_closing([0., -15., 0.], [0.; 3], [0., 1., 0.], true)
                    .unwrap(),
                15.
            )
        );
        assert_eq!(
            p.landing_closing([0., -15., 0.], [0., -15., 0.], [0., 1., 0.], true),
            Some(0.)
        );
        assert!(
            !p.bad_landing(
                p.landing_closing([0., -15., 0.], [0., -4., 0.], [0., 1., 0.], true)
                    .unwrap(),
                11.
            )
        );
        let ramp = p
            .landing_closing([70., -1., 0.], [0.; 3], [-0.5, 0.8660254, 0.], true)
            .unwrap();
        assert!(ramp > p.bad_landing_closing_mps);
        assert!(
            !p.bad_landing(ramp, 1.),
            "horizontal ramp speed is not a severe vertical landing"
        );
        for normal in [[1., 0., 0.], [0., -1., 0.], [0.; 3], [0., f32::NAN, 0.]] {
            assert!(
                p.landing_closing([0., -25., 0.], [0.; 3], normal, true)
                    .is_none()
            );
        }
        assert!(
            p.landing_closing([0., -25., 0.], [0.; 3], [0., 1., 0.], false)
                .is_none()
        );
        assert!(
            !Policy {
                bad_landing_enabled: false,
                ..p
            }
            .bad_landing(100., 100.)
        );
    }
}
