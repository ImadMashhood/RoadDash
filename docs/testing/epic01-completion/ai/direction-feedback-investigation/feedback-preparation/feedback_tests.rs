#[cfg(test)]
mod action_feedback_tests {
    use super::*;
    const OWNER: u64 = 0x100000007;
    const GOAL: [f32; 2] = [10., 20.];
    const DT: f32 = 1. / 60.;
    fn memory(owned: bool) -> Memory {
        let mut memory = Memory { path: vec![GOAL], heading: Some([0., 1.]), ..Default::default() };
        memory.oriented.synchronize(OWNER, Some(GOAL), false);
        memory.oriented.departing = owned;
        memory
    }
    fn command(memory: &mut Memory, owner: u64, safe: bool) -> Command {
        memory.command_with_goals(owner, DT, [0., 0.], 0., [0., 1.],
            || panic!("retained path must not replan"), false, &mut 0, |_| true, |_, _| safe).unwrap()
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
        assert!(no_path.command_with_goals(OWNER, DT, [0., 0.], 0., [0., 1.],
            || panic!("no search budget"), false, &mut 0, |_| true, |_, _| true).is_none());
        assert!(!no_path.oriented.departing);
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
