//! Retain ready non-actor prop geometry while its next cosmetic LOD instantiates.
use super::*;
#[cfg(test)]
use bevy::camera::visibility::VisibilityRange;
use bevy::world_serialization::WorldInstance;

const MAX_PENDING: usize = 8;

#[derive(Component)]
struct Group(Entity);
#[derive(Component)]
pub(super) struct Ready;

pub(super) fn group(
    commands: &mut Commands,
    owner: Entity,
    handle: Handle<WorldAsset>,
    hidden: bool,
) -> Entity {
    commands
        .spawn((
            Group(owner),
            WorldAssetRoot(handle),
            Transform::IDENTITY,
            if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            ChildOf(owner),
        ))
        .observe(ready)
        .id()
}

fn ready(
    event: On<bevy::world_serialization::WorldInstanceReady>,
    groups: Query<&Group>,
    owners: Query<&PropVisual>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    mut commands: Commands,
) {
    let Ok(group) = groups.get(event.entity) else {
        return;
    };
    let Ok(owner) = owners.get(group.0) else {
        return;
    };
    commands.entity(event.entity).insert(Ready);
    if let Some(range) = &owner.range {
        for entity in children.iter_descendants(event.entity) {
            if meshes.contains(entity) {
                commands.entity(entity).insert(range.clone());
            }
        }
    }
}

/// Prefer the active driving camera; standalone inspectors have one active3D view.
/// Multiple unrelated active views fail open instead of choosing an arbitrary one.
fn camera_entity(
    cameras: &Query<(Entity, &Camera, Has<crate::game::ChaseCamera>), With<Camera3d>>,
) -> Option<Entity> {
    let mut active = cameras.iter().filter(|(_, camera, _)| camera.is_active);
    let mut fallback = None;
    let mut fallback_count = 0;
    let mut driving = None;
    for (entity, _, chase) in &mut active {
        fallback = Some(entity);
        fallback_count += 1;
        if chase && driving.replace(entity).is_some() {
            return None;
        }
    }
    driving.or_else(|| (fallback_count == 1).then_some(fallback).flatten())
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut cache: ResMut<SceneCache>,
    cameras: Query<(Entity, &Camera, Has<crate::game::ChaseCamera>), With<Camera3d>>,
    transforms: TransformHelper,
    mut props: Query<(
        Entity,
        &GlobalTransform,
        &mut PropVisual,
        Option<&crate::destruction::FrozenVisual>,
    )>,
    instances: Query<&WorldInstance, With<Ready>>,
    spawner: Res<bevy::world_serialization::WorldInstanceSpawner>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>)>,
    meshes: Res<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    detail: Option<Res<crate::material_detail::Queue>>,
    mut stats: ResMut<PropStats>,
    bindings: Query<(), With<ActorBinding>>,
    mut order: Local<Vec<(Entity, f32, usize)>>,
) {
    let Some(camera) =
        camera_entity(&cameras).and_then(|entity| transforms.compute_global_transform(entity).ok())
    else {
        return;
    };
    stats.rendered = props.iter().count();
    stats.skins = bindings.iter().count();
    order.clear();
    let mut pending_count = props
        .iter()
        .filter(|(_, _, p, _)| p.pending.is_some())
        .count();
    for (entity, transform, mut prop, frozen) in &mut props {
        let distance_squared = transform
            .translation()
            .distance_squared(camera.translation());
        let desired = prop.lod_range.select(prop.lod, distance_squared);
        let outside = distance_squared > prop.lod_range.limit.powi(2);
        if (prop.pending.is_some_and(|(lod, _)| Some(lod) != desired)
            || frozen.is_some()
            || outside)
            && let Some((_, pending)) = prop.pending.take()
        {
            commands.entity(pending).despawn();
            pending_count -= 1;
        }
        if frozen.is_some() || outside {
            continue;
        }
        let Some(next) = desired else { continue };
        if let Some((lod, pending)) = prop.pending {
            let mut count = 0;
            let ready = instances
                .get(pending)
                .is_ok_and(|instance| spawner.instance_is_ready(**instance))
                && children.iter_descendants(pending).all(|child| {
                    parts.get(child).map_or(true, |(mesh, material)| {
                        count += 1;
                        let Some(material) = material else {
                            return false;
                        };
                        meshes.get(&mesh.0).is_some()
                            && detail
                                .as_ref()
                                .is_none_or(|detail| detail.material_ready(material.0.id()))
                            && materials.get(&material.0).is_some_and(|material| {
                                material.normal_map_texture.is_none()
                                    || meshes.get(&mesh.0).is_some_and(|mesh| {
                                        mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
                                    })
                            })
                    })
                });
            if ready && count > 0 {
                commands.entity(pending).insert(Visibility::Inherited);
                commands.entity(prop.active).despawn();
                prop.active = pending;
                prop.pending = None;
                prop.lod = lod;
                pending_count -= 1;
            }
            continue;
        }
        order.push((entity, distance_squared, next));
    }
    // Only owners actually requesting a new LOD need distance ordering. Most
    // scenery is settled/out of range; avoid sorting the entire map each frame.
    order.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    for &(entity, _, next) in order.iter().take(MAX_PENDING.saturating_sub(pending_count)) {
        let Ok((_, _, mut prop, _)) = props.get_mut(entity) else {
            continue;
        };
        let path = format!("props://{}#Scene0", prop.files[next]);
        let handle = cache
            .0
            .entry(path.clone())
            .or_insert_with(|| server.load(path.clone()))
            .clone();
        if let Some(bevy::asset::LoadState::Failed(error)) = server.get_load_state(handle.id()) {
            panic!("Prop scene failed {path}: {error}");
        }
        if server.is_loaded_with_dependencies(handle.id()) {
            prop.pending = Some((next, group(&mut commands, entity, handle, true)));
        }
    }
}

/// Visibility uses the final propagated render-camera position. Scene preparation
/// remains in Update, so no scene/mesh is spawned late in PostUpdate.
#[allow(clippy::type_complexity)]
pub(super) fn visibility(
    cameras: Query<(Entity, &Camera, Has<crate::game::ChaseCamera>), With<Camera3d>>,
    transforms: Query<&GlobalTransform>,
    mut props: Query<
        (&GlobalTransform, &PropVisual, &mut Visibility),
        Without<crate::destruction::FrozenVisual>,
    >,
) {
    let Some(camera) = camera_entity(&cameras).and_then(|entity| transforms.get(entity).ok())
    else {
        return;
    };
    for (transform, prop, mut visible) in &mut props {
        visible.set_if_neq(
            if transform
                .translation()
                .distance_squared(camera.translation())
                > prop.lod_range.limit.powi(2)
            {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        asset::AssetApp, ecs::system::RunSystemOnce, world_serialization::WorldSerializationPlugin,
    };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            WorldSerializationPlugin,
            TransformPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<SceneCache>()
        .init_resource::<PropStats>()
        .register_type::<Transform>()
        .register_type::<GlobalTransform>()
        .register_type::<bevy::transform::components::TransformTreeChanged>()
        .register_type::<Visibility>()
        .register_type::<InheritedVisibility>()
        .register_type::<ViewVisibility>()
        .register_type::<Children>()
        .register_type::<ChildOf>()
        .register_type::<Mesh3d>()
        .register_type::<MeshMaterial3d<StandardMaterial>>();
        app.world_mut()
            .spawn((Camera3d::default(), Transform::IDENTITY));
        app
    }

    fn scene(app: &mut App, size: f32) -> Handle<WorldAsset> {
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::from_length(size));
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let mut world = World::new();
        world.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Inherited,
        ));
        app.world()
            .resource::<AssetServer>()
            .add(WorldAsset::new(world))
    }

    fn owner(
        app: &mut App,
        active_scene: Handle<WorldAsset>,
        range: Option<VisibilityRange>,
    ) -> Entity {
        app.world_mut()
            .run_system_once(move |mut commands: Commands| {
                let owner = commands
                    .spawn((Transform::IDENTITY, Visibility::Inherited))
                    .id();
                let active = group(&mut commands, owner, active_scene.clone(), false);
                commands.entity(owner).insert(PropVisual {
                    id: "test".into(),
                    files: ["high".into(), "middle".into(), "low".into()],
                    lod: 2,
                    lod_range: LodRange::for_builder("broadleaf"),
                    family: "test",
                    active,
                    pending: None,
                    range: range.clone(),
                });
                owner
            })
            .unwrap()
    }

    #[test]
    fn retains_old_real_instance_until_nonempty_replacement_is_ready() {
        let mut app = app();
        let low = scene(&mut app, 1.);
        let high = scene(&mut app, 2.);
        let owner = owner(&mut app, low, None);
        app.world_mut()
            .resource_mut::<SceneCache>()
            .0
            .insert("props://high#Scene0".into(), high);
        for _ in 0..4 {
            app.update();
        }
        let original = app.world().get::<PropVisual>(owner).unwrap().active;
        assert!(app.world().get::<WorldInstance>(original).is_some());
        app.world_mut().run_system_once(update).unwrap();
        let pending = app
            .world()
            .get::<PropVisual>(owner)
            .unwrap()
            .pending
            .unwrap()
            .1;
        assert_eq!(
            app.world().get::<Visibility>(pending),
            Some(&Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<PropVisual>(owner).unwrap().active,
            original
        );
        assert!(app.world().get::<WorldInstance>(original).is_some());
        // Before the ordinary scene schedule runs, asset-ready is insufficient.
        app.world_mut().run_system_once(update).unwrap();
        assert_eq!(
            app.world().get::<PropVisual>(owner).unwrap().active,
            original
        );
        for _ in 0..4 {
            app.update();
        }
        app.world_mut().run_system_once(update).unwrap();
        assert_eq!(
            app.world().get::<PropVisual>(owner).unwrap().active,
            pending
        );
        assert_eq!(app.world().get::<PropVisual>(owner).unwrap().lod, 0);
        assert!(app.world().get_entity(original).is_err());
        assert_eq!(
            app.world().get::<Visibility>(pending),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            *app.world().get::<Transform>(pending).unwrap(),
            Transform::IDENTITY
        );
        assert!(app.world().get::<WorldInstance>(pending).is_some());
    }

    #[test]
    fn preparation_cap_and_frozen_cancellation_preserve_active_geometry() {
        let mut app = app();
        let low = scene(&mut app, 1.);
        let high = scene(&mut app, 2.);
        app.world_mut()
            .resource_mut::<SceneCache>()
            .0
            .insert("props://high#Scene0".into(), high);
        let owners: Vec<_> = (0..12)
            .map(|_| owner(&mut app, low.clone(), None))
            .collect();
        for _ in 0..4 {
            app.update();
        }
        app.world_mut().run_system_once(update).unwrap();
        let prepared: Vec<_> = owners
            .iter()
            .copied()
            .filter(|entity| {
                app.world()
                    .get::<PropVisual>(*entity)
                    .unwrap()
                    .pending
                    .is_some()
            })
            .collect();
        assert_eq!(prepared.len(), MAX_PENDING);
        let frozen = prepared[0];
        let original = app.world().get::<PropVisual>(frozen).unwrap().active;
        let pending = app
            .world()
            .get::<PropVisual>(frozen)
            .unwrap()
            .pending
            .unwrap()
            .1;
        app.world_mut()
            .entity_mut(frozen)
            .insert(crate::destruction::FrozenVisual);
        app.world_mut().run_system_once(update).unwrap();
        assert!(
            app.world()
                .get::<PropVisual>(frozen)
                .unwrap()
                .pending
                .is_none()
        );
        assert_eq!(
            app.world().get::<PropVisual>(frozen).unwrap().active,
            original
        );
        assert!(app.world().get_entity(pending).is_err());
        assert!(app.world().get_entity(original).is_ok());
        assert!(
            owners
                .iter()
                .filter(|entity| app
                    .world()
                    .get::<PropVisual>(**entity)
                    .unwrap()
                    .pending
                    .is_some())
                .count()
                <= MAX_PENDING
        );
    }

    #[test]
    fn paired_tree_range_is_applied_to_actual_initial_and_replacement_meshes() {
        let mut app = app();
        let low = scene(&mut app, 1.);
        let high = scene(&mut app, 2.);
        let range = VisibilityRange {
            start_margin: 0. ..0.,
            end_margin: 420. ..480.,
            use_aabb: false,
        };
        let owner = owner(&mut app, low, Some(range.clone()));
        app.world_mut()
            .resource_mut::<SceneCache>()
            .0
            .insert("props://high#Scene0".into(), high);
        for _ in 0..4 {
            app.update();
        }
        for pass in 0..2 {
            let active = app.world().get::<PropVisual>(owner).unwrap().active;
            let descendants: Vec<_> = app
                .world()
                .get::<Children>(active)
                .unwrap()
                .iter()
                .collect();
            assert!(!descendants.is_empty());
            for child in descendants {
                if app.world().get::<Mesh3d>(child).is_some() {
                    let actual = app.world().get::<VisibilityRange>(child).unwrap();
                    assert_eq!(actual.end_margin, range.end_margin);
                    assert!(!actual.use_aabb);
                }
            }
            if pass == 0 {
                app.world_mut().run_system_once(update).unwrap();
                for _ in 0..4 {
                    app.update();
                }
                app.world_mut().run_system_once(update).unwrap();
            }
        }
    }

    #[test]
    fn mesh_without_material_and_empty_instances_cannot_replace_visible_group() {
        let mut app = app();
        let low = scene(&mut app, 1.);
        let incomplete = scene(&mut app, 2.);
        let owner = owner(&mut app, low, None);
        app.world_mut()
            .resource_mut::<SceneCache>()
            .0
            .insert("props://high#Scene0".into(), incomplete);
        for _ in 0..4 {
            app.update();
        }
        let original = app.world().get::<PropVisual>(owner).unwrap().active;
        app.world_mut().run_system_once(update).unwrap();
        for _ in 0..4 {
            app.update();
        }
        let pending = app
            .world()
            .get::<PropVisual>(owner)
            .unwrap()
            .pending
            .unwrap()
            .1;
        let child = app.world().get::<Children>(pending).unwrap()[0];
        app.world_mut()
            .entity_mut(child)
            .remove::<MeshMaterial3d<StandardMaterial>>();
        app.world_mut().run_system_once(update).unwrap();
        assert_eq!(
            app.world().get::<PropVisual>(owner).unwrap().active,
            original
        );
        assert_eq!(
            app.world().get::<Visibility>(pending),
            Some(&Visibility::Hidden)
        );
        app.world_mut().entity_mut(child).remove::<Mesh3d>();
        app.world_mut().run_system_once(update).unwrap();
        assert_eq!(
            app.world().get::<PropVisual>(owner).unwrap().active,
            original
        );
        assert!(app.world().get_entity(original).is_ok());
    }

    #[test]
    fn culling_uses_final_camera_propagation_and_preserves_frozen_visibility() {
        let mut app = app();
        let low = scene(&mut app, 1.);
        let visible_owner = owner(&mut app, low.clone(), None);
        let frozen = owner(&mut app, low, None);
        app.world_mut()
            .entity_mut(frozen)
            .insert((crate::destruction::FrozenVisual, Visibility::Hidden));
        app.add_systems(
            PostUpdate,
            (
                (|mut cameras: Query<&mut Transform, With<Camera3d>>| {
                    for mut camera in &mut cameras {
                        camera.translation.x = 800.;
                    }
                })
                .before(bevy::transform::TransformSystems::Propagate),
                visibility.after(bevy::transform::TransformSystems::Propagate),
            ),
        );
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(visible_owner),
            Some(&Visibility::Hidden)
        );
        assert_eq!(
            app.world().get::<Visibility>(frozen),
            Some(&Visibility::Hidden)
        );
    }

    #[test]
    fn camera_selection_ignores_inactive_views_and_supports_standalone_preview() {
        let mut app = app();
        let standalone = app
            .world_mut()
            .query_filtered::<Entity, With<Camera3d>>()
            .single(app.world())
            .unwrap();
        app.world_mut().spawn((
            Camera3d::default(),
            Camera {
                is_active: false,
                ..default()
            },
            Transform::from_xyz(900., 0., 0.),
        ));
        assert_eq!(
            app.world_mut()
                .run_system_once(
                    |cameras: Query<
                        (Entity, &Camera, Has<crate::game::ChaseCamera>),
                        With<Camera3d>,
                    >| camera_entity(&cameras)
                )
                .unwrap(),
            Some(standalone)
        );
        let driving = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                crate::game::ChaseCamera,
                Transform::IDENTITY,
            ))
            .id();
        assert_eq!(
            app.world_mut()
                .run_system_once(
                    |cameras: Query<
                        (Entity, &Camera, Has<crate::game::ChaseCamera>),
                        With<Camera3d>,
                    >| camera_entity(&cameras)
                )
                .unwrap(),
            Some(driving)
        );
        app.world_mut()
            .entity_mut(driving)
            .remove::<crate::game::ChaseCamera>();
        assert_eq!(
            app.world_mut()
                .run_system_once(
                    |cameras: Query<
                        (Entity, &Camera, Has<crate::game::ChaseCamera>),
                        With<Camera3d>,
                    >| camera_entity(&cameras)
                )
                .unwrap(),
            None
        );
    }
}
