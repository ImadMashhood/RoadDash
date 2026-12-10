//! Shared actual-terrain setup for the burial, drift and uphill regressions.
use super::*;
use crate::vehicle::{BikeState, VehiclePhysicsAdapter};

fn world_fixture(adapter: VehiclePhysicsAdapter) -> (App, Entity) {
    let mut app = crate::game::tests::simulation();
    let owner = {
        let w = app.world_mut();
        w.query_filtered::<Entity, With<Rider>>().single(w).unwrap()
    };
    let original = app.world().get::<Rider>(owner).unwrap().conditions();
    app.insert_resource(Track::hills().unwrap())
        .insert_resource(adapter)
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>();
    let old = {
        let w = app.world_mut();
        w.query_filtered::<Entity, With<world::Ground>>()
            .iter(w)
            .collect::<Vec<_>>()
    };
    assert_eq!(old.len(), 1);
    for e in old {
        app.world_mut().despawn(e);
    }
    app.world_mut()
        .run_system_once(crate::world::setup_world)
        .unwrap();
    app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
    for _ in 0..3 {
        app.update();
        assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
        assert_eq!(
            app.world().get::<Rider>(owner).unwrap().conditions(),
            original
        );
        assert_eq!(
            app.world().get::<Recovery>(owner).unwrap().stage,
            RecoveryStage::Riding
        );
    }
    (app, owner)
}
fn supported_rays(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    pose: Transform,
    ground: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
) -> bool {
    [-0.78f32, 0.78].into_iter().all(|z| {
        let origin = pose.translation + pose.rotation * Vec3::new(0., 0.9, z);
        ctx.cast_ray_and_get_normal(
            origin,
            Vec3::NEG_Y,
            1.35,
            true,
            QueryFilter::default()
                .exclude_rigid_body(owner)
                .exclude_sensors()
                .predicate(ground),
        )
        .is_some_and(|(_, hit)| (pose.rotation * Vec3::Y).dot(hit.normal) >= 0.2)
    })
}
// Geometry-only initial authoring. Search bracket and first representable f32
// above the actual tangent are the original regression recipe, not a runtime skin.
fn initial_pose(
    ctx: &bevy_rapier3d::plugin::RapierContext<'_>,
    owner: Entity,
    sampled: Transform,
    shape: &Collider,
    ground: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
    adapter: VehiclePhysicsAdapter,
) -> Transform {
    let filter = QueryFilter::default()
        .exclude_rigid_body(owner)
        .exclude_sensors();
    let y = match adapter {
        VehiclePhysicsAdapter::Assisted => {
            let from = sampled.translation + Vec3::Y * 30.;
            assert!(!support_pose_overlap(
                ctx,
                owner,
                Transform {
                    translation: from,
                    ..sampled
                },
                shape
            ));
            let (entity, hit) = ctx
                .cast_shape(
                    from,
                    sampled.rotation,
                    Vec3::NEG_Y,
                    shape.raw.as_ref(),
                    ShapeCastOptions {
                        max_time_of_impact: 80.,
                        target_distance: 0.,
                        stop_at_penetration: true,
                        compute_impact_geometry_on_penetration: true,
                    },
                    filter,
                )
                .expect("actual full-shape support; no alternative setup");
            let details = hit.details.expect("actual impact details");
            assert!(ground(
                entity,
                &ctx.colliders.colliders[*ctx.colliders.entity2collider().get(&entity).unwrap()]
            ));
            assert_eq!(
                hit.status,
                bevy_rapier3d::parry::query::ShapeCastStatus::Converged
            );
            assert!(
                hit.time_of_impact.is_finite()
                    && hit.time_of_impact > 0.
                    && hit.time_of_impact <= 80.
            );
            assert!((sampled.rotation * Vec3::Y).dot(details.normal1) >= 0.2);
            let tangent = f64::from(from.y) - f64::from(hit.time_of_impact);
            let nearest = tangent as f32;
            let y = if f64::from(nearest) > tangent {
                nearest
            } else {
                nearest.next_up()
            };
            let rounding = f64::from(y) - tangent;
            let ulp = f64::from(y) - f64::from(y.next_down());
            assert!(y.is_finite() && rounding > 0. && rounding <= ulp);
            y
        }
        VehiclePhysicsAdapter::Dynamic => [-0.78f32, 0.78]
            .into_iter()
            .map(|z| {
                let offset = sampled.rotation * Vec3::new(0., 0.9, z);
                let from = sampled.translation + offset + Vec3::Y * 30.;
                let (_, hit) = ctx
                    .cast_ray_and_get_normal(from, Vec3::NEG_Y, 80., true, filter.predicate(ground))
                    .expect("actual wheel support; no alternate site");
                assert!((sampled.rotation * Vec3::Y).dot(hit.normal) >= 0.2);
                let y = (from - Vec3::Y * hit.time_of_impact).y + 0.9 - offset.y;
                assert!(y.is_finite());
                y
            })
            .max_by(f32::total_cmp)
            .unwrap(),
    };
    let pose = Transform {
        translation: sampled.translation.with_y(y),
        ..sampled
    };
    assert!(!support_pose_overlap(ctx, owner, pose, shape));
    assert!(supported_rays(ctx, owner, pose, ground));
    pose
}
fn park(app: &mut App, owner: Entity, adapter: VehiclePhysicsAdapter, station: f32) -> Transform {
    let (p, q) = app
        .world()
        .resource::<Track>()
        .sample_route(0, station, 10.);
    let shape = app.world().get::<Collider>(owner).unwrap().clone();
    let pose = app
        .world_mut()
        .run_system_once(
            move |context: ReadRapierContext, ground: Query<(), With<world::Ground>>| {
                let ctx = context.single().unwrap();
                let predicate =
                    |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                initial_pose(
                    &ctx,
                    owner,
                    Transform::from_translation(p).with_rotation(q),
                    &shape,
                    &predicate,
                    adapter,
                )
            },
        )
        .unwrap();
    let w = app.world_mut();
    *w.get_mut::<Transform>(owner).unwrap() = pose;
    {
        let mut r = w.get_mut::<Rider>(owner).unwrap();
        r.route = 0;
        r.progress = station;
        r.lane = 10.;
        r.speed = 0.;
        r.motion_velocity = Vec3::ZERO;
        r.side_velocity = 0.;
        r.hop_velocity = 0.;
    }
    if let Some(mut v) = w.get_mut::<Velocity>(owner) {
        *v = Velocity::zero();
    }
    if let Some(mut b) = w.get_mut::<BikeState>(owner) {
        *b = BikeState {
            position: pose.translation,
            ..default()
        };
    }
    w.resource_mut::<Race>().phase = Phase::Racing;
    pose
}
fn vector(v: &Value) -> Vec3 {
    Vec3::new(
        v[0].as_f64().unwrap() as f32,
        v[1].as_f64().unwrap() as f32,
        v[2].as_f64().unwrap() as f32,
    )
}
fn observe_supported(app: &mut App, owner: Entity) -> (Vec3, Vec3, Vec3, Quat) {
    let state = snapshot(app, owner);
    assert_eq!(state["healthy_clear"], true, "{state}");
    assert_eq!(state["backend"]["enabled"], true);
    let ecs = vector(&state["pose"]);
    let backend = vector(&state["backend"]["pose"]);
    let velocity = vector(&state["backend"]["linear"]);
    let q = Quat::from_array(std::array::from_fn(|i| {
        state["backend"]["q"][i].as_f64().unwrap() as f32
    }));
    assert!(ecs.is_finite() && backend.is_finite() && velocity.is_finite() && q.is_finite());
    let pose = *app.world().get::<Transform>(owner).unwrap();
    assert!(
        app.world_mut()
            .run_system_once(
                move |context: ReadRapierContext, ground: Query<(), With<world::Ground>>| {
                    let ctx = context.single().unwrap();
                    let predicate =
                        |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                    supported_rays(&ctx, owner, pose, &predicate)
                        && supported_rays(
                            &ctx,
                            owner,
                            Transform::from_translation(backend).with_rotation(q),
                            &predicate,
                        )
                }
            )
            .unwrap()
    );
    assert_eq!(app.world().resource::<Race>().phase, Phase::Racing);
    assert!(app.world().get::<Rider>(owner).unwrap().racing());
    (ecs, backend, velocity, q)
}
#[test]
fn actual_10740_clear_compound_does_not_rebury_on_first_fixed_tick() {
    let (mut app, owner) = world_fixture(VehiclePhysicsAdapter::Assisted);
    let analytic = app
        .world()
        .resource::<Track>()
        .sample_route(0, 10740., 10.)
        .0;
    assert_eq!(analytic, Vec3::new(-378.88965, 103.5113, 9413.563));
    let authored = park(&mut app, owner, VehiclePhysicsAdapter::Assisted, 10740.);
    assert!(authored.translation.y - analytic.y > 0.6);
    let tick = app
        .world()
        .resource::<crate::runtime::SimulationClock>()
        .ticks;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyS);
    app.update();
    assert_eq!(
        app.world()
            .resource::<crate::runtime::SimulationClock>()
            .ticks,
        tick + 1
    );
    observe_supported(&mut app, owner);
    assert!(app.world().get::<Rider>(owner).unwrap().drive_intent.brake);
}
#[test]
fn stationary_same10740_has_no_ratchet_for1800_after_exact_three_settle() {
    let (mut app, owner) = world_fixture(VehiclePhysicsAdapter::Assisted);
    park(&mut app, owner, VehiclePhysicsAdapter::Assisted, 10740.);
    let tick = app
        .world()
        .resource::<crate::runtime::SimulationClock>()
        .ticks;
    let mut anchor = None;
    for i in 0..1803 {
        app.update();
        let (ecs, backend, _, _) = observe_supported(&mut app, owner);
        assert_eq!(
            app.world()
                .resource::<crate::runtime::SimulationClock>()
                .ticks,
            tick + i + 1
        );
        let intent = app.world().get::<Rider>(owner).unwrap().drive_intent;
        assert!(!intent.throttle && !intent.brake && intent.steer == 0.);
        if i == 2 {
            anchor = Some(ecs);
        }
        if let Some(a) = anchor {
            for p in [ecs, backend] {
                assert!(
                    p.to_array()
                        .into_iter()
                        .zip(a.to_array())
                        .all(|(v, a)| v >= a.next_down() && v <= a.next_up()),
                    "index={i} anchor={a:?} ecs={ecs:?} backend={backend:?}"
                );
            }
        }
    }
}
fn select_actual_uphill(app: &mut App) -> f32 {
    app.world_mut()
        .run_system_once(
            |context: ReadRapierContext,
             ground: Query<(), With<world::Ground>>,
             track: Res<Track>| {
                let ctx = context.single().unwrap();
                let predicate =
                    |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                let mut selected = None;
                for station in (5600..12000).step_by(20) {
                    let station = station as f32;
                    let p = [-8., 8.].map(|offset| {
                        let from = track.sample_route(0, station + offset, 10.).0 + Vec3::Y * 64.;
                        let (_, hit) = ctx
                            .cast_ray_and_get_normal(
                                from,
                                Vec3::NEG_Y,
                                128.,
                                true,
                                QueryFilter::default()
                                    .exclude_sensors()
                                    .predicate(&predicate),
                            )
                            .expect("all320 actual pairs must exist; no missing-site filter");
                        from - Vec3::Y * hit.time_of_impact
                    });
                    let delta = p[1] - p[0];
                    let run = delta.with_y(0.).length();
                    assert!(run.is_finite() && run > 0.);
                    let grade = delta.y / run;
                    assert!(grade.is_finite());
                    if selected.is_none_or(|(_, best)| grade < best) {
                        selected = Some((station, grade));
                    }
                }
                let (station, grade) = selected.unwrap();
                assert!(grade < 0.);
                for offset in [-8., 0., 8.] {
                    assert_eq!(
                        track.surface_route(0, station + offset, 10.),
                        rr_content::track::Surface::Sand
                    );
                }
                eprintln!("actual uphill selector station={station} forward_grade={grade}");
                station
            },
        )
        .unwrap()
}
#[test]
fn selected_actual_uphill_backs_out_both_adapters_with_preserved_geometry() {
    let (mut first, owner) = world_fixture(VehiclePhysicsAdapter::Assisted);
    let station = select_actual_uphill(&mut first);
    let mut prepared = Some((first, owner));
    for adapter in [
        VehiclePhysicsAdapter::Assisted,
        VehiclePhysicsAdapter::Dynamic,
    ] {
        let (mut app, owner) = prepared.take().unwrap_or_else(|| world_fixture(adapter));
        let authored = park(&mut app, owner, adapter, station);
        let forward = (authored.rotation * Vec3::Z).with_y(0.).normalize();
        let bounds = app
            .world()
            .get::<Collider>(owner)
            .unwrap()
            .raw
            .compute_local_aabb();
        let body_length = bounds.maxs.z - bounds.mins.z;
        let conditions = app.world().get::<Rider>(owner).unwrap().conditions();
        let tick = app
            .world()
            .resource::<crate::runtime::SimulationClock>()
            .ticks;
        let active = app
            .world()
            .resource::<crate::runtime::SimulationClock>()
            .active_ticks;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyS);
        let mut previous = None;
        let mut final_data = None;
        for i in 0..360 {
            app.update();
            let data = observe_supported(&mut app, owner);
            assert_eq!(
                app.world()
                    .resource::<crate::runtime::SimulationClock>()
                    .ticks,
                tick + i + 1
            );
            assert_eq!(
                app.world()
                    .resource::<crate::runtime::SimulationClock>()
                    .active_ticks,
                active + i + 1
            );
            assert_eq!(
                app.world().get::<Rider>(owner).unwrap().conditions(),
                conditions
            );
            let keys = app.world().resource::<ButtonInput<KeyCode>>();
            assert!(
                keys.pressed(KeyCode::KeyS)
                    && ![KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyD]
                        .into_iter()
                        .any(|k| keys.pressed(k))
            );
            previous = final_data.map(|(_, p, _, _)| p);
            final_data = Some(data);
        }
        let (ecs, backend, raw_sdk, q) = final_data.unwrap();
        let actual_forward = (q * Vec3::Z).with_y(0.).normalize();
        let dt = app.world().resource::<Time<Fixed>>().delta_secs();
        let fixed_root = (backend - previous.unwrap()) / dt;
        let final_signed = if adapter == VehiclePhysicsAdapter::Assisted {
            fixed_root.dot(actual_forward)
        } else {
            raw_sdk.dot(actual_forward)
        };
        eprintln!(
            "uphill adapter={adapter:?} station={station} actual_root_final={} raw_SDK_substep_final={}",
            fixed_root.dot(actual_forward),
            raw_sdk.dot(actual_forward)
        );
        assert!(
            (ecs - authored.translation).dot(forward) < -body_length
                && (backend - authored.translation).dot(forward) < -body_length
        );
        assert!(ecs.y > authored.translation.y && backend.y > authored.translation.y);
        assert!(final_signed < 0.);
    }
}
