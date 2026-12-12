from pathlib import Path
r=Path('/tmp/epic01-direction-feedback-private/candidate');p=r/'src/game/oriented_escape.rs';s=p.read_text();s=s.replace('use rr_core::escape::oriented::{MAX_DISTANCE, turn_angle};','''use rr_core::escape::oriented::{MAX_DISTANCE, turn_angle};
use rr_core::escape::{ActionFeedback, Command};
pub(super) struct Admission {
    pub go: bool,
    pub feedback: ActionFeedback,
}
impl Admission {
    fn original(go: bool) -> Self { Self { go, feedback: ActionFeedback::Original } }
    fn checked(go: bool) -> Self { Self { go, feedback: if go { ActionFeedback::Accepted } else { ActionFeedback::Rejected } } }
}''');a=s.index('#[allow(clippy::too_many_arguments)]\npub(super) fn admit(');b=s.index('\n#[cfg(test)]\nmod tests',a);chunk=s[a:b];chunk=chunk.replace('''    go: bool,
    reverse: bool,''','''    command: &Command,''');chunk=chunk.replace(''') -> bool {
    memory.oriented.synchronize''',''') -> Admission {
    let go = command.original_go;
    let reverse = command.reverse;
    memory.oriented.synchronize''',1);chunk=chunk.replace('''    if reverse {
        return go;
    }''','''    let continuation = command.continuation
        && memory.oriented.continuation_for(owner.to_bits(), goal, reverse);
    if reverse {
        return Admission::original(go);
    }''');chunk=chunk.replace('''return unresolved_query(memory, fallback_heading, go);''','''return unresolved_admission(memory, fallback_heading, go);''');chunk=chunk.replace('''return unresolved_query(memory, heading.xz().to_array(), go);''','''return unresolved_admission(memory, heading.xz().to_array(), go);''');chunk=chunk.replace('''return go;''','''return Admission::original(go);''');chunk=chunk.replace('''        || !go''','''        || !(go || continuation)''');chunk=chunk.replace('''        memory.heading = hold;
        return false;
    }
    let straight''','''        memory.heading = hold;
        return if go || continuation { Admission::checked(false) } else { Admission::original(false) };
    }
    let straight''');chunk=chunk.replace('''        return false;''','''        return Admission::checked(false);''');chunk=chunk.replace('''    memory.oriented.departing = !rotation_clear;''','''    // Checked ownership survives handoff until the original planner resumes.
    memory.oriented.departing = !rotation_clear || !go;''');chunk=chunk.replace('''    go
}''','''    Admission::checked(true)
}''');s=s[:a]+chunk+s[b:];a=s.index('#[allow(clippy::too_many_arguments)]\npub(super) fn admit(');s=s[:a]+'''fn unresolved_admission(memory: &mut rr_core::escape::Memory, fallback: [f32; 2], go: bool) -> Admission {
    let owned = memory.oriented.departing;
    let go = unresolved_query(memory, fallback, go);
    Admission { go, feedback: if owned { ActionFeedback::Rejected } else { ActionFeedback::Original } }
}
'''+s[a:]
# Existing missing-backend test uses a real pure planner command, not a public construction escape hatch.
old='''                    let permitted = admit(
                        &ctx,
                        &mut parameters,''';new='''                    let mut planning_budget = 1;
                    let _ = memory.command_with_goals(owner.to_bits(), 10.1, [0., 0.], 0., [0., 1.],
                        || [[0., 10.]; 3], false, &mut planning_budget, |_| true, |_, _| true).unwrap();
                    memory.oriented.departing = active;
                    let command = memory.command_with_goals(owner.to_bits(), 0., [0., 0.], 0., [0., 1.],
                        || [[0., 10.]; 3], false, &mut planning_budget, |_| true, |_, _| true).unwrap();
                    memory.heading = Some([1., 0.]);
                    let permitted = admit(
                        &ctx,
                        &mut parameters,''';assert old in s;s=s.replace(old,new);s=s.replace('''                        &mut memory,
                        true,
                        false,
                        QueryFilter::default(),''','''                        &mut memory,
                        &command,
                        QueryFilter::default(),''');s=s.replace('''assert_eq!(permitted, !active);''','''assert_eq!(permitted.go, !active);
                    assert_eq!(permitted.feedback, if active { ActionFeedback::Rejected } else { ActionFeedback::Original });''');p.write_text(s)
p=r/'src/game/driving.rs';s=p.read_text();s=s.replace('''if let Some((mut go, reverse)) = r.ai_escape.tick_with_goals(
                    dt,''','''if let Some(command) = r.ai_escape.command_with_goals(
                    entity.to_bits(),
                    dt,''');s=s.replace('''                    go = super::oriented_escape::admit(''','''                    let admission = super::oriented_escape::admit(''');s=s.replace('''                        &mut r.ai_escape,
                        go,
                        reverse,''','''                        &mut r.ai_escape,
                        &command,''');needle='''                    r.ai_drive.cancel_reverse();
                    r.ai_escape.reverse = reverse && go;''';s=s.replace(needle,'''                    let go = admission.go;
                    let reverse = command.reverse;
                    r.ai_escape.record_action(command, admission.feedback);
                    r.ai_drive.cancel_reverse();
                    r.ai_escape.reverse = reverse && go;''');p.write_text(s)
