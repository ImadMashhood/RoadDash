//! Opt-in synthetic initial-state native acceptance scenarios. Rider motion after
//! setup belongs exclusively to the production controller/physics. This is not
//! an exact replay of missing historical collider/recovery state.
use super::*;
use bevy::camera::visibility::VisibilitySystems;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

fn backend_state(
    context: &RapierContext<'_>,
    entity: Entity,
    road: Option<Vec3>,
) -> serde_json::Value {
    let handle = context
        .rigidbody_set
        .entity2body()
        .get(&entity)
        .copied()
        .or_else(|| {
            context
                .colliders
                .entity2collider()
                .get(&entity)
                .and_then(|h| context.colliders.colliders.get(*h))
                .and_then(|c| c.parent())
        });
    let Some(body) = handle.and_then(|h| context.rigidbody_set.bodies.get(h)) else {
        return serde_json::Value::Null;
    };
    let linear = body.linvel().to_array();
    let rotation = body.rotation().to_array();
    let forward = Quat::from_array(rotation) * Vec3::Z;
    serde_json::json!({"position":body.translation().to_array(),"rotation_xyzw":rotation,
        "linear_velocity":linear,"angular_velocity":body.angvel().to_array(),
        "road_signed_speed":road.map(|f|Vec3::from_array(linear).dot(f)),
        "body_forward_signed_speed":Vec3::from_array(linear).dot(forward),
        "body_type":format!("{:?}",body.body_type())})
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    EscapeRetry,
    SealedEscapeRetry,
    FollowingVisibility,
}
impl Case {
    fn is_queue(self) -> bool {
        matches!(self, Self::EscapeRetry | Self::SealedEscapeRetry)
    }
    fn label(self) -> &'static str {
        match self {
            Self::EscapeRetry => "escape-retry",
            Self::SealedEscapeRetry => "sealed-escape-retry",
            Self::FollowingVisibility => "following-visibility",
        }
    }
}
#[derive(Resource)]
struct Fixture {
    case: Case,
    initialized: bool,
    start_tick: u64,
    ticks: u64,
    renders: u32,
    riders: Vec<Entity>,
    trucks: Vec<Entity>,
    samples: Vec<serde_json::Value>,
    released: bool,
    sealed_safe: bool,
    unavailable_escape_seen: bool,
    sealed_route_snapshots: Vec<serde_json::Value>,
    overlaps: u64,
    contacts: u64,
    detail_keys: Vec<(u8, Entity, Entity)>,
    contact_details: Vec<serde_json::Value>,
    invalid_rider: bool,
    max_visible_meshes: usize,
    visible_far_frames: u32,
    hidden_near_frames: u32,
    far_zero_tick_frames: u32,
    visibility_failures: u32,
    last_render_tick: Option<u64>,
}
impl Fixture {
    fn new(case: Case) -> Self {
        Self {
            case,
            initialized: false,
            start_tick: 0,
            ticks: 0,
            renders: 0,
            riders: vec![],
            trucks: vec![],
            samples: vec![],
            released: false,
            sealed_safe: true,
            unavailable_escape_seen: false,
            sealed_route_snapshots: vec![],
            overlaps: 0,
            contacts: 0,
            detail_keys: vec![],
            contact_details: vec![],
            invalid_rider: false,
            max_visible_meshes: 0,
            visible_far_frames: 0,
            hidden_near_frames: 0,
            far_zero_tick_frames: 0,
            visibility_failures: 0,
            last_render_tick: None,
        }
    }
}
pub(crate) fn install(app: &mut App) {
    let case = match std::env::var("ROADDASH_NATIVE_ACCEPTANCE").as_deref() {
        Ok("escape-retry") => Case::EscapeRetry,
        Ok("sealed-escape-retry") => Case::SealedEscapeRetry,
        Ok("following-visibility") => Case::FollowingVisibility,
        _ => panic!(
            "unknown ROADDASH_NATIVE_ACCEPTANCE; expected escape-retry, sealed-escape-retry or following-visibility"
        ),
    };
    if case == Case::FollowingVisibility {
        // Exercise genuine zero-fixed-tick render frames, not a second physics rate.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 144.),
        ));
    }
    app.insert_resource(Fixture::new(case))
        .add_systems(FixedUpdate, release_blockers.before(DriveSet::Clock))
        .add_systems(FixedPostUpdate, observe_fixed)
        .add_systems(
            PostUpdate,
            (setup, frame_camera)
                .chain()
                .after(super::camera)
                .before(super::camera_occlusion)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(
            PostUpdate,
            observe_render.after(VisibilitySystems::CheckVisibility),
        );
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn setup(
    mut commands: Commands,
    mut fixture: ResMut<Fixture>,
    screen: Res<State<crate::runtime::AppScreen>>,
    clock: Res<crate::runtime::SimulationClock>,
    track: Res<Track>,
    art: Res<Art>,
    mut race: ResMut<Race>,
    mut next: ResMut<NextState<crate::runtime::AppScreen>>,
    mut riders: Query<(
        Entity,
        &mut Rider,
        &mut Transform,
        &mut Velocity,
        Option<&mut crate::vehicle::BikeState>,
    )>,
) {
    if fixture.initialized
        || matches!(
            screen.get(),
            crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
        )
    {
        return;
    }
    assert!(
        track.is_hills(),
        "native acceptance scenarios require Hills"
    );
    std::fs::create_dir_all("screenshots").expect("fixture output directory");
    let start = if fixture.case.is_queue() {
        4360.
    } else {
        1200.
    };
    for (entity, mut rider, mut pose, mut velocity, bike) in &mut riders {
        if ![7, 14].contains(&rider.id) {
            continue;
        }
        let station = start - if rider.id == 14 { 5. } else { 0. };
        let lane = if fixture.case.is_queue() { -1.5 } else { 0. };
        let (point, rotation) = track.sample_route(0, station, lane);
        rider.route = 0;
        rider.progress = station;
        rider.lane = lane;
        rider.speed = 0.;
        rider.health = 100.;
        rider.motion_velocity = Vec3::ZERO;
        rider.motion_angular_velocity = Vec3::ZERO;
        rider.ai_plan = None;
        rider.ai_pass = default();
        rider.ai_escape = default();
        rider.ai_drive = default();
        // A locomotion/visibility control, with the independently verified active
        // combat fixtures retained. No production acquisition/attack rule changes.
        rider.attack = 1000.;
        rider.combat_mind.defer_combat(1000.);
        *pose = Transform::from_translation(point).with_rotation(rotation);
        *velocity = Velocity::zero();
        if let Some(mut bike) = bike {
            *bike = crate::vehicle::BikeState {
                position: point,
                was_riding: true,
                ..default()
            };
        }
        fixture.riders.push(entity);
    }
    assert_eq!(
        fixture.riders.len(),
        2,
        "two actual production racers required"
    );
    if fixture.case.is_queue() {
        // Resident fixture fences seal verge bypass; two real semis seal the
        // remaining road. Only their cruise requests change at release.
        for station in (4330..=4490).step_by(5) {
            for lane in [-3.8, 3.8] {
                let (point, rotation) = track.sample_route(0, station as f32, lane);
                commands.spawn((
                    Name::new("Native queue fixture fence"),
                    world::Obstacle,
                    RigidBody::Fixed,
                    Collider::cuboid(0.2, 1.8, 2.7),
                    Transform::from_translation(point + Vec3::Y * 1.5).with_rotation(rotation),
                ));
            }
        }
        if fixture.case == Case::SealedEscapeRetry {
            // Additive negative control only: the original scene remains open
            // behind the riders and retains its original coverage predicate.
            let (point, rotation) = track.sample_route(0, 4330., 0.);
            commands.spawn((
                Name::new("Native sealed queue rear closure"),
                world::Obstacle,
                RigidBody::Fixed,
                Collider::cuboid(4.0, 1.8, 0.2),
                Transform::from_translation(point + Vec3::Y * 1.5).with_rotation(rotation),
            ));
        }
        for (index, lane) in [-1.5, 1.5].into_iter().enumerate() {
            let station = start + 15.;
            let (point, rotation) = track.sample_route(0, station, lane);
            let truck = commands
                .spawn((
                    Name::new("Native queue fixture semitrailer"),
                    crate::online::TrafficId(90000 + index as u32),
                    Traffic {
                        route: 0,
                        progress: station,
                        lane,
                        speed: 0.,
                    },
                    TrafficYield {
                        cruise: Some(0.),
                        lane_ratio: Some(lane / track.half_width(station)),
                        start_progress: Some(station),
                        ..default()
                    },
                    Transform::from_translation(point).with_rotation(rotation),
                    Visibility::Visible,
                    RigidBody::KinematicPositionBased,
                ))
                .id();
            crate::heavy_traffic::spawn(
                &mut commands,
                &art,
                truck,
                crate::heavy_traffic::Kind::Semi,
                27 + index,
            );
            fixture.trucks.push(truck);
        }
    }
    race.phase = Phase::Racing;
    race.elapsed = 10.;
    next.set(crate::runtime::AppScreen::Race);
    fixture.start_tick = clock.ticks;
    fixture.initialized = true;
}
fn release_blockers(mut fixture: ResMut<Fixture>, mut trucks: Query<&mut TrafficYield>) {
    if !fixture.case.is_queue() || !fixture.initialized || fixture.released || fixture.ticks < 480 {
        return;
    }
    for entity in &fixture.trucks {
        trucks.get_mut(*entity).expect("fixture truck").cruise = Some(18.);
    }
    fixture.released = true;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe_fixed(
    mut fixture: ResMut<Fixture>,
    clock: Res<crate::runtime::SimulationClock>,
    track: Res<Track>,
    riders: Query<(&Rider, &Recovery, &Transform, &Collider)>,
    cars: Query<&Traffic>,
    context: ReadRapierContext,
    ground: Query<(), With<world::Ground>>,
    owned: Query<&recovery::OwnedBody>,
    metadata: Query<(
        Option<&Name>,
        Option<&crate::online::TrafficId>,
        Option<&recovery::OwnedBody>,
        Has<world::Ground>,
        Option<&ChildOf>,
        Option<&Collider>,
        Option<&Transform>,
        Option<&GlobalTransform>,
        Option<&Rider>,
        Option<&Velocity>,
        Option<&crate::vehicle::BikeState>,
    )>,
) {
    if !fixture.initialized {
        return;
    }
    fixture.ticks = clock.ticks.saturating_sub(fixture.start_tick);
    let Ok(ctx) = context.single() else {
        return;
    };
    // Bounded read-only semantic records; all existing overlap/contact predicates
    // and geometry remain unchanged for this diagnostic replay.
    let describe = |entity: Entity| {
        let mut chain = Vec::new();
        let mut current = Some(entity);
        for _ in 0..8 {
            let Some(entity) = current else {
                break;
            };
            let Ok((
                name,
                traffic,
                owned,
                ground,
                parent,
                shape,
                local,
                global,
                rider,
                velocity,
                _bike,
            )) = metadata.get(entity)
            else {
                break;
            };
            chain.push(serde_json::json!({
                "entity":format!("{entity:?}"),"name":name.map(|name|name.as_str()),
                "traffic_id":traffic.map(|traffic|traffic.0),"racer_id":rider.map(|rider|rider.id),
                "traffic_state":cars.get(entity).ok().map(|c|serde_json::json!({"route":c.route,"progress":c.progress,"lane":c.lane,"reported_speed":c.speed})),
                "ecs_rotation_xyzw":local.map(|p|p.rotation.to_array()),
                "ecs_velocity":velocity.map(|v|serde_json::json!({"linear":v.linear.to_array(),"angular":v.angular.to_array()})),
                "backend":backend_state(&ctx,entity,cars.get(entity).ok().map(|c|track.sample_route(c.route,c.progress,c.lane).1*Vec3::Z)),
                "is_sensor":ctx.colliders.entity2collider().get(&entity).and_then(|h|ctx.colliders.colliders.get(*h)).map(|c|c.is_sensor()),
                "owned_by":owned.map(|owned|format!("{:?}",owned.owner)),"world_ground":ground,
                "local_translation":local.map(|pose|pose.translation.to_array()),
                "global_translation":global.map(|pose|pose.translation().to_array()),
                "shape":shape.map(|shape|format!("{:?}",shape.raw.shape_type())),
                "bounds_in_collider_frame":shape.map(|shape|{let(a,b)=recovery::collider_bounds(&Transform::IDENTITY,shape);[a.to_array(),b.to_array()]}),
            }));
            current = parent.map(|parent| parent.parent());
        }
        chain
    };
    let entities = fixture.riders.clone();
    for entity in entities {
        let Ok((rider, recovery, pose, shape)) = riders.get(entity) else {
            fixture.invalid_rider = true;
            continue;
        };
        fixture.invalid_rider |= rider.health != 100.
            || recovery.stage != RecoveryStage::Riding
            || recovery.rescues != 0
            || rider.wasted.is_some();
        let predicate = |other| {
            !ground.contains(other) && !owned.get(other).is_ok_and(|part| part.owner == entity)
        };
        let rapier_predicate =
            |other, _: &bevy_rapier3d::rapier::geometry::Collider| predicate(other);
        let filter = QueryFilter::default()
            .exclude_rigid_body(entity)
            .exclude_sensors()
            .predicate(&rapier_predicate);
        let endpoint_diagnostics = || {
            let position = pose.translation.xz();
            let ahead = (rider.progress + 22.).min(track.length);
            let b = ai_free_bounds(&track, rider.route, ahead);
            let preferred = rival_escape_goal(
                &track,
                rider.route,
                rider.progress,
                rider.lane,
                rider.ai_plan.map_or(0., |p| p.lane),
            );
            let goals = [
                preferred,
                track.sample_route(rider.route, ahead, b.0).0,
                track.sample_route(rider.route, ahead, b.1).0,
            ]
            .map(|p| position + (p.xz() - position).clamp_length_max(65.));
            let endpoint_filter = QueryFilter::default()
                .exclude_rigid_body(entity)
                .predicate(&rapier_predicate);
            let height = |p: Vec2| Vec3::new(p.x, track.terrain_height(p.x, p.y) + 0.85, p.y);
            goals.into_iter().enumerate().map(|(index,goal)|{
                let mut blockers=Vec::new();ctx.intersect_shape(height(goal),Quat::IDENTITY,&Collider::ball(1.1),endpoint_filter,
                    |e,_|{blockers.push(describe(e));blockers.len()<4});
                let route=rr_core::escape::route(position.to_array(),goal.to_array(),|a,b|{
                    let a=height(Vec2::from_array(a));let b=height(Vec2::from_array(b));let d=b-a;
                    ctx.cast_shape(a,Quat::IDENTITY,d.normalize_or_zero(),Collider::ball(1.1).raw.as_ref(),
                        ShapeCastOptions{max_time_of_impact:d.length(),stop_at_penetration:false,..default()},endpoint_filter).is_none()});
                serde_json::json!({"candidate_index":index,"goal":goal.to_array(),"blockers_max4":blockers,
                    "route_points":route.as_ref().map(Vec::len),"route_available":route.is_some(),
                    "semantics":"postphysics passive re-evaluation; production default filter including sensors; not fed to planner"})
            }).collect::<Vec<_>>()
        };
        let road_forward = track
            .sample_route(rider.route, rider.progress, rider.lane)
            .1
            * Vec3::Z;
        let rear_probe = ctx
            .cast_shape(
                pose.translation + Vec3::Y * 0.8,
                pose.rotation,
                -(pose.rotation * Vec3::Z),
                Collider::cuboid(0.48, 0.45, 1.05).raw.as_ref(),
                ShapeCastOptions {
                    max_time_of_impact: 3.5,
                    ..default()
                },
                QueryFilter::default()
                    .exclude_rigid_body(entity)
                    .predicate(&rapier_predicate),
            )
            .is_none();
        let observation = serde_json::json!({"tick":fixture.ticks,"racer_id":rider.id,
            "backend":backend_state(&ctx,entity,Some(road_forward)),"ecs_position":pose.translation.to_array(),
            "ecs_rotation_xyzw":pose.rotation.to_array(),"reported_motion":rider.motion_velocity.to_array(),
            "reported_road_signed_speed":rider.motion_velocity.dot(road_forward),
            "ai_drive_reverse":rider.ai_drive.reversing(),"escape_reverse":rider.ai_escape.reverse,
            "filtered_lane":rider.ai_drive.lane,"steering_force":rider.steering.force,"side_velocity":rider.side_velocity,
            "road_curvature":track.curvature_route(rider.route,rider.progress),
            "escape_heading":rider.ai_escape.heading,"escape_goal":rider.ai_escape.current_goal(),
            "postphysics_rear_probe_clear":rear_probe,"normal_rear_probe_gate":rider.speed<1.||rider.ai_drive.reversing(),
            "control":format!("{:?}",rider.drive_intent),"plan":rider.ai_plan.map(|p|serde_json::json!({"lane":p.lane,"speed":p.speed,"avoiding":p.avoiding})),
            "bike":metadata.get(entity).ok().and_then(|m|m.10).map(|b|serde_json::json!({"grip_force":b.grip_force,"applied_tire_force":b.applied_tire_force.to_array(),"grounded":b.grounded,"yaw_rate":b.yaw_rate,"lean":b.lean,"slip":b.slip,"slip_angle":b.slip_angle,"surface_mu":b.surface_mu})),
            "semantics":"passive postphysics snapshot; rear probe is recomputed, not the predrive value"});
        let first_contact_for_rider = !fixture.contact_details.iter().any(|v| {
            v.get("racer_id").and_then(serde_json::Value::as_u64) == Some(rider.id as u64)
        });
        let recent_samples: Vec<_> = fixture
            .samples
            .iter()
            .rev()
            .filter(|v| v.get("id").and_then(serde_json::Value::as_u64) == Some(rider.id as u64))
            .take(4)
            .cloned()
            .collect();
        let mut overlap = false;
        let mut first_overlap = None;
        ctx.intersect_shape(
            pose.translation,
            pose.rotation,
            shape.raw.as_ref(),
            filter,
            |other, _| {
                overlap = true;
                first_overlap = Some(other);
                false
            },
        );
        fixture.overlaps += u64::from(overlap);
        if let Some(other) = first_overlap
            && fixture.detail_keys.len() < 32
            && !fixture.detail_keys.contains(&(0, entity, other))
        {
            let tick = fixture.ticks;
            fixture.detail_keys.push((0, entity, other));
            fixture.contact_details.push(serde_json::json!({"kind":"overlap","tick":tick,"racer_id":rider.id,"racer_pose":pose.translation.to_array(),"racer_progress":rider.progress,"other":describe(other),"motion":observation,"recent_30tick_samples":recent_samples,"endpoint_diagnostics":if first_contact_for_rider{Some(endpoint_diagnostics())}else{None}}));
        }
        for pair in ctx.contact_pairs_with(entity) {
            let other = if pair.collider1() == Some(entity) {
                pair.collider2()
            } else {
                pair.collider1()
            };
            if pair.has_any_active_contact() && other.is_some_and(predicate) {
                fixture.contacts += 1;
                if let Some(other) = other
                    && fixture.detail_keys.len() < 32
                    && !fixture.detail_keys.contains(&(1, entity, other))
                {
                    let tick = fixture.ticks;
                    let manifold = pair.manifold(0);
                    let normal = manifold
                        .as_ref()
                        .map(|manifold| manifold.normal().to_array());
                    let distance = manifold
                        .as_ref()
                        .and_then(|manifold| manifold.solver_contact(0))
                        .map(|contact| contact.dist());
                    fixture.detail_keys.push((1, entity, other));
                    fixture.contact_details.push(serde_json::json!({"kind":"active-contact","tick":tick,"racer_id":rider.id,"racer_pose":pose.translation.to_array(),"racer_progress":rider.progress,"normal":normal,"solver_distance":distance,"other":describe(other),"motion":observation,"recent_30tick_samples":recent_samples,"endpoint_diagnostics":if first_contact_for_rider{Some(endpoint_diagnostics())}else{None}}));
                }
            }
        }
        if fixture.case.is_queue() && !fixture.released {
            fixture.sealed_safe &= rider.progress < 4370.;
            if fixture.ticks >= 240 {
                // Read-only exact escape-route witness using the production
                // radius, terrain height, goal and shape-cast semantics.
                let goal = rival_escape_goal(
                    &track,
                    rider.route,
                    rider.progress,
                    rider.lane,
                    rider.ai_plan.map_or(0., |plan| plan.lane),
                );
                let clear = |a: [f32; 2], b: [f32; 2]| {
                    let from = Vec3::new(a[0], track.terrain_height(a[0], a[1]) + 0.85, a[1]);
                    let to = Vec3::new(b[0], track.terrain_height(b[0], b[1]) + 0.85, b[1]);
                    let delta = to - from;
                    ctx.cast_shape(
                        from,
                        Quat::IDENTITY,
                        delta.normalize_or_zero(),
                        Collider::ball(1.1).raw.as_ref(),
                        ShapeCastOptions {
                            max_time_of_impact: delta.length(),
                            stop_at_penetration: false,
                            ..default()
                        },
                        filter,
                    )
                    .is_none()
                };
                let unavailable = rr_core::escape::route(
                    pose.translation.xz().to_array(),
                    goal.xz().to_array(),
                    clear,
                )
                .is_none();
                fixture.unavailable_escape_seen |= unavailable && !rider.ai_escape.active();
            }
        }
        if fixture.case == Case::SealedEscapeRetry
            && !fixture.released
            && fixture.ticks >= 240
            && fixture.ticks.is_multiple_of(120)
        {
            // Probe all current production candidates, using the same shape,
            // bounded search and filters as the passive endpoint diagnostic.
            // These observations never select a route or alter rider state.
            let candidates = endpoint_diagnostics();
            let all_unavailable = candidates.len() == 3
                && candidates
                    .iter()
                    .all(|candidate| candidate["route_available"] == false);
            let inactive_hold = !rider.ai_escape.active()
                && !rider.ai_escape.reverse
                && !rider.ai_drive.reversing()
                && rider.drive_intent.throttle_strength() == 0.
                && rider.drive_intent.brake_strength() > 0.;
            let tick = fixture.ticks;
            fixture.sealed_route_snapshots.push(serde_json::json!({
                "tick":tick,"racer_id":rider.id,"candidates":candidates,
                "all_three_unavailable":all_unavailable,"inactive_ordinary_hold":inactive_hold,
                "escape_active":rider.ai_escape.active(),"escape_reverse":rider.ai_escape.reverse,
                "ai_drive_reverse":rider.ai_drive.reversing(),"control":observation["control"],
            }));
        }
        if fixture.ticks.is_multiple_of(30) {
            let tick = fixture.ticks;
            let released = fixture.released;
            fixture.samples.push(serde_json::json!({"tick":tick,"released":released,"id":rider.id,"progress":rider.progress,"lane":rider.lane,"speed":rider.speed,"health":rider.health,"recovery":format!("{:?}",recovery.stage),"escape":rider.ai_escape.active(),"reverse":rider.ai_escape.reverse,"plan":rider.ai_plan.map(|plan|serde_json::json!({"lane":plan.lane,"speed":plan.speed,"avoiding":plan.avoiding})),"throttle":rider.drive_intent.throttle_strength(),"brake":rider.drive_intent.brake_strength(),"motion":observation,"endpoint_diagnostics":if tick.is_multiple_of(240){Some(endpoint_diagnostics())}else{None}}));
        }
    }
    if fixture.ticks.is_multiple_of(30) {
        for entity in fixture.trucks.clone() {
            if let Ok(car) = cars.get(entity) {
                let tick = fixture.ticks;
                fixture.samples.push(serde_json::json!({"tick":tick,"truck":true,"progress":car.progress,"speed":car.speed,"lane":car.lane}));
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn frame_camera(
    fixture: Res<Fixture>,
    fixed: Res<Time<Fixed>>,
    riders: Query<
        (&Transform, Option<&crate::runtime::PoseHistory>),
        (With<Rider>, Without<ChaseCamera>),
    >,
    mut camera: Query<&mut Transform, (With<ChaseCamera>, Without<Rider>)>,
) {
    if !fixture.initialized {
        return;
    }
    let Some(entity) = fixture.riders.first() else {
        return;
    };
    let Ok((physical, history)) = riders.get(*entity) else {
        return;
    };
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };
    let pose = crate::runtime::interpolated(physical, history, fixed.overstep_fraction());
    let center = pose.translation + Vec3::Y * 1.3;
    if fixture.case.is_queue() {
        *camera = Transform::from_translation(center + pose.rotation * Vec3::new(12., 10., -18.))
            .looking_at(center + pose.rotation * Vec3::Z * 10., Vec3::Y);
    } else {
        // Alternate overlapping and clear camera distance while the follower's
        // actual controller keeps driving; include zero-fixed-tick renders.
        let distance = if (fixture.renders / 90).is_multiple_of(2) {
            1.2
        } else {
            2.0
        };
        *camera = Transform::from_translation(center - pose.rotation * Vec3::Z * distance)
            .looking_at(center, Vec3::Y);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe_render(
    mut commands: Commands,
    mut fixture: ResMut<Fixture>,
    clock: Res<crate::runtime::SimulationClock>,
    camera: Query<&Transform, With<ChaseCamera>>,
    fixed: Res<Time<Fixed>>,
    riders: Query<(
        &Rider,
        &Transform,
        &Visibility,
        Option<&crate::runtime::PoseHistory>,
    )>,
    cars: Query<&Traffic>,
    meshes: Query<(Entity, &ViewVisibility), With<Mesh3d>>,
    parents: Query<&ChildOf>,
    visual_roots: Query<&crate::runtime::VisualRoot>,
    mut exit: MessageWriter<AppExit>,
) {
    if !fixture.initialized {
        return;
    }
    fixture.renders += 1;
    fixture.max_visible_meshes = fixture
        .max_visible_meshes
        .max(meshes.iter().filter(|(_, visible)| visible.get()).count());
    if fixture.case == Case::FollowingVisibility {
        if let (Some(entity), Ok(camera)) = (fixture.riders.first(), camera.single())
            && let Ok((rider, physical, visibility, history)) = riders.get(*entity)
        {
            let pose = crate::runtime::interpolated(physical, history, fixed.overstep_fraction());
            let distance = camera
                .translation
                .distance(pose.translation + Vec3::Y * 1.3);
            let zero_tick = fixture.last_render_tick == Some(clock.ticks);
            let mut visible_meshes = 0;
            for (mesh, visible) in &meshes {
                if !visible.get() {
                    continue;
                }
                let mut current = mesh;
                for _ in 0..32 {
                    if current == *entity
                        || visual_roots
                            .get(current)
                            .is_ok_and(|root| root.owner == *entity)
                    {
                        visible_meshes += 1;
                        break;
                    }
                    let Ok(parent) = parents.get(current) else {
                        break;
                    };
                    current = parent.parent();
                }
            }
            let far = distance > 1.4;
            if far {
                fixture.visible_far_frames +=
                    u32::from(*visibility != Visibility::Hidden && visible_meshes > 0);
                fixture.far_zero_tick_frames += u32::from(zero_tick);
                fixture.visibility_failures +=
                    u32::from(*visibility == Visibility::Hidden || visible_meshes == 0);
            } else {
                fixture.hidden_near_frames += u32::from(*visibility == Visibility::Hidden);
            }
            if fixture.renders.is_multiple_of(15) {
                let frame = fixture.renders;
                fixture.samples.push(serde_json::json!({"frame":frame,"tick":clock.ticks,"zero_fixed_tick":zero_tick,"distance_m":distance,"id":rider.id,"progress":rider.progress,"root_hidden":*visibility==Visibility::Hidden,"visible_descendant_meshes":visible_meshes}));
            }
        }
        fixture.last_render_tick = Some(clock.ticks);
        if [120, 210, 300].contains(&fixture.renders) {
            let name = format!("screenshots/follower-{}.png", fixture.renders);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(name));
        }
    }
    let finished = if fixture.case.is_queue() {
        fixture.ticks >= 2280
    } else {
        fixture.renders >= 900
    };
    if !finished {
        return;
    }
    let progress_ok = fixture.riders.iter().all(|entity| {
        riders
            .get(*entity)
            .is_ok_and(|(rider, _, _, _)| rider.progress > 4440. && rider.speed > 5.)
    });
    let trucks_moved = fixture.trucks.iter().all(|entity| {
        cars.get(*entity)
            .is_ok_and(|car| car.progress > 4405. && car.speed > 5.)
    });
    let moving_followers = fixture.riders.iter().all(|entity| {
        riders
            .get(*entity)
            .is_ok_and(|(rider, _, _, _)| rider.progress > 1220. && rider.speed > 5.)
    });
    let sealed_all_candidates_unavailable = fixture.sealed_route_snapshots.len() >= 4
        && [7, 14].into_iter().all(|id| {
            fixture
                .sealed_route_snapshots
                .iter()
                .any(|sample| sample["racer_id"] == id)
        })
        && fixture.sealed_route_snapshots.iter().all(|sample| {
            sample["all_three_unavailable"] == true && sample["inactive_ordinary_hold"] == true
        });
    let passed = if fixture.case.is_queue() {
        fixture.released
            && fixture.sealed_safe
            && fixture.unavailable_escape_seen
            && (fixture.case != Case::SealedEscapeRetry || sealed_all_candidates_unavailable)
            && progress_ok
            && trucks_moved
            && !fixture.invalid_rider
            && fixture.overlaps == 0
            && fixture.contacts == 0
    } else {
        moving_followers
            && fixture.visible_far_frames > 30
            && fixture.hidden_near_frames > 30
            && fixture.far_zero_tick_frames > 10
            && fixture.visibility_failures == 0
            && !fixture.invalid_rider
            && fixture.overlaps == 0
            && fixture.contacts == 0
    };
    let report = serde_json::json!({"fixture":fixture.case.label(),"passed":passed,"synthetic_initial_state":true,"historical_exact_replay":false,"rider_motion":"production planner/controller/Rapier only after initial setup; locomotion control defers combat","ticks":fixture.ticks,"render_frames":fixture.renders,"sealed_safe":fixture.sealed_safe,"unavailable_escape_seen":fixture.unavailable_escape_seen,"sealed_all_candidates_unavailable":sealed_all_candidates_unavailable,"sealed_route_snapshots":fixture.sealed_route_snapshots,"released_by_cruise_request":fixture.released,"progress_ok":progress_ok,"trucks_moved_under_actual_traffic_drive":trucks_moved,"invalid_rider":fixture.invalid_rider,"physical_overlap_ticks":fixture.overlaps,"active_contact_ticks":fixture.contacts,"bounded_contact_details":fixture.contact_details,"visible_far_frames":fixture.visible_far_frames,"hidden_near_frames":fixture.hidden_near_frames,"far_zero_fixed_tick_frames":fixture.far_zero_tick_frames,"visibility_failures":fixture.visibility_failures,"max_visible_mesh_entities":fixture.max_visible_meshes,"moving_followers":moving_followers,"samples":fixture.samples,"limits":"Synthetic scenario at reported Hills4360m, not missing historical-state replay. Fixed 60Hz physics; visibility case144Hz render clock. Render-entity census only, no GPU/FPS claim, human balance or all-course acceptance."});
    std::fs::write(
        "screenshots/native-acceptance.json",
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .expect("write native acceptance");
    println!("Native acceptance completed: passed={passed}");
    exit.write(if passed {
        AppExit::Success
    } else {
        AppExit::error()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    #[test]
    fn moving_camera_reveals_riding_rival_without_a_fixed_tick_and_preserves_recovery_hide() {
        let mut app = App::new();
        app.init_resource::<Time<Fixed>>();
        let camera = app
            .world_mut()
            .spawn((ChaseCamera, Transform::from_xyz(0., 2., 0.)))
            .id();
        let rider = app
            .world_mut()
            .spawn((
                Rider::new(7),
                Recovery::default(),
                Transform::from_xyz(0., 0.7, 0.2),
                Visibility::Visible,
            ))
            .id();
        let recovering = app
            .world_mut()
            .spawn((
                Rider::new(14),
                Recovery {
                    stage: RecoveryStage::Falling,
                    ..default()
                },
                Transform::from_xyz(0., 0.7, 0.2),
                Visibility::Hidden,
            ))
            .id();
        app.world_mut()
            .run_system_once(super::camera_occlusion)
            .unwrap();
        assert_eq!(
            *app.world().get::<Visibility>(rider).unwrap(),
            Visibility::Hidden
        );
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .x = 2.;
        // No fixed schedule or simulation write occurs between these render calls.
        app.world_mut()
            .run_system_once(super::camera_occlusion)
            .unwrap();
        assert_eq!(
            *app.world().get::<Visibility>(rider).unwrap(),
            Visibility::Visible,
            "outside1.4m must be visible on a zero-fixed-tick render"
        );
        assert_eq!(
            *app.world().get::<Visibility>(recovering).unwrap(),
            Visibility::Hidden,
            "recovering physical root must stay hidden"
        );
    }
}
