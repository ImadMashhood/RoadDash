//! Private qualification: same actual inputs/kernel/max-fold, no tolerance.
use super::*;

fn reference(support: &MountedSupport) -> MountedSupport {
    MountedSupport {
        sources: support.sources.clone(),
        triangles: support.triangles.clone(),
        cells: support.cells.clone(),
        coverage: support.coverage.clone(),
        foot: support.foot.clone(),
        track_key: support.track_key,
        reference_query: true,
    }
}
fn witness(result: Result<ObservedSupport, Error>) -> Result<(u64, usize), String> {
    result
        .map(|value| (value.signed_deficit.to_bits(), value.ground_triangle_index))
        .map_err(|error| format!("{error:?}"))
}
fn height(result: Result<f32, Error>) -> Result<u32, String> {
    result
        .map(f32::to_bits)
        .map_err(|error| format!("{error:?}"))
}
fn actual_support(track: &Track) -> Arc<MountedSupport> {
    let world = World::new();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let art = crate::world::Art {
        props: None,
        models: None,
        cube: Handle::default(),
        sphere: Handle::default(),
        wheel: Handle::default(),
        dark: Handle::default(),
        metal: Handle::default(),
        white: Handle::default(),
        colors: vec![],
        helmets: vec![],
        bike_colors: vec![],
    };
    crate::world_gen::hills::geometry::spawn(
        &mut Commands::new(&mut queue, &world),
        &mut Assets::<Mesh>::default(),
        &mut Assets::<StandardMaterial>::default(),
        &art,
        track,
        &mut crate::world_gen::hills::Census::default(),
        None,
    )
}

#[test]
fn actual_ground_pose_corpus_preserves_every_winner_deficit_and_height_bit() {
    let track = Track::hills().unwrap();
    let candidate = actual_support(&track);
    let baseline = reference(&candidate);
    let mut old_stats = QueryStats::default();
    let mut new_stats = QueryStats::default();
    let mut witnesses = 0_u64;
    let mut heights = 0_u64;
    for actor in 0..mounted::COUNT {
        for elapsed in [
            0.,
            f32::from_bits(0x3ea22224),
            0.5,
            1.25,
            5.,
            12.,
            23.05,
            37.125,
            61.,
            80.,
        ] {
            let base = mounted::pose(&track, actor, elapsed);
            let old_height = baseline.height_recorded(actor, elapsed, base, &mut old_stats);
            let new_height = candidate.height_recorded(actor, elapsed, base, &mut new_stats);
            let corrected = new_height.as_ref().ok().copied();
            assert_eq!(
                height(old_height),
                height(new_height),
                "actor={actor} elapsed={elapsed}"
            );
            heights += 1;
            let poses = [
                base,
                Transform {
                    rotation: GlobalTransform::from(base).compute_transform().rotation,
                    ..base
                },
                Transform {
                    translation: base
                        .translation
                        .with_y(corrected.unwrap_or(base.translation.y)),
                    ..base
                },
            ];
            for pose in poses {
                let root = GlobalTransform::from(pose);
                for leg in 0..4 {
                    let (upper, lower) = mounted::leg_bind(actor, leg, elapsed);
                    let graph = root.mul_transform(upper).mul_transform(lower);
                    for foot in candidate.foot_triangles() {
                        let foot = foot.map(|p| graph.transform_point(p));
                        assert_eq!(
                            witness(baseline.observed_triangle_support(
                                actor,
                                foot,
                                &mut old_stats
                            )),
                            witness(candidate.observed_triangle_support(
                                actor,
                                foot,
                                &mut new_stats
                            )),
                            "actor={actor} elapsed={elapsed} leg={leg}"
                        );
                        witnesses += 1;
                    }
                }
            }
        }
    }
    assert_eq!(
        old_stats.foot_triangle_requests,
        new_stats.foot_triangle_requests
    );
    assert_eq!(
        old_stats.cell_candidate_visits,
        new_stats.cell_candidate_visits
    );
    assert_eq!(old_stats.clipped_pairs, new_stats.clipped_pairs);
    assert_eq!(old_stats.correction_passes, new_stats.correction_passes);
    assert_eq!(
        old_stats.kernel_calls,
        new_stats.kernel_calls + new_stats.memoized_pair_results
    );
    println!(
        "MOUNT_SUPPORT_PARITY heights={heights} witnesses={witnesses} old={} candidate={} triangle_bytes={} retained={}",
        serde_json::to_string(&old_stats).unwrap(),
        serde_json::to_string(&new_stats).unwrap(),
        std::mem::size_of::<Triangle>(),
        candidate.triangles.len()
    );
}

fn boundary_support(count: usize, degenerate: bool) -> Arc<MountedSupport> {
    let track = Track::hills().unwrap();
    let mut builder = Builder::new(&track, &mounted::support_foot_mesh()).unwrap();
    builder.support.coverage = vec![Bounds {
        min: Vec2::splat(-1.),
        max: Vec2::splat(5.),
    }];
    let vertices = if degenerate {
        [
            Vec3::new(-4., 0., 0.),
            Vec3::new(4., 1., 0.),
            Vec3::new(8., 2., 0.),
        ]
    } else {
        [
            Vec3::new(-16., -0., -16.),
            Vec3::new(32., 0., -16.),
            Vec3::new(-16., -0., 32.),
        ]
    };
    let source = builder
        .capture(
            "private/boundary".into(),
            Vec3::ZERO,
            &vertices,
            &vec![[0, 1, 2]; count],
        )
        .unwrap();
    let mut world = World::new();
    builder
        .bind_entity(source, world.spawn_empty().id())
        .unwrap();
    builder.finish().unwrap()
}
#[test]
fn memo_overflow_boundaries_errors_and_signed_zero_folds_retain_original_results() {
    for count in [1, 32, 80] {
        let candidate = boundary_support(count, false);
        let baseline = reference(&candidate);
        let mut old = QueryStats::default();
        let mut new = QueryStats::default();
        for foot in [
            [
                Vec3::new(-0.5, 0., -0.5),
                Vec3::new(4.5, 0., -0.5),
                Vec3::new(-0.5, 0., 4.5),
            ],
            [Vec3::new(4., -0., 4.); 3],
            [
                Vec3::new(0., 1., 0.),
                Vec3::new(4., -1., 0.),
                Vec3::new(0., 1., 4.),
            ],
            [Vec3::new(0., f32::NAN, 0.); 3],
            [Vec3::new(1e9, 0., 1e9); 3],
        ] {
            for actor in [0, 1] {
                assert_eq!(
                    witness(baseline.observed_triangle_support(actor, foot, &mut old)),
                    witness(candidate.observed_triangle_support(actor, foot, &mut new))
                );
            }
        }
        assert!(new.memoized_pair_results > 0);
        assert_eq!(old.cell_candidate_visits, new.cell_candidate_visits);
        assert_eq!(old.clipped_pairs, new.clipped_pairs);
        assert_eq!(
            old.kernel_calls,
            new.kernel_calls + new.memoized_pair_results
        );
        if count == 80 {
            assert!(
                new.kernel_calls > count as u64,
                "overflow must recompute instead of dropping pairs"
            );
        }
    }
    let candidate = boundary_support(1, true);
    let baseline = reference(&candidate);
    let foot = [
        Vec3::new(-0.5, 0., -0.5),
        Vec3::new(0.5, 0., -0.5),
        Vec3::new(0., 0., 0.5),
    ];
    let expected = witness(baseline.observed_triangle_support(0, foot, &mut QueryStats::default()));
    assert_eq!(
        expected,
        witness(candidate.observed_triangle_support(0, foot, &mut QueryStats::default()))
    );
    assert!(matches!(expected, Err(error) if error.contains("DegenerateGroundProjection")));

    // Replaying every visit is required even for signed-zero equal-height ties.
    for values in [[-0., 0.], [0., -0.], [-0., -0.], [0., 0.], [2., 2.]] {
        let mut memo = PairMemo::default();
        let mut old = None;
        let mut new = None;
        for index in [0, 1, 0, 1, 0] {
            let value = values[index];
            old = Some(match old {
                Some(best) => max_observed_support(best, value, index),
                None => ObservedSupport {
                    signed_deficit: value,
                    ground_triangle_index: index,
                },
            });
            let cached = match memo.get(index) {
                Some(value) => value.unwrap(),
                None => {
                    memo.insert(index, Some(value));
                    value
                }
            };
            new = Some(match new {
                Some(best) => max_observed_support(best, cached, index),
                None => ObservedSupport {
                    signed_deficit: cached,
                    ground_triangle_index: index,
                },
            });
        }
        assert_eq!(witness(Ok(old.unwrap())), witness(Ok(new.unwrap())));
    }
}
