use bevy_rapier3d::rapier::dynamics::ccd_raw_probe as trace;
use serde_json::json;
fn main() {
    let output = std::env::args().nth(1).expect("controls report path");
    assert!(!trace::enabled());
    assert!(trace::start(0).is_err());
    assert!(trace::start(trace::MAX_ROWS + 1).is_err());
    trace::start(2).unwrap();
    assert!(trace::start(2).is_err());
    trace::frame(1);
    trace::frame(2);
    trace::frame(3);
    let report = trace::finish().unwrap();
    assert_eq!(report.rows.len(), 2);
    assert_eq!(report.dropped, 1);
    assert_eq!(report.counts[0], 3);
    assert!(report.poisoned_or_incomplete);
    assert!(!trace::enabled());
    trace::frame(4);
    let disabled = trace::finish().unwrap();
    assert!(disabled.rows.is_empty());
    trace::start(1).unwrap();
    let fresh = trace::finish().unwrap();
    assert!(fresh.rows.is_empty());
    assert_eq!(fresh.dropped, 0);
    assert!(!fresh.poisoned_or_incomplete);
    std::fs::write(output,serde_json::to_string_pretty(&json!({"invalid_capacities_rejected":true,"nested_start_rejected":true,
        "bounded_rows":report.rows.len(),"overflow_retained":report.dropped,"overflow_incomplete":report.poisoned_or_incomplete,
        "disabled_frame_added_no_rows":true,"fresh_session_cleared_faults":true,"scope":"recorder API controls only; no game fixture"})).unwrap()).unwrap();
}
