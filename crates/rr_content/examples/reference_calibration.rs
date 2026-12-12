//! Optional local research report; never called by the game or normal CI.
fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: reference_calibration /local/BIKESPEC.RSC");
    let bytes = std::fs::read(path).expect("read explicitly selected local SPEC file");
    let specs = rr_content::reference_calibration::decode_specs(&bytes)
        .expect("validate local SPEC metadata");
    let mut cases = Vec::new();
    for record in specs {
        for rider_value in [50, 75, 145, 200] {
            let calibration = rr_core::reference_calibration::calibrate(&record.spec, rider_value)
                .expect("supported local spec must have valid calibration divisors");
            cases.push(serde_json::json!({"spec_id":record.id,"rider_value":rider_value,"calibration":calibration}));
        }
    }
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({"schema_version":1,
        "scope":"derived local numerical comparison only; no raw retail words/media; not default tuning or full handling parity",
        "cases":cases})).unwrap());
}
