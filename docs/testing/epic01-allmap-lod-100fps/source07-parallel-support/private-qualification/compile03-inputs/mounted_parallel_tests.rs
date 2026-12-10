//! Exact same-tick batching controls against Source06's unchanged serial update.
use super::*;
use bevy::tasks::{TaskPool, TaskPoolBuilder};
use std::sync::Arc;

fn pool(threads: usize) -> Arc<TaskPool> {
    let pool = Arc::new(TaskPoolBuilder::new().num_threads(threads).build());
    assert_eq!(pool.thread_num(), threads);
    pool
}
fn bits(transform: Transform) -> Vec<u32> {
    transform
        .translation
        .to_array()
        .into_iter()
        .chain(transform.rotation.to_array())
        .chain(transform.scale.to_array())
        .map(f32::to_bits)
        .collect()
}
fn result_bits(result: Result<f32, super::super::mounted_support::Error>) -> Result<u32, String> {
    result
        .map(f32::to_bits)
        .map_err(|error| format!("{error:?}"))
}
fn requests(
    track: &Track,
    support: &Arc<super::super::mounted_support::MountedSupport>,
    elapsed: f32,
) -> Vec<HeightRequest> {
    (0..COUNT)
        .map(|index| HeightRequest {
            index,
            elapsed,
            base: pose(track, index, elapsed),
            support: support.clone(),
            entity: Entity::PLACEHOLDER,
            teleport: false,
        })
        .collect()
}
fn witness(
    result: Result<
        super::super::mounted_support::ObservedSupport,
        super::super::mounted_support::Error,
    >,
) -> Result<(u64, usize), String> {
    result
        .map(|v| (v.signed_deficit.to_bits(), v.ground_triangle_index))
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn actual_110_heights_and_221760_witnesses_match_with_zero_one_and_four_workers() {
    let track = Track::hills().unwrap();
    let support = super::tests::support_for_tests();
    let pools = [pool(0), pool(1), pool(4)];
    let mut heights = 0;
    let mut witnesses = 0;
    let mut terrain = super::super::terrain_cache::RuntimeCache::default();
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
        let requests = terrain.sample(&track, false, || requests(&track, &support, elapsed));
        let serial: Vec<_> = terrain.sample(&track, false, || {
            (0..COUNT)
                .map(|i| pose_with_support(&track, i, elapsed, &support).unwrap())
                .collect()
        });
        let mut four = Vec::new();
        for executor in std::iter::once(None).chain(pools.iter().map(|p| Some(&**p))) {
            let actual = support_heights(&requests, executor);
            assert_eq!(actual.len(), COUNT);
            let mut placed = Vec::new();
            for (request, result) in requests.iter().zip(actual) {
                let result = result.unwrap();
                let placed_pose = Transform {
                    translation: request.base.translation.with_y(result),
                    ..request.base
                };
                assert_eq!(
                    bits(placed_pose),
                    bits(serial[request.index]),
                    "index={} elapsed={elapsed} threads={:?}",
                    request.index,
                    executor.map(TaskPool::thread_num)
                );
                placed.push(placed_pose);
            }
            if executor.is_some_and(|pool| pool.thread_num() == 4) {
                four = placed;
            }
        }
        assert_eq!(four.len(), COUNT);
        for index in 0..COUNT {
            heights += 1;
            let base = requests[index].base;
            let original = [
                base,
                Transform {
                    rotation: GlobalTransform::from(base).compute_transform().rotation,
                    ..base
                },
                serial[index],
            ];
            let candidate = [
                base,
                Transform {
                    rotation: GlobalTransform::from(base).compute_transform().rotation,
                    ..base
                },
                four[index],
            ];
            for (original, candidate) in original.into_iter().zip(candidate) {
                let old_root = GlobalTransform::from(original);
                let new_root = GlobalTransform::from(candidate);
                for leg in 0..4 {
                    let (upper, lower) = leg_bind(index, leg, elapsed);
                    let old_graph = old_root.mul_transform(upper).mul_transform(lower);
                    let new_graph = new_root.mul_transform(upper).mul_transform(lower);
                    for foot in support.foot_triangles() {
                        let old_foot = foot.map(|p| old_graph.transform_point(p));
                        let new_foot = foot.map(|p| new_graph.transform_point(p));
                        assert_eq!(
                            witness(support.observed_triangle_support(
                                index,
                                old_foot,
                                &mut super::super::mounted_support::QueryStats::default()
                            )),
                            witness(support.observed_triangle_support(
                                index,
                                new_foot,
                                &mut super::super::mounted_support::QueryStats::default()
                            ))
                        );
                        witnesses += 1;
                    }
                }
            }
        }
    }
    assert_eq!((heights, witnesses), (110, 221760));
    println!(
        "PARALLEL_ACTUAL {}",
        serde_json::json!({"height_results":heights,"height_executor_comparisons":440,"witnesses":witnesses,"worker_counts":[0,1,4],"serial_fallback":true,"kernel":"currentSource06StageD","frame_gain_claim":false})
    );
}

#[test]
fn mixed_errors_and_fresh_inputs_keep_original_request_order() {
    let track = Track::hills().unwrap();
    let support = super::tests::support_for_tests();
    let mut requests = requests(&track, &support, 1.25);
    requests[1].index = COUNT;
    requests[3].elapsed = f32::NAN;
    requests[5].base.translation = Vec3::splat(1e8);
    requests[7].base.rotation = Quat::from_xyzw(f32::NAN, 0., 0., 1.);
    let expected: Vec<_> = support_heights(&requests, None)
        .into_iter()
        .map(result_bits)
        .collect();
    assert!(expected[0].is_ok());
    assert_eq!(expected[1], Err("InvalidActor".into()));
    assert_eq!(expected[3], Err("InvalidActor".into()));
    assert!(expected[5].is_err());
    assert_eq!(expected[7], Err("InvalidActor".into()));
    for threads in [0, 1, 4] {
        let pool = pool(threads);
        assert_eq!(
            support_heights(&requests, Some(&pool))
                .into_iter()
                .map(result_bits)
                .collect::<Vec<_>>(),
            expected
        );
        requests[0].elapsed += 0.5;
        requests[0].base = pose(&track, 0, requests[0].elapsed);
        let fresh = result_bits(support.height(0, requests[0].elapsed, requests[0].base));
        assert_eq!(
            result_bits(support_heights(&requests, Some(&pool)).remove(0)),
            fresh
        );
        assert!(support_heights(&[], Some(&pool)).is_empty());
        assert_eq!(
            support_heights(&requests[..1], Some(&pool))
                .into_iter()
                .map(result_bits)
                .collect::<Vec<_>>(),
            vec![fresh]
        );
        requests[0].elapsed = 1.25;
        requests[0].base = pose(&track, 0, 1.25);
    }
}

fn app(
    support: &Arc<super::super::mounted_support::MountedSupport>,
    serial: bool,
    pool: Option<Arc<TaskPool>>,
) -> (App, Vec<Entity>, Vec<Entity>) {
    let mut app = App::new();
    app.insert_resource(Track::hills().unwrap())
        .insert_resource(Race::default());
    app.insert_resource(HeightPoolOverride(pool));
    if serial {
        app.add_systems(FixedUpdate, serial_reference_update);
    } else {
        app.add_systems(FixedUpdate, update);
    }
    app.edit_schedule(FixedUpdate, |schedule| {
        schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
    });
    let mut roots = Vec::new();
    let mut limbs = Vec::new();
    for index in [6, 2, 10, 0, 8, 1, 7, 4, 9, 3, 5] {
        roots.push(
            app.world_mut()
                .spawn((
                    Mounted {
                        index,
                        last_elapsed: 0.,
                        phase_delay: 0.,
                        cowboy_parts: Vec::new(),
                        support: support.clone(),
                    },
                    crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                    Transform::IDENTITY,
                ))
                .id(),
        );
        for leg in 0..4 {
            for lower in [false, true] {
                limbs.push(
                    app.world_mut()
                        .spawn((MountedLimb { index, leg, lower }, Transform::IDENTITY))
                        .id(),
                );
            }
        }
    }
    (app, roots, limbs)
}
fn online(app: &mut App, enabled: bool) {
    if enabled {
        app.insert_resource(crate::online::Online {
            lobby: Some(crate::online::LobbyView {
                code: String::new(),
                public: false,
                host: true,
                map: crate::online::OnlineMap::Hills,
                players: Vec::new(),
                countdown: None,
            }),
            ..default()
        });
    } else {
        app.world_mut().remove_resource::<crate::online::Online>();
    }
}
fn compare_apps(old: &App, new: &App, roots: &[Entity], limbs: &[Entity]) {
    for &entity in roots {
        let a = old.world().get::<Mounted>(entity).unwrap();
        let b = new.world().get::<Mounted>(entity).unwrap();
        assert_eq!(
            (
                a.index,
                a.last_elapsed.to_bits(),
                a.phase_delay.to_bits(),
                &a.cowboy_parts
            ),
            (
                b.index,
                b.last_elapsed.to_bits(),
                b.phase_delay.to_bits(),
                &b.cowboy_parts
            )
        );
        assert_eq!(
            bits(*old.world().get::<Transform>(entity).unwrap()),
            bits(*new.world().get::<Transform>(entity).unwrap())
        );
    }
    for &entity in limbs {
        assert_eq!(
            bits(*old.world().get::<Transform>(entity).unwrap()),
            bits(*new.world().get::<Transform>(entity).unwrap())
        );
    }
}
#[test]
fn eleven_actor_ecs_matches_serial_across_inactive_pause_online_restart_and_fault_latch() {
    let support = super::tests::support_for_tests();
    let mut comparisons = 0;
    for executor in [None, Some(0), Some(1), Some(4)] {
        let (mut old, roots, limbs) = app(&support, true, None);
        let (mut new, new_roots, new_limbs) = app(&support, false, executor.map(pool));
        assert_eq!(roots, new_roots);
        assert_eq!(limbs, new_limbs);
        for (step, elapsed) in [
            0.,
            0.5,
            0.5,
            1.,
            1.25,
            2.,
            2.5,
            2.5,
            3.,
            3.25,
            4.,
            4.5,
            5.,
            5.5,
            0.,
            1. / 60.,
        ]
        .into_iter()
        .enumerate()
        {
            for app in [&mut old, &mut new] {
                app.world_mut().resource_mut::<Race>().elapsed = elapsed;
                app.world_mut().resource_mut::<Race>().phase = if step == 2 || step == 7 {
                    crate::game::Phase::Paused
                } else {
                    crate::game::Phase::Racing
                };
                online(app, (9..13).contains(&step));
                for &entity in &roots {
                    let index = app.world().get::<Mounted>(entity).unwrap().index;
                    let mut npc = app.world_mut().get_mut::<crate::npc::Npc>(entity).unwrap();
                    npc.parts.clear();
                    npc.retired_awaiting_clear = false;
                    if (3..6).contains(&step) && [1, 5, 9].contains(&index)
                        || step == 11 && index == 7
                    {
                        npc.parts.push(entity);
                    }
                    if (5..8).contains(&step) && index == 3 {
                        npc.retired_awaiting_clear = true;
                    }
                }
                app.world_mut().run_schedule(FixedUpdate);
            }
            compare_apps(&old, &new, &roots, &limbs);
            comparisons += 1;
        }
        let original = old.world().resource::<Track>().points[0];
        for app in [&mut old, &mut new] {
            app.world_mut().resource_mut::<Track>().points[0].y += 1.;
        }
        for elapsed in [1., 1.5, 2.] {
            for app in [&mut old, &mut new] {
                app.world_mut().resource_mut::<Race>().elapsed = elapsed;
                app.world_mut().run_schedule(FixedUpdate);
            }
            compare_apps(&old, &new, &roots, &limbs);
            comparisons += 1;
        }
        for app in [&mut old, &mut new] {
            app.world_mut().resource_mut::<Track>().points[0] = original;
            app.world_mut().resource_mut::<Race>().elapsed = 4.;
            app.world_mut().run_schedule(FixedUpdate);
        }
        compare_apps(&old, &new, &roots, &limbs);
        comparisons += 1;
    }
    println!(
        "PARALLEL_ECS {}",
        serde_json::json!({"actor_count":11,"limb_count":88,"state_comparisons":comparisons,"pool_modes":["None","0","1","4"],"serial_reference":"capturedSource06update","global_pool_initialized":bevy::tasks::ComputeTaskPool::try_get().is_some()})
    );
}
/// Schedule in FixedUpdate after Gameplay and before PhysicsSet::SyncBackend.
/// This also runs for guests, whose race elapsed is supplied by host snapshots.
#[allow(clippy::too_many_arguments)]
fn serial_reference_update(
    mut commands: Commands,
    race: Res<Race>,
    track: Res<Track>,
    online: Option<Res<crate::online::Online>>,
    mut roots: Query<
        (Entity, &mut Mounted, &crate::npc::Npc, &mut Transform),
        Without<MountedLimb>,
    >,
    mut limbs: Query<(&MountedLimb, &mut Transform), Without<Mounted>>,
    mut support: Local<super::super::terrain_cache::RuntimeCache>,
    coverage: Option<Res<super::super::mounted_support::Coverage>>,
    mut invalid_support: Local<bool>,
) {
    if *invalid_support || coverage.as_ref().is_some_and(|coverage| !coverage.passed) {
        return;
    }
    // Track edits cannot make an immutable scene index valid on the following
    // tick merely because Changed<Track> clears. A new app owns a fresh latch.
    if track.is_changed()
        && let Some((_, mounted, _, _)) = roots
            .iter()
            .find(|(_, mounted, _, _)| !mounted.support.matches_track(&track))
    {
        *invalid_support = true;
        error!(
            "mounted support scene does not match changed Track for {}; support updates disabled",
            mounted.index
        );
        return;
    }
    // Network mounts retain the absolute replicated clock until their paused
    // path phase is part of the protocol. A local delay must not drift peers.
    let offline = online.as_ref().is_none_or(|online| online.lobby.is_none());
    let mut failed = [false; COUNT];
    support.sample(&track, track.is_changed(), || {
        for (entity, mut mounted, npc, mut transform) in &mut roots {
            let restarted = race.elapsed < mounted.last_elapsed;
            let resumed_online = !offline && mounted.phase_delay > 0.;
            if restarted || !offline {
                mounted.phase_delay = 0.;
            } else if !npc.active() {
                mounted.phase_delay += race.elapsed - mounted.last_elapsed;
            }
            mounted.last_elapsed = race.elapsed;
            if !npc.active() {
                continue;
            }
            let next = match pose_with_support(
                &track,
                mounted.index,
                race.elapsed - mounted.phase_delay,
                &mounted.support,
            ) {
                Ok(next) => next,
                Err(error) => {
                    failed[mounted.index] = true;
                    error!("mounted support failed for {}: {error:?}", mounted.index);
                    continue;
                }
            };
            if restarted || resumed_online {
                crate::environment::teleport_kinematic(&mut commands, entity, next);
            }
            *transform = next;
        }
    });
    let mut delays = [0.; COUNT];
    for (_, mounted, _, _) in &roots {
        delays[mounted.index] = mounted.phase_delay;
    }
    for (limb, mut transform) in &mut limbs {
        if failed[limb.index] {
            continue;
        }
        let (upper, lower) = leg_bind(limb.index, limb.leg, race.elapsed - delays[limb.index]);
        transform.rotation = if limb.lower {
            lower.rotation
        } else {
            upper.rotation
        };
    }
}

#[test]
#[ignore = "Private declared-load height-only timing; not gameplay FPS"]
fn actual_eleven_actor_height_work_microbenchmark() {
    use std::{hint::black_box, time::Instant};
    let track = Track::hills().unwrap();
    let support = super::tests::support_for_tests();
    let pool = pool(4);
    let frames: Vec<_> = [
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
    ]
    .into_iter()
    .map(|elapsed| requests(&track, &support, elapsed))
    .collect();
    for frame in &frames {
        for executor in [None, Some(&*pool)] {
            assert!(
                support_heights(frame, executor)
                    .into_iter()
                    .all(|x| x.is_ok())
            );
        }
    }
    for repeat in 0..3 {
        let mut elapsed_ns = [0_u128; 2];
        let mut checksums = [0_u64; 2];
        for side in if repeat == 1 { [1, 0] } else { [0, 1] } {
            let executor = if side == 0 { None } else { Some(&*pool) };
            let start = Instant::now();
            let mut checksum = 0_u64;
            for frame in &frames {
                for height in support_heights(black_box(frame), executor) {
                    checksum =
                        checksum.rotate_left(3) ^ u64::from(black_box(height.unwrap()).to_bits());
                }
            }
            elapsed_ns[side] = start.elapsed().as_nanos();
            checksums[side] = black_box(checksum);
        }
        assert_eq!(checksums[0], checksums[1]);
        println!(
            "PARALLEL_HEIGHT_MICRO {}",
            serde_json::json!({"repeat":repeat,"frames":10,"actors_per_frame":11,"serial_ns":elapsed_ns[0],"parallel_ns":elapsed_ns[1],"workers":4,"checksum":checksums[0],"quiet_cpu":false,"frame_gain_claim":false,"kernel":"Source06StageD","scope":"support_heights including dispatch+sort; excludesTrack/metadata/ECS/render/physics"})
        );
    }
}
