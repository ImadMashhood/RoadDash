use super::*;

struct Fixture {
    spec: CalibratedSpec,
    frame: Frame,
    state: State,
}
fn fixture() -> Fixture {
    Fixture {
        spec: CalibratedSpec {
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
        frame: Frame {
            native_step: 1,
            scalar_speed: 1,
            coefficient: 65536,
            flags: 0,
            output_inhibit: false,
            selected_player: true,
            counter: 0,
            special_mode: 0,
        },
        state: State {
            memory: 95,
            output: 0,
        },
    }
}
macro_rules! direct {
    ($name:ident, [$($mode:expr),+], $prepare:expr, $memory:expr, $output:expr) => {
        #[test]
        fn $name() {
            let mut c=fixture();$prepare(&mut c);
            for mode in [$($mode),+] { c.state=step_mode(c.state,&c.spec,c.frame,mode).unwrap(); }
            assert_eq!(c.state,State{memory:$memory,output:$output});
        }
    };
}
direct!(
    retail_synthetic_throttle_clamp,
    [Mode::Throttle],
    |_: &mut Fixture| {},
    100,
    100
);
direct!(
    retail_synthetic_positive_release,
    [Mode::Release],
    |_: &mut Fixture| {},
    88,
    88
);
#[test]
fn retail_synthetic_ordered_both_real_caller() {
    let c = fixture();
    assert_eq!(
        step_inputs(c.state, &c.spec, c.frame, 3).unwrap(),
        State {
            memory: 96,
            output: 0
        }
    );
}
direct!(
    retail_synthetic_reversed_order_is_distinct,
    [Mode::Brake, Mode::Throttle],
    |_: &mut Fixture| {},
    100,
    100
);
direct!(
    retail_synthetic_zero_speed_brake,
    [Mode::Brake],
    |c: &mut Fixture| {
        c.frame.scalar_speed = 0;
    },
    0,
    0
);
direct!(
    retail_synthetic_inhibit_preserves_memory,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.frame.output_inhibit = true;
    },
    100,
    0
);
direct!(
    retail_synthetic_reverse_negates_before_sar,
    [Mode::Brake],
    |c: &mut Fixture| {
        c.state.memory = 100;
        c.frame.scalar_speed = -1;
    },
    96,
    -1
);
direct!(
    retail_synthetic_negative_release_far,
    [Mode::Release],
    |c: &mut Fixture| {
        c.state.memory = -40;
    },
    0,
    0
);
direct!(
    retail_synthetic_negative_release_near_crosses_zero,
    [Mode::Release],
    |c: &mut Fixture| {
        c.state.memory = -4;
    },
    4,
    0
);
direct!(
    retail_synthetic_low32_rise_overflow,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.state.memory = 0;
        c.frame.native_step = 2;
        c.spec.drive_rise = 0x40000000;
    },
    i32::MIN,
    -8388608
);
direct!(
    retail_synthetic_low32_coefficient_product,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.frame.coefficient = 0x40000000;
    },
    100,
    0
);
direct!(
    retail_synthetic_intmin_negation_wrap,
    [Mode::Brake],
    |c: &mut Fixture| {
        c.state.memory = i32::MIN;
        c.spec.brake_target = i32::MIN;
        c.frame.scalar_speed = -1;
    },
    i32::MIN,
    -8388608
);
direct!(
    retail_synthetic_player_counter_fallback,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.frame.counter = 1;
    },
    91,
    0
);
direct!(
    retail_synthetic_flag10_fallback,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.frame.flags = 0x10;
    },
    91,
    0
);
direct!(
    retail_synthetic_zero_native_multiplier,
    [Mode::Throttle],
    |c: &mut Fixture| {
        c.frame.native_step = 0;
    },
    95,
    95
);

#[test]
fn unsupported_modes_fail_without_mutating_the_prior_state() {
    let c = fixture();
    let original = c.state;
    for flags in [1, 0x20, 0xff] {
        assert_eq!(
            step_inputs(c.state, &c.spec, Frame { flags, ..c.frame }, 1),
            Err(Unsupported::Flags)
        );
    }
    assert_eq!(
        step_inputs(
            c.state,
            &c.spec,
            Frame {
                special_mode: 1,
                ..c.frame
            },
            1
        ),
        Err(Unsupported::SpecialMode)
    );
    for native_step in [-1, 3, i32::MAX] {
        assert_eq!(
            step_mode(
                c.state,
                &c.spec,
                Frame {
                    native_step,
                    ..c.frame
                },
                Mode::Throttle
            ),
            Err(Unsupported::NativeStep)
        );
    }
    for bits in [4, 255] {
        assert_eq!(
            step_inputs(c.state, &c.spec, c.frame, bits),
            Err(Unsupported::InputBits)
        );
    }
    assert_eq!(c.state, original);
}
#[test]
fn caller_memory_persists_across_held_then_released_ticks() {
    let c = fixture();
    let mut state = State::default();
    state = step_inputs(state, &c.spec, c.frame, 1).unwrap();
    assert_eq!(
        state,
        State {
            memory: 10,
            output: 10
        }
    );
    state = step_inputs(state, &c.spec, c.frame, 1).unwrap();
    assert_eq!(
        state,
        State {
            memory: 20,
            output: 20
        }
    );
    state = step_inputs(state, &c.spec, c.frame, 0).unwrap();
    assert_eq!(
        state,
        State {
            memory: 13,
            output: 13
        }
    );
}
