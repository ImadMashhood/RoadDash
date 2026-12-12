//! Optional virtual-game input experiment, NOT the original E-only protocol.
//! One declared2.5m reverse profile; original full40s outcomes remain decisive.
use super::*;
const REVERSE_METRES: f32 = 2.5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Waiting,
    Reverse,
    WStop,
    Off,
    Done,
    Failed,
}
#[derive(Resource)]
pub(super) struct Study {
    owner: Entity,
    target: Entity,
    stage: Stage,
    origin: Option<Vec3>,
    axis: Vec3,
    press_tick: Option<u64>,
    last_tick: Option<u64>,
    s: bool,
    w: bool,
    transition_records: Vec<Value>,
    force_observations: Vec<Value>,
    transition_overflow: usize,
    remount_tick: Option<u64>,
    fault: Option<String>,
}
pub(super) fn arm(world: &mut World, owner: Entity, target: Entity) {
    if std::env::var("ROADDASH_ANIMAL_YIELD_STUDY").as_deref() == Ok("1")
        && !world.contains_resource::<Study>()
    {
        world.insert_resource(Study {
            owner,
            target,
            stage: Stage::Waiting,
            origin: None,
            axis: Vec3::ZERO,
            press_tick: None,
            last_tick: None,
            s: false,
            w: false,
            transition_records: vec![],
            force_observations: vec![],
            transition_overflow: 0,
            remount_tick: None,
            fault: None,
        });
    }
}
fn row(s: &mut Study, value: Value) {
    if value["phase"].is_string() {
        if s.force_observations.len() >= 96 {
            s.force_observations.remove(0);
        }
        s.force_observations.push(value);
    } else if s.transition_records.len() < 8 {
        s.transition_records.push(value);
    } else {
        s.transition_overflow += 1;
        s.fault = Some("input study transition evidence overflow".into());
    }
}
fn owner_contact_after(events: &[Value], foreign: &[Value], owner: Entity, remount: u64) -> bool {
    events.iter().chain(foreign.iter()).any(|e| {
        e["tick"].as_u64().is_some_and(|tick| tick >= remount)
            && [&e["root1"], &e["root2"]]
                .iter()
                .any(|root| root.as_u64() == Some(owner.to_bits()))
    })
}
fn new_foreign_after(foreign: &[Value], pressed: u64) -> bool {
    foreign
        .iter()
        .any(|e| e["tick"].as_u64().is_some_and(|tick| tick > pressed))
}

fn keys(world: &mut World, s: &mut Study, brake: bool, throttle: bool) {
    if s.s != brake {
        emit_key_code(world, KeyCode::KeyS, brake);
        s.s = brake;
    }
    if s.w != throttle {
        emit_key_code(world, KeyCode::KeyW, throttle);
        s.w = throttle;
    }
}
pub(super) fn release(world: &mut World) {
    if let Some(mut s) = world.remove_resource::<Study>() {
        keys(world, &mut s, false, false);
        world.insert_resource(s);
    }
}
fn backend_pose(world: &mut World, owner: Entity) -> Result<Transform, String> {
    let mut state = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = state
        .get(world)
        .map_err(|e| format!("input study context {e}"))?;
    let ctx = read.single().map_err(|_| "input study context missing")?;
    let h = ctx
        .rigidbody_set
        .entity2body()
        .get(&owner)
        .ok_or("input study original body generation missing")?;
    let body = ctx
        .rigidbody_set
        .bodies
        .get(*h)
        .ok_or("input study backend body missing")?;
    if !body.is_dynamic()
        || !body.is_enabled()
        || !body.is_ccd_enabled()
        || !body.translation().is_finite()
    {
        return Err("input study backend Dynamic/enabled/CCD premise lost".into());
    }
    Ok(Transform::from_translation(body.translation()).with_rotation(*body.rotation()))
}
fn step(world: &mut World, trial: &Trial, s: &mut Study) -> Result<(), String> {
    let tick = world.resource::<SimulationClock>().ticks;
    if trial.owner != Some(s.owner) || trial.target != Some(s.target) {
        return Err("input study original identity changed".into());
    }
    if tick - trial.start.ok_or("input study original start missing")? >= MAX_TICKS {
        return Err("input study original40s deadline".into());
    }
    if let Some(error) = &s.fault {
        return Err(error.clone());
    }
    if !trial.rider_recovered {
        return Ok(());
    }
    let rec = world
        .get::<Recovery>(s.owner)
        .ok_or("input study Recovery missing")?;
    let rider = world
        .get::<Rider>(s.owner)
        .ok_or("input study Rider missing")?;
    if rec.stage != RecoveryStage::Riding
        || rec.rescues != 0
        || rider.wasted.is_some()
        || rider.finished.is_some()
        || world.resource::<Race>().phase != Phase::Racing
    {
        return Err("input study ordinary healthy remount lost".into());
    }
    let remount = *s.remount_tick.get_or_insert(tick);
    if owner_contact_after(&trial.events, &trial.foreign, s.owner, remount) {
        return Err("input study owner post-remount collision".into());
    }
    if world.get::<RigidBody>(s.owner) != Some(&RigidBody::Dynamic)
        || world.get::<ColliderDisabled>(s.owner).is_some()
        || world.get::<RigidBodyDisabled>(s.owner).is_some()
        || !world.get::<Ccd>(s.owner).is_some_and(|c| c.enabled)
    {
        return Err("input study original ECS Dynamic/enabled/CCD premise lost".into());
    }
    let budget = near_input_budget(world)?;
    let backend_pose = backend_pose(world, s.owner)?;
    let position = backend_pose.translation;
    let backend = actual_backend_forward_speed(world, s.owner)?;
    let ecs = current_ecs_forward_speed(world, s.owner)?;
    let pose = *world
        .get::<Transform>(s.owner)
        .ok_or("input study authoritative pose missing")?;
    let velocity = world
        .get::<Velocity>(s.owner)
        .ok_or("input study velocity missing")?
        .linear;
    if !pose.translation.is_finite() || !pose.rotation.is_finite() || !velocity.is_finite() {
        return Err("input study nonfinite state".into());
    }
    let bike = world
        .get::<BikeState>(s.owner)
        .ok_or("input study BikeState missing")?;
    let actual_off = !bike.intent.throttle && !bike.intent.brake;
    let dt = world.resource::<Time<Fixed>>().delta_secs();
    if s.stage != Stage::Waiting && !bike.grounded.iter().all(|x| *x) {
        return Err("input study lost actual both-wheel support".into());
    }
    if s.stage == Stage::Waiting {
        if !bike.was_riding || !bike.grounded.iter().all(|x| *x) {
            return Ok(());
        }
        if !release_near_brake(backend.abs(), backend.abs(), dt)?
            || !release_near_brake(ecs.abs(), ecs.abs(), dt)?
        {
            return Ok(());
        }
        s.axis = -(backend_pose.rotation * Vec3::Z)
            .with_y(0.)
            .normalize_or_zero();
        if s.axis == Vec3::ZERO || !s.axis.is_finite() {
            return Err("input study reverse axis invalid".into());
        }
        s.origin = Some(position);
        s.press_tick = Some(tick);
        keys(world, s, true, false);
        s.stage = Stage::Reverse;
        row(
            s,
            json!({"tick":tick,"edge":"S pressed","profile_reverse_m":REVERSE_METRES,
            "initial_backend_position":position.to_array(),"axis":s.axis.to_array(),"actual_next_frame_fixed_budget":budget,
            "actual_remount_observed_tick":remount,"prior_foreign_failures_retained":trial.foreign.iter().filter(|e|e["tick"].as_u64().is_some_and(|t|t<=tick)).count(),
            "continuing_diagnostic_does_not_clear_prior_overall_failures":true}),
        );
    }
    let displacement = (position - s.origin.ok_or("input study origin missing")?).dot(s.axis);
    if s.press_tick
        .is_some_and(|pressed| new_foreign_after(&trial.foreign, pressed))
    {
        return Err("input study new post-press foreign collision".into());
    }
    if s.stage == Stage::Reverse && displacement >= REVERSE_METRES {
        keys(world, s, false, true);
        s.stage = Stage::WStop;
        row(
            s,
            json!({"tick":tick,"edge":"S released/W pressed","actual_reverse_displacement_m":displacement,
            "backend_signed_speed":backend,"ecs_signed_speed":ecs,"authority_writes":false}),
        );
    } else if s.stage == Stage::WStop
        && (backend >= 0. || ecs >= 0. || release_near_brake(backend.abs(), ecs.abs(), dt)?)
    {
        keys(world, s, false, false);
        s.stage = Stage::Off;
        row(
            s,
            json!({"tick":tick,"edge":"W released/both OFF","actual_reverse_displacement_m":displacement,
            "backend_signed_speed":backend,"ecs_signed_speed":ecs}),
        );
        // A forward zero-crossing inside the existing near-zero band is
        // observed, not hidden. Outside that band is an explicit failed study.
        if [backend, ecs]
            .into_iter()
            .any(|v| v > 0. && rr_core::reverse::acceleration(v, false, true, 1., dt).is_none())
        {
            return Err("input study W stop overshot existing near-zero speed band".into());
        }
    } else if s.stage == Stage::Off
        && actual_off
        && rr_core::reverse::acceleration(velocity.length(), false, true, 1., dt).is_some()
    {
        s.stage = Stage::Done;
        row(
            s,
            json!({"tick":tick,"actual_stop_with_inputs_OFF":true,"actual_total_speed":velocity.length(),
            "actual_reverse_displacement_m":displacement,"goal":"measure natural NPC occupancy/restoration; no admission write"}),
        );
    }
    s.last_tick = Some(tick);
    Ok(())
}
pub(super) fn update(world: &mut World, trial: &mut Trial) {
    let Some(mut s) = world.remove_resource::<Study>() else {
        return;
    };
    let tick = world.resource::<SimulationClock>().ticks;
    if !matches!(s.stage, Stage::Done | Stage::Failed)
        && s.last_tick != Some(tick)
        && let Err(error) = step(world, trial, &mut s)
    {
        keys(world, &mut s, false, false);
        s.stage = Stage::Failed;
        row(
            &mut s,
            json!({"tick":tick,"error":error,"owned_keys_released":true}),
        );
        trial.errors.push(error);
    }
    world.insert_resource(s);
}
/// Read-only actual policy evidence after ordinary input/cleanup, before forces.
pub(super) fn pre_force(world: &mut World) {
    let Some(s) = world.get_resource::<Study>() else {
        return;
    };
    if !matches!(s.stage, Stage::Reverse | Stage::WStop | Stage::Off) {
        return;
    }
    let (owner, stage) = (s.owner, s.stage);
    let Some(r) = world.get::<Rider>(owner) else {
        return;
    };
    let Some(t) = world.get::<Transform>(owner) else {
        return;
    };
    let Some(v) = world.get::<Velocity>(owner) else {
        return;
    };
    let input = r.drive_intent;
    let ordinary = world.resource::<Race>().phase == Phase::Racing
        && r.wasted.is_none()
        && r.finished.is_none()
        && world
            .get::<Recovery>(owner)
            .is_some_and(|r| r.stage == RecoveryStage::Riding)
        && world.get::<BikeState>(owner).is_some_and(|b| b.was_riding);
    let signed = v
        .linear
        .dot((t.rotation * Vec3::Z).with_y(0.).normalize_or_zero());
    let tick = world.resource::<SimulationClock>().ticks;
    let dt = world.resource::<Time<Fixed>>().delta_secs();
    let reverse = rr_core::reverse::acceleration(
        signed,
        input.throttle,
        input.brake,
        input.brake_strength(),
        dt,
    );
    let expected = ordinary
        && !input.nitro
        && input.steer == 0.
        && match stage {
            Stage::Reverse => input.brake && !input.throttle && reverse.is_some(),
            Stage::WStop => input.throttle && !input.brake && reverse.is_none(),
            Stage::Off => !input.throttle && !input.brake,
            _ => true,
        };
    let mut s = world.resource_mut::<Study>();
    row(
        &mut s,
        json!({"tick":tick,"phase":"afterCleanup beforevehicle::forces",
        "stage":format!("{stage:?}"),"actual_signed_speed":signed,"actual_drive_intent":format!("{input:?}"),
        "actual_reverse_policy_for_actual_input":reverse,"actual_force_branch_eligible":ordinary,"actual_expected_edge_consumed":expected}),
    );
    if !expected {
        s.fault = Some("input study actual pre-force intent/reverse mismatch".into());
    }
}
pub(super) fn report(world: &World) -> Option<Value> {
    world.get_resource::<Study>().map(|s|json!({
    "protocol":"extra-real-input-cow-yield-diagnostic/v1","original_E_only_16_case_protocol":false,"stage":format!("{:?}",s.stage),"completed":s.stage==Stage::Done,
    "declared_reverse_m":REVERSE_METRES,"transition_records":s.transition_records,"force_observations":s.force_observations,
    "transition_overflow_count":s.transition_overflow,"remount_observed_tick":s.remount_tick,"owned_keys_requested_OFF":!s.s&&!s.w,
    "last_actual_drive_intent":world.get::<Rider>(s.owner).map(|r|format!("{:?}",r.drive_intent)),
    "future_safety_certificate":false,"authority_writes":false,"original40s_and_foreign_criteria_unchanged":true}))
}

pub(super) fn completed_or_disabled(world: &World) -> bool {
    world
        .get_resource::<Study>()
        .is_none_or(|s| s.stage == Stage::Done)
}
#[cfg(test)]
mod tests;
