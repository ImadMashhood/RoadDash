//! Supplementary close-view census; never substitutes for the original pilot.
use super::*;
const SHOTS: usize = 32;
const ROWS: usize = 1024;
#[derive(Resource, Default)]
struct Study {
    rows: Vec<Value>,
    epochs: Vec<Value>,
    shots: Vec<Value>,
    identity: Option<Value>,
    start: Option<f32>,
    period: Option<f32>,
    next: usize,
    pending: Option<(Entity, Instant, Value)>,
    errors: Vec<String>,
    observer_frame: u64,
    camera_enabled: bool,
    camera_valid: bool,
    camera_writes: u64,
    last_camera_write: u64,
    stable_frames: usize,
}
pub(super) fn install(app: &mut App) {
    if std::env::var("ROADDASH_ANIMAL_COW_GAIT_VIEW").as_deref() != Ok("1") {
        return;
    }
    let allowed = std::env::var("ROADDASH_NATIVE_ACCEPTANCE")
        .ok()
        .and_then(|s| super::parse_case(&s).ok())
        .is_some_and(|c| c.species == Species::Cow && c.near);
    assert!(
        allowed,
        "supplementary gait view requires explicit Cow near case"
    );
    app.init_resource::<Study>()
        .add_systems(
            PostUpdate,
            camera
                .after(super::camera)
                .before(crate::world_gen::hills::atmosphere::reset)
                .before(crate::world_gen::hills::wildlife::animate)
                .before(crate::game::camera_occlusion)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Last, observe.before(super::capture_review));
}
pub(super) fn busy(world: &World) -> bool {
    world
        .get_resource::<Study>()
        .is_some_and(|s| s.pending.is_some())
}
fn original_complete(trial: &Trial) -> bool {
    trial.captures.len() == 4 && trial.shot_queue.is_empty() && trial.pending.is_none()
}
fn camera_entity(world: &mut World) -> Result<Entity, String> {
    let windows = world
        .query_filtered::<(Entity, &Window), With<PrimaryWindow>>()
        .iter(world)
        .map(|(e, w)| (e, w.physical_width(), w.physical_height()))
        .collect::<Vec<_>>();
    if windows.len() != 1 || windows[0].1 == 0 || windows[0].2 == 0 {
        return Err("one nonzero primary window required".into());
    }
    let cameras = world
        .query_filtered::<(
            Entity,
            &Camera,
            Option<&bevy::camera::RenderTarget>,
            Option<&ChildOf>,
            Option<&RigidBody>,
        ), With<ChaseCamera>>()
        .iter(world)
        .map(|(e, c, t, p, b)| {
            (
                e,
                c.is_active,
                t.cloned().unwrap_or_default(),
                p.is_some(),
                b.is_some(),
            )
        })
        .collect::<Vec<_>>();
    if cameras.len() != 1 || !cameras[0].1 || cameras[0].3 || cameras[0].4 {
        return Err("one active unparented nonphysical ChaseCamera required".into());
    }
    let expected =
        bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(windows[0].0));
    if cameras[0].2.normalize(Some(windows[0].0)) != expected.normalize(Some(windows[0].0)) {
        return Err("ChaseCamera must render primary window".into());
    }
    Ok(cameras[0].0)
}
fn camera(world: &mut World) {
    world.resource_mut::<Study>().camera_valid = false;
    let Some(trial) = world.get_resource::<Trial>() else {
        return;
    };
    if trial.done || !original_complete(trial) || !world.resource::<Study>().camera_enabled {
        return;
    }
    let Some(target) = trial.target else {
        return;
    };
    let Some(pose) = world.get::<Transform>(target).copied() else {
        return;
    };
    let Ok(entity) = camera_entity(world) else {
        return;
    };
    let view = Transform::from_translation(pose.translation + Vec3::new(5., 2., 4.))
        .looking_at(pose.translation + Vec3::Y * 0.7, Vec3::Y);
    if !view.is_finite() {
        return;
    }
    // Only the validated unparented client camera; no actor transforms.
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        *transform = view;
    } else {
        return;
    }
    let mut state = world.resource_mut::<Study>();
    state.camera_valid = true;
    state.camera_writes += 1;
}
fn global(world: &mut World) -> Value {
    let ready = super::global_ready(world);
    let mut bad = Vec::new();
    let mut count = 0usize;
    let server = world.get_resource::<AssetServer>();
    let spawner = world.get_resource::<WorldInstanceSpawner>();
    // EntityRef enumeration avoids creating a mutable QueryState under resource borrows.
    for e in world.iter_entities() {
        let Some(asset) = e.get::<WorldAssetRoot>() else {
            continue;
        };
        let loaded = server.is_some_and(|s| s.is_loaded_with_dependencies(asset.id()));
        let instance = e.get::<WorldInstance>();
        let instance_ready =
            instance.is_some_and(|i| spawner.is_some_and(|s| s.instance_is_ready(**i)));
        if !loaded || !instance_ready {
            count += 1;
            if bad.len() < 32 {
                bad.push(
                    json!({"entity":e.id().to_bits(),"asset":format!("{:?}",asset.id()),
                "loaded":loaded,"instance_ready":instance_ready}),
                );
            }
        }
    }
    json!({"original_global_ready":ready,"unready_scene_count":count,"first_unready_scenes":bad,
        "material_settled":world.get_resource::<crate::material_detail::Queue>().map(|q|q.settled()),
        "tangent_settled":world.get_resource::<crate::tangent_detail::Queue>().map(|q|q.settled()),
        "facades_ready":world.get_resource::<crate::world_gen::metropolis::facades::Kit>().map(|q|q.ready()),
        "identity_ready":world.get_resource::<crate::world_gen::architecture::identity::Identity>().map(|q|q.ready()),
        "streaming_ready":world.get_resource::<crate::world_gen::architecture::render::Streaming>()
            .map(|q|server.is_some_and(|s|q.ready(s))),
        "catalog_ready":world.get_resource::<crate::world_gen::city::visuals::ModelCatalog>()
            .map(|q|server.is_some_and(|s|q.ready(s)))})
}
fn epoch(s: &mut Study, identity: Option<Value>, elapsed: f32, reason: Option<String>) {
    if s.identity != identity {
        if s.epochs.len() < 32 {
            s.epochs
                .push(json!({"elapsed":elapsed,"identity":identity,"reason":reason}));
        } else if !s.errors.iter().any(|e| e == "identity epoch cap") {
            s.errors.push("identity epoch cap".into());
        }
        s.identity = identity;
    }
}
fn ack(
    event: On<ScreenshotCaptured>,
    mut s: ResMut<Study>,
    clock: Res<SimulationClock>,
    race: Res<Race>,
    time: Res<Time<bevy::time::Real>>,
) {
    let Some((entity, _, _)) = s.pending.as_ref() else {
        return;
    };
    if *entity != event.entity {
        return;
    }
    let (_, _, mut record) = s.pending.take().unwrap();
    record["ack"] = json!({"tick":clock.ticks,"elapsed":race.elapsed,"real_seconds":time.elapsed_secs_f64(),
        "observer_frame_at_ack":s.observer_frame,
        "dimensions":[event.image.texture_descriptor.size.width,event.image.texture_descriptor.size.height]});
    s.shots.push(record);
}
fn observe(world: &mut World) {
    if world
        .get_resource::<Study>()
        .is_some_and(|s| s.next >= SHOTS && s.pending.is_none())
    {
        return;
    }
    let Some(trial) = world.get_resource::<Trial>() else {
        return;
    };
    if trial.done || trial.start.is_none() {
        return;
    }
    let Some(target) = trial.target else {
        return;
    };
    let original_pending = trial.pending.is_some();
    let originals_complete = original_complete(trial);
    let out = trial.out.clone();
    let elapsed = world.resource::<Race>().elapsed;
    let tick = world.resource::<SimulationClock>().ticks;
    let real = world
        .resource::<Time<bevy::time::Real>>()
        .elapsed_secs_f64();
    let readiness = global(world);
    let selected = super::cow_motion::sample(world, target);
    world.resource_scope(|world, mut s: Mut<Study>| {
        s.observer_frame += 1;
        let observer_frame = s.observer_frame;
        if s.pending.as_ref().is_some_and(|(_,t,_)|t.elapsed().as_secs_f32()>15.) {
            let (_,_,record)=s.pending.take().unwrap();
            s.shots.push(json!({"request":record,"error":"acknowledgement exceeded15wallseconds; no retry"}));
            s.errors.push("screenshot acknowledgement timeout".into());
            s.next = SHOTS; // A timed-out GPU capture may still exist; no further requests.
        }
        let (identity, sample, period) = match selected {
            Ok((i,r,p)) => (Some(i),r,Some(p)),
            Err(e) => (None,json!({"selected_error":e}),None),
        };
        let identity_stable = identity.is_some() && s.identity == identity;
        let wrote_camera = s.camera_writes > s.last_camera_write && s.camera_valid;
        s.last_camera_write = s.camera_writes;
        if s.start.is_none() {
            if originals_complete { s.camera_enabled = true; }
            if originals_complete && wrote_camera && identity_stable {
                s.stable_frames += 1;
            } else { s.stable_frames = 0; }
        }
        let preparation = json!({"original_four_acks_complete_queue_empty": originals_complete,
            "camera_enabled":s.camera_enabled,"camera_valid_this_frame":s.camera_valid,
            "camera_writes":s.camera_writes,"stable_selected_camera_frames":s.stable_frames,
            "waiting_original_acks":!originals_complete,"waiting_stable_eight":s.stable_frames<8,
            "waiting_current_global_ready":readiness["original_global_ready"]!=true,
            "schedule_started":s.start.is_some()});
        epoch(&mut s, identity.clone(),elapsed,sample["selected_error"].as_str().map(str::to_owned));
        let row = json!({"tick":tick,"observer_frame":observer_frame,"elapsed":elapsed,"real_seconds":real,"global":readiness,
            "selected_identity":identity,"actual_selected_sample":sample,"preparation":preparation});
        if s.rows.len()<ROWS { s.rows.push(row.clone()); }
        else if !s.errors.iter().any(|e|e=="row cap; incomplete") { s.errors.push("row cap; incomplete".into()); }
        if s.start.is_none() && originals_complete && s.camera_valid && s.stable_frames>=8
            && readiness["original_global_ready"]==true && let Some(p)=period {
            s.start=Some(elapsed); s.period=Some(p);
        }
        let (Some(start),Some(period))=(s.start,s.period) else { return; };
        if s.next>=SHOTS { return; }
        let due=start+2.*period*s.next as f32/(SHOTS-1) as f32;
        if elapsed<due { return; }
        // Never queue or retry a missed phase. Record actual lateness for every request.
        let index=s.next; s.next+=1;
        if s.pending.is_some() || original_pending || identity.is_none() || !s.camera_valid {
            s.shots.push(json!({"index":index,"due_elapsed":due,"observed_elapsed":elapsed,
                "error":"scheduled phase unavailable or screenshot in flight; not retried","row":row}));
            return;
        }
        let windows=world.query_filtered::<Entity,With<PrimaryWindow>>().iter(world).collect::<Vec<_>>();
        let cameras=world.query_filtered::<(&Camera,&GlobalTransform),With<ChaseCamera>>()
            .iter(world).map(|(c,t)|(c.is_active,t.to_matrix().to_cols_array())).collect::<Vec<_>>();
        if windows.len()!=1 || cameras.len()!=1 || !cameras[0].0 {
            s.errors.push("one active camera and primary window required".into());return;
        }
        let expected = bevy::camera::RenderTarget::Window(bevy::window::WindowRef::Entity(windows[0]));
        let targets = world.query_filtered::<Option<&bevy::camera::RenderTarget>, With<ChaseCamera>>()
            .iter(world).map(|t|t.cloned().unwrap_or_default()).collect::<Vec<_>>();
        if targets.len()!=1 || targets[0].normalize(Some(windows[0])) != expected.normalize(Some(windows[0])) {
            s.errors.push("supplementary camera must render actual primary window".into()); return;
        }
        let path=out.join(format!("gait-{index:02}.png"));
        let request=json!({"index":index,"due_elapsed":due,"elapsed":elapsed,"lateness_seconds":elapsed-due,
            "tick":tick,"real_seconds":real,"window":windows[0].to_bits(),"camera":cameras[0].1,
            "path":path,"row":row});
        let entity=world.spawn(Screenshot::window(windows[0])).observe(save_to_disk(path)).observe(ack).id();
        s.pending=Some((entity,Instant::now(),request));
    });
}
pub(super) fn report(world: &World) -> Option<Value> {
    let s = world.get_resource::<Study>()?;
    Some(
        json!({"schema":"supplementary-close-cow-gait/v1","original_16_case_refresh":false,
        "original_v1_motion_and_trial_verdict_unchanged":true,"camera_override":"presentation-only stable relative close view",
        "rows":s.rows,"epochs":s.epochs,"captures":s.shots,"scheduled_count":s.next,"pending":s.pending.is_some(),
        "start_elapsed":s.start,"actual_period":s.period,"camera_writes":s.camera_writes,"errors":s.errors,"human_approval":false,
        "scope":"Last actual drivers/production skin zip/final transforms; render sampled, repeated fixed ticks possible; request and ACK distinct, no continuous motion or performance claim"}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unrelated_global_scene_does_not_fabricate_selected_binding_loss() {
        let mut world = World::new();
        let owner = world.spawn_empty().id();
        assert!(super::super::cow_motion::sample(&world, owner).is_err());
        let mut s = Study::default();
        let identity = json!({"owner":owner.to_bits(),"instance":"actual-test-epoch"});
        epoch(&mut s, Some(identity.clone()), 0., None);
        // A global failure is a separate fact, not an identity transition.
        assert!(!super::super::global_ready(&mut world));
        assert_eq!(s.identity, Some(identity));
        assert_eq!(s.epochs.len(), 1);
        epoch(
            &mut s,
            None,
            1.,
            Some("selected actual owner unavailable".into()),
        );
        assert!(s.identity.is_none());
        assert_eq!(s.epochs.len(), 2);
    }
    #[test]
    fn selected_current_typed_owner_failure_is_observed_even_when_global_is_unready() {
        let mut world = World::new();
        let owner = world
            .spawn((
                crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                crate::environment::Patrol {
                    center: Vec3::ZERO,
                    axis: Vec3::X,
                    extent: 2.,
                    speed: 0.88,
                    phase: 0.,
                    one_way: false,
                },
            ))
            .id();
        assert!(!super::super::global_ready(&mut world));
        assert!(
            super::super::cow_motion::sample(&world, owner)
                .unwrap_err()
                .contains("exactly one")
        );
        world
            .get_mut::<crate::npc::Npc>(owner)
            .unwrap()
            .retired_awaiting_clear = true;
        assert!(
            super::super::cow_motion::sample(&world, owner)
                .unwrap_err()
                .contains("inactive")
        );
        world.despawn(owner);
        assert!(
            super::super::cow_motion::sample(&world, owner)
                .unwrap_err()
                .contains("inactive")
        );
    }
    #[test]
    fn actual_camera_must_be_unique_unparented_nonphysical_primary_target() {
        let mut world = World::new();
        world.spawn((Window::default(), PrimaryWindow));
        let camera = world
            .spawn((Camera::default(), ChaseCamera, Transform::IDENTITY))
            .id();
        assert_eq!(camera_entity(&mut world).unwrap(), camera);
        let parent = world.spawn(Transform::IDENTITY).id();
        world.entity_mut(camera).insert(ChildOf(parent));
        assert!(camera_entity(&mut world).is_err());
        world.entity_mut(camera).remove::<ChildOf>();
        world.entity_mut(camera).insert(RigidBody::Fixed);
        assert!(camera_entity(&mut world).is_err());
        world.entity_mut(camera).remove::<RigidBody>();
        world.get_mut::<Camera>(camera).unwrap().is_active = false;
        assert!(camera_entity(&mut world).is_err());
    }
}
