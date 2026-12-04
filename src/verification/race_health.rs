//! Opt-in native acceptance. Initial condition exhaustion / real river
//! gravity entry only. Production outcome, frontend and retry own all results.
use crate::{
    game::{Phase, Race, Rider},
    recovery::{OwnedBody, Recovery, RecoveryStage},
    sound::{AudioCue, Cue},
    vehicle::{BikeState, VehiclePhysicsAdapter},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rr_core::race::{RaceHealth, WasteCause};

#[derive(Resource)]
struct Trial {
    cause: WasteCause,
    renders: u32,
    owner: Option<Entity>,
    start: Option<u64>,
    initial: Option<serde_json::Value>,
    terminal_tick: Option<u64>,
    terminal_actors: Vec<Entity>,
    max_parts: usize,
    expected_parts: usize,
    splashes: Vec<Vec3>,
    fall_before_contact: bool,
    descending_airborne_ticks: u32,
    above_before_contact: bool,
    finite: bool,
    wasted_text_seen: bool,
    results_seen: bool,
    retry_press: Option<u32>,
    retry_release: bool,
    reset_seen: bool,
    captures: Vec<serde_json::Value>,
    capture_entities: Vec<Entity>,
    captured_entities: Vec<Entity>,
    capture_acknowledgements: Vec<serde_json::Value>,
    capture_wait_renders: u32,
    post_retry_clean_checks: u32,
    final_retry_clean: bool,
    samples: Vec<serde_json::Value>,
    error: Option<String>,
    done: bool,
}
pub(crate) fn install(app: &mut App) {
    super::query_warmup::install(app);
    let cause = match std::env::var("ROADDASH_NATIVE_ACCEPTANCE").as_deref() {
        Ok("health-bike") => WasteCause::Bike,
        Ok("health-rider") => WasteCause::Rider,
        Ok("health-river") => WasteCause::River,
        _ => panic!("expected health-bike, health-rider or health-river"),
    };
    app.insert_resource(Trial {
        cause,
        renders: 0,
        owner: None,
        start: None,
        initial: None,
        terminal_tick: None,
        terminal_actors: vec![],
        max_parts: 0,
        expected_parts: 0,
        splashes: vec![],
        fall_before_contact: false,
        descending_airborne_ticks: 0,
        above_before_contact: false,
        finite: true,
        wasted_text_seen: false,
        results_seen: false,
        retry_press: None,
        retry_release: false,
        reset_seen: false,
        captures: vec![],
        capture_entities: vec![],
        captured_entities: vec![],
        capture_acknowledgements: vec![],
        capture_wait_renders: 0,
        post_retry_clean_checks: 0,
        final_retry_clean: false,
        samples: vec![],
        error: None,
        done: false,
    })
    .add_systems(FixedPostUpdate, observe)
    .add_systems(Update, review.after(crate::ui::update_ui));
}
fn captured(
    capture: On<bevy::render::view::screenshot::ScreenshotCaptured>,
    mut state: ResMut<Trial>,
    clock: Res<crate::runtime::SimulationClock>,
) {
    if !state.capture_entities.contains(&capture.entity)
        || state.captured_entities.contains(&capture.entity)
    {
        return;
    }
    let size = capture.image.texture_descriptor.size;
    if size.width == 0 || size.height == 0 {
        state.error = Some("empty captured screenshot".into());
        return;
    }
    state.captured_entities.push(capture.entity);
    state.capture_acknowledgements.push(serde_json::json!({"entity":capture.entity.to_bits(),"tick":clock.ticks,"width":size.width,"height":size.height}));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe(
    mut s: ResMut<Trial>,
    clock: Res<crate::runtime::SimulationClock>,
    race: Res<Race>,
    river: Option<Res<crate::world_gen::hills::river::RiverSurface>>,
    riders: Query<(&Rider, &Recovery, &Transform, &Velocity, Option<&BikeState>)>,
    owned: Query<(Entity, &OwnedBody, &Transform, &Velocity)>,
    mut cues: MessageReader<AudioCue>,
) {
    if s.done || s.start.is_none() {
        cues.clear();
        return;
    }
    for cue in cues.read() {
        if matches!(cue.kind, Cue::RiverSplash) {
            if s.splashes.len() < 8 {
                s.splashes.push(cue.position);
            } else {
                s.error = Some("unbounded duplicate splash".into());
            }
        }
    }
    let Some(owner) = s.owner else {
        return;
    };
    let Ok((r, rec, p, v, bike)) = riders.get(owner) else {
        s.error = Some("player entity missing".into());
        return;
    };
    s.finite &= p.translation.is_finite()
        && p.rotation.is_finite()
        && v.linear.is_finite()
        && v.angular.is_finite();
    s.max_parts = s.max_parts.max(rec.parts.len());
    let contact = river
        .as_deref()
        .and_then(|water| water.contact(p.translation));
    if s.terminal_tick.is_none() && r.wasted.is_none() && s.cause == WasteCause::River {
        s.above_before_contact |= contact.is_none();
        let descending = contact.is_none()
            && v.linear.y < 0.
            && bike.is_some_and(|b| b.grounded.iter().all(|g| !*g));
        s.fall_before_contact |= descending;
        s.descending_airborne_ticks += u32::from(descending);
    }
    if let Some(cause) = r.wasted {
        if cause != s.cause {
            s.error = Some(format!("unexpected production outcome {cause:?}"));
        }
        if s.terminal_tick.is_none() {
            s.terminal_tick = Some(clock.ticks);
        }
    }
    for (entity, body, p, v) in &owned {
        if body.owner == owner {
            s.finite &= p.translation.is_finite()
                && p.rotation.is_finite()
                && v.linear.is_finite()
                && v.angular.is_finite();
            if !s.terminal_actors.contains(&entity) && s.terminal_actors.len() < 64 {
                s.terminal_actors.push(entity);
            }
        }
    }
    if s.samples.len() < 256 {
        s.samples.push(serde_json::json!({"tick":clock.ticks,
        "phase":format!("{:?}",race.phase),"condition":[r.race_health.bike,r.race_health.rider],
        "wasted":r.wasted.map(|v|format!("{v:?}")),"position":p.translation.to_array(),
        "velocity":v.linear.to_array(),"actual_water_contact":contact.map(|p|p.to_array()),
        "grounded":bike.map(|b|b.grounded),"stage":format!("{:?}",rec.stage),
        "parts":rec.parts.len(),"wreck":rec.wreck.map(|e|e.to_bits())}));
    }
}
fn snapshot(world: &mut World, s: &mut Trial, label: &str) {
    let entity = world
        .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
        .observe(bevy::render::view::screenshot::save_to_disk(format!(
            "race-health-{label}.png"
        )))
        .observe(captured)
        .id();
    s.capture_entities.push(entity);
    s.captures.push(
        serde_json::json!({"label":label,"entity":entity.to_bits(),"render":s.renders,
        "tick":world.resource::<crate::runtime::SimulationClock>().ticks}),
    );
}
fn retry_key(world: &mut World, pressed: bool) {
    let mut state = bevy::ecs::system::SystemState::<Commands>::new(world);
    super::retry_key(
        &mut state
            .get_mut(world)
            .expect("native keyboard commands must be available"),
        pressed,
    );
    state.apply(world);
}
fn review(world: &mut World) {
    let mut s = world.remove_resource::<Trial>().unwrap();
    if s.done {
        world.insert_resource(s);
        return;
    }
    if world
        .get_resource::<State<crate::runtime::AppScreen>>()
        .is_some_and(|v| {
            matches!(
                v.get(),
                crate::runtime::AppScreen::Boot | crate::runtime::AppScreen::Loading
            )
        })
    {
        world.insert_resource(s);
        return;
    }
    s.renders += 1;
    if s.renders > 2400 {
        s.error = Some("native outcome/retry render watchdog".into());
    }
    if s.error.is_some() {
        finish(world, &mut s);
        world.insert_resource(s);
        return;
    }
    if s.start.is_none() {
        if s.renders < 30 {
            world.insert_resource(s);
            return;
        }
        match super::query_warmup::ready(world) {
            Ok(true) => {}
            Ok(false) => {
                world.insert_resource(s);
                return;
            }
            Err(error) => {
                s.error = Some(error);
                finish(world, &mut s);
                world.insert_resource(s);
                return;
            }
        }
        let setup = initialize(world, &mut s);
        if let Err(error) = setup {
            s.error = Some(error);
            finish(world, &mut s);
        }
        world.insert_resource(s);
        return;
    }
    let owner = s.owner.unwrap();
    s.wasted_text_seen |= world
        .query::<&Text>()
        .iter(world)
        .any(|t| t.0.contains("WASTED"));
    let results = world.resource::<crate::frontend::Frontend>().flow.page
        == rr_core::frontend::Page::Results
        && *world.resource::<State<crate::runtime::AppScreen>>().get()
            == crate::runtime::AppScreen::Results;
    s.results_seen |= results;
    if s.terminal_tick.is_some() && s.captures.len() == 1 {
        snapshot(world, &mut s, "wasted");
    }
    if results && s.captures.len() == 2 {
        snapshot(world, &mut s, "results");
    }
    if results && s.captures.len() == 3 && s.retry_press.is_none() {
        // Leave the real Results page visible for30render frames. Record this
        // screenshot request separately; do not force any frontend/result state.
        let requested = s.captures[2]["render"].as_u64().unwrap() as u32;
        if s.renders - requested >= 30 {
            retry_key(world, true);
            s.retry_press = Some(s.renders);
        }
    }
    if let Some(pressed) = s.retry_press {
        if s.renders > pressed && !s.retry_release {
            retry_key(world, false);
            s.retry_release = true;
        }
        let clean = retry_clean(world, owner, &s.terminal_actors);
        if s.reset_seen {
            s.post_retry_clean_checks += 1;
            if !clean {
                s.error = Some("post-retry clean state regressed during observation window".into());
            }
        }
        if clean && !s.reset_seen {
            s.reset_seen = true;
            snapshot(world, &mut s, "retry");
        }
        if s.reset_seen {
            let requested = s.captures.last().unwrap()["render"].as_u64().unwrap() as u32;
            if s.renders - requested >= 30 {
                s.capture_wait_renders += 1;
                let captures_done = s.capture_entities.len() == 4 && s.captured_entities.len() == 4;
                if captures_done || s.capture_wait_renders >= 120 || s.error.is_some() {
                    if !captures_done && s.error.is_none() {
                        s.error = Some(
                            "four screenshots did not complete within bounded render wait".into(),
                        );
                    }
                    finish(world, &mut s);
                }
            }
        }
    }
    world.insert_resource(s);
}

fn retry_clean(world: &mut World, owner: Entity, terminal_actors: &[Entity]) -> bool {
    let Some(r) = world.get::<Rider>(owner) else {
        return false;
    };
    let Some(rec) = world.get::<Recovery>(owner) else {
        return false;
    };
    let race = world.resource::<Race>();
    let clean = r.race_health.bike == 100.
        && r.race_health.rider == 100.
        && r.wasted.is_none()
        && race.player_wasted.is_none()
        && rec.stage == RecoveryStage::Riding
        && rec.parts.is_empty()
        && rec.torso.is_none()
        && rec.wreck.is_none()
        && rec.runner.is_none()
        && world.get::<ColliderDisabled>(owner).is_none()
        && world.get::<RigidBodyDisabled>(owner).is_none()
        && matches!(race.phase, Phase::Countdown | Phase::Racing)
        && *world.resource::<State<crate::runtime::AppScreen>>().get()
            == crate::runtime::AppScreen::Race;
    let owned_clear = world
        .query::<&OwnedBody>()
        .iter(world)
        .all(|body| body.owner != owner);
    clean
        && owned_clear
        && terminal_actors
            .iter()
            .all(|entity| world.get_entity(*entity).is_err())
}

fn initialize(world: &mut World, s: &mut Trial) -> Result<(), String> {
    if !world.resource::<crate::track::Track>().is_hills() {
        return Err("requires real Hills world".into());
    }
    if *world.resource::<VehiclePhysicsAdapter>() != VehiclePhysicsAdapter::Dynamic {
        return Err("requires actual Dynamic adapter".into());
    }
    let owner = world
        .query::<(Entity, &Rider)>()
        .iter(world)
        .find(|(_, r)| r.id == 0)
        .map(|(e, _)| e)
        .ok_or("native player missing")?;
    if world.get::<BikeState>(owner).is_none() {
        return Err("Dynamic chassis not ready".into());
    }
    let mut pose = *world.get::<Transform>(owner).ok_or("player pose missing")?;
    let mut waterline = None;
    if s.cause == WasteCause::River {
        let (water, q) = {
            let track = world.resource::<crate::track::Track>();
            let (deck, q) = crate::world_gen::hills::bridge::deck_sample(
                track,
                crate::world_gen::hills::bridge::CENTER,
                0.,
            );
            let probe = deck.with_y(track.terrain_height(deck.x, deck.z));
            let river = world
                .get_resource::<crate::world_gen::hills::river::RiverSurface>()
                .ok_or("actual RiverSurface missing")?;
            (
                river
                    .contact(probe)
                    .ok_or("single authored river candidate outside real footprint")?,
                q,
            )
        };
        let shape = world
            .get::<Collider>(owner)
            .ok_or("Dynamic collider missing")?
            .clone();
        let bounds = shape
            .raw
            .compute_aabb(&bevy_rapier3d::rapier::math::Pose::IDENTITY);
        // A geometry-derived above-surface start; never underwater. No new plane,
        // gravity/CCD/force settings, collision exclusion, or falling impulse.
        let height = bounds.maxs.y + (bounds.maxs.y - bounds.mins.y);
        let forward = q * Vec3::Z;
        pose = Transform::from_translation(water + Vec3::Y * height)
            .with_rotation(Quat::from_rotation_y(forward.x.atan2(forward.z)));
        if world
            .resource::<crate::world_gen::hills::river::RiverSurface>()
            .contact(pose.translation)
            .is_some()
        {
            return Err("initial river pose must be above the real surface".into());
        }
        let mut read = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
        let param = read
            .get(world)
            .map_err(|error| format!("river physics parameters unavailable: {error}"))?;
        let ctx = param.single().map_err(|_| "physics context missing")?;
        if let Some((other, hit)) = ctx.cast_shape(
            pose.translation,
            pose.rotation,
            water - pose.translation,
            shape.raw.as_ref(),
            bevy_rapier3d::parry::query::ShapeCastOptions {
                max_time_of_impact: 1.,
                stop_at_penetration: true,
                ..default()
            },
            QueryFilter::default()
                .exclude_sensors()
                .exclude_rigid_body(owner),
        ) {
            return Err(format!(
                "single river gravity-entry corridor obstructed by {other:?}: {hit:?}"
            ));
        }
        waterline = Some(water);
    }
    *world.get_mut::<Transform>(owner).unwrap() = pose;
    *world.get_mut::<Velocity>(owner).unwrap() = Velocity::zero();
    if let Some(mut force) = world.get_mut::<ExternalForce>(owner) {
        *force = default();
    }
    *world.get_mut::<Recovery>(owner).unwrap() = default();
    let initial_health = {
        let mut r = world.get_mut::<Rider>(owner).unwrap();
        r.race_health = RaceHealth::default();
        match s.cause {
            WasteCause::Bike => r.race_health.damage(100., 0.),
            WasteCause::Rider => r.race_health.damage(0., 100.),
            WasteCause::River => {}
            _ => unreachable!(),
        };
        r.speed = 0.;
        r.motion_velocity = Vec3::ZERO;
        r.motion_angular_velocity = Vec3::ZERO;
        r.drive_intent = default();
        r.steering = default();
        r.immunity = 0.;
        if s.cause == WasteCause::River {
            r.progress = crate::world_gen::hills::bridge::CENTER;
            r.route = 0;
            r.lane = 0.;
        }
        [r.race_health.bike, r.race_health.rider]
    };
    let expected = match s.cause {
        WasteCause::Bike => [0., 100.],
        WasteCause::Rider => [100., 0.],
        _ => [100., 100.],
    };
    if initial_health != expected {
        return Err("independent condition boundary violated".into());
    }
    *world.get_mut::<BikeState>(owner).unwrap() = BikeState {
        position: pose.translation,
        yaw: (pose.rotation * Vec3::Z)
            .x
            .atan2((pose.rotation * Vec3::Z).z),
        was_riding: true,
        ..default()
    };
    if let Some(mut history) = world.get_mut::<crate::runtime::PoseHistory>(owner) {
        history.previous = pose;
        history.current = pose;
    }
    world.resource_mut::<crate::controls::Controls>().buffer = default();
    world.resource_mut::<Race>().phase = Phase::Racing;
    world.resource_mut::<Race>().elapsed = 0.;
    world
        .resource_mut::<NextState<crate::runtime::AppScreen>>()
        .set(crate::runtime::AppScreen::Race);
    crate::authority::begin_race(world);
    s.expected_parts = if world.resource::<crate::biomechanics::Settings>().enabled {
        16
    } else {
        11
    };
    s.owner = Some(owner);
    s.start = Some(world.resource::<crate::runtime::SimulationClock>().ticks);
    s.initial = Some(
        serde_json::json!({"label":"synthetic one-time initial condition; production outcome thereafter",
        "health":initial_health,"position":pose.translation.to_array(),"velocity":[0.,0.,0.],
        "real_waterline":waterline.map(|p|p.to_array()),"rig_enabled":world.resource::<crate::biomechanics::Settings>().enabled}),
    );
    snapshot(world, s, "initial");
    Ok(())
}
fn finish(world: &mut World, s: &mut Trial) {
    s.done = true;
    s.final_retry_clean = s
        .owner
        .is_some_and(|owner| retry_clean(world, owner, &s.terminal_actors));
    let captures_done = s.capture_entities.len() == 4 && s.captured_entities.len() == 4;
    let water_valid = if s.cause == WasteCause::River {
        s.splashes.len() == 1
            && s.fall_before_contact
            && s.descending_airborne_ticks >= 3
            && s.above_before_contact
            && world
                .get_resource::<crate::world_gen::hills::river::RiverSurface>()
                .is_some_and(|river| river.contact(s.splashes[0]) == Some(s.splashes[0]))
    } else {
        s.splashes.is_empty()
    };
    let pass = s.error.is_none()
        && s.finite
        && water_valid
        && s.retry_release
        && s.reset_seen
        && s.final_retry_clean
        && s.post_retry_clean_checks > 0
        && captures_done
        && s.results_seen
        && s.wasted_text_seen
        && s.terminal_tick.is_some()
        && s.max_parts == s.expected_parts
        && !s.terminal_actors.is_empty();
    let report = serde_json::json!({"case":format!("{:?}",s.cause),"passed":pass,
        "error":s.error,"initial":s.initial,"finite":s.finite,"terminal_tick":s.terminal_tick,
        "expected_rig_parts":s.expected_parts,"max_actual_rig_parts":s.max_parts,
        "terminal_actor_ids":s.terminal_actors.iter().map(|e|e.to_bits()).collect::<Vec<_>>(),
        "splash_positions":s.splashes.iter().map(|p|p.to_array()).collect::<Vec<_>>(),
        "above_before_contact":s.above_before_contact,"natural_descent_before_contact":s.fall_before_contact,
        "descending_airborne_fixed_ticks":s.descending_airborne_ticks,
        "wasted_text_seen":s.wasted_text_seen,"normal_results_seen":s.results_seen,
        "real_keyboard_retry_render":s.retry_press,"retry_release":s.retry_release,
        "reset100_100_and_cleanup":s.reset_seen,"post_retry_clean_checks":s.post_retry_clean_checks,
        "final_retry_clean":s.final_retry_clean,"captures":s.captures,
        "screenshot_acknowledgements":s.capture_acknowledgements,"capture_wait_render_frames":s.capture_wait_renders,"samples":s.samples,
        "preparation_query_warmup":world.get_resource::<super::query_warmup::QueryWarmup>()});
    std::fs::write(
        "race-health-native.json",
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    world.write_message(if pass {
        AppExit::Success
    } else {
        AppExit::error()
    });
}
