//! Bounded obstacle-aware rejoin planning; callers supply real swept-body clearance.
use std::{cmp::Reverse, collections::BinaryHeap};
pub mod oriented;
const DRIVE_ALIGNMENT: f32 = 0.65;
const BLOCKED_SECONDS: f32 = 1.5;
const BLOCKED_RETRY_SECONDS: f32 = 0.5;
const RETRY_STALLED: f32 = 11.;
/// Original planner result and a narrowly retained checked-action continuation.
/// Consume each command once when recording actual admission feedback.
#[derive(Debug)]
pub struct Command {
    pub original_go: bool,
    pub reverse: bool,
    pub continuation: bool,
    owner: Option<u64>,
    waypoint: Option<[f32; 2]>,
    blocked_before: f32,
    dt: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionFeedback {
    Original,
    Accepted,
    Rejected,
}
pub fn route(
    start: [f32; 2],
    goal: [f32; 2],
    clear: impl Fn([f32; 2], [f32; 2]) -> bool,
) -> Option<Vec<[f32; 2]>> {
    if clear(start, goal) {
        return Some(vec![goal]);
    }
    const N: usize = 49;
    const MID: usize = N / 2;
    const STEP: f32 = 3.;
    let point = |i: usize| {
        [
            start[0] + (i % N) as f32 * STEP - MID as f32 * STEP,
            start[1] + (i / N) as f32 * STEP - MID as f32 * STEP,
        ]
    };
    let distance =
        |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    if distance(start, goal) > 68. {
        return None;
    }
    let first = MID * N + MID;
    let mut costs = vec![f32::INFINITY; N * N];
    let mut prev = vec![None; N * N];
    let mut done = vec![false; N * N];
    let mut heap = BinaryHeap::new();
    costs[first] = 0.;
    heap.push(Reverse((0u32, first)));
    let mut expanded = 0;
    while let Some(Reverse((_, u))) = heap.pop() {
        if done[u] {
            continue;
        }
        done[u] = true;
        expanded += 1;
        if expanded > 1024 {
            return None;
        }
        let a = point(u);
        if distance(a, goal) < 6. && clear(a, goal) {
            let mut path = vec![goal];
            let mut i = u;
            while i != first {
                path.push(point(i));
                i = prev[i]?;
            }
            path.reverse();
            let mut compact = vec![];
            let mut at = start;
            let mut index = 0;
            while index < path.len() {
                let mut next = index;
                for j in (index + 1..path.len()).rev() {
                    if clear(at, path[j]) {
                        next = j;
                        break;
                    }
                }
                compact.push(path[next]);
                at = path[next];
                index = next + 1;
            }
            return Some(compact);
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let x = (u % N) as i32 + dx;
                let z = (u / N) as i32 + dz;
                if x < 0 || z < 0 || x >= N as i32 || z >= N as i32 {
                    continue;
                }
                let v = z as usize * N + x as usize;
                if done[v] {
                    continue;
                }
                let b = point(v);
                let cost = costs[u] + distance(a, b);
                if cost < costs[v] && clear(a, b) {
                    costs[v] = cost;
                    prev[v] = Some(u);
                    heap.push(Reverse((((cost + distance(b, goal)) * 1000.) as u32, v)));
                }
            }
        }
    }
    None
}
/// Fixed-tick escape state, independent of rendering and physics interfaces.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    best_progress: Option<f32>,
    // Failed candidate roles for this stalled episode; tiny endpoint jitter is immaterial.
    failed_endpoints: u8,
    stalled: f32,
    retry: f32,
    blocked: f32,
    path: Vec<[f32; 2]>,
    pub heading: Option<[f32; 2]>,
    pub oriented: oriented::State,
    pub reverse: bool,
    backward: bool,
}
impl Memory {
    pub fn active(&self) -> bool {
        self.heading.is_some()
    }
    /// A reverse detour yields only to an available ordinary forward intent.
    /// Keep existing retry timing while resetting the progress anchor after backing.
    pub fn release_reverse_to_race(
        &mut self,
        progress: f32,
        plan: Option<crate::traffic_avoidance::Plan>,
        intent: crate::VehicleIntent,
        grounded: bool,
        road_heading_dot: f32,
        special_truck_queue: bool,
    ) -> bool {
        if !self.active()
            || !self.backward
            || !grounded
            || special_truck_queue
            || road_heading_dot <= DRIVE_ALIGNMENT
            || !road_heading_dot.is_finite()
            || !plan.is_some_and(|plan| plan.speed > 4.)
            || !intent.throttle
            || intent.throttle_strength() <= 0.
            || intent.brake
        {
            return false;
        }
        self.path.clear();
        self.oriented.clear();
        self.heading = None;
        self.reverse = false;
        self.best_progress = Some(progress);
        self.stalled = 0.;
        true
    }
    /// Passive observation of the retained endpoint; never changes planning.
    pub fn current_goal(&self) -> Option<[f32; 2]> {
        self.path.last().copied()
    }
    /// Steering follows the next waypoint; final-endpoint observers stay unchanged.
    pub fn current_waypoint(&self) -> Option<[f32; 2]> {
        self.path.first().copied()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f32,
        position: [f32; 2],
        progress: f32,
        heading: [f32; 2],
        goal: [f32; 2],
        wants_progress: bool,
        budget: &mut usize,
        clear: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Option<(bool, bool)> {
        self.tick_with_goals(
            dt,
            position,
            progress,
            heading,
            || [goal; 3],
            wants_progress,
            budget,
            |_| true,
            clear,
        )
    }
    /// Preflight a bounded set of observed endpoints only when a replan is due.
    /// Keep the preferred endpoint when free, otherwise choose the nearest free
    /// alternative and perform at most ONE search from the existing attempt budget.
    #[allow(clippy::too_many_arguments)]
    pub fn tick_with_goals(
        &mut self,
        dt: f32,
        position: [f32; 2],
        progress: f32,
        heading: [f32; 2],
        goal_candidates: impl FnOnce() -> [[f32; 2]; 3],
        wants_progress: bool,
        budget: &mut usize,
        endpoint_clear: impl Fn([f32; 2]) -> bool,
        clear: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Option<(bool, bool)> {
        self.plan_with_goals(
            None,
            dt,
            position,
            progress,
            heading,
            goal_candidates,
            wants_progress,
            budget,
            endpoint_clear,
            clear,
        )
        .map(|command| (command.original_go, command.reverse))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn command_with_goals(
        &mut self,
        owner: u64,
        dt: f32,
        position: [f32; 2],
        progress: f32,
        heading: [f32; 2],
        goal_candidates: impl FnOnce() -> [[f32; 2]; 3],
        wants_progress: bool,
        budget: &mut usize,
        endpoint_clear: impl Fn([f32; 2]) -> bool,
        clear: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Option<Command> {
        self.plan_with_goals(
            Some(owner),
            dt,
            position,
            progress,
            heading,
            goal_candidates,
            wants_progress,
            budget,
            endpoint_clear,
            clear,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn plan_with_goals(
        &mut self,
        owner: Option<u64>,
        dt: f32,
        position: [f32; 2],
        progress: f32,
        heading: [f32; 2],
        goal_candidates: impl FnOnce() -> [[f32; 2]; 3],
        wants_progress: bool,
        budget: &mut usize,
        endpoint_clear: impl Fn([f32; 2]) -> bool,
        clear: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Option<Command> {
        self.retry = (self.retry - dt).max(0.);
        let best = *self.best_progress.get_or_insert(progress);
        if progress > best + 4. {
            self.best_progress = Some(progress);
            self.stalled = 0.;
            self.failed_endpoints = 0;
        } else {
            self.stalled += dt;
        }
        if self.path.is_empty() {
            self.oriented.clear();
        }
        let threshold = if wants_progress { 3. } else { 10. };
        if self.path.is_empty() && self.stalled > threshold && self.retry == 0. && *budget > 0 {
            *budget -= 1;
            self.retry = 2.;
            let goals = goal_candidates();
            // The legacy single-goal API supplies three equal endpoints. Its
            // ordinary retry must keep running the original one search.
            let single_endpoint = goals.iter().skip(1).all(|goal| *goal == goals[0]);
            if single_endpoint {
                self.failed_endpoints = 0;
            }
            let preferred = goals.first().copied();
            let selected_role = preferred
                .filter(|goal| self.failed_endpoints & 1 == 0 && endpoint_clear(*goal))
                .map(|goal| (0, goal))
                .or_else(|| {
                    let preferred = preferred?;
                    let cost = |goal: [f32; 2]| {
                        (goal[0] - preferred[0]).powi(2) + (goal[1] - preferred[1]).powi(2)
                    };
                    goals
                        .iter()
                        .copied()
                        .enumerate()
                        .skip(1)
                        .filter(|(role, goal)| {
                            self.failed_endpoints & (1 << role) == 0 && endpoint_clear(*goal)
                        })
                        .min_by(|(_, a), (_, b)| {
                            cost(*a)
                                .total_cmp(&cost(*b))
                                .then(a[0].total_cmp(&b[0]))
                                .then(a[1].total_cmp(&b[1]))
                        })
                });
            let selected = selected_role.map(|(_, goal)| goal);
            self.path = selected
                .and_then(|goal| route(position, goal, &clear))
                .unwrap_or_default();
            if self.path.is_empty() {
                if let Some((_, selected_goal)) = selected_role {
                    if !single_endpoint {
                        // Duplicate roles are one failed endpoint, not extra
                        // search opportunities for the same disconnected site.
                        for (role, goal) in goals.iter().enumerate() {
                            if *goal == selected_goal {
                                self.failed_endpoints |= 1 << role;
                            }
                        }
                    }
                } else {
                    // No remaining eligible free endpoint: start a new cycle on
                    // the next ordinary retry so changed blockers are retried.
                    self.failed_endpoints = 0;
                }
            } else {
                self.failed_endpoints = 0;
            }
        }
        let distance =
            |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        while self
            .path
            .first()
            .is_some_and(|p| distance(*p, position) < 1.2)
        {
            self.path.remove(0);
            self.heading = None;
        }
        let Some(next) = self.path.first().copied() else {
            self.heading = None;
            self.oriented.clear();
            self.reverse = false;
            // Let the ordinary swept traffic plan resume if no escape route exists.
            return None;
        };
        let d = distance(next, position).max(0.001);
        let direction = [(next[0] - position[0]) / d, (next[1] - position[1]) / d];
        let dot = heading[0] * direction[0] + heading[1] * direction[1];
        if self.heading.is_none() {
            self.backward = dot < -0.35;
        }
        let sign = if self.backward { -1. } else { 1. };
        self.heading = Some(direction.map(|v| v * sign));
        let safe = clear(
            position,
            [
                position[0] + direction[0] * d.min(3.),
                position[1] + direction[1] * d.min(3.),
            ],
        );
        let blocked_before = self.blocked;
        if let Some(owner) = owner {
            self.oriented.synchronize(owner, Some(next), self.backward);
        }
        let continuation = owner.is_some_and(|owner| {
            self.oriented
                .continuation_for(owner, Some(next), self.backward)
        });
        // A retained departure commands a different direction. Its actual
        // full-shape admission supplies this tick's blocked feedback below.
        if !continuation {
            self.blocked = if safe { 0. } else { self.blocked + dt };
        }
        let mut command = Command {
            original_go: safe && dot * sign > DRIVE_ALIGNMENT,
            reverse: self.backward,
            continuation,
            owner,
            waypoint: Some(next),
            blocked_before,
            dt,
        };
        if !continuation && self.blocked > BLOCKED_SECONDS {
            self.abandon_blocked();
            command.original_go = false;
            command.reverse = false;
            command.waypoint = None;
        }
        Some(command)
    }
    /// Record the certified action actually selected this tick, once. Owner
    /// and waypoint changes cannot apply old feedback to a new route.
    pub fn record_action(&mut self, command: Command, feedback: ActionFeedback) {
        let Some(owner) = command.owner else {
            return;
        };
        if self.path.first().copied() != command.waypoint
            || !self.oriented.identity_matches(owner, command.waypoint)
            || command.reverse
        {
            return;
        }
        match feedback {
            ActionFeedback::Accepted => self.blocked = 0.,
            ActionFeedback::Rejected => self.blocked = command.blocked_before + command.dt,
            ActionFeedback::Original if command.continuation => {
                // Missing certification cannot silently continue ownership.
                self.blocked = command.blocked_before + command.dt;
            }
            ActionFeedback::Original => return,
        }
        if self.blocked > BLOCKED_SECONDS {
            self.abandon_blocked();
        }
    }
    fn abandon_blocked(&mut self) {
        self.path.clear();
        self.heading = None;
        self.oriented.clear();
        self.reverse = false;
        self.retry = BLOCKED_RETRY_SECONDS;
        self.stalled = RETRY_STALLED;
    }
}
#[derive(Clone, Debug, Default)]
pub struct WalkWatch {
    anchor: Option<[f32; 2]>,
    elapsed: f32,
}
impl WalkWatch {
    /// Automatic recovery can be exceptionally rescued only after remaining
    /// inside one half-metre region for the entire configured wait. Manual
    /// control clears the watch; walking progress resets its anchor.
    pub fn seek_rescue_due(&mut self, dt: f32, p: [f32; 2], automatic: bool, wait: f32) -> bool {
        if !automatic {
            *self = Self::default();
            return false;
        }
        self.stalled(dt, p);
        self.elapsed > wait
    }
    pub fn stationary_seconds(&self) -> f32 {
        self.elapsed
    }
    pub fn stalled(&mut self, dt: f32, p: [f32; 2]) -> bool {
        let a = *self.anchor.get_or_insert(p);
        if (a[0] - p[0]).powi(2) + (a[1] - p[1]).powi(2) > 0.25 {
            self.anchor = Some(p);
            self.elapsed = 0.;
        } else {
            self.elapsed += dt;
        }
        self.elapsed > 2.
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn u_clear(a: [f32; 2], b: [f32; 2]) -> bool {
        (0..=100).all(|i| {
            let t = i as f32 / 100.;
            let x = a[0] + (b[0] - a[0]) * t;
            let z = a[1] + (b[1] - a[1]) * t;
            !((x.abs() < 8. && (8. ..11.).contains(&z))
                || ((5. ..8.).contains(&x.abs()) && (-10. ..11.).contains(&z)))
        })
    }
    #[test]
    fn grounded_reverse_detour_yields_to_reopened_forward_route_without_retry_reset() {
        let mut memory = Memory {
            stalled: 11.,
            ..Default::default()
        };
        let mut budget = 1;
        assert!(
            memory
                .tick(
                    1. / 60.,
                    [0., 0.],
                    100.,
                    [0., 1.],
                    [0., 22.],
                    false,
                    &mut budget,
                    u_clear
                )
                .is_some()
        );
        assert!(memory.active() && memory.backward);
        let saved = memory.clone();
        let retry = memory.retry;
        let requested = crate::traffic_avoidance::Plan {
            lane: 0.,
            speed: 13.,
            avoiding: true,
        };
        let plan = Some(requested);
        let intent = crate::VehicleIntent {
            throttle: true,
            throttle_amount: 1.,
            ..Default::default()
        };
        for (available, controls, grounded, alignment, special) in [
            (None, intent, true, 1., false),
            (
                Some(crate::traffic_avoidance::Plan {
                    speed: 4.,
                    ..requested
                }),
                intent,
                true,
                1.,
                false,
            ),
            (plan, crate::VehicleIntent::default(), true, 1., false),
            (
                plan,
                crate::VehicleIntent {
                    brake: true,
                    ..intent
                },
                true,
                1.,
                false,
            ),
            (
                plan,
                crate::VehicleIntent {
                    throttle_amount: -1.,
                    ..intent
                },
                true,
                1.,
                false,
            ),
            (plan, intent, false, 1., false),
            (plan, intent, true, 0.65, false),
            (plan, intent, true, 1., true),
        ] {
            let mut denied = saved.clone();
            assert!(
                !denied.release_reverse_to_race(
                    94., available, controls, grounded, alignment, special
                )
            );
            assert_eq!(denied.current_goal(), saved.current_goal());
            assert_eq!(denied.retry, retry);
        }
        let mut digital = saved.clone();
        assert!(
            digital.release_reverse_to_race(
                94.,
                plan,
                crate::VehicleIntent {
                    throttle_amount: 0.,
                    ..intent
                },
                true,
                1.,
                false
            ),
            "legacy held digital input is full throttle"
        );
        assert!(memory.release_reverse_to_race(94., plan, intent, true, 1., false));
        assert!(!memory.active());
        assert_eq!(memory.current_goal(), None);
        assert!(!memory.reverse);
        assert_eq!(memory.retry, retry);
        assert_eq!(memory.best_progress, Some(94.));
        let mut next_budget = 1;
        assert_eq!(
            memory.tick(
                1. / 60.,
                [0., 0.],
                94.,
                [0., 1.],
                [0., 22.],
                true,
                &mut next_budget,
                u_clear
            ),
            None
        );
        assert_eq!(
            next_budget, 1,
            "handoff must not immediately recreate the old detour"
        );
        let mut forward = saved;
        forward.backward = false;
        assert!(!forward.release_reverse_to_race(94., plan, intent, true, 1., false));
    }
    #[test]
    fn occupied_endpoint_uses_one_free_alternative_only_when_replan_is_due() {
        use std::cell::Cell;
        let endpoints = Cell::new(0);
        let mut memory = Memory::default();
        let mut budget = 1;
        let goals = [[0., 9.], [10., 9.], [-10., 9.]];
        memory.tick_with_goals(
            1. / 60.,
            [0., 0.],
            0.,
            [0., 1.],
            || goals,
            true,
            &mut budget,
            |p| {
                endpoints.set(endpoints.get() + 1);
                u_clear(p, p)
            },
            u_clear,
        );
        assert_eq!(endpoints.get(), 0);
        assert_eq!(budget, 1);
        memory.stalled = 4.;
        memory.tick_with_goals(
            1. / 60.,
            [0., 0.],
            0.,
            [0., 1.],
            || goals,
            true,
            &mut budget,
            |p| {
                endpoints.set(endpoints.get() + 1);
                u_clear(p, p)
            },
            u_clear,
        );
        assert_eq!(endpoints.get(), 3);
        assert_eq!(budget, 0);
        assert!(!memory.path.is_empty());
        assert!(goals[1..].contains(memory.path.last().unwrap()));
        let checks = endpoints.get();
        memory.tick_with_goals(
            1. / 60.,
            [0., 0.],
            0.,
            [0., 1.],
            || goals,
            true,
            &mut budget,
            |p| {
                endpoints.set(endpoints.get() + 1);
                u_clear(p, p)
            },
            u_clear,
        );
        assert_eq!(
            endpoints.get(),
            checks,
            "a held path must not add endpoint work each tick"
        );
    }
    #[test]
    fn all_occupied_endpoints_spend_one_attempt_without_running_a_full_search() {
        use std::cell::Cell;
        let segments = Cell::new(0);
        let mut budget = 1;
        let mut memory = Memory {
            stalled: 4.,
            ..Default::default()
        };
        let result = memory.tick_with_goals(
            1. / 60.,
            [0., 0.],
            0.,
            [0., 1.],
            || [[0., 9.], [0., 10.], [0., 9.]],
            true,
            &mut budget,
            |p| u_clear(p, p),
            |_, _| {
                segments.set(segments.get() + 1);
                true
            },
        );
        assert_eq!(result, None);
        assert_eq!(segments.get(), 0);
        assert_eq!(budget, 0);
        assert!(!memory.active());
    }
    #[test]
    fn exceptional_seek_waits_for_full_stagnation_and_never_overrides_manual_or_progress() {
        let mut watch = WalkWatch::default();
        for _ in 0..480 {
            assert!(!watch.seek_rescue_due(0.25, [0., 0.], true, 120.));
        }
        assert!(watch.seek_rescue_due(0.25, [0.1, -0.1], true, 120.));
        assert!(watch.stationary_seconds() > 120.);
        assert!(!watch.seek_rescue_due(0.25, [0.1, 0.1], false, 120.));
        assert_eq!(watch.stationary_seconds(), 0.);
        for _ in 0..480 {
            assert!(!watch.seek_rescue_due(0.25, [0., 0.], true, 120.));
        }
        // Meaningful displacement, even slow continuous walking, clears the timer.
        assert!(!watch.seek_rescue_due(0.25, [0.6, 0.], true, 120.));
        for i in 0..2000 {
            assert!(!watch.seek_rescue_due(0.25, [0.6 + i as f32 * 0.01, 0.], true, 120.));
        }
        let before = watch.stationary_seconds();
        for _ in 0..10000 {
            assert!(!watch.seek_rescue_due(0., [20.59, 0.], true, 120.));
        }
        assert_eq!(watch.stationary_seconds(), before);
    }
    #[test]
    fn exits_a_concave_dead_end_before_rejoining_ahead() {
        let start = [0., 0.];
        let path = route(start, [0., 20.], u_clear).unwrap();
        assert!(path.iter().any(|p| p[1] < -10.));
        let mut p = start;
        for q in path {
            assert!(u_clear(p, q));
            p = q;
        }
        assert_eq!(p, [0., 20.]);
    }
    #[test]
    fn impossible_routes_are_bounded_and_never_return_wall_crossings() {
        let calls = std::cell::Cell::new(0);
        assert!(
            route([0., 0.], [0., 20.], |_, _| {
                calls.set(calls.get() + 1);
                false
            })
            .is_none()
        );
        assert!(calls.get() < 20);
    }
    #[test]
    fn already_clear_rejoin_has_no_detour() {
        assert_eq!(
            route([0., 0.], [6., 12.], |_, _| true),
            Some(vec![[6., 12.]])
        );
    }
}

#[cfg(test)]
mod memory_tests {
    use super::*;
    #[test]
    fn short_queues_wait_but_oscillating_backups_do_not_hide_deadlock() {
        let mut m = Memory::default();
        for _ in 0..120 {
            assert!(
                m.tick(
                    1. / 60.,
                    [0., 0.],
                    0.,
                    [0., 1.],
                    [0., 20.],
                    false,
                    &mut 1,
                    |_, _| true
                )
                .is_none()
            );
        }
        for i in 0..200 {
            m.tick(
                1. / 60.,
                [0., if i % 2 == 0 { -3. } else { 0. }],
                0.,
                [0., 1.],
                [0., 20.],
                true,
                &mut 1,
                |_, _| true,
            );
        }
        assert!(m.active());
    }
    #[test]
    fn unavailable_escape_leaves_control_with_the_traffic_planner() {
        let mut memory = Memory::default();
        let mut budget = 1;
        assert_eq!(
            memory.tick(
                11.,
                [0., 0.],
                20.,
                [0., 1.],
                [0., 22.],
                false,
                &mut budget,
                |_, _| false
            ),
            None
        );
        assert_eq!(budget, 0);
        assert!(!memory.active());
    }
    #[test]
    fn closing_obstacle_stops_motion_and_invalidates_cached_path() {
        let mut m = Memory::default();
        assert_eq!(
            m.tick(
                4.,
                [0., 0.],
                0.,
                [0., 1.],
                [0., 20.],
                true,
                &mut 1,
                |_, _| true
            ),
            Some((true, false))
        );
        assert_eq!(
            m.tick(
                0.1,
                [0., 0.],
                0.,
                [0., 1.],
                [0., 20.],
                true,
                &mut 1,
                |_, _| false
            ),
            Some((false, false))
        );
        m.tick(
            2.,
            [0., 0.],
            0.,
            [0., 1.],
            [0., 20.],
            true,
            &mut 1,
            |_, _| false,
        );
        assert!(!m.active());
    }
}

#[cfg(test)]
mod action_feedback_tests {
    use super::*;
    const OWNER: u64 = 0x100000007;
    const GOAL: [f32; 2] = [10., 20.];
    const DT: f32 = 1. / 60.;
    fn memory(owned: bool) -> Memory {
        let mut memory = Memory {
            path: vec![GOAL],
            heading: Some([0., 1.]),
            ..Default::default()
        };
        memory.oriented.synchronize(OWNER, Some(GOAL), false);
        memory.oriented.departing = owned;
        memory
    }
    fn command(memory: &mut Memory, owner: u64, safe: bool) -> Command {
        memory
            .command_with_goals(
                owner,
                DT,
                [0., 0.],
                0.,
                [0., 1.],
                || panic!("retained path must not replan"),
                false,
                &mut 0,
                |_| true,
                |_, _| safe,
            )
            .unwrap()
    }
    #[test]
    fn accepted_checked_departure_does_not_expire_from_an_unrelated_proxy_chord() {
        let mut memory = memory(true);
        for _ in 0..240 {
            let cmd = command(&mut memory, OWNER, false);
            assert!(!cmd.original_go && cmd.continuation && !cmd.reverse);
            memory.record_action(cmd, ActionFeedback::Accepted);
            assert_eq!(memory.blocked, 0.);
            assert_eq!(memory.path, vec![GOAL]);
        }
    }
    #[test]
    fn checked_failures_expire_with_original_timer_even_when_proxy_is_clear() {
        for initially_owned in [false, true] {
            let mut memory = memory(initially_owned);
            for _ in 0..90 {
                let cmd = command(&mut memory, OWNER, true);
                assert!(cmd.original_go);
                memory.record_action(cmd, ActionFeedback::Rejected);
                assert_eq!(memory.path, vec![GOAL]);
            }
            let cmd = command(&mut memory, OWNER, true);
            memory.record_action(cmd, ActionFeedback::Rejected);
            assert!(memory.path.is_empty());
            assert_eq!(memory.retry, BLOCKED_RETRY_SECONDS);
            assert_eq!(memory.stalled, RETRY_STALLED);
            assert!(memory.heading.is_none());
            assert!(!memory.oriented.departing);
        }
    }
    #[test]
    fn owner_goal_reverse_and_empty_path_do_not_authorize_continuation() {
        let mut changed_owner = memory(true);
        assert!(!command(&mut changed_owner, OWNER + 1, false).continuation);
        let mut changed_goal = memory(true);
        changed_goal.path = vec![[11., 20.]];
        assert!(!command(&mut changed_goal, OWNER, false).continuation);
        let mut reverse = memory(true);
        reverse.backward = true;
        let cmd = command(&mut reverse, OWNER, false);
        assert!(cmd.reverse);
        assert!(!cmd.continuation);
        let mut no_path = memory(true);
        no_path.path.clear();
        assert!(
            no_path
                .command_with_goals(
                    OWNER,
                    DT,
                    [0., 0.],
                    0.,
                    [0., 1.],
                    || panic!("no search budget"),
                    false,
                    &mut 0,
                    |_| true,
                    |_, _| true
                )
                .is_none()
        );
        assert!(!no_path.oriented.departing);
    }
    #[test]
    fn path_completion_releases_checked_ownership_without_new_movement() {
        let mut memory = memory(true);
        assert!(
            memory
                .command_with_goals(
                    OWNER,
                    DT,
                    GOAL,
                    0.,
                    [0., 1.],
                    || panic!("completed retained path"),
                    false,
                    &mut 0,
                    |_| true,
                    |_, _| true
                )
                .is_none()
        );
        assert!(!memory.oriented.departing);
        assert!(memory.heading.is_none());
    }
    #[test]
    fn stale_action_feedback_does_not_change_a_new_owner_or_waypoint() {
        let mut memory = memory(true);
        let cmd = command(&mut memory, OWNER, true);
        memory.oriented.synchronize(OWNER + 1, Some(GOAL), false);
        memory.blocked = 0.25;
        memory.record_action(cmd, ActionFeedback::Rejected);
        assert_eq!(memory.blocked, 0.25);
        let mut memory = self::memory(true);
        let cmd = command(&mut memory, OWNER, true);
        memory.path = vec![[11., 20.]];
        memory.oriented.synchronize(OWNER, Some([11., 20.]), false);
        memory.blocked = 0.25;
        memory.record_action(cmd, ActionFeedback::Rejected);
        assert_eq!(memory.blocked, 0.25);
    }
    #[test]
    fn absent_actual_certification_cannot_hold_a_continuation_forever() {
        let mut memory = memory(true);
        for _ in 0..91 {
            let cmd = command(&mut memory, OWNER, true);
            memory.record_action(cmd, ActionFeedback::Original);
        }
        assert!(memory.path.is_empty());
    }
}

#[cfg(test)]
mod failed_endpoint_retry_tests {
    use super::*;
    use std::cell::RefCell;
    const START: [f32; 2] = [0., 0.];
    const PREFERRED: [f32; 2] = [18., 0.];
    const ALTERNATIVE: [f32; 2] = [0., 18.];
    const GOALS: [[f32; 2]; 3] = [PREFERRED, ALTERNATIVE, [0., -18.]];
    const WALLS: [[f32; 4]; 4] = [
        [14., -5., 15., 5.],
        [21., -5., 22., 5.],
        [14., -5., 22., -4.],
        [14., 4., 22., 5.],
    ];
    fn intersects(a: [f32; 2], b: [f32; 2], r: [f32; 4]) -> bool {
        let (mut lo, mut hi) = (0_f32, 1_f32);
        for axis in 0..2 {
            let d = b[axis] - a[axis];
            if d == 0. {
                if a[axis] < r[axis] || a[axis] > r[axis + 2] {
                    return false;
                }
            } else {
                let t0 = (r[axis] - a[axis]) / d;
                let t1 = (r[axis + 2] - a[axis]) / d;
                lo = lo.max(t0.min(t1));
                hi = hi.min(t0.max(t1));
                if lo > hi {
                    return false;
                }
            }
        }
        true
    }
    fn clear(a: [f32; 2], b: [f32; 2]) -> bool {
        WALLS.iter().all(|r| !intersects(a, b, *r))
    }
    struct Attempt {
        command: Option<(bool, bool)>,
        ticks: usize,
        endpoints: Vec<[f32; 2]>,
        sweeps: Vec<([f32; 2], [f32; 2])>,
    }
    fn next_attempt(
        memory: &mut Memory,
        goals: [[f32; 2]; 3],
        endpoint: impl Fn([f32; 2]) -> bool,
        sweep: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) -> Attempt {
        let endpoints = RefCell::new(Vec::new());
        let sweeps = RefCell::new(Vec::new());
        for ticks in 1..=200 {
            let mut budget = 1;
            let command = memory.tick_with_goals(
                1. / 60.,
                START,
                0.,
                [0., 1.],
                || goals,
                true,
                &mut budget,
                |p| {
                    endpoints.borrow_mut().push(p);
                    endpoint(p)
                },
                |a, b| {
                    sweeps.borrow_mut().push((a, b));
                    sweep(a, b)
                },
            );
            if budget == 0 {
                assert_eq!(memory.retry, 2.);
                return Attempt {
                    command,
                    ticks,
                    endpoints: endpoints.into_inner(),
                    sweeps: sweeps.into_inner(),
                };
            }
            assert!(endpoints.borrow().is_empty());
            assert!(sweeps.borrow().is_empty());
        }
        panic!("original retry/stall bounds did not admit one attempt");
    }
    #[test]
    fn failed_preferred_advances_only_on_next_original_retry() {
        let mut memory = Memory::default();
        let first = next_attempt(&mut memory, GOALS, |p| clear(p, p), clear);
        assert_eq!(first.ticks, 181);
        assert_eq!(first.command, None);
        assert_eq!(first.endpoints, vec![PREFERRED]);
        assert_eq!(memory.failed_endpoints, 1);
        let expected_sweeps = RefCell::new(Vec::new());
        assert!(
            route(START, PREFERRED, |a, b| {
                expected_sweeps.borrow_mut().push((a, b));
                clear(a, b)
            })
            .is_none()
        );
        assert_eq!(first.sweeps, expected_sweeps.into_inner());
        let second = next_attempt(&mut memory, GOALS, |p| clear(p, p), clear);
        assert_eq!(second.ticks, 121);
        assert_eq!(second.command, Some((true, true)));
        assert_eq!(second.endpoints, vec![ALTERNATIVE, [0., -18.]]);
        assert_eq!(second.sweeps, vec![(START, [0., -18.]), (START, [0., -3.])]);
        assert_eq!(memory.current_goal(), Some([0., -18.]));
        assert_eq!(memory.failed_endpoints, 0);
    }
    #[test]
    fn first_preferred_success_retains_exact_original_callbacks() {
        let mut memory = Memory::default();
        let attempt = next_attempt(
            &mut memory,
            [ALTERNATIVE, PREFERRED, [0., -18.]],
            |_| true,
            |_, _| true,
        );
        assert_eq!(attempt.ticks, 181);
        assert_eq!(attempt.endpoints, vec![ALTERNATIVE]);
        assert_eq!(
            attempt.sweeps,
            vec![(START, ALTERNATIVE), (START, [0., 3.])]
        );
        assert_eq!(attempt.command, Some((true, false)));
        assert_eq!(memory.failed_endpoints, 0);
    }
    #[test]
    fn initially_blocked_preferred_retains_nearest_free_tie_order() {
        let goals = [[0., 18.], [12., 18.], [-12., 18.]];
        let mut memory = Memory::default();
        let attempt = next_attempt(&mut memory, goals, |p| p != goals[0], |_, _| true);
        assert_eq!(attempt.endpoints, goals);
        assert_eq!(memory.current_goal(), Some(goals[2]));
        assert_eq!(attempt.sweeps[0], (START, goals[2]));
        assert_eq!(memory.failed_endpoints, 0);
    }
    #[test]
    fn tiny_goal_jitter_does_not_restart_failed_preferred() {
        let mut memory = Memory::default();
        next_attempt(&mut memory, GOALS, |p| clear(p, p), clear);
        let goals = [[18.01, 0.01], [0.01, 18.01], [0.01, -18.01]];
        let next = next_attempt(&mut memory, goals, |p| clear(p, p), clear);
        assert_eq!(next.ticks, 121);
        assert_eq!(next.endpoints, vec![goals[1], goals[2]]);
        assert!(next.command.is_some());
        assert_eq!(memory.current_goal(), Some(goals[1]));
    }
    #[test]
    fn progress_default_and_success_reset_but_clone_retains_episode() {
        let mut memory = Memory::default();
        next_attempt(&mut memory, GOALS, |p| clear(p, p), clear);
        assert_eq!(memory.clone().failed_endpoints, 1);
        let mut budget = 1;
        memory.tick_with_goals(
            1. / 60.,
            START,
            4.01,
            [0., 1.],
            || GOALS,
            true,
            &mut budget,
            |_| panic!("no replan"),
            |_, _| panic!("no sweep"),
        );
        assert_eq!(memory.failed_endpoints, 0);
        assert_eq!(budget, 1);
        assert_eq!(Memory::default().failed_endpoints, 0);
    }
    #[test]
    fn all_unreachable_endpoints_cycle_without_spending_extra_attempts() {
        let walls_for = |goal: [f32; 2]| {
            WALLS.map(|r| {
                [
                    r[0] - 18. + goal[0],
                    r[1] + goal[1],
                    r[2] - 18. + goal[0],
                    r[3] + goal[1],
                ]
            })
        };
        let clear_all = |a, b| {
            GOALS
                .iter()
                .all(|g| walls_for(*g).iter().all(|r| !intersects(a, b, *r)))
        };
        let mut memory = Memory::default();
        for (i, expected) in [Some(0), Some(2), Some(1), None, Some(0)]
            .into_iter()
            .enumerate()
        {
            let attempt = next_attempt(&mut memory, GOALS, |p| clear_all(p, p), clear_all);
            assert_eq!(attempt.ticks, if i == 0 { 181 } else { 121 });
            assert!(attempt.command.is_none());
            assert!(attempt.endpoints.len() <= 3);
            let expected_sweeps = RefCell::new(Vec::new());
            if let Some(role) = expected {
                assert!(
                    route(START, GOALS[role], |a, b| {
                        expected_sweeps.borrow_mut().push((a, b));
                        clear_all(a, b)
                    })
                    .is_none()
                );
            }
            assert_eq!(attempt.sweeps, expected_sweeps.into_inner());
        }
    }
    #[test]
    fn all_occupied_endpoints_reset_exhaustion_without_route_queries() {
        let mut memory = Memory {
            failed_endpoints: 1,
            ..Default::default()
        };
        let attempt = next_attempt(
            &mut memory,
            GOALS,
            |_| false,
            |_, _| panic!("occupied endpoints must not run route"),
        );
        assert_eq!(attempt.endpoints, vec![ALTERNATIVE, [0., -18.]]);
        assert_eq!(memory.failed_endpoints, 0);
        assert!(attempt.command.is_none());
    }

    #[test]
    fn single_goal_preserves_four_original_retry_callback_streams() {
        let expected = RefCell::new(Vec::new());
        assert!(
            route(START, PREFERRED, |a, b| {
                expected.borrow_mut().push([
                    a[0].to_bits(),
                    a[1].to_bits(),
                    b[0].to_bits(),
                    b[1].to_bits(),
                ]);
                clear(a, b)
            })
            .is_none()
        );
        let expected = expected.into_inner();
        let mut memory = Memory::default();
        let mut attempts = Vec::new();
        for tick in 1..=600 {
            let calls = RefCell::new(Vec::new());
            let mut budget = 1;
            let command = memory.tick(
                1. / 60.,
                START,
                0.,
                [0., 1.],
                PREFERRED,
                true,
                &mut budget,
                |a, b| {
                    calls.borrow_mut().push([
                        a[0].to_bits(),
                        a[1].to_bits(),
                        b[0].to_bits(),
                        b[1].to_bits(),
                    ]);
                    clear(a, b)
                },
            );
            if budget == 0 {
                attempts.push(tick);
                assert!(command.is_none());
                assert_eq!(calls.into_inner(), expected);
                assert_eq!(memory.failed_endpoints, 0);
            } else {
                assert!(calls.borrow().is_empty());
            }
        }
        assert_eq!(attempts, [181, 302, 423, 544]);
    }
    #[test]
    fn failed_duplicate_roles_advance_to_the_distinct_free_endpoint() {
        let goals = [PREFERRED, PREFERRED, ALTERNATIVE];
        let mut memory = Memory::default();
        let first = next_attempt(&mut memory, goals, |p| clear(p, p), clear);
        assert!(first.command.is_none());
        assert_eq!(first.endpoints, vec![PREFERRED]);
        assert_eq!(memory.failed_endpoints, 0b011);
        let second = next_attempt(&mut memory, goals, |p| clear(p, p), clear);
        assert_eq!(second.ticks, 121);
        assert_eq!(second.command, Some((true, false)));
        assert_eq!(second.endpoints, vec![ALTERNATIVE]);
        assert_eq!(second.sweeps, vec![(START, ALTERNATIVE), (START, [0., 3.])]);
        assert_eq!(memory.failed_endpoints, 0);
    }
    #[test]
    fn collapsing_to_one_goal_restores_legacy_checks_after_failed_roles() {
        let mut memory = Memory::default();
        next_attempt(&mut memory, GOALS, |p| clear(p, p), clear);
        assert_ne!(memory.failed_endpoints, 0);
        let single = next_attempt(&mut memory, [PREFERRED; 3], |p| clear(p, p), clear);
        assert_eq!(single.ticks, 121);
        assert_eq!(single.endpoints, vec![PREFERRED]);
        assert!(single.command.is_none());
        assert_eq!(memory.failed_endpoints, 0);
        let occupied = next_attempt(
            &mut memory,
            [PREFERRED; 3],
            |_| false,
            |_, _| panic!("no occupied endpoint search"),
        );
        assert_eq!(occupied.ticks, 121);
        assert_eq!(occupied.endpoints, vec![PREFERRED; 3]);
        assert!(occupied.sweeps.is_empty());
        assert_eq!(memory.failed_endpoints, 0);
    }
}
