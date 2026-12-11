from pathlib import Path
p=Path('/tmp/epic01-direction-feedback-private/candidate/crates/rr_core/src/escape.rs');s=p.read_text();s=s.replace('const DRIVE_ALIGNMENT: f32 = 0.65;','''const DRIVE_ALIGNMENT: f32 = 0.65;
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
}''')
a=s.index('    #[allow(clippy::too_many_arguments)]\n    pub fn tick_with_goals(');b=s.index('        self.retry =',a);old_sig=s[a:b];wrapper=old_sig+'''        self.plan_with_goals(None, dt, position, progress, heading, goal_candidates,
            wants_progress, budget, endpoint_clear, clear)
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
        self.plan_with_goals(Some(owner), dt, position, progress, heading, goal_candidates,
            wants_progress, budget, endpoint_clear, clear)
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
''';s=s[:a]+wrapper+s[b:]
a=s.index('        self.blocked = if safe { 0. } else { self.blocked + dt };');b=s.index('\n}\n#[derive(Clone, Debug, Default)]\npub struct WalkWatch',a)
s=s[:a]+'''        let blocked_before = self.blocked;
        if let Some(owner) = owner {
            self.oriented.synchronize(owner, Some(next), self.backward);
        }
        let continuation = owner.is_some_and(|owner|
            self.oriented.continuation_for(owner, Some(next), self.backward));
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
        let Some(owner) = command.owner else { return; };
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
'''+s[b:];p.write_text(s)
p=Path('/tmp/epic01-direction-feedback-private/candidate/crates/rr_core/src/escape/oriented.rs');s=p.read_text();needle='''    /// Query loss may preserve''';idx=s.index(needle);s=s[:idx]+'''    pub fn identity_matches(&self, owner: u64, goal: Option<[f32; 2]>) -> bool {
        goal.is_some() && self.owner == Some(owner) && self.goal == goal
    }
    pub fn continuation_for(&self, owner: u64, goal: Option<[f32; 2]>, reverse: bool) -> bool {
        self.departing && !reverse && self.identity_matches(owner, goal)
    }
'''+s[idx:];p.write_text(s)
