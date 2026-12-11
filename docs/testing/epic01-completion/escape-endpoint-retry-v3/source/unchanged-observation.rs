//! Opt-in same-thread observation of existing calls; never supplies decisions.
use std::cell::RefCell;
#[derive(Clone, Debug, serde::Serialize)]
pub struct State {
    pub best_progress: Option<f32>,
    pub stalled: f32,
    pub retry: f32,
    pub blocked: f32,
    pub path: Vec<[f32; 2]>,
    pub path_total: usize,
    pub path_truncated: bool,
    pub heading: Option<[f32; 2]>,
    pub reverse: bool,
    pub backward: bool,
    pub oriented: String,
}
#[derive(Debug, serde::Serialize)]
pub enum Event {
    Input {
        position: [f32; 2],
        progress: f32,
        heading: [f32; 2],
        wants_progress: bool,
        budget: usize,
        state: State,
    },
    Endpoint {
        point: [f32; 2],
        clear: bool,
    },
    Search {
        goals: [[f32; 2]; 3],
        selected: Option<[f32; 2]>,
        state: State,
        budget_after: usize,
    },
    Chord {
        position: [f32; 2],
        next: [f32; 2],
        heading: [f32; 2],
        dot: f32,
        sign: f32,
        safe: bool,
        continuation: bool,
        original_go: bool,
        blocked_before: f32,
        state: State,
    },
    ReturnedNone {
        state: State,
    },
    Feedback {
        feedback: String,
        state: State,
    },
}
#[derive(Debug, serde::Serialize)]
pub struct Trace {
    pub events: Vec<Event>,
    pub omitted: u64,
}
thread_local! {static CURRENT:RefCell<Option<Trace>>=const{RefCell::new(None)};}
pub fn begin() {
    CURRENT.with(|v| {
        *v.borrow_mut() = Some(Trace {
            events: Vec::new(),
            omitted: 0,
        })
    });
}
pub fn active() -> bool {
    CURRENT.with(|v| v.borrow().is_some())
}
pub fn emit(event: impl FnOnce() -> Event) {
    CURRENT.with(|v| {
        let mut v = v.borrow_mut();
        if let Some(v) = v.as_mut() {
            if v.events.len() < 32 {
                v.events.push(event());
            } else {
                v.omitted += 1;
            }
        }
    });
}
pub fn finish() -> Option<Trace> {
    CURRENT.with(|v| v.borrow_mut().take())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_does_not_evaluate_capture_and_cap_is_explicit() {
        finish();
        emit(|| panic!("disabled capture evaluated"));
        assert!(!active());
        begin();
        for _ in 0..34 {
            emit(|| Event::Endpoint {
                point: [0.; 2],
                clear: false,
            });
        }
        let t = finish().unwrap();
        assert_eq!(t.events.len(), 32);
        assert_eq!(t.omitted, 2);
        assert!(!active());
    }
}

#[cfg(test)]
mod passivity {
    use super::*;
    use crate::escape::Memory;
    type Outcome = (String, Vec<([f32; 2], [f32; 2])>, usize, Option<Trace>);
    fn blocked(enabled: bool) -> Outcome {
        finish();
        if enabled {
            begin();
        }
        let mut memory = Memory::default();
        let mut budget = 1;
        let calls = RefCell::new(Vec::new());
        let command = memory.command_with_goals(
            1,
            11.,
            [0.; 2],
            0.,
            [0., 1.],
            || [[0., 22.], [12., 22.], [-12., 22.]],
            false,
            &mut budget,
            |_| true,
            |a, b| {
                calls.borrow_mut().push((a, b));
                false
            },
        );
        assert!(command.is_none());
        (format!("{memory:?}"), calls.into_inner(), budget, finish())
    }
    #[test]
    fn original_endpoint_and_search_calls_are_identical_off_on() {
        let off = blocked(false);
        let on = blocked(true);
        assert_eq!(off.0, on.0);
        assert_eq!(off.1, on.1);
        assert_eq!(off.2, on.2);
        let events = on.3.unwrap().events;
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Endpoint { .. }))
                .count(),
            1
        );
        assert!(
            events.iter().any(
                |e| matches!(e,Event::Search{selected:Some(_),state,..}if state.path.is_empty())
            )
        );
    }
    #[test]
    fn actual_safe_misaligned_chord_is_recorded_without_changing_command() {
        begin();
        let mut memory = Memory::default();
        let mut budget = 1;
        let command = memory
            .command_with_goals(
                1,
                11.,
                [0.; 2],
                0.,
                [0., 1.],
                || [[22., 0.]; 3],
                false,
                &mut budget,
                |_| true,
                |_, _| true,
            )
            .unwrap();
        assert!(!command.original_go);
        assert!(memory.active());
        let trace = finish().unwrap();
        assert!(
            trace
                .events
                .iter()
                .any(|e| matches!(e,Event::Chord{safe:true,dot,original_go:false,..}if *dot==0.))
        );
    }
}
