//! Optional comparison data only. Outputs depend on local SPEC and stay private.
use rr_core::reference_calibration::{
    CalibratedSpec, calibrate,
    drive::{Frame, Mode, State, step_inputs, step_mode},
};
use serde_json::{Value, json};

fn synthetic() -> (CalibratedSpec, Frame, State) {
    (
        CalibratedSpec {
            native_mass: 0,
            effective_weight: 0,
            throttle_force: 0,
            brake_force: 0,
            drive_target: 100,
            brake_target: -80,
            drive_rise: 10,
            drive_return: 7,
            brake_rise: -4,
            brake_return: -8,
            steer_rise: 0,
            steer_return: 0,
            steer_rise_ticks: 0,
            steer_return_ticks: 0,
        },
        Frame {
            native_step: 1,
            scalar_speed: 1,
            coefficient: 65536,
            flags: 0,
            output_inhibit: false,
            selected_player: true,
            counter: 0,
            special_mode: 0,
        },
        State {
            memory: 95,
            output: 0,
        },
    )
}
fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        2,
        "usage: reference_drive /local/BIKESPEC.RSC /local/DECLARED_RUN_PLAN.json; output is PRIVATE candidate data, not hash verification"
    );
    let bytes = std::fs::read(&args[0]).expect("read explicitly supplied local SPEC");
    let mut records = rr_content::reference_calibration::decode_specs(&bytes)
        .expect("bounded supported SPEC schema");
    records.sort_by_key(|record| record.id);
    assert_eq!(
        records.iter().map(|r| r.id).collect::<Vec<_>>(),
        (1..=15).collect::<Vec<_>>()
    );
    let plan: Value = serde_json::from_slice(
        &std::fs::read(&args[1]).expect("read declared synthetic input plan"),
    )
    .expect("plan JSON");
    let bits = plan["input_bits_64"]
        .as_array()
        .expect("64 declared bits")
        .iter()
        .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
        .collect::<Vec<_>>();
    let expected = [1, 0, 2, 3]
        .into_iter()
        .flat_map(|bits| std::iter::repeat_n(bits, 16))
        .collect::<Vec<_>>();
    assert_eq!(bits, expected);
    let mut cases = Vec::new();
    for record in records {
        for rider_value in [50, 75, 145, 200] {
            let spec =
                calibrate(&record.spec, rider_value).expect("valid local native calibration");
            let frame = Frame {
                coefficient: record
                    .spec
                    .copied_field(0x1d0)
                    .expect("first native coefficient"),
                ..synthetic().1
            };
            let mut state = State::default();
            let mut steps = Vec::new();
            for (tick, input) in bits.iter().copied().enumerate() {
                state = step_inputs(state, &spec, frame, input)
                    .expect("supported reference-only frame");
                steps.push(json!({"tick":tick,"bits":input,"state":state}));
            }
            cases.push(json!({"spec_id":record.id,"rider_value":rider_value,"steps":steps}));
        }
    }
    let mut controls = Vec::new();
    for control in plan["synthetic_controls"]
        .as_array()
        .expect("synthetic control inputs")
    {
        let (mut spec, mut frame, mut state) = synthetic();
        for (key, value) in control["set"]
            .as_object()
            .expect("only declared explicit overrides")
        {
            let v = i32::try_from(value.as_i64().expect("signed native integer")).unwrap();
            match key.as_str() {
                "memory" => state.memory = v,
                "output" => state.output = v,
                "step" => frame.native_step = v,
                "flags" => frame.flags = u8::try_from(v).unwrap(),
                "speed" => frame.scalar_speed = v,
                "inhibit" => frame.output_inhibit = v != 0,
                "gear" => assert_eq!(v, 0, "only baseline coefficient selector"),
                "coefficient" => frame.coefficient = v,
                "counter" => frame.counter = v,
                "special_mode" => frame.special_mode = u8::try_from(v).unwrap(),
                "drive_target" => spec.drive_target = v,
                "drive_rise" => spec.drive_rise = v,
                "drive_return" => spec.drive_return = v,
                "brake_target" => spec.brake_target = v,
                "brake_rise" => spec.brake_rise = v,
                "brake_return" => spec.brake_return = v,
                _ => panic!("unsupported synthetic field {key}"),
            }
        }
        let inputs = control["inputs"].as_array().unwrap();
        for input in inputs {
            let value = u8::try_from(input.as_u64().unwrap()).unwrap();
            state = if control["kind"] == "caller" {
                step_inputs(state, &spec, frame, value)
            } else {
                let mode = match value {
                    0 => Mode::Release,
                    1 => Mode::Throttle,
                    2 => Mode::Brake,
                    _ => panic!("not a mode"),
                };
                step_mode(state, &spec, frame, mode)
            }
            .expect("supported synthetic frame");
        }
        // Expected outputs are deliberately NOT read from the input plan.
        controls.push(json!({"name":control["name"],"steps_count":inputs.len(),"state":state}));
    }
    assert_eq!(controls.len(), 15);
    println!("{}",serde_json::to_string(&json!({"schema_version":1,"scope":"comparison-only native integers; no default handling or SI claim","cases":cases,"synthetic":controls})).unwrap());
}
