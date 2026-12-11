use super::*;
use std::hint::black_box;
fn bits(result: Result<Option<f64>, Error>) -> Result<Option<u64>, Error> {
    result.map(|value| value.map(f64::to_bits))
}
fn parity(foot: [Point; 3], ground: [Point; 3], work: &mut PreparedWork) {
    assert_eq!(
        bits(support_lift_for_triangles(foot, ground)),
        bits(PreparedGround::new(ground).support_recorded(foot, work)),
        "foot={foot:?} ground={ground:?}"
    );
}
const FLOOR: [Point; 3] = [[-4., 0., -4.], [4., 0., -4.], [0., 0., 4.]];
#[test]
fn dense_edges_windings_signed_zeros_and_degenerate_inputs_match_exactly() {
    let mut work = PreparedWork::default();
    for offset in [[0., 0., 0.], [1e6, 1e5, -1e6]] {
        for winding in [false, true] {
            let mut ground = FLOOR.map(|p| std::array::from_fn(|i| p[i] + offset[i]));
            if winding {
                ground.swap(0, 2);
            }
            for x in -20..=20 {
                for z in -20..=20 {
                    let x = x as f64 * 0.25 + offset[0];
                    let z = z as f64 * 0.25 + offset[2];
                    for y in [-0., 0., -0.25, 0.25] {
                        let y = y + offset[1];
                        let foot = [
                            [x, y, z],
                            [x + 0.125, y + 0.25, z],
                            [x, y - 0.25, z + 0.125],
                        ];
                        parity(foot, ground, &mut work);
                        parity([foot[2], foot[1], foot[0]], ground, &mut work);
                        parity([foot[0]; 3], ground, &mut work);
                    }
                }
            }
        }
    }
    for ground in [
        FLOOR,
        [FLOOR[2], FLOOR[1], FLOOR[0]],
        [[0., 0., 0.], [1., 1., 0.], [2., 2., 0.]],
    ] {
        for foot in [
            [[-4., -0., -4.], [4., 0., -4.], [0., -0., 4.]],
            [[0., -0., -4.], [0., 0., -4.], [0., -0., -4.]],
            [
                [0., 0., -4f64.next_up()],
                [1., 0., -4.],
                [0., 0., -4f64.next_down()],
            ],
            [[-1., 0., 0.], [0., 0., 0.], [1., 0., 0.]],
        ] {
            parity(foot, ground, &mut work);
        }
    }
    assert!(work.contained_hits > 0 && work.clipped_queries > 0);
    println!("PREPARED_DENSE_WORK {work:?}");
}

#[test]
fn unsupported_and_overflow_error_order_always_delegates_to_original() {
    let foot = [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]];
    let mut work = PreparedWork::default();
    for bad in [
        f64::NAN,
        f64::from_bits(0xfff8000000000001),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
    ] {
        for vertex in 0..3 {
            for axis in 0..3 {
                let mut changed = foot;
                changed[vertex][axis] = bad;
                parity(changed, FLOOR, &mut work);
                parity(foot, changed, &mut work);
                parity(changed, changed, &mut work);
            }
        }
    }
    let extremes = [
        [[1e308, 0., 1e308], [-1e308, 0., 1e308], [0., 0., -1e308]],
        [[0., 0., 0.], [1e-300, 0., 0.], [0., 0., 1e-300]],
        [[0., 0., 0.], [1e150, 0., 0.], [0., 1e308, 1e150]],
    ];
    for ground in extremes {
        parity(foot, ground, &mut work);
        parity(ground, ground, &mut work);
        let mut bad_foot = foot;
        bad_foot[0][1] = f64::NAN;
        parity(bad_foot, ground, &mut work);
    }
}

#[test]
fn actual_source_fixture_prepared_result_and_all_permutations_match() {
    let foot = [
        [0xc4099647, 0x428be11d, 0x459a32af],
        [0xc40998e8, 0x428be386, 0x459a3295],
        [0xc40995ee, 0x428bdba9, 0x459a3234],
    ]
    .map(|p| p.map(|v| f32::from_bits(v) as f64));
    let ground = [
        [0xc4099348, 0x428c0ccd, 0x459a2fe8],
        [0xc40cce36, 0x428c0ccd, 0x459a2470],
        [0xc4099c27, 0x428c0ccd, 0x459a39e7],
    ]
    .map(|p| p.map(|v| f32::from_bits(v) as f64));
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut work = PreparedWork::default();
    for a in permutations {
        for b in permutations {
            parity(a.map(|i| foot[i]), b.map(|i| ground[i]), &mut work);
        }
    }
    assert!(work.contained_hits > 0);
}
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn bounded(&mut self) -> f64 {
        (self.next() % 160001) as f64 / 10000. - 8.
    }
}
#[test]
fn deterministic_random_finite_and_ieee_patterns_match_bits_errors_and_empty() {
    let mut rng = Random(0x11fa_4092_7acb_f1d5);
    let mut work = PreparedWork::default();
    for index in 0..100_000 {
        let mut foot = [[0.; 3]; 3];
        let mut ground = [[0.; 3]; 3];
        for p in foot.iter_mut().chain(ground.iter_mut()) {
            for v in p {
                *v = if index % 4 == 0 {
                    f64::from_bits(rng.next())
                } else {
                    rng.bounded()
                };
            }
        }
        parity(foot, ground, &mut work);
    }
    assert_eq!(work.queries, 100_000);
    assert!(work.contained_hits > 0 && work.clipped_queries > work.contained_hits);
    println!("PREPARED_RANDOM_WORK {work:?}");
}

#[test]
#[ignore = "Private bounded optimized diagnostic; not a frame-time or quiet CPU benchmark"]
fn private_prepared_kernel_microbench() {
    let floor = PreparedGround::new(FLOOR);
    let inside = [[-0.1, 0.2, -0.1], [0.1, 0.3, -0.1], [0., 0.4, 0.1]];
    let partial = [[-5., 0.2, -5.], [5., 0.3, -5.], [0., 0.4, 5.]];
    let outside = [[20., 0.2, 20.], [21., 0.3, 20.], [20., 0.4, 21.]];
    let mut receipts = Vec::new();
    for percent in [100, 75, 25, 0] {
        let inputs: Vec<_> = (0..100)
            .map(|i| {
                if i < percent {
                    inside
                } else if i % 2 == 0 {
                    partial
                } else {
                    outside
                }
            })
            .collect();
        let mut work = PreparedWork::default();
        for foot in &inputs {
            let _ = floor.support_recorded(*foot, &mut work);
        }
        for repeat in 0..3 {
            let mut sums = [0_u64; 2];
            let mut ns = [0_u128; 2];
            // Alternate execution order to retain diagnostic scheduling context.
            for implementation in if repeat % 2 == 0 { [0, 1] } else { [1, 0] } {
                let start = std::time::Instant::now();
                for i in 0..200_000 {
                    let foot = black_box(inputs[i % inputs.len()]);
                    let value = if implementation == 0 {
                        support_lift_for_triangles(foot, black_box(FLOOR))
                    } else {
                        black_box(&floor).support(foot)
                    };
                    let value = black_box(bits(value).unwrap().unwrap_or(0x123456789abcdef));
                    sums[implementation] = sums[implementation].wrapping_add(value);
                }
                ns[implementation] = start.elapsed().as_nanos();
            }
            assert_eq!(sums[0], sums[1]);
            let row = format!(
                "{{\"contained_percent\":{percent},\"repeat\":{repeat},\"calls\":200000,\"old_ns\":{},\"candidate_ns\":{},\"hit_count_per100\":{},\"clipped_count_per100\":{},\"checksum\":{},\"quiet_cpu\":false,\"fullframe_claim\":false}}",
                ns[0], ns[1], work.contained_hits, work.clipped_queries, sums[0]
            );
            println!("PREPARED_MICROBENCH {row}");
            receipts.push(row);
        }
    }
    if let Ok(path) = std::env::var("PREPARED_BENCH_OUT") {
        std::fs::write(path, format!("[{}]\n", receipts.join(",\n"))).unwrap();
    }
}
