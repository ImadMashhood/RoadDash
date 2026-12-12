//! RFU-HILLS-06 opt-in bounded observations; never changes actors or controls.
//! Capture matching requires the separate camera request/ack receipt. A root
//! projection or an identity trace alone does not prove displayed pixels.
use crate::{
    game::{Phase, Race, Rider, Traffic},
    online::TrafficId,
    runtime::SimulationClock,
    world::Ground,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use serde_json::json;
use std::{collections::BTreeMap, fs::OpenOptions, io::Write};
const IDS: [u32; 6] = [38, 39, 40, 41, 42, 43];
const MAX_TICKS: u64 = 3600;
const CADENCE: u64 = 6;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    PlayerArrival,
    FixedOpeningV2,
}
impl Mode {
    fn parse(raw: Option<&str>) -> Result<Self, &'static str> {
        match raw {
            None => Ok(Self::PlayerArrival),
            Some("fixed-opening-v2") => Ok(Self::FixedOpeningV2),
            _ => Err("unknown traffic-arrival mode"),
        }
    }
    fn targets(self) -> [f32; 2] {
        match self {
            Self::PlayerArrival => [400., 550.],
            Self::FixedOpeningV2 => [20., 30.],
        }
    }
}
fn renders_primary(
    camera: &Camera,
    target: Option<&bevy::camera::RenderTarget>,
    primary: Entity,
) -> bool {
    let target = target.cloned().unwrap_or_default();
    camera.is_active
        && target.normalize(Some(primary))
            == bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(primary))
                .normalize(Some(primary))
}
fn apply_camera_frame(
    camera: &Camera,
    target: Option<&bevy::camera::RenderTarget>,
    primary: Entity,
    pose: &mut Transform,
    desired: Transform,
) {
    if renders_primary(camera, target, primary) {
        *pose = desired;
    }
}
fn observational_camera(world: &World, entity: Entity, primary: Entity) -> bool {
    world.get::<ChildOf>(entity).is_none()
        && world.get::<RigidBody>(entity).is_none()
        && world.get::<Collider>(entity).is_none()
        && world.get::<Camera>(entity).is_some_and(|camera| {
            renders_primary(
                camera,
                world.get::<bevy::camera::RenderTarget>(entity),
                primary,
            )
        })
}
fn opening_camera_pose(track: &crate::track::Track) -> Transform {
    // Actual road-centre samples, never a lateral building/facade offset.
    let camera = track.street_sample(0, 500. - 32., 0.).0 + Vec3::Y * 12.;
    let aim = track.street_sample(0, 500. + 60., 0.).0;
    Transform::from_translation(camera).looking_at(aim, Vec3::Y)
}
#[allow(clippy::type_complexity)]
fn fixed_opening_camera(
    state: Res<Observer>,
    track: Res<crate::track::Track>,
    windows: Query<(Entity, &Window), With<bevy::window::PrimaryWindow>>,
    mut cameras: Query<
        (&mut Transform, &Camera, Option<&bevy::camera::RenderTarget>),
        (
            With<crate::game::ChaseCamera>,
            Without<ChildOf>,
            Without<RigidBody>,
            Without<Collider>,
        ),
    >,
) {
    if state.mode != Mode::FixedOpeningV2 {
        return;
    }
    let Ok((primary, window)) = windows.single() else {
        return;
    };
    if window.physical_width() == 0 || window.physical_height() == 0 {
        return;
    }
    if let Ok((mut pose, camera, target)) = cameras.single_mut() {
        apply_camera_frame(
            camera,
            target,
            primary,
            &mut pose,
            opening_camera_pose(&track),
        );
    }
}
#[derive(Clone, Copy)]
struct Previous {
    entity: Entity,
    tick: u64,
    position: Vec3,
    station: f32,
}
struct PendingCapture {
    entity: Entity,
    request_frame: u64,
    request_tick: u64,
    dimensions: (u32, u32),
    wall: std::time::Instant,
    ready_through_ack: bool,
}
#[derive(Clone, Copy)]
struct WaitStart {
    frame: u64,
    tick: u64,
    station: f32,
    race_elapsed: f32,
}
struct CaptureState {
    pending: Option<PendingCapture>,
    requested: [bool; 2],
    first_crossing: [Option<WaitStart>; 2],
    frame: u64,
    prefix: std::path::PathBuf,
}
#[derive(Resource)]
struct Observer {
    mode: Mode,
    output: std::fs::File,
    first: Option<u64>,
    previous: BTreeMap<u32, Previous>,
    markers: [bool; 2],
    done: bool,
    previous_elapsed: Option<f32>,
    captures: CaptureState,
}
fn cohort<'a>(
    rows: impl Iterator<Item = (Entity, &'a TrafficId, &'a Traffic)>,
) -> Result<BTreeMap<u32, Entity>, String> {
    let mut all = BTreeMap::new();
    for (entity, id, _) in rows {
        if all.insert(id.0, entity).is_some() {
            return Err(format!("duplicate TrafficId{}", id.0));
        }
    }
    if all.len() != 44 || all.keys().copied().ne(0..44) {
        return Err("actual original44 fleet identities missing or changed".into());
    }
    Ok(all.into_iter().filter(|(id, _)| IDS.contains(id)).collect())
}
fn measured_velocity(displacement: Vec3, fixed_dt: f32) -> Result<Vec3, &'static str> {
    if !fixed_dt.is_finite() || fixed_dt <= 0. {
        return Err("fixed_dt_not_finite_positive");
    }
    if !displacement.is_finite() {
        return Err("nonfinite_displacement");
    }
    let velocity = displacement / fixed_dt;
    if velocity.is_finite() {
        Ok(velocity)
    } else {
        Err("nonfinite_derived_velocity")
    }
}
fn raw_dt(fixed_dt: f32) -> serde_json::Value {
    json!({"seconds_if_finite":fixed_dt.is_finite().then_some(fixed_dt),"raw_bits":fixed_dt.to_bits(),
        "raw_debug":format!("{fixed_dt:?}"),"finite_positive":fixed_dt.is_finite() && fixed_dt>0.})
}
pub(crate) fn install(app: &mut App) {
    let mode_text = std::env::var("ROADDASH_TRAFFIC_ARRIVAL_MODE").ok();
    let mode = Mode::parse(mode_text.as_deref()).expect("valid arrival mode");
    // Existing unteleported real-player throttle survey; no new setup path.
    assert!(std::env::args().any(|arg| arg == "--racer-ai-survey"));
    assert_eq!(
        std::env::var("ROADDASH_AI_SURVEY_HOLD_W").as_deref(),
        Ok("1")
    );
    assert_eq!(std::env::var("ROADDASH_TRACK").as_deref(), Ok("hills"));
    assert!(std::env::var_os("ROADDASH_AI_SURVEY_SEGMENT").is_none());
    assert!(std::env::var_os("ROADDASH_AI_AUTHORITY_TICKS").is_none());
    let path = std::env::var_os("ROADDASH_TRAFFIC_ARRIVAL_OUT")
        .expect("explicit fresh arrival trace output path");
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("fresh arrival trace");
    let mut header = json!({"kind":"header","requirement":"RFU-HILLS-06","ids":IDS,"maximum_racing_ticks":MAX_TICKS,"cadence_fixed_ticks":CADENCE,
        "actor_writes":false,"controls":"existing unteleported real-player HOLD_W survey","limits":"bounded sparse observation only; no literal new distance/contact/human/performance gate; separate camera readiness+PNG review required"});
    if mode == Mode::FixedOpeningV2 {
        header["schema_version"] = json!(2);
        header["mode"] = json!("fixed-opening-v2");
        header["scope"] =
            json!("fixed-camera opening cohort observation; NOT player-arrival replay");
        header["view_station_m"] = json!(500.);
        header["target_race_seconds"] = json!([20., 30.]);
    }
    writeln!(output, "{}", header).unwrap();
    app.insert_resource(Observer {
        mode,
        output,
        first: None,
        previous: BTreeMap::new(),
        markers: [false; 2],
        done: false,
        previous_elapsed: None,
        captures: CaptureState {
            pending: None,
            requested: [false; 2],
            first_crossing: [None; 2],
            frame: 0,
            prefix: std::path::PathBuf::from(path).with_extension(""),
        },
    })
    .add_systems(FixedPostUpdate, observe)
    .add_systems(Last, capture_frame);
    if mode == Mode::FixedOpeningV2 {
        app.add_systems(
            PostUpdate,
            fixed_opening_camera
                .after(crate::game::camera)
                .before(crate::game::camera_occlusion)
                .before(crate::world_gen::hills::atmosphere::reset)
                .before(crate::world_gen::hills::wildlife::animate)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe(
    mut state: ResMut<Observer>,
    race: Res<Race>,
    clock: Res<SimulationClock>,
    fixed: Res<Time<Fixed>>,
    players: Query<(Entity, &Rider, &Transform, &crate::recovery::Recovery)>,
    cars: Query<(
        Entity,
        &TrafficId,
        &Traffic,
        &Transform,
        &Collider,
        Option<&ColliderDisabled>,
        Option<&RigidBodyDisabled>,
    )>,
    read: ReadRapierContext,
    ground: Query<(), With<Ground>>,
) {
    if state.done || race.phase != Phase::Racing {
        return;
    }
    if state.previous_elapsed.is_some_and(|old| race.elapsed < old) {
        writeln!(state.output,"{}",json!({"kind":"observation_error","tick":clock.ticks,"error":"race elapsed rolled back during once-only observation"})).unwrap();
        state.output.flush().unwrap();
        state.done = true;
        return;
    }
    state.previous_elapsed = Some(race.elapsed);
    let first = *state.first.get_or_insert(clock.ticks);
    let age = clock.ticks.saturating_sub(first);
    if age >= MAX_TICKS {
        writeln!(state.output,"{}",json!({"kind":"bounded_end","tick":clock.ticks,"race_elapsed":race.elapsed,"observed_racing_tick_span":age,"not_acceptance":true})).unwrap();
        state.output.flush().unwrap();
        state.done = true;
        return;
    }
    let selected = match cohort(cars.iter().map(|(e, id, c, _, _, _, _)| (e, id, c))) {
        Ok(c) => c,
        Err(error) => {
            writeln!(
                state.output,
                "{}",
                json!({"kind":"observation_error","tick":clock.ticks,"error":error})
            )
            .unwrap();
            state.output.flush().unwrap();
            state.done = true;
            return;
        }
    };
    let player = players.iter().find(|(_, r, _, _)| r.id == 0);
    let mut crossed = Vec::new();
    if let Some((_, r, _, _)) = player {
        for (i, station) in [400., 550.].into_iter().enumerate() {
            if !state.markers[i] && r.progress >= station {
                state.markers[i] = true;
                crossed.push(station);
            }
        }
    }
    let record = age.is_multiple_of(CADENCE) || !crossed.is_empty();
    let Ok(ctx) = read.single() else {
        writeln!(state.output,"{}",json!({"kind":"observation_error","tick":clock.ticks,"error":"actual backend context unavailable"})).unwrap();
        state.output.flush().unwrap();
        state.done = true;
        return;
    };
    let fixed_dt = fixed.delta_secs();
    let mut rows = Vec::new();
    for (id, entity) in selected {
        let (_, _, car, pose, shape, disabled, rb_disabled) = cars.get(entity).unwrap();
        let previous = state.previous.insert(
            id,
            Previous {
                entity,
                tick: clock.ticks,
                position: pose.translation,
                station: car.progress,
            },
        );
        if !record {
            continue;
        }
        let delta =
            previous.filter(|p| p.entity == entity && p.tick.checked_add(1) == Some(clock.ticks));
        let measured = delta.map(|p| {
            if !(car.progress - p.station).is_finite() {
                Err("nonfinite_station_delta")
            } else {
                measured_velocity(pose.translation - p.position, fixed_dt)
            }
        });
        let motion = match (delta, measured) {
            (Some(p), Some(Ok(velocity))) => {
                json!({"known":true,"from_tick":p.tick,"from_station":p.station,
                "station_delta":car.progress-p.station,"translation_delta":(pose.translation-p.position).to_array(),
                "fixed_dt":raw_dt(fixed_dt),"actual_velocity":velocity.to_array()})
            }
            (_, Some(Err(reason))) => {
                json!({"known":false,"reason":reason,"fixed_dt":raw_dt(fixed_dt)})
            }
            _ => {
                json!({"known":false,"reason":"no_adjacent_same_owner_sample","fixed_dt":raw_dt(fixed_dt)})
            }
        };
        let motion_finite =
            fixed_dt.is_finite() && fixed_dt > 0. && measured.is_none_or(|v| v.is_ok());
        let actual = ctx
            .colliders
            .entity2collider()
            .get(&entity)
            .and_then(|h| ctx.colliders.colliders.get(*h));
        let mut support = Vec::new();
        // Same stock one-cuboid physical bottom / rolling-datum contract as
        // existing774sample authoring census. No compound-AABB corner fiction.
        let stock = shape
            .raw
            .as_compound()
            .filter(|c| c.shapes().len() == 1)
            .and_then(|c| {
                let (part_pose, part) = &c.shapes()[0];
                part.as_cuboid().map(|part| (part_pose, part.half_extents))
            });
        if let Some((part_pose, half)) = stock {
            for x in [-half.x, 0., half.x] {
                for z in [-half.z, 0., half.z] {
                    let bottom =
                        pose.transform_point(part_pose.transform_point(Vec3::new(x, -half.y, z)));
                    let datum = pose.transform_point(
                        part_pose
                            .transform_point(Vec3::new(x, -half.y, z))
                            .with_y(0.),
                    );
                    let predicate =
                        |e, _: &bevy_rapier3d::rapier::geometry::Collider| ground.contains(e);
                    let hit = ctx.cast_ray(
                        datum + Vec3::Y * 2.,
                        Vec3::NEG_Y,
                        4.,
                        true,
                        QueryFilter::only_fixed().predicate(&predicate),
                    );
                    support.push(json!({"datum":datum.to_array(),"physical_bottom":bottom.to_array(),"hit":hit.map(|(e,t)|json!({"entity":e.to_bits(),"ground_y":datum.y+2.-t,"datum_minus_ground":t-2.,"physical_bottom_minus_ground":bottom.y-(datum.y+2.-t)}))}));
                }
            }
        }
        let contacts:Vec<_>=ctx.contact_pairs_with(entity).filter(|p|p.has_any_active_contact()).map(|pair|{
            let other=if pair.collider1()==Some(entity){pair.collider2()}else{pair.collider1()};
            json!({"other":other.map(Entity::to_bits),"ground":other.is_some_and(|e|ground.contains(e))})
        }).take(65).collect();
        let backend=actual.map(|c|json!({"position":c.translation().to_array(),"rotation":c.rotation().to_array(),"enabled":c.is_enabled(),"shape_type":format!("{:?}",c.shape().shape_type())}));
        rows.push(json!({"id":id,"entity":entity.to_bits(),"route":car.route,"station":car.progress,"lane":car.lane,"signed_controller_speed":car.speed,
            "position":pose.translation.to_array(),"rotation":pose.rotation.to_array(),"collider_disabled":disabled.is_some(),"rigid_body_disabled":rb_disabled.is_some(),
            "finite":pose.translation.is_finite()&&pose.rotation.is_finite()&&car.progress.is_finite()&&car.speed.is_finite()&&motion_finite,
            "adjacent_fixed_motion":motion,
            "backend":backend,"rolling_support_supported_shape":stock.is_some(),"rolling_support":support,"active_pairs":contacts,"active_pairs_maybe_truncated":contacts.len()>64}));
    }
    if record {
        writeln!(state.output,"{}",json!({"kind":"sample","tick":clock.ticks,"fixed_elapsed":fixed.elapsed_secs_f64(),"fixed_dt":raw_dt(fixed_dt),"race_elapsed":race.elapsed,"arrival_markers":crossed,
            "player":player.map(|(e,r,p,recovery)|json!({"entity":e.to_bits(),"id":r.id,"route":r.route,"station":r.progress,"speed":r.speed,"health":r.health,"position":p.translation.to_array(),"recovery":format!("{:?}",recovery.stage)})),"cohort":rows})).unwrap();
        state.output.flush().unwrap();
    }
}
// Last follows propagated render camera/global transforms. The request records
// THIS frame's roots/camera; acknowledgement records only later readback facts.
fn capture_frame(world: &mut World) {
    use bevy::{
        camera::RenderTarget,
        render::view::screenshot::{Screenshot, save_to_disk},
        window::PrimaryWindow,
    };
    let Some(mut state) = world.remove_resource::<Observer>() else {
        return;
    };
    state.captures.frame += 1;
    let frame = state.captures.frame;
    let tick = world.resource::<SimulationClock>().ticks;
    let (ready, readiness) = super::hills_encounters::arrival_capture_readiness(world);
    if let Some(pending) = state.captures.pending.as_mut() {
        pending.ready_through_ack &= ready;
        if pending.wall.elapsed().as_secs() > 20 {
            writeln!(state.output,"{}",json!({"kind":"capture_error","error":"single-inflight readback timeout; no retry","request_frame":pending.request_frame,"request_tick":pending.request_tick,"frame":frame,"tick":tick})).unwrap();
            state.captures.pending = None;
            state.done = true;
        }
    }
    let player=world.query::<(Entity,&Rider,&Transform)>().iter(world).find(|(_,r,_)|r.id==0)
        .map(|(e,r,p)|(e,r.progress,json!({"entity":e.to_bits(),"station":r.progress,"route":r.route,"position":p.translation.to_array(),"health":r.health})));
    let race_elapsed = world.resource::<Race>().elapsed;
    if state.mode == Mode::FixedOpeningV2
        && world.resource::<Race>().phase == Phase::Racing
        && player.is_none()
    {
        writeln!(state.output,"{}",json!({"kind":"capture_error","error":"fixed opening observation lacks actual player0; do not invent player arrival","frame":frame,"tick":tick})).unwrap();
        state.output.flush().unwrap();
        state.done = true;
        world.insert_resource(state);
        return;
    }
    let trigger_value = match state.mode {
        Mode::PlayerArrival => player.as_ref().map(|p| p.1),
        Mode::FixedOpeningV2 => {
            (world.resource::<Race>().phase == Phase::Racing).then_some(race_elapsed)
        }
    };
    if let Some(trigger_value) = trigger_value {
        for (index, threshold) in state.mode.targets().into_iter().enumerate() {
            if state.captures.first_crossing[index].is_none() && trigger_value >= threshold {
                state.captures.first_crossing[index] = Some(WaitStart {
                    frame,
                    tick,
                    station: player.as_ref().map_or(0., |p| p.1),
                    race_elapsed,
                });
                let mut wait_row = json!({"kind":"capture_wait_started","threshold_station":threshold,"first_eligible_actual_station":player.as_ref().map(|p|p.1),
                    "first_eligible_frame":frame,"first_eligible_tick":tick,"first_eligible_race_elapsed":race_elapsed,
                    "readiness":readiness,"other_capture_in_flight":state.captures.pending.is_some(),
                    "limits":"threshold trigger only, eventual image is labeled by its actual request station"});
                if state.mode == Mode::FixedOpeningV2 {
                    let object = wait_row.as_object_mut().unwrap();
                    object.remove("threshold_station");
                    object.insert("target_race_seconds".into(), json!(threshold));
                    object.insert("mode".into(), json!("fixed-opening-v2"));
                    object.insert("view_station_m".into(), json!(500.));
                }
                writeln!(state.output, "{}", wait_row).unwrap();
            }
        }
    }
    let request = trigger_value.and_then(|value| {
        state
            .mode
            .targets()
            .into_iter()
            .enumerate()
            .find(|(i, target)| !state.captures.requested[*i] && value >= *target)
    });
    if !state.done
        && state.captures.pending.is_none()
        && ready
        && let Some((index, station)) = request
    {
        let windows = world
            .query_filtered::<(Entity, &Window), With<PrimaryWindow>>()
            .iter(world)
            .map(|(e, w)| (e, w.physical_width(), w.physical_height()))
            .collect::<Vec<_>>();
        let cameras=world.query_filtered::<(Entity,&Camera,&GlobalTransform,Option<&RenderTarget>),With<crate::game::ChaseCamera>>().iter(world).map(|(e,c,p,t)|(e,c.is_active,*p,t.cloned().unwrap_or_default())).collect::<Vec<_>>();
        let correct_target = windows.len() == 1
            && cameras.len() == 1
            && cameras[0].1
            && windows[0].1 > 0
            && windows[0].2 > 0
            && cameras[0].3.normalize(Some(windows[0].0))
                == RenderTarget::Window(bevy::window::WindowRef::Entity(windows[0].0))
                    .normalize(Some(windows[0].0));
        if !correct_target {
            writeln!(state.output,"{}",json!({"kind":"capture_error","error":"unique active chase camera / primary window target invalid","frame":frame,"tick":tick})).unwrap();
            state.done = true;
        } else {
            let (camera_entity, _, camera_pose, _) = cameras[0];
            let mut cohort=world.query::<(Entity,&TrafficId,&Traffic,&Transform,&GlobalTransform)>().iter(world)
                .filter(|(_,id,_,_,_)|IDS.contains(&id.0)).map(|(e,id,c,p,g)|{
                    let projection=world.get::<Camera>(camera_entity).and_then(|camera|camera.world_to_ndc(&camera_pose,g.translation()));
                    json!({"id":id.0,"entity":e.to_bits(),"route":c.route,"station":c.progress,"signed_controller_speed":c.speed,
                        "authoritative_root_position":p.translation.to_array(),"propagated_root_position":g.translation().to_array(),
                        "collider_present":world.get::<Collider>(e).is_some(),"collider_disabled":world.get::<ColliderDisabled>(e).is_some(),"rigid_body_disabled":world.get::<RigidBodyDisabled>(e).is_some(),
                        "reported_velocity":world.get::<Velocity>(e).map(|v|v.linear.to_array()),
                        "root_center_ndc_guide_only_not_pixel_identity":projection.map(|n|n.to_array())})
                }).collect::<Vec<_>>();
            cohort.sort_by_key(|row| row["id"].as_u64());
            let suffix = match state.mode {
                Mode::PlayerArrival => format!("{}", station as u32),
                Mode::FixedOpeningV2 => format!("fixed-opening-{}s", station as u32),
            };
            let path = std::path::PathBuf::from(format!(
                "{}-{suffix}.png",
                state.captures.prefix.display()
            ));
            if path.exists() {
                state.done = true;
                writeln!(state.output,"{}",json!({"kind":"capture_error","error":"capture path already exists; no overwrite","path":path})).unwrap();
            } else {
                let wait = state.captures.first_crossing[index]
                    .expect("eligible threshold has recorded wait");
                let actual_station = player.as_ref().unwrap().1;
                let mut wait_metadata = json!({"first_eligible_frame":wait.frame,"first_eligible_tick":wait.tick,"first_eligible_actual_station":wait.station,
                    "first_eligible_race_elapsed":wait.race_elapsed,"wait_render_frames":frame.saturating_sub(wait.frame),"wait_fixed_ticks":tick.saturating_sub(wait.tick),
                    "wait_race_seconds":race_elapsed-wait.race_elapsed,"actual_request_station":actual_station,
                    "station_overshoot_from_threshold_m":actual_station-station,"station_advance_while_waiting_m":actual_station-wait.station,
                    "label_scope":"400/550 identifies the trigger, not an exact capture station; no overshoot acceptance threshold added"});
                if state.mode == Mode::FixedOpeningV2 {
                    let object = wait_metadata.as_object_mut().unwrap();
                    object.remove("station_overshoot_from_threshold_m");
                    object.insert("actual_request_race_elapsed".into(), json!(race_elapsed));
                    object.insert(
                        "race_time_overshoot_from_target_seconds".into(),
                        json!(race_elapsed - station),
                    );
                    object.insert("label_scope".into(),json!("20/30s are declared race-time triggers; view station500m is NOT player station or player arrival"));
                }
                let entity = world
                    .spawn(Screenshot::window(windows[0].0))
                    .observe(save_to_disk(path.clone()))
                    .observe(capture_ack)
                    .id();
                let mut request_row = json!({"kind":"capture_request","request_frame":frame,"request_tick":tick,"screenshot_entity":entity.to_bits(),"threshold_station":station,"capture_wait":wait_metadata,
                    "actual_player":player.as_ref().map(|p|&p.2),"cohort_same_request_frame":cohort,"camera_entity":camera_entity.to_bits(),
                    "final_propagated_camera_position":camera_pose.translation().to_array(),"final_propagated_camera_rotation":camera_pose.rotation().to_array(),
                    "primary_window":windows[0].0.to_bits(),"dimensions":[windows[0].1,windows[0].2],"readiness":readiness,"path":path,
                    "limits":"request-frame root guide; no pixel classification or ACK-pose substitution; explicit still-image review and file/hash validation required"});
                if state.mode == Mode::FixedOpeningV2 {
                    let track = world.resource::<crate::track::Track>();
                    let expected = opening_camera_pose(track);
                    let camera_contract = observational_camera(world, camera_entity, windows[0].0);
                    let expected_global = GlobalTransform::from(expected);
                    let object = request_row.as_object_mut().unwrap();
                    object.remove("threshold_station");
                    object.insert("schema_version".into(), json!(2));
                    object.insert("mode".into(), json!("fixed-opening-v2"));
                    object.insert(
                        "scope".into(),
                        json!("fixed-camera opening cohort observation; NOT player-arrival replay"),
                    );
                    object.insert("target_race_seconds".into(), json!(station));
                    object.insert("actual_race_elapsed".into(), json!(race_elapsed));
                    object.insert("view_station_m".into(), json!(500.));
                    object.insert("camera_contract".into(),json!({"unparented_nonphysical":camera_contract,"road_camera_station_m":468.,"road_aim_station_m":560.,"camera_height_above_sample_m":12.,
                        "expected_global_position":expected_global.translation().to_array(),"expected_global_rotation":expected_global.rotation().to_array(),
                        "actual_minus_expected_translation":(camera_pose.translation()-expected_global.translation()).to_array(),
                        "actual_expected_rotation_abs_dot":camera_pose.rotation().dot(expected_global.rotation()).abs()}));
                }
                writeln!(state.output, "{}", request_row).unwrap();
                state.captures.requested[index] = true;
                state.captures.pending = Some(PendingCapture {
                    entity,
                    request_frame: frame,
                    request_tick: tick,
                    dimensions: (windows[0].1, windows[0].2),
                    wall: std::time::Instant::now(),
                    ready_through_ack: true,
                });
            }
        }
    }
    state.output.flush().unwrap();
    world.insert_resource(state);
}
fn capture_ack(
    event: On<bevy::render::view::screenshot::ScreenshotCaptured>,
    mut state: ResMut<Observer>,
    clock: Res<SimulationClock>,
) {
    if state
        .captures
        .pending
        .as_ref()
        .is_some_and(|p| p.entity == event.entity)
    {
        let pending = state.captures.pending.take().unwrap();
        let size = event.image.texture_descriptor.size;
        let ack_frame = state.captures.frame;
        writeln!(state.output,"{}",json!({"kind":"capture_ack","screenshot_entity":event.entity.to_bits(),"request_frame":pending.request_frame,"request_tick":pending.request_tick,
            "ack_frame":ack_frame,"ack_tick":clock.ticks,"actual_dimensions":[size.width,size.height],"expected_dimensions":[pending.dimensions.0,pending.dimensions.1],
            "ready_through_last_completed_frame":pending.ready_through_ack,"dimensions_match":(size.width,size.height)==pending.dimensions,
            "limits":"readback metadata only; captured actors/camera are request-frame values, never these ACK-tick values"})).unwrap();
        state.output.flush().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_opening_v2_is_separate_from_original_player_arrival_targets() {
        assert!(Mode::parse(None) == Ok(Mode::PlayerArrival));
        assert_eq!(Mode::PlayerArrival.targets(), [400., 550.]);
        assert!(Mode::parse(Some("fixed-opening-v2")) == Ok(Mode::FixedOpeningV2));
        assert_eq!(Mode::FixedOpeningV2.targets(), [20., 30.]);
        assert!(Mode::parse(Some("fixed-opening")).is_err());
    }
    #[test]
    fn fixed_view_uses_real_road_center_not_a_lateral_facade_offset() {
        let track = crate::track::Track::hills().unwrap();
        let camera = opening_camera_pose(&track);
        let road = track.street_sample(0, 468., 0.).0;
        let aim = track.street_sample(0, 560., 0.).0;
        assert_eq!(camera.translation, road + Vec3::Y * 12.);
        assert!(camera.translation.is_finite() && camera.rotation.is_finite());
        assert!(
            (camera.rotation * Vec3::NEG_Z).dot((aim - camera.translation).normalize()) > 0.9999
        );
    }
    #[test]
    fn camera_contract_rejects_inactive_or_wrong_target_before_mutation_admission() {
        let mut world = World::new();
        let primary = world
            .spawn((Window::default(), bevy::window::PrimaryWindow))
            .id();
        let other = world.spawn(Window::default()).id();
        let camera = world
            .spawn((
                Camera::default(),
                crate::game::ChaseCamera,
                Transform::IDENTITY,
            ))
            .id();
        assert!(observational_camera(&world, camera, primary));
        world.get_mut::<Camera>(camera).unwrap().is_active = false;
        assert!(!observational_camera(&world, camera, primary));
        let original = Transform::from_xyz(1., 2., 3.);
        let desired = Transform::from_xyz(4., 5., 6.);
        let mut pose = original;
        apply_camera_frame(
            world.get::<Camera>(camera).unwrap(),
            None,
            primary,
            &mut pose,
            desired,
        );
        assert_eq!(pose, original, "inactive camera must not be mutated");
        world.get_mut::<Camera>(camera).unwrap().is_active = true;
        world
            .entity_mut(camera)
            .insert(bevy::camera::RenderTarget::Window(
                bevy::window::WindowRef::Entity(other),
            ));
        assert!(!observational_camera(&world, camera, primary));
        apply_camera_frame(
            world.get::<Camera>(camera).unwrap(),
            world.get::<bevy::camera::RenderTarget>(camera),
            primary,
            &mut pose,
            desired,
        );
        assert_eq!(pose, original, "wrong-target camera must not be mutated");
        world
            .entity_mut(camera)
            .insert(bevy::camera::RenderTarget::Window(
                bevy::window::WindowRef::Entity(primary),
            ));
        assert!(observational_camera(&world, camera, primary));
        apply_camera_frame(
            world.get::<Camera>(camera).unwrap(),
            world.get::<bevy::camera::RenderTarget>(camera),
            primary,
            &mut pose,
            desired,
        );
        assert_eq!(pose, desired, "active primary-target camera receives frame");
    }
    #[test]
    fn camera_contract_rejects_physical_or_parented_entity() {
        let mut world = World::new();
        let primary = world
            .spawn((Window::default(), bevy::window::PrimaryWindow))
            .id();
        let root = world
            .spawn((
                crate::game::ChaseCamera,
                Camera::default(),
                Transform::IDENTITY,
            ))
            .id();
        assert!(observational_camera(&world, root, primary));
        world.entity_mut(root).insert(Collider::ball(0.1));
        assert!(!observational_camera(&world, root, primary));
        world
            .entity_mut(root)
            .remove::<Collider>()
            .insert(RigidBody::Fixed);
        assert!(!observational_camera(&world, root, primary));
        world.entity_mut(root).remove::<RigidBody>();
        let parent = world.spawn_empty().id();
        world.entity_mut(root).insert(ChildOf(parent));
        assert!(!observational_camera(&world, root, primary));
    }
    #[test]
    fn derived_velocity_requires_finite_positive_dt_and_keeps_raw_invalid_values() {
        assert_eq!(measured_velocity(Vec3::X, 0.5), Ok(Vec3::X * 2.));
        for dt in [0., -1., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                measured_velocity(Vec3::X, dt),
                Err("fixed_dt_not_finite_positive")
            );
            let raw = raw_dt(dt);
            assert_eq!(raw["raw_bits"].as_u64(), Some(dt.to_bits() as u64));
            assert_eq!(raw["finite_positive"], false);
            assert!(raw["raw_debug"].is_string());
        }
        assert_eq!(
            measured_velocity(Vec3::splat(f32::MAX), f32::MIN_POSITIVE),
            Err("nonfinite_derived_velocity")
        );
        assert_eq!(
            measured_velocity(Vec3::splat(f32::NAN), 1.),
            Err("nonfinite_displacement")
        );
    }
    #[test]
    fn real_typed_fleet_selection_preserves_exact_ids_and_rejects_missing_or_duplicate_identity() {
        let mut world = World::new();
        for id in 0..44 {
            world.spawn((
                TrafficId(id),
                Traffic {
                    route: (id % 2) as usize,
                    progress: id as f32,
                    lane: 0.,
                    speed: if id % 2 == 0 { -13. } else { 18. },
                },
            ));
        }
        let mut query = world.query::<(Entity, &TrafficId, &Traffic)>();
        let selected = cohort(query.iter(&world)).unwrap();
        assert_eq!(selected.keys().copied().collect::<Vec<_>>(), IDS);
        let owner = selected[&38];
        world.entity_mut(owner).remove::<TrafficId>();
        assert!(cohort(query.iter(&world)).is_err());
        world.entity_mut(owner).insert(TrafficId(39));
        assert!(cohort(query.iter(&world)).is_err());
    }
}
