//! PRIVATE read-only pending-material/view/cache associations. Not draw/GPU proof.
use bevy::{
    prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{CachedRenderPipelineId, PipelineCache},
        sync_world::MainEntity,
        view::{ExtractedView, RenderVisibleEntities},
    },
};
use serde_json::{Value, json};
use std::{
    any::TypeId,
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
const MATERIAL_CAP: usize = 32;
const OWNER_CAP: usize = 8;
const VIEW_CAP: usize = 4;
#[derive(Resource, Clone, ExtractResource, Default)]
#[extract_app(bevy::render::RenderApp)]
struct Frame {
    sequence: u64,
    fixed_tick: Option<u64>,
    race_phase: Option<String>,
    owners: Vec<Entity>,
    cameras: Vec<Entity>,
    main: Value,
    latest_render: Arc<Mutex<Option<Value>>>,
}
pub(super) fn install(app: &mut App) {
    app.init_resource::<Frame>()
        .add_plugins(ExtractResourcePlugin::<Frame>::default())
        .add_systems(Last, capture.before(super::observe));
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.add_systems(
            bevy::render::Render,
            observe_render.after(super::render_probe),
        );
    }
}
pub(super) fn snapshot(world: &World) -> Value {
    let Some(f) = world.get_resource::<Frame>() else {
        return json!({"status":"disabled"});
    };
    json!({"main_observer_sequence":f.sequence,"race_phase":f.race_phase,"main":f.main,"latest_render":f.latest_render.lock().ok().and_then(|v|v.clone()),"phase":"main Last; render snapshot after Render/PostCleanup","GPU_source_frame":"UNKNOWN","exact_main_render_same_frame_claim":false})
}
/// Only diagnostic observation clocks are ignored for equality; all actual state remains semantic.
pub(super) fn semantic(value: &Value) -> Value {
    let mut value = value.clone();
    if let Some(association) = value.get_mut("associations").and_then(Value::as_object_mut) {
        association.remove("main_observer_sequence");
        if let Some(render) = association
            .get_mut("latest_render")
            .and_then(Value::as_object_mut)
        {
            render.remove("extract_source_main_sequence");
            render.remove("extract_source_fixed_tick");
        }
    }
    value
}
fn ancestry(world: &World, entity: Entity) -> Value {
    let mut cursor = Some(entity);
    let mut chain = Vec::new();
    let mut root = None;
    for _ in 0..32 {
        let Some(e) = cursor else { break };
        if chain.contains(&e.to_bits()) {
            return json!({"status":"cycle","chain":chain});
        }
        chain.push(e.to_bits());
        if world.get::<super::Root>(e).is_some() {
            root = Some(e);
            break;
        }
        cursor = world.get::<ChildOf>(e).map(ChildOf::parent);
    }
    json!({"scene_root":root.map(Entity::to_bits),"scene_asset_id":root.and_then(|e|world.get::<super::Root>(e)).map(|r|format!("{:?}",r.0.id())),"instance":root.map(|e|world.get::<super::Instance>(e).is_some()),"ancestry":chain,"truncated":root.is_none()&&cursor.is_some()})
}
fn camera_target(world: &World, e: Entity, c: &Camera) -> Value {
    #[cfg(feature = "engine_pair_17")]
    let target = Some(format!("{:?}", c.target));
    #[cfg(not(feature = "engine_pair_17"))]
    let target = world
        .get::<bevy::camera::RenderTarget>(e)
        .map(|v| format!("{v:?}"));
    #[cfg(feature = "engine_pair_17")]
    let _ = (world, e);
    json!({"target":target,"viewport":c.viewport.as_ref().map(|v|format!("{v:?}")),"actual_physical_viewport":c.physical_viewport_size().map(|v|v.to_array())})
}
fn main_snapshot(
    world: &mut World,
    mut pending: Vec<AssetId<StandardMaterial>>,
) -> (Value, Vec<Entity>) {
    pending.sort_by_key(|id| format!("{id:?}"));
    let total_materials = pending.len();
    pending.truncate(MATERIAL_CAP);
    let mut q = world.query::<(
        Entity,
        &Camera,
        Option<&Camera3d>,
        Option<&Projection>,
        Option<&bevy::camera::visibility::VisibleEntities>,
    )>();
    let mut views=q.iter(world).map(|(e,c,scene,p,visible)|{
        let membership=visible.map(|v|v.get(TypeId::of::<Mesh3d>()).to_vec());
        (e,c.is_active,scene.is_some(),json!({"entity":e.to_bits(),"active":c.is_active,"camera3d":scene.is_some(),"order":c.order,"projection":p.map(|p|format!("{p:?}")),"output":camera_target(world,e,c),"visible_mesh_count":membership.as_ref().map(Vec::len)}),membership)
    }).collect::<Vec<_>>();
    views.sort_by_key(|v| v.0.to_bits());
    let view_count = views.len();
    views.truncate(VIEW_CAP);
    let mut query = world.query::<(
        Entity,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        Option<&Visibility>,
        Option<&InheritedVisibility>,
        Option<&ViewVisibility>,
    )>();
    let mut records: BTreeMap<String, Vec<(Entity, Value)>> = pending
        .iter()
        .map(|id| (format!("{id:?}"), Vec::new()))
        .collect();
    for (e, mesh, material, visibility, inherited, view) in query.iter(world) {
        let Some(owners) = records.get_mut(&format!("{:?}", material.0.id())) else {
            continue;
        };
        owners.push((e,json!({"entity":e.to_bits(),"mesh_id":format!("{:?}",mesh.0.id()),"material_id":format!("{:?}",material.0.id()),"visibility":visibility.map(|v|format!("{v:?}")),"inherited_visible":inherited.map(|v|v.get()),"visible_to_any_view":view.map(|v|v.get()),"scene":ancestry(world,e),"per_view":views.iter().map(|(camera,active,scene,_,members)|json!({"view":camera.to_bits(),"active":active,"camera3d":scene,"member":members.as_ref().map(|v|v.contains(&e))})).collect::<Vec<_>>()})));
    }
    let mut entities = Vec::new();
    let mut rows = Vec::new();
    for (id, mut owners) in records {
        owners.sort_by_key(|v| v.0.to_bits());
        let count = owners.len();
        owners.truncate(OWNER_CAP);
        entities.extend(owners.iter().map(|v| v.0));
        rows.push(json!({"material_id":id,"owner_count":count,"owners":owners.into_iter().map(|v|v.1).collect::<Vec<_>>(),"owners_omitted":count.saturating_sub(OWNER_CAP)}));
    }
    (
        json!({"materials_total":total_materials,"materials_omitted":total_materials.saturating_sub(MATERIAL_CAP),"materials":rows,"view_count":view_count,"views_omitted":view_count.saturating_sub(VIEW_CAP),"views":views.into_iter().map(|v|v.3).collect::<Vec<_>>(),"scope":"actual main-world handles/visibility/current per-camera candidate membership; not GPU occlusion or draw success"}),
        entities,
    )
}
fn capture(world: &mut World) {
    let pending = world
        .get_resource::<crate::material_detail::Queue>()
        .map(|q| q.pair_pending_material_ids())
        .unwrap_or_default();
    let (main, owners) = main_snapshot(world, pending);
    let tick = world
        .get_resource::<crate::runtime::SimulationClock>()
        .map(|v| v.ticks);
    let phase = world
        .get_resource::<crate::game::Race>()
        .map(|r| format!("{:?}", r.phase));
    let cameras = world
        .query_filtered::<Entity, With<Camera>>()
        .iter(world)
        .collect::<Vec<_>>();
    let mut frame = world.resource_mut::<Frame>();
    frame.sequence += 1;
    frame.fixed_tick = tick;
    frame.race_phase = phase;
    frame.owners = owners;
    frame.cameras = cameras;
    frame.main = main;
}
fn in_view(visible: &RenderVisibleEntities, main: MainEntity) -> Value {
    #[cfg(feature = "engine_pair_17")]
    {
        json!({"cpu_or_legacy_candidate":visible.get::<Mesh3d>().iter().any(|(_,m)|*m==main),"GPU_occlusion_draw_result":"UNKNOWN"})
    }
    #[cfg(not(feature = "engine_pair_17"))]
    {
        let class = visible.classes.get(&TypeId::of::<Mesh3d>());
        json!({"cpu_candidate":class.map(|c|c.entities_cpu_culling.iter().any(|(_,m)|*m==main)),"gpu_candidate":class.map(|c|c.entities_gpu_culling.contains_key(&main)),"GPU_occlusion_draw_result":"UNKNOWN"})
    }
}
fn cached_color(
    world: &World,
    view: bevy::render::view::RetainedViewEntity,
    main: MainEntity,
) -> Option<CachedRenderPipelineId> {
    let value = world
        .get_resource::<bevy::pbr::SpecializedMaterialPipelineCache>()?
        .get(&view)?
        .get(&main)?;
    #[cfg(feature = "engine_pair_17")]
    {
        Some(value.1)
    }
    #[cfg(not(feature = "engine_pair_17"))]
    {
        Some(*value)
    }
}
fn cached_prepass(
    world: &World,
    view: bevy::render::view::RetainedViewEntity,
    main: MainEntity,
) -> Option<CachedRenderPipelineId> {
    Some(
        world
            .get_resource::<bevy::pbr::SpecializedPrepassMaterialPipelineCache>()?
            .get(&view)?
            .get(&main)?
            .1,
    )
}
fn pipeline(world: &World, id: Option<CachedRenderPipelineId>) -> Value {
    let Some(id) = id else {
        return json!({"status":"no cached association"});
    };
    if id == CachedRenderPipelineId::INVALID {
        return json!({"cache_id":"INVALID","state":"UNKNOWN"});
    }
    let Some(cache) = world.get_resource::<PipelineCache>() else {
        return json!({"cache_id":id.id(),"state":"UNKNOWN:cache absent"});
    };
    let state = match cache.get_render_pipeline_state(id) {
        bevy::render::render_resource::CachedPipelineState::Queued => "Queued",
        bevy::render::render_resource::CachedPipelineState::Creating(..) => "Creating",
        bevy::render::render_resource::CachedPipelineState::Ok(..) => "Ok",
        bevy::render::render_resource::CachedPipelineState::Err(..) => "Err",
    };
    json!({"cache_id":id.id(),"state":state,"exact_composite_key":"UNKNOWN:not retained by entity cache","cache_presence_is_draw_proof":false})
}
type ViewCandidate = (
    Entity,
    bevy::render::view::RetainedViewEntity,
    Option<RenderVisibleEntities>,
);
fn camera_views(
    cameras: &[Entity],
    views: Vec<ViewCandidate>,
) -> (Vec<ViewCandidate>, usize, usize) {
    let total = views.len();
    let mut matched = views
        .into_iter()
        .filter(|v| cameras.contains(&v.1.main_entity.id()))
        .collect::<Vec<_>>();
    matched.sort_by_key(|v| (v.1.main_entity.id().to_bits(), v.1.subview_index));
    let count = matched.len();
    matched.truncate(VIEW_CAP);
    (matched, count, total - count)
}
fn observe_render(world: &mut World) {
    let Some(frame) = world.get_resource::<Frame>().cloned() else {
        return;
    };
    let mut query = world.query::<(Entity, &ExtractedView, Option<&RenderVisibleEntities>)>();
    let views = query
        .iter(world)
        .map(|(e, v, vis)| (e, v.retained_view_entity, vis.cloned()))
        .collect::<Vec<_>>();
    let all_view_count = views.len();
    let (views, count, non_camera_count) = camera_views(&frame.cameras, views);
    let mut rows = Vec::new();
    for (e, v, visible) in views {
        let owners=frame.owners.iter().map(|entity|{
            let main=MainEntity::from(*entity);
            let mat=world.get_resource::<bevy::pbr::RenderMaterialInstances>().and_then(|m|m.instances.get(&main)).map(|m|format!("{:?}",m.asset_id));
            let mesh=world.get_resource::<bevy::pbr::RenderMeshInstances>().and_then(|m|m.mesh_asset_id(main)).map(|m|format!("{m:?}"));
            json!({"main_entity":entity.to_bits(),"render_material_id":mat,"render_mesh_id":mesh,"visible_candidates":visible.as_ref().map(|vis|in_view(vis,main)),"color":pipeline(world,cached_color(world,v,main)),"prepass":pipeline(world,cached_prepass(world,v,main))})
        }).collect::<Vec<_>>();
        rows.push(json!({"render_view_entity":e.to_bits(),"main_view_entity":v.main_entity.id().to_bits(),"subview_index":v.subview_index,"owners":owners}));
    }
    let report = json!({"extract_source_main_sequence":frame.sequence,"extract_source_fixed_tick":frame.fixed_tick,"extract_source_race_phase":frame.race_phase,"main_snapshot_extracted":frame.main,"phase":"Render after existing probe/PostCleanup","view_count":count,"all_render_view_count":all_view_count,"non_camera_view_count":non_camera_count,"non_camera_shadow_association":"UNKNOWN:not sampled","views_omitted":count.saturating_sub(VIEW_CAP),"views":rows,"GPU_source_submission_frame":"UNKNOWN","cached_or_visibility_candidate_not_draw_success":true});
    if let Ok(mut out) = frame.latest_render.lock() {
        *out = Some(report)
    };
}
#[cfg(test)]
mod association_tests {
    use super::*;
    fn fixture() -> (World, AssetId<StandardMaterial>, Handle<Mesh>) {
        let mut world = World::new();
        let mut materials = Assets::<StandardMaterial>::default();
        let material = materials.add(StandardMaterial::default());
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(Mesh::from(Cuboid::new(1., 1., 1.)));
        world.insert_resource(materials);
        world.insert_resource(meshes);
        (world, material.id(), mesh)
    }
    fn owner(
        world: &mut World,
        id: AssetId<StandardMaterial>,
        mesh: Handle<Mesh>,
        inherited: bool,
    ) -> Entity {
        let h = world
            .resource_mut::<Assets<StandardMaterial>>()
            .get_strong_handle(id)
            .unwrap();
        world
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(h),
                if inherited {
                    InheritedVisibility::VISIBLE
                } else {
                    InheritedVisibility::HIDDEN
                },
            ))
            .id()
    }
    fn view(world: &mut World, members: Vec<Entity>) -> Entity {
        let mut v = bevy::camera::visibility::VisibleEntities::default();
        *v.get_mut(TypeId::of::<Mesh3d>()) = members;
        world
            .spawn((Camera::default(), Camera3d::default(), v))
            .id()
    }
    #[test]
    fn actual_material_mesh_and_primary_membership_are_observed() {
        let (mut w, id, mesh) = fixture();
        let e = owner(&mut w, id, mesh, true);
        let camera = view(&mut w, vec![e]);
        let (s, entities) = main_snapshot(&mut w, vec![id]);
        assert_eq!(entities, vec![e]);
        let r = &s["materials"][0]["owners"][0];
        assert_eq!(r["entity"], e.to_bits());
        assert_eq!(r["inherited_visible"], true);
        assert_eq!(r["per_view"][0]["view"], camera.to_bits());
        assert_eq!(r["per_view"][0]["member"], true);
        assert!(r["mesh_id"].as_str().unwrap().contains("AssetId"));
    }
    #[test]
    fn hidden_and_shared_material_owners_are_not_collapsed() {
        let (mut w, id, mesh) = fixture();
        let visible = owner(&mut w, id, mesh.clone(), true);
        let hidden = owner(&mut w, id, mesh, false);
        view(&mut w, vec![visible]);
        let (s, _) = main_snapshot(&mut w, vec![id]);
        assert_eq!(s["materials"][0]["owner_count"], 2);
        let owners = s["materials"][0]["owners"].as_array().unwrap();
        let h = owners
            .iter()
            .find(|v| v["entity"] == hidden.to_bits())
            .unwrap();
        assert_eq!(h["inherited_visible"], false);
        assert_eq!(h["per_view"][0]["member"], false);
    }
    #[test]
    fn another_view_membership_is_not_primary_membership() {
        let (mut w, id, mesh) = fixture();
        let e = owner(&mut w, id, mesh, true);
        let first = view(&mut w, vec![]);
        let second = view(&mut w, vec![e]);
        let (s, _) = main_snapshot(&mut w, vec![id]);
        let per = s["materials"][0]["owners"][0]["per_view"]
            .as_array()
            .unwrap();
        assert_eq!(
            per.iter().find(|v| v["view"] == first.to_bits()).unwrap()["member"],
            false
        );
        assert_eq!(
            per.iter().find(|v| v["view"] == second.to_bits()).unwrap()["member"],
            true
        );
    }
    #[test]
    fn stale_entity_generation_is_not_a_membership_match() {
        let (mut w, id, mesh) = fixture();
        let old = owner(&mut w, id, mesh.clone(), true);
        w.despawn(old);
        let current = owner(&mut w, id, mesh, true);
        assert_ne!(old, current);
        view(&mut w, vec![old]);
        let (s, entities) = main_snapshot(&mut w, vec![id]);
        assert_eq!(entities, vec![current]);
        assert_eq!(
            s["materials"][0]["owners"][0]["per_view"][0]["member"],
            false
        );
    }
    #[test]
    fn owner_and_view_caps_preserve_actual_omission_counts() {
        let (mut w, id, mesh) = fixture();
        for _ in 0..OWNER_CAP + 1 {
            owner(&mut w, id, mesh.clone(), true);
        }
        for _ in 0..VIEW_CAP + 1 {
            view(&mut w, vec![]);
        }
        let (s, entities) = main_snapshot(&mut w, vec![id]);
        assert_eq!(s["materials"][0]["owner_count"], OWNER_CAP + 1);
        assert_eq!(s["materials"][0]["owners_omitted"], 1);
        assert_eq!(entities.len(), OWNER_CAP);
        assert_eq!(s["views_omitted"], 1);
    }
    #[test]
    fn real_specialization_cache_does_not_make_entity_visible() {
        let mut w = World::new();
        let entity = w.spawn_empty().id();
        let view_entity = w.spawn_empty().id();
        let main = MainEntity::from(entity);
        let view = bevy::render::view::RetainedViewEntity::new(view_entity.into(), None, 0);
        let mut cache = bevy::pbr::SpecializedMaterialPipelineCache::default();
        #[cfg(feature = "engine_pair_17")]
        cache.entry(view).or_default().insert(
            main,
            (
                bevy::ecs::component::Tick::new(1),
                CachedRenderPipelineId::INVALID,
            ),
        );
        #[cfg(not(feature = "engine_pair_17"))]
        cache
            .entry(view)
            .or_default()
            .insert(main, CachedRenderPipelineId::INVALID);
        w.insert_resource(cache);
        assert_eq!(
            cached_color(&w, view, main),
            Some(CachedRenderPipelineId::INVALID)
        );
        let visible = in_view(&RenderVisibleEntities::default(), main);
        #[cfg(feature = "engine_pair_17")]
        assert_eq!(visible["cpu_or_legacy_candidate"], false);
        #[cfg(not(feature = "engine_pair_17"))]
        assert!(visible["cpu_candidate"].is_null());
    }
    #[test]
    fn extraction_carries_exact_main_sequence_without_gpu_frame_claim() {
        let mut source = Frame {
            sequence: 42,
            fixed_tick: Some(1800),
            main: json!({"actual":"snapshot"}),
            ..default()
        };
        let extracted = Frame::extract_resource(&source);
        source.sequence = 43;
        assert_eq!(extracted.sequence, 42);
        assert_eq!(extracted.fixed_tick, Some(1800));
        assert_eq!(extracted.main["actual"], "snapshot");
    }
    #[test]
    fn actual_same_state_updates_extract_and_cache_without_spending_change_budget() {
        let (mut world, id, mesh) = fixture();
        let entity = owner(&mut world, id, mesh, true);
        view(&mut world, vec![entity]);
        let (main, owners) = main_snapshot(&mut world, vec![id]);
        world.insert_resource(Frame {
            sequence: 1,
            fixed_tick: Some(1800),
            race_phase: Some("Racing".into()),
            main,
            owners,
            ..default()
        });
        *world.resource::<Frame>().latest_render.lock().unwrap() = Some(
            json!({"extract_source_main_sequence":1,"extract_source_fixed_tick":1800,"extract_source_race_phase":"Racing","views":[]}),
        );
        let mut changes = super::super::Changes::new(8);
        assert!(
            changes
                .observe(json!({"associations":snapshot(&world)}))
                .is_some()
        );
        {
            let mut f = world.resource_mut::<Frame>();
            f.sequence = 2;
            f.fixed_tick = Some(1801);
            *f.latest_render.lock().unwrap() = Some(
                json!({"extract_source_main_sequence":2,"extract_source_fixed_tick":1801,"extract_source_race_phase":"Racing","views":[]}),
            );
        }
        let extracted = Frame::extract_resource(world.resource::<Frame>());
        assert_eq!(extracted.sequence, 2);
        assert!(
            changes
                .observe(json!({"associations":snapshot(&world)}))
                .is_none()
        );
        assert_eq!(changes.emitted, 1);
        assert_eq!(changes.omitted, 0);
        assert_eq!(
            changes.last.as_ref().unwrap()["associations"]["main_observer_sequence"],
            2
        );
        *world.get_mut::<InheritedVisibility>(entity).unwrap() = InheritedVisibility::HIDDEN;
        let (main, owners) = main_snapshot(&mut world, vec![id]);
        {
            let mut f = world.resource_mut::<Frame>();
            f.sequence = 3;
            f.main = main;
            f.owners = owners;
        }
        let emitted = changes
            .observe(json!({"associations":snapshot(&world)}))
            .expect("actual changed typed visibility remains a semantic change");
        assert_eq!(emitted["associations"]["main_observer_sequence"], 3);
        assert_eq!(changes.emitted, 2);
        world.resource_mut::<Frame>().race_phase = Some("Garage".into());
        assert!(
            changes
                .observe(json!({"associations":snapshot(&world)}))
                .is_some()
        );
    }
    #[test]
    fn actual_camera_ids_keep_light_subviews_from_consuming_camera_cap() {
        let (mut world, id, mesh) = fixture();
        let e = owner(&mut world, id, mesh, true);
        let lights = (0..VIEW_CAP + 2)
            .map(|_| world.spawn(DirectionalLight::default()).id())
            .collect::<Vec<_>>();
        let camera = view(&mut world, vec![e]);
        let cameras = world
            .query_filtered::<Entity, With<Camera>>()
            .iter(&world)
            .collect::<Vec<_>>();
        let all = lights
            .iter()
            .copied()
            .chain([camera])
            .map(|e| {
                (
                    e,
                    bevy::render::view::RetainedViewEntity::new(e.into(), None, 0),
                    None,
                )
            })
            .collect();
        let (selected, count, non_camera) = camera_views(&cameras, all);
        assert_eq!(count, 1);
        assert_eq!(non_camera, VIEW_CAP + 2);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].1.main_entity.id(), camera);
    }
}
