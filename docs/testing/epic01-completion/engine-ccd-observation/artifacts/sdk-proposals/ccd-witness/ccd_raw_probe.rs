//! PRIVATE, UNCOMPILED diagnostic proposal. Never used by gameplay admission.
//! All storage is reserved before stepping. No query, formatting, or file I/O here.
#![allow(missing_docs)] // Private trace schema only, not a runtime product API.
use crate::dynamics::RigidBodyHandle;
use crate::geometry::ColliderHandle;
use crate::math::{Pose, Real, Vector};
use crate::parry::query::sweep_toi::{Sweep, SweepToiOutput, ToiProxy};
use crate::parry::query::{NonlinearRigidMotion, ShapeCastHit};
use crate::parry::shape::SharedShape;
use std::cell::Cell;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex,
};
use std::vec::Vec;

pub const MAX_ROWS: usize = 65536;
static ENABLED: AtomicBool = AtomicBool::new(false);
static FAULT: AtomicBool = AtomicBool::new(false);
static SEQUENCE: AtomicU64 = AtomicU64::new(0);
static STATE: Mutex<State> = Mutex::new(State {
    rows: Vec::new(),
    frame: 0,
    cap: 0,
    dropped: 0,
    counts: [0; 8],
});
std::thread_local! { static BODY: Cell<Option<u64>> = const { Cell::new(None) }; static PAIR: Cell<Option<u64>> = const { Cell::new(None) }; }
struct State {
    rows: Vec<Row>,
    frame: u64,
    cap: usize,
    dropped: u64,
    counts: [u64; 8],
}
#[derive(Debug)]
pub struct Row {
    pub frame: u64,
    pub event: Event,
}
#[derive(Debug)]
pub enum Event {
    Frame,
    BodyBegin {
        id: u64,
        body: RigidBodyHandle,
        start: Pose,
        end: Pose,
        dt: Real,
        slop: Real,
        record_pseudo: bool,
    },
    BodyEnd {
        id: u64,
        fraction: Real,
        pseudo_hits: usize,
    },
    NeverSwept {
        body: u64,
        collider: ColliderHandle,
    },
    PairBegin {
        id: u64,
        body: Option<u64>,
        fast: ColliderHandle,
        target: ColliderHandle,
        fast_body: RigidBodyHandle,
        target_body: Option<RigidBodyHandle>,
        fast_user_data: u128,
        target_user_data: u128,
        fast_shape: SharedShape,
        target_shape: SharedShape,
        fast_start: Pose,
        fast_end: Pose,
        target_current_pose: Pose,
        max_fraction: Real,
        dt: Real,
        slop: Real,
        pseudo: bool,
    },
    PairTargetPose {
        pair: Option<u64>,
        pose: Pose,
    },
    PairEnd {
        id: u64,
        accepted_fraction: Option<Real>,
    },
    Proxy {
        pair: Option<u64>,
        fast: Proxy,
        target: Proxy,
        fast_sweep: Sweep,
        target_sweep: Sweep,
        max_fraction: Real,
        slop: Real,
        output: SweepToiOutput,
    },
    Composite {
        pair: Option<u64>,
        fast: Proxy,
        sweep: Sweep,
        target_pose: Pose,
        local_centroid: Vector,
        min_extent: Real,
        one_sided: bool,
        pseudo: bool,
        max_fraction: Real,
        slop: Real,
        output: Option<SweepToiOutput>,
    },
    Nonlinear {
        pair: Option<u64>,
        fast_motion: NonlinearRigidMotion,
        target_motion: NonlinearRigidMotion,
        start_time: Real,
        end_time: Real,
        stop_at_penetration: bool,
        result: Result<Option<ShapeCastHit>, ()>,
    },
    NonlinearZeroDt {
        pair: Option<u64>,
    },
}
#[derive(Clone, Copy, Debug)]
pub struct Proxy {
    pub points: [Vector; 8],
    pub count: usize,
    pub radius: Real,
    pub complete: bool,
}
impl Proxy {
    pub(crate) fn capture(proxy: &ToiProxy) -> Self {
        let mut points = [Vector::ZERO; 8];
        let count = proxy.points().len();
        for (to, from) in points.iter_mut().zip(proxy.points()) {
            *to = *from;
        }
        if count > 8 {
            FAULT.store(true, Ordering::Relaxed);
        }
        Self {
            points,
            count,
            radius: proxy.radius,
            complete: count <= 8,
        }
    }
}
#[derive(Debug)]
pub struct Report {
    pub rows: Vec<Row>,
    pub dropped: u64,
    pub counts: [u64; 8],
    pub poisoned_or_incomplete: bool,
}
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}
pub fn start(capacity: usize) -> Result<(), &'static str> {
    if capacity == 0 || capacity > MAX_ROWS {
        return Err("invalid bounded CCD diagnostic capacity");
    }
    if enabled() {
        return Err("CCD diagnostic already active");
    }
    let mut state = STATE.lock().map_err(|_| "CCD diagnostic poisoned")?;
    *state = State {
        rows: Vec::with_capacity(capacity),
        frame: 0,
        cap: capacity,
        dropped: 0,
        counts: [0; 8],
    };
    FAULT.store(false, Ordering::Relaxed);
    SEQUENCE.store(0, Ordering::Relaxed);
    ENABLED.store(true, Ordering::Relaxed);
    Ok(())
}
pub fn frame(frame: u64) {
    if !enabled() {
        return;
    }
    match STATE.lock() {
        Ok(mut state) => state.frame = frame,
        Err(_) => {
            FAULT.store(true, Ordering::Relaxed);
            return;
        }
    }
    record(Event::Frame, 0);
}
pub fn finish() -> Result<Report, &'static str> {
    ENABLED.store(false, Ordering::Relaxed);
    let mut state = STATE.lock().map_err(|_| "CCD diagnostic poisoned")?;
    Ok(Report {
        rows: std::mem::take(&mut state.rows),
        dropped: state.dropped,
        counts: state.counts,
        poisoned_or_incomplete: FAULT.load(Ordering::Relaxed) || state.dropped != 0,
    })
}
pub(crate) fn record(event: Event, counter: usize) {
    if !enabled() {
        return;
    }
    let Ok(mut state) = STATE.lock() else {
        FAULT.store(true, Ordering::Relaxed);
        return;
    };
    state.counts[counter] += 1;
    if state.rows.len() == state.cap {
        state.dropped += 1;
        return;
    }
    let frame = state.frame;
    state.rows.push(Row { frame, event });
}
pub(crate) fn pair_id() -> Option<u64> {
    PAIR.with(Cell::get)
}
pub(crate) fn body_id() -> Option<u64> {
    BODY.with(Cell::get)
}
pub(crate) fn id() -> u64 {
    SEQUENCE.fetch_add(1, Ordering::Relaxed)
}
pub(crate) struct Guard {
    previous: Option<u64>,
    pair: bool,
}
impl Guard {
    pub(crate) fn body(id: u64) -> Self {
        Self {
            previous: BODY.with(|v| v.replace(Some(id))),
            pair: false,
        }
    }
    pub(crate) fn pair(id: u64) -> Self {
        Self {
            previous: PAIR.with(|v| v.replace(Some(id))),
            pair: true,
        }
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        if self.pair {
            PAIR.with(|v| v.set(self.previous));
        } else {
            BODY.with(|v| v.set(self.previous));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_capture_retains_overflow_and_disabled_path() {
        assert!(start(0).is_err());
        assert!(start(MAX_ROWS + 1).is_err());
        start(2).unwrap();
        frame(4);
        frame(5);
        frame(6);
        let report = finish().unwrap();
        assert_eq!(report.rows.len(), 2);
        assert_eq!(report.dropped, 1);
        assert_eq!(report.counts[0], 3);
        assert!(report.poisoned_or_incomplete);
        frame(7);
        let disabled = finish().unwrap();
        assert!(disabled.rows.is_empty());
    }
}
