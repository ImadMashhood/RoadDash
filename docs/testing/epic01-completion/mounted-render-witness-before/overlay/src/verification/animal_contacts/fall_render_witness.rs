//! Opt-in observations only. No readiness predicate, delay, prewarm or actor write.
use super::*;
use crate::world_gen::hills::mounted::fall_presentation::HorseFallSkin;
use bevy::{
    diagnostic::FrameCount,
    ecs::system::SystemParam,
    mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    pbr::{PreparedMaterial, SkinUniforms, SpecializedMaterialPipelineCache},
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        erased_render_asset::ErasedRenderAssets,
        mesh::RenderMesh,
        render_asset::RenderAssets,
        render_resource::{CachedPipelineState, PipelineCache},
        sync_world::MainEntity,
    },
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
const PRELUDE: usize = 8;
const MAIN_WINDOW: usize = 48;
const RENDER_CAP: usize = 64;
const ITEM_CAP: usize = 10;
const VERTEX_CAP: usize = 65_536;
#[derive(Clone)]
struct Item {
    entity: Entity,
    mesh: AssetId<Mesh>,
    material: AssetId<StandardMaterial>,
    role: &'static str,
}
#[derive(Clone)]
struct Packet {
    main_frame: Option<u32>,
    tick: Option<u64>,
    serial: u64,
    fallen: bool,
    items: Vec<Item>,
}
#[derive(Default)]
struct Store {
    latest: Option<Packet>,
    main_prelude: VecDeque<Value>,
    main_rows: Vec<Value>,
    render_prelude: VecDeque<Value>,
    render_rows: Vec<Value>,
    started: bool,
    render_started: bool,
    post_rows: usize,
    main_serial: u64,
    main_dropped: usize,
    render_dropped: usize,
    render_app_available: bool,
    closed: bool,
    main_prelude_dropped: usize,
    render_prelude_dropped: usize,
}
#[derive(Resource, Clone, Default)]
struct Shared(Arc<Mutex<Store>>);
#[derive(Resource, Default)]
struct Extracted {
    packet: Option<Packet>,
    sequence: u64,
    frame: Option<u32>,
    tick: Option<u64>,
}
pub(super) fn install(app: &mut App) {
    if std::env::var("ROADDASH_MOUNT_FALL_RENDER_WITNESS").as_deref() != Ok("1") {
        return;
    }
    assert!(
        std::env::var("ROADDASH_NATIVE_ACCEPTANCE")
            .ok()
            .and_then(|s| super::parse_case(&s).ok())
            .is_some_and(|c| c.species == Species::Mount && !c.near),
        "render witness requires explicit mounted-hit case"
    );
    install_enabled(app);
}
fn install_enabled(app: &mut App) {
    let shared = Shared::default();
    app.insert_resource(shared.clone())
        .add_systems(Last, observe_main.after(super::capture_review));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        shared.0.lock().unwrap().render_app_available = true;
        render
            .insert_resource(shared)
            .init_resource::<Extracted>()
            .add_systems(ExtractSchedule, extract)
            .add_systems(
                Render,
                observe_render
                    .after(RenderSystems::Render)
                    .before(RenderSystems::Cleanup),
            );
    }
}
fn ring(ring: &mut VecDeque<Value>, row: Value) {
    if ring.len() == PRELUDE {
        ring.pop_front();
    }
    ring.push_back(row);
}
fn matrix(global: Option<&GlobalTransform>) -> Value {
    global
        .map(|t| t.to_matrix())
        .filter(|m| m.is_finite())
        .map(|m| json!(m.to_cols_array()))
        .unwrap_or(json!(null))
}
fn cpu_bounds(world: &World, mesh: &Mesh, skin: &SkinnedMesh) -> Value {
    let unknown = |reason| json!({"status":"UNKNOWN","reason":reason});
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return unknown("position format unavailable");
    };
    let Some(VertexAttributeValues::Uint16x4(indices)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        return unknown("joint-index format unavailable");
    };
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        return unknown("weight format unavailable");
    };
    if positions.len() > VERTEX_CAP
        || positions.len() != indices.len()
        || positions.len() != weights.len()
    {
        return unknown("vertex cap or attribute lengths");
    }
    let Some(binds) = world
        .get_resource::<Assets<SkinnedMeshInverseBindposes>>()
        .and_then(|a| a.get(&skin.inverse_bindposes))
    else {
        return unknown("inverse-bind asset absent");
    };
    let transforms: Option<Vec<Mat4>> = skin
        .joints
        .iter()
        .zip(binds.iter())
        .map(|(joint, inverse)| {
            world
                .get::<GlobalTransform>(*joint)
                .map(|t| t.to_matrix() * *inverse)
                .filter(|m| m.is_finite())
        })
        .collect();
    let Some(transforms) = transforms else {
        return unknown("joint global missing/nonfinite");
    };
    if transforms.len() != skin.joints.len() {
        return unknown("inverse-bind count mismatch");
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for ((position, indices), weights) in positions.iter().zip(indices).zip(weights) {
        if !weights.iter().all(|w| w.is_finite() && *w >= 0.) {
            return unknown("nonfinite/negative weights");
        }
        let mut point = Vec3::ZERO;
        for i in 0..4 {
            let Some(transform) = transforms.get(indices[i] as usize) else {
                return unknown("joint index outside actual bind");
            };
            point += transform.transform_point3(Vec3::from_array(*position)) * weights[i];
        }
        if !point.is_finite() {
            return unknown("nonfinite evaluated world vertex");
        }
        min = min.min(point);
        max = max.max(point);
    }
    if positions.is_empty() {
        return unknown("empty positions");
    }
    json!({"status":"complete CPU LBS of retained current attributes/globals/inverse binds","vertices":positions.len(),
        "world_min":min.to_array(),"world_max":max.to_array(),"not_gpu_completion_or_raster_visibility":true})
}
fn observe_main(world: &mut World) {
    let Some(shared) = world.get_resource::<Shared>().cloned() else {
        return;
    };
    if shared.0.lock().is_ok_and(|s| s.closed) {
        return;
    }
    let Some(trial) = world.get_resource::<Trial>() else {
        return;
    };
    if trial.done
        || trial.start.is_none()
        || !trial
            .case
            .as_ref()
            .is_ok_and(|c| c.species == Species::Mount && !c.near)
    {
        return;
    }
    let Some(owner) = trial.target else {
        return;
    };
    let fallen = trial.knockdown_tick.is_some();
    let requests = trial.capture_requests.clone();
    let captures = trial.captures.clone();
    let pending=trial.pending.as_ref().map(|(e,p,t,w,h)|json!({"entity":e.to_bits(),"file":p,"request_tick":t,"dimensions":[w,h]}));
    let frame = world.get_resource::<FrameCount>().map(|f| f.0);
    let tick = world.get_resource::<SimulationClock>().map(|c| c.ticks);
    let skins = world
        .query::<(Entity, &HorseFallSkin)>()
        .iter(world)
        .filter(|(_, s)| s.owner == owner)
        .map(|(e, s)| (e, s.bodies.clone()))
        .collect::<Vec<_>>();
    let skin_count = skins.len();
    let mut entities = vec![(owner, "original standing root")];
    entities.extend(
        skins
            .iter()
            .take(9)
            .map(|(e, _)| (*e, "new horse fall skin")),
    );
    let mut items = Vec::new();
    let mut observed = Vec::new();
    for (entity, role) in entities.into_iter().take(ITEM_CAP) {
        let mesh = world.get::<Mesh3d>(entity);
        let material = world.get::<MeshMaterial3d<StandardMaterial>>(entity);
        if let (Some(mesh), Some(material)) = (mesh, material) {
            items.push(Item {
                entity,
                mesh: mesh.0.id(),
                material: material.0.id(),
                role,
            });
        }
        let skin = world.get::<SkinnedMesh>(entity);
        let mesh_asset = mesh.and_then(|m| {
            world
                .get_resource::<Assets<Mesh>>()
                .and_then(|a| a.get(&m.0))
        });
        let binds = skin.and_then(|s| {
            world
                .get_resource::<Assets<SkinnedMeshInverseBindposes>>()
                .and_then(|a| a.get(&s.inverse_bindposes))
        });
        observed.push(json!({"main_entity":entity.to_bits(),"role":role,"mesh":mesh.map(|m|format!("{:?}",m.0.id())),
            "material":material.map(|m|format!("{:?}",m.0.id())),"mesh_cpu_loaded":mesh_asset.is_some(),
            "has_vertex_colors":mesh_asset.map(|m|m.contains_attribute(Mesh::ATTRIBUTE_COLOR)),"skinned":skin.is_some(),
            "global":matrix(world.get::<GlobalTransform>(entity)),
            "view_visible":world.get::<ViewVisibility>(entity).map(|v|v.get()),
            "inherited_visible":world.get::<InheritedVisibility>(entity).map(|v|v.get()),
            "inverse_binds_all_finite":binds.map(|b|b.iter().all(|m|m.is_finite())),"inverse_binds":binds.map(|b|b.iter().map(|m|m.to_cols_array()).collect::<Vec<_>>()),
            "joints":skin.map(|s|s.joints.iter().take(10).map(|e|json!({"entity":e.to_bits(),"global":matrix(world.get::<GlobalTransform>(*e))})).collect::<Vec<_>>()),
            "cpu_lbs_bounds":match (mesh_asset,skin){(Some(m),Some(s))=>cpu_bounds(world,m,s),_=>json!({"status":"UNKNOWN or not skinned"})}}));
    }
    let bodies: BTreeSet<_> = skins.iter().flat_map(|(_, b)| b.iter().copied()).collect();
    let body_rows=bodies.iter().take(10).map(|e|json!({"entity":e.to_bits(),"ecs_pose":world.get::<Transform>(*e).map(pose_json),
        "global":matrix(world.get::<GlobalTransform>(*e)),"ecs_rigid_body_type":world.get::<RigidBody>(*e).map(|b|format!("{b:?}")),
        "owned_body_current_owner":world.get::<OwnedBody>(*e).map(|b|b.owner.to_bits()),"current_owned_ragdoll":world.get::<OwnedBody>(*e).map(|b|b.kind==BodyKind::Ragdoll),"velocity":world.get::<Velocity>(*e).map(|v|json!({"linear":v.linear.to_array(),"angular":v.angular.to_array()}))})).collect::<Vec<_>>();
    let windows = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .iter(world)
        .collect::<Vec<_>>();
    let primary = (windows.len() == 1).then(|| windows[0]);
    let cameras=world.query_filtered::<(Entity,&Camera,&GlobalTransform,Option<&bevy::camera::RenderTarget>),With<ChaseCamera>>()
        .iter(world).take(4).map(|(e,c,t,target)|json!({"main_entity":e.to_bits(),"active":c.is_active,
            "final_global":matrix(Some(t)),"normalized_target":format!("{:?}",target.cloned().unwrap_or_default().normalize(primary))})).collect::<Vec<_>>();
    let mut store = match shared.0.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    store.main_serial += 1;
    let serial = store.main_serial;
    let row = json!({"stage":"Last after original capture_review and final transform propagation","observer_sequence":serial,
        "main_frame_observed":frame,"fixed_tick":tick,"race_elapsed":world.get_resource::<Race>().map(|r|r.elapsed),"fall_seen":fallen,"owner":owner.to_bits(),"new_skin_count":skin_count,
        "skin_items_omitted":skin_count.saturating_sub(9),"primary_window_count":windows.len(),"primary_window":primary.map(Entity::to_bits),"chase_camera_main_entities_first4":cameras,"items":observed,"body_rows":body_rows,"body_rows_omitted":bodies.len().saturating_sub(10),
        "original_capture_requests":requests,"original_capture_acks":captures,"original_capture_pending":pending});
    if fallen && !store.started {
        store.started = true;
        while let Some(r) = store.main_prelude.pop_front() {
            store.main_rows.push(r);
        }
    }
    if store.started {
        store.main_rows.push(row);
        store.post_rows += 1;
    } else {
        if store.main_prelude.len() == PRELUDE {
            store.main_prelude_dropped += 1;
        }
        ring(&mut store.main_prelude, row);
    }
    if store.post_rows >= MAIN_WINDOW {
        store.closed = true;
        store.latest = None;
    } else {
        store.latest = Some(Packet {
            main_frame: frame,
            tick,
            serial,
            fallen,
            items,
        });
    }
}
fn extract(
    shared: Extract<Res<Shared>>,
    frame: Extract<Option<Res<FrameCount>>>,
    clock: Extract<Option<Res<SimulationClock>>>,
    mut out: ResMut<Extracted>,
) {
    out.sequence += 1;
    out.frame = frame.as_deref().map(|f| f.0);
    out.tick = clock.as_deref().map(|c| c.ticks);
    out.packet = shared.0.lock().ok().and_then(|s| s.latest.clone());
}
#[derive(SystemParam)]
struct Gpu<'w> {
    meshes: Option<Res<'w, RenderAssets<RenderMesh>>>,
    materials: Option<Res<'w, ErasedRenderAssets<PreparedMaterial>>>,
    skins: Option<Res<'w, SkinUniforms>>,
    specialized: Option<Res<'w, SpecializedMaterialPipelineCache>>,
    pipelines: Option<Res<'w, PipelineCache>>,
}
fn observe_render(shared: Res<Shared>, extracted: Res<Extracted>, gpu: Gpu) {
    let Some(packet) = &extracted.packet else {
        return;
    };
    let mut rows = Vec::new();
    for item in &packet.items {
        let main = MainEntity::from(item.entity);
        let mesh = gpu.meshes.as_ref().and_then(|a| a.get(item.mesh));
        let material = gpu
            .materials
            .as_ref()
            .map(|a| a.get(item.material).is_some());
        let mut pipelines = Vec::new();
        let mut omitted = 0;
        if let Some(cache) = gpu.specialized.as_ref() {
            for (view, cache) in cache.iter() {
                if let Some(id) = cache.get(&main) {
                    if pipelines.len() == 8 {
                        omitted += 1;
                        continue;
                    }
                    let state =
                        gpu.pipelines
                            .as_ref()
                            .map(|c| match c.get_render_pipeline_state(*id) {
                                CachedPipelineState::Queued => "Queued",
                                CachedPipelineState::Creating(_) => "Creating",
                                CachedPipelineState::Ok(_) => "Ok",
                                CachedPipelineState::Err(_) => "Err",
                            });
                    pipelines.push(json!({"view":format!("{view:?}"),"view_main_entity":view.main_entity.id().to_bits(),"pipeline_id":format!("{id:?}"),"pipeline_state":state,
                        "pipeline_object_available":gpu.pipelines.as_ref().map(|c|c.get_render_pipeline(*id).is_some())}));
                }
            }
        }
        rows.push(json!({"main_entity":item.entity.to_bits(),"role":item.role,
            "prepared_render_mesh":gpu.meshes.as_ref().map(|_|mesh.is_some()),"prepared_material":material,
            "prepared_mesh_vertices":mesh.map(|m|m.vertex_count),"prepared_mesh_key_bits":mesh.map(|m|format!("{:?}",m.key_bits)),
            "prepared_layout_color":mesh.map(|m|m.layout.0.contains(Mesh::ATTRIBUTE_COLOR)),
            "prepared_layout_joint_index":mesh.map(|m|m.layout.0.contains(Mesh::ATTRIBUTE_JOINT_INDEX)),
            "skin_uniforms_resource_available":gpu.skins.is_some(),"pipeline_cache_resource_available":gpu.pipelines.is_some(),
            "skin_allocation_index":gpu.skins.as_ref().and_then(|s|s.skin_index(main)),
            "specialization_cache_available":gpu.specialized.is_some(),"per_view_pipeline_records":pipelines,"pipeline_records_omitted":omitted,
            "gpu_draw_submission_and_pixels":"UNKNOWN; afterRender read-only cache state, not instrumented draw commands or GPU completion",
            "skin_gpu_upload_and_private_staging":"UNKNOWN; public skin allocation is not proof of GPU buffer contents"}));
    }
    let row = json!({"stage":"Render after RenderSystems::Render before Cleanup; post-render cache readiness","extract_sequence":extracted.sequence,
        "main_frame_at_extract":extracted.frame,"fixed_tick_at_extract":extracted.tick,
        "source_main_observer_sequence":packet.serial,"source_main_frame":packet.main_frame,"source_main_tick":packet.tick,"items":rows});
    let mut store = match shared.0.lock() {
        Ok(s) => s,
        Err(_) => return,
    };
    if packet.fallen && !store.render_started {
        store.render_started = true;
        while let Some(r) = store.render_prelude.pop_front() {
            store.render_rows.push(r);
        }
    }
    if store.render_started {
        if store.render_rows.len() < RENDER_CAP {
            store.render_rows.push(row);
        } else {
            store.render_dropped += 1;
        }
    } else {
        if store.render_prelude.len() == PRELUDE {
            store.render_prelude_dropped += 1;
        }
        ring(&mut store.render_prelude, row);
    }
}
pub(super) fn report(world: &World) -> Option<Value> {
    let shared = world.get_resource::<Shared>()?;
    let Ok(s) = shared.0.lock() else {
        return Some(json!({"status":"UNKNOWN poisoned diagnostic mutex"}));
    };
    Some(
        json!({"schema":"mounted-fall-public-render-witness/v1","render_app_available":s.render_app_available,"window_closed":s.closed,
        "main_rows":s.main_rows,"render_rows":s.render_rows,"main_untriggered_prelude":s.main_prelude,"render_untriggered_prelude":s.render_prelude,
        "main_dropped":s.main_dropped,"render_dropped":s.render_dropped,"main_prelude_older_rows_dropped":s.main_prelude_dropped,"render_prelude_older_rows_dropped":s.render_prelude_dropped,"limits":{"prelude":PRELUDE,"main_after_fall":MAIN_WINDOW,"render_rows":RENDER_CAP,"items":ITEM_CAP,"cpu_vertices_per_skin":VERTEX_CAP},
        "original_verdict_modified":false,"physics_actor_clock_input_mesh_writes":false,
        "scope":"Actual mainLast and RenderApp extraction/postRender-cache observations; not actual GPU frame/completion, no identityprewarm, readinesswait or capture delay. Missing public data UNKNOWN. Diagnostic overhead may change scheduling; not a bitwise D0 replay."}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_render_app_is_reported_unknown_without_fake_gpu_state() {
        let mut app = App::new();
        install_enabled(&mut app);
        let r = report(app.world()).unwrap();
        assert_eq!(r["render_app_available"], false);
        assert!(r["render_rows"].as_array().unwrap().is_empty());
    }
    #[test]
    fn bounded_prelude_retains_actual_order_and_drops_old_rows() {
        let mut rows = VecDeque::new();
        for i in 0..32 {
            ring(&mut rows, json!({"actual_sequence":i}));
        }
        assert_eq!(rows.len(), PRELUDE);
        assert_eq!(rows.front().unwrap()["actual_sequence"], 24);
        assert_eq!(rows.back().unwrap()["actual_sequence"], 31);
    }
    #[test]
    fn cpu_lbs_uses_actual_joint_global_and_inverse_bind_not_mesh_global() {
        use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};
        let mut world = World::new();
        let joint = world
            .spawn(GlobalTransform::from_translation(Vec3::new(10., 20., 30.)))
            .id();
        let mut assets = Assets::<SkinnedMeshInverseBindposes>::default();
        let handle = assets.add(SkinnedMeshInverseBindposes::from(vec![
            Mat4::from_translation(Vec3::new(-2., 0., 0.)),
        ]));
        world.insert_resource(assets);
        let mut mesh = Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[1., 2., 3.]]);
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(vec![[0, 0, 0, 0]]),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1., 0., 0., 0.]]);
        let skin = SkinnedMesh {
            inverse_bindposes: handle,
            joints: vec![joint],
        };
        let result = cpu_bounds(&world, &mesh, &skin);
        assert_eq!(result["world_min"], json!([9., 22., 33.]));
        assert_eq!(result["world_max"], json!([9., 22., 33.]));
        world.despawn(joint);
        assert_eq!(cpu_bounds(&world, &mesh, &skin)["status"], "UNKNOWN");
    }
}
