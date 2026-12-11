use bevy_rapier3d::rapier::dynamics::ccd_raw_probe as trace;
use serde_json::json;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        4,
        "usage: probe enabled|disabled metrics.json metadata.json"
    );
    let enabled = match args[1].as_str() {
        "enabled" => true,
        "disabled" => false,
        _ => panic!("invalid explicit tracing mode"),
    };
    if enabled {
        trace::start(trace::MAX_ROWS).expect("bounded diagnostic setup");
    }
    let outcome = road_dash::biomechanics::lab::run(std::path::Path::new(&args[2]));
    let metadata = if enabled {
        let report = trace::finish().expect("diagnostic finish");
        json!({"tracing_enabled":true,"activation":"external start around original public lab::run; no application source hook",
            "suite_frame_metadata":"unpartitioned frame0; no per-case/frame API",
            "recorded_events":report.rows.len(),"dropped_events":report.dropped,"counts":report.counts,
            "incomplete_capture":report.poisoned_or_incomplete,"complete_branch_witness_claim":false,
            "scope":"original18row result passivity ONLY; not four enabled tests"})
    } else {
        json!({"tracing_enabled":false,"complete_branch_witness_claim":false})
    };
    std::fs::write(&args[3], serde_json::to_string_pretty(&metadata).unwrap()).unwrap();
    if let Err(error) = outcome {
        eprintln!("original public lab returned {error}");
        std::process::exit(2);
    }
}
