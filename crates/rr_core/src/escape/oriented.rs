//! Identity and command math for a bounded AI departure from a blocked turn.
pub const MAX_DISTANCE: f32 = 65.;
fn unit(v: [f32; 2]) -> Option<[f32; 2]> {
    let length = v[0].hypot(v[1]);
    (v.into_iter().all(f32::is_finite) && length.is_finite() && length > f32::EPSILON)
        .then(|| v.map(|x| x / length))
}
pub fn turn_angle(from: [f32; 2], to: [f32; 2]) -> Option<f32> {
    let a = unit(from)?;
    let b = unit(to)?;
    Some((a[1] * b[0] - a[0] * b[1]).atan2(a[0] * b[0] + a[1] * b[1]))
}
#[derive(Clone, Debug, Default)]
pub struct State {
    owner: Option<u64>,
    goal: Option<[f32; 2]>,
    pub departing: bool,
}
impl State {
    pub fn synchronize(&mut self, owner: u64, goal: Option<[f32; 2]>, reverse: bool) {
        if reverse || goal.is_none() || self.owner != Some(owner) || self.goal != goal {
            self.departing = false;
        }
        self.owner = Some(owner);
        self.goal = goal;
    }
    pub fn identity_matches(&self, owner: u64, goal: Option<[f32; 2]>) -> bool {
        goal.is_some() && self.owner == Some(owner) && self.goal == goal
    }
    pub fn continuation_for(&self, owner: u64, goal: Option<[f32; 2]>, reverse: bool) -> bool {
        self.departing && !reverse && self.identity_matches(owner, goal)
    }
    pub fn on_step_accepted(&mut self, turn_clear: bool, original_go: bool) {
        self.departing = !turn_clear || !original_go;
    }
    /// Query loss may preserve an original action, but never extend a departure
    /// or authorize an unchecked handoff from one.
    pub fn on_unavailable_query(&self, original_go: bool) -> bool {
        original_go && !self.departing
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn active() -> State {
        let mut state = State::default();
        state.synchronize(7, Some([10., 20.]), false);
        state.departing = true;
        state
    }
    #[test]
    fn retained_departure_requires_same_owner_goal_and_forward_mode() {
        let mut state = active();
        state.synchronize(7, Some([10., 20.]), false);
        assert!(state.departing);
        for (owner, goal, reverse) in [
            (8, Some([10., 20.]), false),
            (7, Some([11., 20.]), false),
            (7, None, false),
            (7, Some([10., 20.]), true),
        ] {
            let mut changed = active();
            changed.synchronize(owner, goal, reverse);
            assert!(!changed.departing);
        }
        state.clear();
        assert!(!state.departing);
        assert_eq!(state.owner, None);
        assert_eq!(state.goal, None);
    }
    #[test]
    fn unavailable_queries_cannot_continue_a_departure_or_override_original_stop() {
        let state = active();
        assert!(!state.on_unavailable_query(true));
        assert!(!state.on_unavailable_query(false));
        let inactive = State::default();
        assert!(inactive.on_unavailable_query(true));
        assert!(!inactive.on_unavailable_query(false));
    }
    #[test]
    fn checked_handoff_keeps_ownership_until_both_turn_and_original_go_resume() {
        let mut state = active();
        for (turn_clear, original_go) in [(false, true), (true, false), (false, false)] {
            state.on_step_accepted(turn_clear, original_go);
            assert!(state.continuation_for(7, Some([10., 20.]), false));
        }
        state.on_step_accepted(true, true);
        assert!(!state.departing);
    }
    #[test]
    fn turn_math_rejects_nonfinite_and_zero_vectors_and_preserves_sign() {
        assert_eq!(turn_angle([0., 1.], [0., 2.]), Some(0.));
        assert!(
            (turn_angle([0., 1.], [1., 0.]).unwrap() - std::f32::consts::FRAC_PI_2).abs() < 1e-6
        );
        assert!(
            (turn_angle([0., 1.], [-1., 0.]).unwrap() + std::f32::consts::FRAC_PI_2).abs() < 1e-6
        );
        for vector in [[0., 0.], [f32::NAN, 1.], [f32::INFINITY, 1.]] {
            assert_eq!(turn_angle(vector, [0., 1.]), None);
            assert_eq!(turn_angle([0., 1.], vector), None);
        }
    }
}
