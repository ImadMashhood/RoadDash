//! Verification-only reconstruction of the reported Hills 831m verge stop.
//! One initial Diamond state; every later authoritative decision is production AI.
use super::*;
use bevy::{
    ecs::system::SystemState,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    window::PrimaryWindow,
    world_serialization::{WorldInstance, WorldInstanceSpawner},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

const RIDER: usize = 4;
const STATION: f32 = 831.19;
const LANE: f32 = 8.62;
const OLD_LANE: f32 = 8.05;
const TICKS: u64 = 2400;
const SUSTAINED_TICKS: u64 = 120;
const MAX_NEARBY_COLLIDERS: usize = 64;
const MAX_SAMPLES: usize = 164;

#[derive(Resource)]
struct Trial {
    owner: Option<Entity>,
    start: Option<u64>,
    wall: Instant,
    setup: Value,
    activation: Value,
    activation_fixed: Option<f64>,
    activation_tick: Option<u64>,
    errors: Vec<String>,
    rows: Vec<Value>,
    foreign: Vec<Value>,
    obstruction: Option<Entity>,
    original_roster: Vec<(usize, u64)>,
    original_traffic: Vec<u64>,
    old_unreachable: bool,
    paved_reachable: bool,
    routes_checked: bool,
    overlap_ticks: u64,
    nonsupport_contact_ticks: u64,
    support_contact_ticks: u64,
    grounded_ticks: u64,
    finite: bool,
    healthy_riding: bool,
    roster_retained: bool,
    body_present_ticks: u64,
    observed_ticks: u64,
    last_tick: Option<u64>,
    gaps: u64,
    last_position: Option<Vec3>,
    physical_distance: f32,
    paved_ticks: u64,
    reentry_tick: Option<u64>,
    escape_seen: bool,
    escape_goals: Vec<Value>,
    terminal: bool,
    done: bool,
    captures: Vec<Value>,
    queue: Vec<String>,
    pending: Option<(Entity, String, PathBuf, u64, u32, u32, Instant)>,
    acknowledgment: Option<(u64, u32, u32)>,
    pending_ready: bool,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            owner: None,
            start: None,
            wall: Instant::now(),
            setup: Value::Null,
            activation: Value::Null,
            activation_fixed: None,
            activation_tick: None,
            errors: vec![],
            rows: vec![],
            foreign: vec![],
            obstruction: None,
            original_roster: vec![],
            original_traffic: vec![],
            old_unreachable: false,
            paved_reachable: false,
            routes_checked: false,
            overlap_ticks: 0,
            nonsupport_contact_ticks: 0,
            support_contact_ticks: 0,
            grounded_ticks: 0,
            finite: true,
            healthy_riding: true,
            roster_retained: true,
            body_present_ticks: 0,
            observed_ticks: 0,
            last_tick: None,
            gaps: 0,
            last_position: None,
            physical_distance: 0.,
            paved_ticks: 0,
            reentry_tick: None,
            escape_seen: false,
            escape_goals: vec![],
            terminal: false,
            done: false,
            captures: vec![],
            queue: vec![],
            pending: None,
            acknowledgment: None,
            pending_ready: true,
        }
    }
}

pub(crate) fn install(app: &mut App) {
    crate::verification::query_warmup::install(app);
    app.init_resource::<Trial>()
        .add_systems(PostUpdate, setup.before(super::camera))
        .add_systems(FixedPostUpdate, observe)
        .add_systems(
            PostUpdate,
            camera
                .after(super::camera)
                .before(super::camera_occlusion)
                .before(crate::world_gen::hills::atmosphere::reset)
                .before(crate::world_gen::hills::wildlife::animate)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Last, capture_and_finish);
}
fn pose(t: &Transform) -> bevy_rapier3d::rapier::math::Pose {
    bevy_rapier3d::rapier::math::Pose::from_parts(t.translation, t.rotation)
}
fn pose_json(t: &Transform) -> Value {
    json!({"position":t.translation.to_array(),"rotation_xyzw":t.rotation.to_array(),"scale":t.scale.to_array()})
}
fn own(world: &World, owner: Entity, e: Entity) -> bool {
    e == owner
        || world
            .get::<recovery::OwnedBody>(e)
            .is_some_and(|part| part.owner == owner)
}
fn metadata(world: &World, ctx: &RapierContext<'_>, e: Entity) -> Value {
    let body = ctx
        .colliders
        .collider_parent(ctx.rigidbody_set, e)
        .unwrap_or(e);
    json!({"entity":e.to_bits(),"body_entity":body.to_bits(),
        "name":world.get::<Name>(e).map(Name::as_str),
        "body_name":world.get::<Name>(body).map(Name::as_str),
        "racer_id":world.get::<Rider>(body).map(|r|r.id),
        "traffic_id":world.get::<crate::online::TrafficId>(body).map(|id|id.0),
        "ground_tag":world.get::<world::Ground>(e).is_some(),
        "body_type":world.get::<RigidBody>(body).map(|b|format!("{b:?}")),
        "shape":world.get::<Collider>(e).map(|c|format!("{:?}",c.raw.shape_type())),
        "pose":world.get::<GlobalTransform>(e).map(|t|pose_json(&t.compute_transform()))})
}
/// Corroborate full-volume intersections with explicit fallible narrow queries.
/// A query unsupported by the current native backend cannot certify clearance.
fn full_volume_intersections(
    world: &World,
    ctx: &RapierContext<'_>,
    owner: Entity,
    candidate: &Transform,
    shape: &Collider,
) -> Result<Vec<Entity>, String> {
    let candidate_pose = pose(candidate);
    let bounds = shape.raw.compute_aabb(&candidate_pose);
    let bounds = bevy::shape::Aabb3d {
        min: bounds.mins.into(),
        max: bounds.maxs.into(),
    };
    let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| !own(world, owner, e);
    let filter = QueryFilter::default()
        .exclude_rigid_body(owner)
        .exclude_sensors()
        .predicate(&predicate);
    ctx.with_query_pipeline(filter, |pipeline| {
        let mut intersections = vec![];
        for (e, other) in pipeline.intersect_aabb_conservative(bounds) {
            match bevy_rapier3d::parry::query::intersection_test(
                &candidate_pose,
                shape.raw.as_ref(),
                other.position(),
                other.shape(),
            ) {
                Ok(hit) if hit.intersecting => {
                    if intersections.len() >= MAX_NEARBY_COLLIDERS {
                        return Err("full-volume nearby-collider observation bound exceeded".into());
                    }
                    intersections.push(e);
                }
                Ok(_) => {}
                Err(error) => {
                    return Err(format!(
                        "unsupported full-volume native query for {e:?}: {error:?}"
                    ));
                }
            }
        }
        Ok(intersections)
    })
}
fn loaded(world: &mut World) -> bool {
    let mut roots = world.query::<(&WorldAssetRoot, Option<&WorldInstance>)>();
    let Some(server) = world.get_resource::<AssetServer>() else {
        return false;
    };
    let spawner = world.get_resource::<WorldInstanceSpawner>();
    roots.iter(world).all(|(asset, instance)| {
        server.is_loaded_with_dependencies(asset.id())
            && instance.is_some_and(|i| spawner.is_some_and(|s| s.instance_is_ready(**i)))
    })
}
fn visible(world: &mut World, owner: Entity) -> bool {
    let mut query = world.query_filtered::<(Entity, &ViewVisibility), With<Mesh3d>>();
    query.iter(world).any(|(e, v)| {
        if !v.get() {
            return false;
        }
        let mut current = e;
        for _ in 0..24 {
            if current == owner {
                return true;
            }
            let Some(parent) = world.get::<ChildOf>(current) else {
                break;
            };
            current = parent.parent();
        }
        false
    })
}
fn capture_phase(world: &World, owner: Entity, label: &str) -> bool {
    let Some(rider) = world.get::<Rider>(owner) else {
        return false;
    };
    let track = world.resource::<Track>();
    let from_street = (rider.lane - track.street_offset(rider.route, rider.progress)).abs();
    match label {
        "verge-approach" => from_street > track.half_width(rider.progress) + 0.35,
        "paved-reentry" | "bounded-final-progress" => {
            from_street <= track.half_width(rider.progress) - 0.65 && rider.progress > STATION + 22.
        }
        _ => false,
    }
}

// The initial full actual chassis volume includes Ground-tagged geometry.
// No broad Ground exemption, pose search, upward nudge or collider replacement.
fn preflight(
    world: &mut World,
    owner: Entity,
    candidate: Transform,
    wall: Transform,
    actual: &Collider,
) -> Result<Value, (String, Value)> {
    let mut parameters = SystemState::<ReadRapierContext>::new(world);
    let read = parameters
        .get(world)
        .map_err(|e| (format!("preflight context: {e}"), Value::Null))?;
    let ctx = read
        .single()
        .map_err(|_| ("preflight context missing".into(), Value::Null))?;
    let intersections =
        full_volume_intersections(world, &ctx, owner, &candidate, actual).map_err(|e| {
            (
                e,
                json!({"candidate":pose_json(&candidate),"unsupported_query":true}),
            )
        })?;
    let intersection_details = intersections
        .iter()
        .take(8)
        .map(|e| metadata(world, &ctx, *e))
        .collect::<Vec<_>>();
    let obstruction = Collider::ball(0.9);
    let obstruction_overlap = bevy_rapier3d::parry::query::intersection_test(
        &pose(&candidate),
        actual.raw.as_ref(),
        &pose(&wall),
        obstruction.raw.as_ref(),
    );
    let support =
        |e, _: &bevy_rapier3d::rapier::geometry::Collider| world.get::<world::Ground>(e).is_some();
    let mut wheel_support = vec![];
    for z in [-0.78, 0.78] {
        let origin = candidate.translation + candidate.rotation * Vec3::new(0., 0.9, z);
        let hit = ctx.cast_ray_and_get_normal(
            origin,
            -Vec3::Y,
            1.35,
            true,
            QueryFilter::default()
                .exclude_rigid_body(owner)
                .exclude_sensors()
                .predicate(&support),
        );
        wheel_support.push(hit.map(|(e, h)| {
            json!({"collider":metadata(world,&ctx,e),
            "origin":origin.to_array(),"toi":h.time_of_impact,"normal":h.normal.to_array(),
            "accepted_original_vehicle_normal":(candidate.rotation*Vec3::Y).dot(h.normal)>=0.2})
        }));
    }
    let supports = wheel_support.iter().all(|s| {
        s.as_ref()
            .is_some_and(|s| s["accepted_original_vehicle_normal"] == true)
    });
    let bounds = actual
        .raw
        .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
    let track = world.resource::<Track>();
    let old_goal = track.sample_route(0, STATION + 22., OLD_LANE).0.xz();
    let paved_goal = super::rival_escape_goal(track, 0, STATION, LANE, OLD_LANE).xz();
    let route_filter = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
        world.get::<world::Ground>(e).is_none() && !own(world, owner, e)
    };
    let route_filter = QueryFilter::default()
        .exclude_rigid_body(owner)
        .predicate(&route_filter);
    let probe = Collider::ball(1.1);
    // Before committing the one initial state, test the existing world union
    // the exact proposed fixture sphere with the same native narrow phase.
    let planned_route = |goal: Vec2| {
        rr_core::escape::route(
            candidate.translation.xz().to_array(),
            goal.to_array(),
            |a, b| {
                let at =
                    |p: [f32; 2]| Vec3::new(p[0], track.terrain_height(p[0], p[1]) + 0.85, p[1]);
                let from = at(a);
                let delta = at(b) - from;
                let options = ShapeCastOptions {
                    max_time_of_impact: delta.length(),
                    stop_at_penetration: false,
                    ..default()
                };
                ctx.cast_shape(
                    from,
                    Quat::IDENTITY,
                    delta.normalize_or_zero(),
                    probe.raw.as_ref(),
                    options,
                    route_filter,
                )
                .is_none()
                    && matches!(
                        bevy_rapier3d::parry::query::cast_shapes(
                            &bevy_rapier3d::rapier::math::Pose::from_parts(from, Quat::IDENTITY),
                            delta.normalize_or_zero(),
                            probe.raw.as_ref(),
                            &pose(&wall),
                            Vec3::ZERO,
                            obstruction.raw.as_ref(),
                            options
                        ),
                        Ok(None)
                    )
            },
        )
    };
    let old_path = planned_route(old_goal);
    let paved_path = planned_route(paved_goal);
    let route_controls_valid = old_path.is_none() && paved_path.is_some();
    let value = json!({"candidate":pose_json(&candidate),"actual_chassis_local_bounds":[bounds.mins.to_array(),bounds.maxs.to_array()],
        "resident_intersections_max8":intersection_details,"resident_intersection_count":intersections.len(),"planned_obstruction_overlap":format!("{obstruction_overlap:?}"),
        "planned_obstruction_query_supported":obstruction_overlap.is_ok(),"planned_obstruction_intersecting":obstruction_overlap.as_ref().ok().map(|hit|hit.intersecting),
        "wheel_support_original_vehicle_ray_contract":wheel_support,"both_wheels_supported":supports,
        "original_collider_unchanged":true,"source_normal_threshold":0.2,"source_ray_length":1.35,
        "planned_old_goal_path":old_path,"planned_paved_goal_path":paved_path,"route_controls_valid":route_controls_valid,
        "route_preflight_semantics":"actual world query union exact proposed fixture sphere; no authoritative setup writes yet"});
    if !intersections.is_empty() {
        return Err((
            "initial actual chassis intersects resident static/dynamic geometry".into(),
            value,
        ));
    }
    if !matches!(obstruction_overlap, Ok(hit) if !hit.intersecting) {
        return Err((
            "initial proposed obstruction intersects chassis or query unsupported".into(),
            value,
        ));
    }
    if !supports {
        return Err((
            "initial pose lacks both original wheel-ray supports".into(),
            value,
        ));
    }
    if !route_controls_valid {
        return Err(("proposed scene fails old-goal-unreachable/paved-goal-reachable preflight; no actor setup committed".into(), value));
    }
    Ok(value)
}

fn original_flags(world: &World, owner: Entity) -> Value {
    json!({"rigid_body":world.get::<RigidBody>(owner).map(|v|format!("{v:?}")),
        "ccd_enabled":world.get::<Ccd>(owner).map(|v|v.enabled),"sensor":world.get::<Sensor>(owner).is_some(),
        "collider_disabled":world.get::<ColliderDisabled>(owner).is_some(),"rigid_body_disabled":world.get::<RigidBodyDisabled>(owner).is_some()})
}
fn activate_ordinary_race(world: &mut World, s: &mut Trial) -> Result<bool, String> {
    if s.wall.elapsed().as_secs() > 180 {
        return Err("ordinary race activation exceeded180s wall bound".into());
    }
    let owners = world
        .query::<(Entity, &Rider)>()
        .iter(world)
        .filter(|(_, r)| r.id == RIDER && r.roster_slot == RIDER)
        .map(|(e, _)| e)
        .collect::<Vec<_>>();
    if owners.len() != 1 {
        return Err("race activation requires exactly original Diamond4".into());
    }
    let owner = owners[0];
    let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
    let fixed = world.resource::<Time<Fixed>>().elapsed_secs_f64();
    if s.activation_fixed.is_none() {
        let race = world.resource::<Race>();
        if !matches!(race.phase, Phase::Garage | Phase::Countdown) || race.elapsed != 0. {
            return Err("race activation requires original warmed Countdown elapsed0".into());
        }
        s.activation = json!({"requests":1,"reference_elapsed":46.5,"before_tick":tick,"before_fixed_elapsed":fixed,"before_race_elapsed":race.elapsed,"before_flags":original_flags(world,owner),"elapsed_assignment_count":1,"target_setup_written":false});
        s.activation_fixed = Some(fixed);
        s.activation_tick = Some(tick);
        crate::authority::begin_race(world);
        {
            let mut race = world.resource_mut::<Race>();
            race.phase = Phase::Racing;
            race.elapsed = 46.5;
            race.countdown = 0.;
            race.race_in_progress = true;
        }
        world
            .resource_mut::<NextState<crate::runtime::AppScreen>>()
            .set(crate::runtime::AppScreen::Race);
        return Ok(false);
    }
    if world.resource::<Race>().phase != Phase::Racing || world.resource::<Race>().elapsed < 46.5 {
        return Err("ordinary race activation phase/elapsed regressed".into());
    }
    if fixed <= s.activation_fixed.unwrap() || tick <= s.activation_tick.unwrap() {
        return Ok(false);
    }
    if fixed - s.activation_fixed.unwrap() > 2. {
        return Err(
            "ordinary dynamic race activation exceeded2fixed seconds; no chassis override/setup"
                .into(),
        );
    }
    let ecs = world.get::<RigidBody>(owner) == Some(&RigidBody::Dynamic)
        && world.get::<ColliderDisabled>(owner).is_none()
        && world.get::<RigidBodyDisabled>(owner).is_none()
        && world.get::<Sensor>(owner).is_none()
        && world.get::<Ccd>(owner).is_some_and(|v| v.enabled);
    if !ecs {
        return Ok(false);
    }
    let active_contexts = {
        let mut query = world.query::<&RapierConfiguration>();
        let contexts = query.iter(world).collect::<Vec<_>>();
        if contexts.is_empty() || contexts.iter().any(|c| !c.physics_pipeline_active) {
            return Ok(false);
        }
        contexts.len()
    };
    let backend = {
        let mut params = SystemState::<ReadRapierContext>::new(world);
        let read = params
            .get(world)
            .map_err(|e| format!("activation backend {e}"))?;
        let ctx = read.single().map_err(|_| "activation backend absent")?;
        let solid = ctx
            .colliders
            .entity2collider()
            .get(&owner)
            .and_then(|h| ctx.colliders.colliders.get(*h))
            .is_some_and(|c| c.is_enabled() && !c.is_sensor());
        solid
            && ctx
                .rigidbody_set
                .entity2body()
                .get(&owner)
                .and_then(|h| ctx.rigidbody_set.bodies.get(*h))
                .is_some_and(|b| b.is_dynamic() && b.is_enabled() && b.is_ccd_enabled())
    };
    if !backend {
        return Ok(false);
    }
    s.activation["after_tick"] = json!(tick);
    s.activation["after_fixed_elapsed"] = json!(fixed);
    s.activation["after_race_elapsed"] = json!(world.resource::<Race>().elapsed);
    s.activation["after_flags"] = original_flags(world, owner);
    s.activation["backend_dynamic_enabled_ccd"] = json!(true);
    s.activation["active_physics_contexts"] = json!(active_contexts);
    Ok(true)
}

fn setup(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    if s.start.is_some() || s.terminal || s.done {
        world.insert_resource(s);
        return;
    }
    if matches!(
        world.resource::<State<crate::runtime::AppScreen>>().get(),
        crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
    ) || !loaded(world)
    {
        if s.wall.elapsed().as_secs() > 180 {
            s.errors.push("loading readiness exceeded180s".into());
            s.terminal = true;
        }
        world.insert_resource(s);
        return;
    }
    match crate::verification::query_warmup::ready(world) {
        Ok(true) => {}
        Ok(false) => {
            world.insert_resource(s);
            return;
        }
        Err(error) => {
            s.errors
                .push(format!("original Countdown query preparation: {error}"));
            s.terminal = true;
            world.insert_resource(s);
            return;
        }
    }
    match activate_ordinary_race(world, &mut s) {
        Ok(true) => {}
        Ok(false) => {
            world.insert_resource(s);
            return;
        }
        Err(error) => {
            s.errors.push(error);
            s.setup = json!({"setup_written":false,"ordinary_race_activation":s.activation});
            s.terminal = true;
            world.insert_resource(s);
            return;
        }
    }
    let result = (|| -> Result<(), String> {
        if !world.resource::<Track>().is_hills() {
            return Err("Hills required".into());
        }
        if *world.resource::<crate::vehicle::VehiclePhysicsAdapter>()
            != crate::vehicle::VehiclePhysicsAdapter::Dynamic
        {
            return Err("original Dynamic adapter required".into());
        }
        let roster = world
            .query::<(Entity, &Rider)>()
            .iter(world)
            .map(|(e, r)| (r.id, e.to_bits()))
            .collect::<Vec<_>>();
        let owners = world
            .query::<(Entity, &Rider)>()
            .iter(world)
            .filter(|(_, r)| {
                r.id == RIDER && r.roster_slot == RIDER && !r.police && !r.human_controlled()
            })
            .map(|(e, _)| e)
            .collect::<Vec<_>>();
        if owners.len() != 1 || roster.len() != 15 {
            return Err(format!(
                "exact Diamond4 and retained15-racer roster required: {} / {}",
                owners.len(),
                roster.len()
            ));
        }
        let owner = owners[0];
        let expected = &world.resource::<GameContent>().0.riders[RIDER].id;
        let identity = world
            .get::<ContentIdentity>(owner)
            .ok_or("Diamond content identity missing")?;
        if &identity.rider != expected {
            return Err("Diamond stable content identity mismatch".into());
        }
        let stable_id = identity.rider.as_str().to_owned();
        let rider = world.get::<Rider>(owner).ok_or("Diamond missing")?;
        let recovery = world
            .get::<Recovery>(owner)
            .ok_or("Diamond recovery missing")?;
        if rider.health != 100.
            || rider.wasted.is_some()
            || recovery.stage != RecoveryStage::Riding
            || recovery.rescues != 0
        {
            return Err("initial actor must be healthy original mounted rider".into());
        }
        let initial_component_flags = json!({
            "rigid_body":world.get::<RigidBody>(owner).map(|body|format!("{body:?}")),
            "collider_disabled":world.get::<ColliderDisabled>(owner).is_some(),
            "rigid_body_disabled":world.get::<RigidBodyDisabled>(owner).is_some(),
            "sensor":world.get::<Sensor>(owner).is_some(),
            "ccd_enabled":world.get::<Ccd>(owner).map(|ccd|ccd.enabled)
        });
        s.setup = json!({"setup_written":false,"original_component_flags":initial_component_flags,
            "preparation_query_warmup":world.get_resource::<crate::verification::query_warmup::QueryWarmup>()});
        if world.get::<RigidBody>(owner) != Some(&RigidBody::Dynamic)
            || world.get::<ColliderDisabled>(owner).is_some()
            || world.get::<Sensor>(owner).is_some()
            || !world.get::<Ccd>(owner).is_some_and(|ccd| ccd.enabled)
        {
            return Err("original solid dynamic chassis required".into());
        }
        let actual = world
            .get::<Collider>(owner)
            .ok_or("actual chassis collider missing")?
            .clone();
        let original = world
            .get::<crate::vehicle::BikeState>(owner)
            .ok_or("original BikeState missing")?
            .clone();
        let track = world.resource::<Track>();
        let (p, q) = track.sample_route(0, STATION, LANE);
        let candidate = Transform::from_translation(p).with_rotation(q);
        let old = track.sample_route(0, STATION + 22., OLD_LANE).0;
        let obstruction = Transform::from_translation(Vec3::new(
            old.x,
            track.terrain_height(old.x, old.z) + 0.85,
            old.z,
        ));
        let paved = super::rival_escape_goal(track, 0, STATION, LANE, OLD_LANE);
        let support = match preflight(world, owner, candidate, obstruction, &actual) {
            Ok(v) => v,
            Err((e, v)) => {
                s.setup = json!({"setup_written":false,"preflight":v});
                return Err(e);
            }
        };
        s.original_roster = roster;
        s.original_traffic = world
            .query_filtered::<Entity, With<Traffic>>()
            .iter(world)
            .map(Entity::to_bits)
            .collect();
        s.setup = json!({"setup_written":true,"racer_id":RIDER,"roster_slot":RIDER,"name":rr_core::cast::NAMES[RIDER],"stable_rider_id":stable_id,
            "route":0,"station":STATION,"lane":LANE,"old_plan_lane":OLD_LANE,"initial_speed":0.,"initial_race_elapsed":world.resource::<Race>().elapsed,"reference_race_elapsed":46.5,"ordinary_race_activation":s.activation,
            "preflight":support,"old_goal":old.to_array(),"paved_goal":paved.to_array(),"obstruction":pose_json(&obstruction),
            "original_component_flags":initial_component_flags,
            "preparation_query_warmup":world.get_resource::<crate::verification::query_warmup::QueryWarmup>(),
            "obstruction_radius":0.9,"escape_sweep_radius":1.1,"baseline":!world.resource::<crate::biomechanics::Settings>().enabled,
            "actual_body_validation":{"solid_dynamic":true,"original_ccd_enabled":true,"original_actual_collider":true,"original_mass_damping_joints_unwritten":true},
            "original_roster":s.original_roster,"original_traffic":s.original_traffic,
            "authoritative_writes":"ONE initial Diamond state plus initial race lifecycle only; no ongoing pose, speed, health, input or target writes",
            "historical_exact_replay":false,"missing_historical_fields":"contact object, exact recovery state, body velocities, physics/AI memories, surrounding actor states were not recorded"});
        let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
        if let Some(mut r) = world.get_mut::<Rider>(owner) {
            r.route = 0;
            r.progress = STATION;
            r.lane = LANE;
            r.speed = 0.;
            r.motion_velocity = Vec3::ZERO;
            r.motion_angular_velocity = Vec3::ZERO;
            r.ai_pass = default();
            r.ai_drive = default();
            r.ai_escape = default();
            r.ai_held_plan = None;
            r.ai_plan = Some(rr_core::traffic_avoidance::Plan {
                lane: OLD_LANE,
                speed: 0.,
                avoiding: true,
            });
            r.steering = default();
            r.raw_steer = 0.;
            r.side_velocity = 0.;
            r.drive_intent = default();
        }
        if let Some(mut p) = world.get_mut::<Transform>(owner) {
            *p = candidate;
        }
        if let Some(mut v) = world.get_mut::<Velocity>(owner) {
            *v = Velocity::zero();
        }
        if let Some(mut h) = world.get_mut::<crate::runtime::PoseHistory>(owner) {
            h.previous = candidate;
            h.current = candidate;
        }
        let forward = q * Vec3::Z;
        if let Some(mut b) = world.get_mut::<crate::vehicle::BikeState>(owner) {
            *b = crate::vehicle::BikeState {
                position: p,
                yaw: forward.x.atan2(forward.z),
                was_riding: true,
                preset: original.preset,
                ..default()
            };
        }
        let obstacle = world
            .spawn((
                Name::new("Verification old sidewalk-goal obstruction"),
                obstruction,
                RigidBody::Fixed,
                Collider::ball(0.9),
            ))
            .id();
        s.owner = Some(owner);
        s.obstruction = Some(obstacle);
        s.start = Some(tick);
        s.last_position = Some(p);
        s.queue.push("verge-approach".into());
        Ok(())
    })();
    if let Err(e) = result {
        s.errors.push(e);
        s.terminal = true;
    }
    world.insert_resource(s);
}

// Exactly the production default escape filter/radius and terrain-height path;
// these witnesses are never returned to or used to modify the live planner.
fn route_witness(
    world: &World,
    ctx: &RapierContext<'_>,
    owner: Entity,
    start: Vec2,
    goal: Vec2,
) -> Option<Vec<[f32; 2]>> {
    let track = world.resource::<Track>();
    let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
        world.get::<world::Ground>(e).is_none() && !own(world, owner, e)
    };
    let filter = QueryFilter::default()
        .exclude_rigid_body(owner)
        .predicate(&predicate);
    rr_core::escape::route(start.to_array(), goal.to_array(), |a, b| {
        let at = |a: [f32; 2]| Vec3::new(a[0], track.terrain_height(a[0], a[1]) + 0.85, a[1]);
        let from = at(a);
        let delta = at(b) - from;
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
    })
}
fn observe(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    if s.start.is_none() || s.terminal || s.done {
        world.insert_resource(s);
        return;
    }
    let outcome = (|| -> Result<(), String> {
        let owner = s.owner.ok_or("target missing")?;
        let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
        if s.last_tick.is_some_and(|last| tick != last + 1) {
            s.gaps += 1;
        }
        s.last_tick = Some(tick);
        s.observed_ticks += 1;
        let elapsed = tick.saturating_sub(s.start.ok_or("start missing")?);
        let mut parameters = SystemState::<ReadRapierContext>::new(world);
        let read = parameters
            .get(world)
            .map_err(|e| format!("live context: {e}"))?;
        let ctx = read.single().map_err(|_| "live context missing")?;
        let rider = world
            .get::<Rider>(owner)
            .ok_or("original target no longer exists")?;
        let recovery = world.get::<Recovery>(owner).ok_or("recovery missing")?;
        let physical = world
            .get::<Transform>(owner)
            .ok_or("physical pose missing")?;
        let velocity = world
            .get::<Velocity>(owner)
            .ok_or("physical velocity missing")?;
        let shape = world
            .get::<Collider>(owner)
            .ok_or("original actual collider missing")?;
        let bike = world
            .get::<crate::vehicle::BikeState>(owner)
            .ok_or("original BikeState missing")?;
        let track = world.resource::<Track>();
        let body = ctx
            .rigidbody_set
            .entity2body()
            .get(&owner)
            .and_then(|h| ctx.rigidbody_set.bodies.get(*h))
            .ok_or("actual backend rigid body missing")?;
        s.body_present_ticks += 1;
        let backend = body.translation();
        s.finite &= physical.translation.is_finite()
            && physical.rotation.is_finite()
            && velocity.linear.is_finite()
            && velocity.angular.is_finite()
            && backend.is_finite()
            && body.linvel().is_finite()
            && body.angvel().is_finite()
            && body.rotation().is_finite()
            && rider.progress.is_finite()
            && rider.lane.is_finite()
            && rider.speed.is_finite();
        s.healthy_riding &= rider.health == 100.
            && rider.wasted.is_none()
            && recovery.stage == RecoveryStage::Riding
            && recovery.rescues == 0
            && world.get::<ColliderDisabled>(owner).is_none()
            && world.get::<RigidBody>(owner) == Some(&RigidBody::Dynamic);
        s.roster_retained &= s.original_roster.iter().all(|(id, bits)| {
            world
                .get::<Rider>(Entity::from_bits(*bits))
                .is_some_and(|r| r.id == *id)
        }) && s
            .original_traffic
            .iter()
            .all(|bits| world.get::<Traffic>(Entity::from_bits(*bits)).is_some());
        if let Some(last) = s.last_position {
            s.physical_distance += backend.distance(last);
        }
        s.last_position = Some(backend);
        s.grounded_ticks += u64::from(bike.grounded.iter().all(|v| *v));
        let overlaps = full_volume_intersections(world, &ctx, owner, physical, shape)?;
        // No Ground tag blanket exemption. Actual support is classified from
        // upward solver manifolds using the unchanged accepted support normal.
        let supported = |e: Entity| {
            if world.get::<world::Ground>(e).is_none() {
                return false;
            }
            let Some(pair) = ctx.contact_pair(owner, e) else {
                return false;
            };
            let mut normals = pair
                .manifolds()
                .filter(|m| m.num_points() > 0)
                .map(|m| {
                    m.normal()
                        * if pair.collider1() == Some(owner) {
                            -1.
                        } else {
                            1.
                        }
                })
                .peekable();
            normals.peek().is_some()
                && normals
                    .all(|n| n.y >= rr_core::crash_thresholds::Policy::ACCEPTED.support_normal_y)
        };
        let foreign_overlap = overlaps
            .iter()
            .copied()
            .filter(|e| !supported(*e))
            .collect::<Vec<_>>();
        s.overlap_ticks += u64::from(!foreign_overlap.is_empty());
        let mut foreign_contacts = vec![];
        for pair in ctx.contact_pairs_with(owner) {
            if !pair.has_any_active_contact() {
                continue;
            }
            let other = if pair.collider1() == Some(owner) {
                pair.collider2()
            } else {
                pair.collider1()
            };
            if let Some(other) = other.filter(|e| !own(world, owner, *e)) {
                if supported(other) {
                    s.support_contact_ticks += 1;
                } else {
                    if foreign_contacts.len() >= MAX_NEARBY_COLLIDERS {
                        return Err("active foreign contact observation bound exceeded".into());
                    }
                    foreign_contacts.push(other);
                }
            }
        }
        s.nonsupport_contact_ticks += u64::from(!foreign_contacts.is_empty());
        if (!foreign_contacts.is_empty() || !foreign_overlap.is_empty()) && s.foreign.len() < 32 {
            s.foreign.push(json!({"tick":tick,"pose":pose_json(physical),"overlaps":foreign_overlap.iter().map(|e|metadata(world,&ctx,*e)).collect::<Vec<_>>(),
                "nonsupport_contacts":foreign_contacts.iter().map(|e|metadata(world,&ctx,*e)).collect::<Vec<_>>() }));
        }
        if !s.routes_checked {
            let old = track.sample_route(0, STATION + 22., OLD_LANE).0.xz();
            let paved = super::rival_escape_goal(track, 0, STATION, LANE, OLD_LANE).xz();
            let start = track.sample_route(0, STATION, LANE).0.xz();
            let old_path = route_witness(world, &ctx, owner, start, old);
            let paved_path = route_witness(world, &ctx, owner, start, paved);
            s.old_unreachable = old_path.is_none();
            s.paved_reachable = paved_path.is_some();
            s.routes_checked = true;
            s.setup["actual_backend_route_witness"] = json!({"tick":tick,"old_goal_path":old_path,"paved_goal_path":paved_path,
                "production_radius":1.1,"observer_only_not_fed_to_planner":true});
            // Preserve unreachable positive controls rather than moving goals.
            if !s.old_unreachable || !s.paved_reachable {
                return Err(
                    "actual old-goal negative/paved-goal positive route controls failed".into(),
                );
            }
        }
        if rider.ai_escape.active() {
            s.escape_seen = true;
            if s.escape_goals.len() < 24 && elapsed.is_multiple_of(30) {
                s.escape_goals.push(json!({"tick":tick,"actual_goal":rider.ai_escape.current_goal(),"heading":rider.ai_escape.heading,"reverse":rider.ai_escape.reverse}));
            }
        }
        let inside = (rider.lane - track.street_offset(rider.route, rider.progress)).abs()
            <= track.half_width(rider.progress) - 0.65;
        if inside
            && rider.progress > STATION + 22.
            && body.linvel().length() > 5.
            && bike.grounded.iter().any(|v| *v)
        {
            if s.reentry_tick.is_none() {
                s.reentry_tick = Some(tick);
                s.queue.push("paved-reentry".into());
            }
            s.paved_ticks += 1;
        } else {
            s.paved_ticks = 0;
        }
        if elapsed.is_multiple_of(15) || elapsed <= 3 || elapsed >= TICKS {
            if s.rows.len() >= MAX_SAMPLES {
                return Err("fixed sample observation bound exceeded".into());
            }
            s.rows.push(json!({"tick":tick,"since_setup":elapsed,"racer_id":rider.id,"roster_slot":rider.roster_slot,
                "progress":rider.progress,"lane":rider.lane,"speed":rider.speed,"health":rider.health,"wasted":format!("{:?}",rider.wasted),
                "recovery":format!("{:?}",recovery.stage),"rescues":recovery.rescues,"ecs_pose":pose_json(physical),
                "backend_position":backend.to_array(),"backend_velocity":body.linvel().to_array(),"backend_rotation":body.rotation().to_array(),
                "backend_angular_velocity":body.angvel().to_array(),"grounded":bike.grounded,"suspension":bike.suspension,
                "drive_intent":format!("{:?}",rider.drive_intent),"plan":rider.ai_plan.map(|p|json!({"lane":p.lane,"speed":p.speed,"avoiding":p.avoiding})),
                "escape_active":rider.ai_escape.active(),"actual_escape_goal":rider.ai_escape.current_goal(),"inside_paved_corridor":inside,
                "overlap_count":foreign_overlap.len(),"nonsupport_contacts":foreign_contacts.len(),"physical_distance":s.physical_distance}));
        }
        if !s.finite
            || !s.healthy_riding
            || !s.roster_retained
            || s.overlap_ticks > 0
            || s.nonsupport_contact_ticks > 0
        {
            return Err(
                "live finite/healthy/original actor retention/contact invariant failed".into(),
            );
        }
        if elapsed >= TICKS {
            if s.paved_ticks < SUSTAINED_TICKS
                || s.physical_distance < 40.
                || rider.progress < STATION + 60.
            {
                s.errors.push(
                    "bounded physical paved progress or sustained support not attained".into(),
                );
            }
            s.queue.push("bounded-final-progress".into());
            s.terminal = true;
        }
        Ok(())
    })();
    if let Err(e) = outcome {
        s.errors.push(e);
        s.terminal = true;
    }
    world.insert_resource(s);
}

fn camera(
    s: Res<Trial>,
    fixed: Res<Time<Fixed>>,
    riders: Query<(&Transform, Option<&crate::runtime::PoseHistory>), With<Rider>>,
    mut cameras: Query<&mut Transform, (With<ChaseCamera>, Without<Rider>)>,
) {
    let Some(owner) = s.owner else { return };
    let Ok((physical, history)) = riders.get(owner) else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };
    let displayed = crate::runtime::interpolated(physical, history, fixed.overstep_fraction());
    let center = displayed.translation + Vec3::Y * 1.;
    *camera = Transform::from_translation(center + displayed.rotation * Vec3::new(12., 9., -17.))
        .looking_at(center + displayed.rotation * Vec3::Z * 5., Vec3::Y);
}
fn captured(
    event: On<ScreenshotCaptured>,
    mut s: ResMut<Trial>,
    clock: Res<crate::runtime::SimulationClock>,
) {
    if s.pending.as_ref().is_some_and(|p| p.0 == event.entity) {
        let size = event.image.texture_descriptor.size;
        s.acknowledgment = Some((clock.ticks, size.width, size.height));
    }
}
fn capture_and_finish(world: &mut World) {
    let Some(mut s) = world.remove_resource::<Trial>() else {
        return;
    };
    if s.done {
        world.insert_resource(s);
        return;
    }
    if s.wall.elapsed().as_secs() > 300 {
        s.errors
            .push("outer native verification bound300s exceeded".into());
        s.terminal = true;
        s.queue.clear();
        s.pending = None;
    }
    if let Some(owner) = s.owner {
        let ready = loaded(world) && visible(world, owner);
        if let Some((_, label, path, request_tick, width, height, start)) = s.pending.clone() {
            s.pending_ready &= ready && capture_phase(world, owner, &label);
            if let Some((ack, w, h)) = s.acknowledgment
                && std::fs::metadata(&path).is_ok_and(|m| m.len() > 0)
            {
                let valid = s.pending_ready && w == width && h == height && w > 0 && h > 0;
                if !valid {
                    s.errors
                        .push(format!("{label} capture lost readiness/dimensions"));
                }
                s.captures.push(json!({"label":label,"file":path,"request_tick":request_tick,"ack_tick":ack,"width":w,"height":h,"ready_through_ack":s.pending_ready,"valid":valid}));
                s.pending = None;
                s.acknowledgment = None;
            } else if start.elapsed().as_secs() > 15 {
                s.errors
                    .push(format!("{label} capture acknowledgement timed out"));
                s.pending = None;
                s.queue.clear();
                s.terminal = true;
            }
        }
        if s.pending.is_none() && !s.queue.is_empty() && ready {
            let label = s.queue.remove(0);
            let window = world
                .query_filtered::<(Entity, &Window), With<PrimaryWindow>>()
                .iter(world)
                .take(3)
                .map(|(e, w)| (e, w.physical_width(), w.physical_height()))
                .collect::<Vec<_>>();
            let cameras = world
                .query_filtered::<(Entity, &Camera, &GlobalTransform), With<ChaseCamera>>()
                .iter(world)
                .take(3)
                .map(|(e, c, t)| (e, c.is_active, t.compute_transform()))
                .collect::<Vec<_>>();
            if window.len() != 1
                || cameras.len() != 1
                || !cameras[0].1
                || window[0].1 == 0
                || window[0].2 == 0
            {
                s.errors
                    .push("unique active primary game window/camera required".into());
                s.terminal = true;
                s.queue.clear();
            } else {
                let target = world
                    .get::<bevy::camera::RenderTarget>(cameras[0].0)
                    .cloned()
                    .unwrap_or_default();
                let expected = bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(
                    window[0].0,
                ));
                if target.normalize(Some(window[0].0)) != expected.normalize(Some(window[0].0)) {
                    s.errors
                        .push("chase camera does not target captured primary window".into());
                    s.terminal = true;
                    s.queue.clear();
                } else {
                    let tick = world.resource::<crate::runtime::SimulationClock>().ticks;
                    let path = PathBuf::from(format!("screenshots/verge-{label}.png"));
                    let entity = world
                        .spawn(Screenshot::window(window[0].0))
                        .observe(save_to_disk(path.clone()))
                        .observe(captured)
                        .id();
                    let phase_matches = capture_phase(world, owner, &label);
                    s.captures.push(json!({"capture_request":label,"tick":tick,"target":owner.to_bits(),"final_propagated_camera":pose_json(&cameras[0].2),
                        "requested_phase_matches":phase_matches,
                        "rider_pose":world.get::<Transform>(owner).map(pose_json),"global_loaded_ready":ready,"target_visible":true,"window":window[0].0.to_bits()}));
                    s.pending = Some((
                        entity,
                        label,
                        path,
                        tick,
                        window[0].1,
                        window[0].2,
                        Instant::now(),
                    ));
                    s.acknowledgment = None;
                    s.pending_ready = phase_matches;
                }
            }
        }
    }
    if s.terminal && s.pending.is_none() && s.queue.is_empty() {
        finish(world, &mut s);
    }
    world.insert_resource(s);
}
fn finish(world: &mut World, s: &mut Trial) {
    let captures_valid = ["verge-approach", "paved-reentry", "bounded-final-progress"]
        .into_iter()
        .all(|label| {
            s.captures
                .iter()
                .any(|v| v["label"] == label && v["valid"] == true)
        });
    let passed = s.errors.is_empty()
        && s.start.is_some()
        && s.routes_checked
        && s.old_unreachable
        && s.paved_reachable
        && s.finite
        && s.healthy_riding
        && s.roster_retained
        && s.overlap_ticks == 0
        && s.nonsupport_contact_ticks == 0
        && s.observed_ticks >= TICKS
        && s.gaps == 0
        && s.body_present_ticks == s.observed_ticks
        && s.paved_ticks >= SUSTAINED_TICKS
        && s.physical_distance >= 40.
        && captures_valid;
    let report = json!({"requirement":"HILLS-VERGE-ESCAPE-01","fixture":"verge-escape","passed":passed,"setup":s.setup,"ordinary_race_activation":s.activation,"errors":s.errors,
        "observed_fixed_ticks":s.observed_ticks,"required_bound_ticks":TICKS,"gaps":s.gaps,"body_present_ticks":s.body_present_ticks,
        "old_goal_unreachable":s.old_unreachable,"paved_goal_reachable":s.paved_reachable,"physical_distance":s.physical_distance,
        "paved_sustained_ticks":s.paved_ticks,"required_sustained_ticks":SUSTAINED_TICKS,"reentry_tick":s.reentry_tick,
        "escape_actually_seen":s.escape_seen,"actual_escape_goals":s.escape_goals,
        "foreign_overlap_ticks":s.overlap_ticks,"nonsupport_contact_ticks":s.nonsupport_contact_ticks,"support_contact_observations":s.support_contact_ticks,
        "two_wheel_grounded_ticks":s.grounded_ticks,"finite":s.finite,"healthy_riding":s.healthy_riding,"original_actors_retained":s.roster_retained,
        "foreign_details_max32":s.foreign,"samples":s.rows,"captures":s.captures,"capture_requirements_met":captures_valid,
        "synthetic_initial_state":true,"historical_exact_replay":false,"ongoing_authoritative_writes":false,
        "limits":"Current complete native Hills world and roster retained. One healthy mounted Diamond initial-state reconstruction from recorded station/lane and old zero plan, plus explicit old-goal obstruction. Historical contact/recovery state was unrecorded. Ordinary AI may find paved progress without invoking escape; escape_seen is an observation, never synthesized. No full-course balance, human acceptance or performance claim."});
    match serde_json::to_vec_pretty(&report)
        .map_err(|e| e.to_string())
        .and_then(|v| std::fs::write("screenshots/verge-escape.json", v).map_err(|e| e.to_string()))
    {
        Ok(()) => {}
        Err(e) => {
            eprintln!("verge receipt write failed: {e}");
            world.write_message(AppExit::error());
            s.done = true;
            return;
        }
    }
    println!("Verge native acceptance completed: passed={passed}");
    world.write_message(if passed {
        AppExit::Success
    } else {
        AppExit::error()
    });
    s.done = true;
}
