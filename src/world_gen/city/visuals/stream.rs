//! Optional City Run: keep old ready geometry until its prepared replacement is
//! ready, then crossfade. Cosmetic scene state never changes collision or lots.
use super::*;
use bevy::camera::visibility::VisibilityRange;
use std::collections::{BTreeMap, BTreeSet};
const MAX_TRANSITIONS: usize = 8;
const CACHE: usize = 48;
#[derive(Component)]
struct Group {
    owner: Entity,
}
#[derive(Component)]
pub struct FadePending;
#[derive(Component)]
pub struct Part {
    owner: Entity,
    group: Entity,
}
#[derive(Component)]
pub struct Instance {
    active: Entity,
    pending: Option<(usize, Entity)>,
    retiring: Option<(usize, Entity)>,
    blend: f32,
}
impl Instance {
    pub(super) fn settled(&self) -> bool {
        self.blend >= 0.999 && self.pending.is_none() && self.retiring.is_none()
    }
}
#[derive(Default)]
pub(super) struct Cache {
    used: BTreeMap<(bool, usize, usize), u64>,
    tick: u64,
}
fn root(
    commands: &mut Commands,
    owner: Entity,
    handle: Handle<WorldAsset>,
    hidden: bool,
) -> Entity {
    let e = commands
        .spawn((
            WorldAssetRoot(handle),
            Transform::IDENTITY,
            if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Group { owner },
        ))
        .observe(scene_ready)
        .id();
    commands.entity(owner).add_child(e);
    e
}
pub(super) fn spawn(
    commands: &mut Commands,
    name: String,
    b: BuildingInstance,
    scene: Handle<WorldAsset>,
    transform: Transform,
) {
    let owner = commands
        .spawn((Name::new(name), b, transform, Visibility::Inherited))
        .id();
    let active = root(commands, owner, scene, false);
    commands.entity(owner).insert(Instance {
        active,
        pending: None,
        retiring: None,
        blend: 1.0,
    });
}
fn scene_ready(
    event: On<bevy::world_serialization::WorldInstanceReady>,
    groups: Query<&Group>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    mut commands: Commands,
) {
    let Ok(group) = groups.get(event.entity) else {
        return;
    };
    commands
        .entity(event.entity)
        .insert((super::distance::Pending(group.owner), FadePending));
    for e in children.iter_descendants(event.entity) {
        if meshes.contains(e) {
            commands.entity(e).insert((
                Part {
                    owner: group.owner,
                    group: event.entity,
                },
                VisibilityRange::abrupt(0.0, 0.0),
            ));
        }
    }
}
impl ModelCatalog {
    fn request(
        &mut self,
        server: &AssetServer,
        key: (bool, usize, usize),
        pinned: &BTreeSet<(bool, usize, usize)>,
    ) -> Option<Handle<WorldAsset>> {
        let (proof, kind, lod) = key;
        if lod < 2 && !self.cache.used.contains_key(&key) {
            if self.cache.used.len() >= CACHE {
                let victim = self
                    .cache
                    .used
                    .iter()
                    .filter(|(k, _)| !pinned.contains(k))
                    .min_by_key(|(_, t)| *t)
                    .map(|(k, _)| *k)?;
                self.cache.used.remove(&victim);
                if victim.0 {
                    self.scenes[victim.1][victim.2] = None;
                } else {
                    self.front_scenes[victim.1][victim.2] = None;
                }
            }
            self.cache.used.insert(key, self.cache.tick);
        }
        if lod < 2 {
            self.cache.used.insert(key, self.cache.tick);
        }
        let collection = if proof {
            &mut self.scenes
        } else {
            &mut self.front_scenes
        };
        Some(
            collection[kind][lod]
                .get_or_insert_with(|| {
                    server.load(format!(
                        "architecture://{}/{}_lod{lod}.glb#Scene0",
                        if proof { "models" } else { "front_modules" },
                        self.ids[kind]
                    ))
                })
                .clone(),
        )
    }
    pub fn cached_high_lods(&self) -> usize {
        self.cache.used.len()
    }
}
fn advance_blend(instance: &mut Mut<Instance>, delta: f32) -> Option<Entity> {
    let next = (instance.blend + delta / 0.3).min(1.0);
    if next != instance.blend {
        instance.blend = next;
    }
    if instance.blend >= 1.0 && instance.retiring.is_some() {
        instance.retiring.take().map(|(_, old)| old)
    } else {
        None
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_lod(
    mut commands: Commands,
    time: Res<Time>,
    mut catalog: ResMut<ModelCatalog>,
    server: Res<AssetServer>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut buildings: Query<(Entity, &Transform, &mut BuildingInstance, &mut Instance)>,
    instances: Query<&bevy::world_serialization::WorldInstance>,
    spawner: Res<bevy::world_serialization::WorldInstanceSpawner>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    materials: Res<Assets<StandardMaterial>>,
    meshes: Res<Assets<Mesh>>,
    detail: Option<Res<crate::material_detail::Queue>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    catalog.cache.tick += 1;
    for (_, _, _, mut instance) in &mut buildings {
        if let Some(old) = advance_blend(&mut instance, time.delta_secs()) {
            commands.entity(old).despawn();
        }
    }
    let mut pinned: BTreeSet<_> = buildings
        .iter()
        .flat_map(|(_, _, b, i)| {
            std::iter::once(b.lod)
                .chain(i.pending.map(|p| p.0))
                .chain(i.retiring.map(|p| p.0))
                .filter(|lod| *lod < 2)
                .map(|lod| (b.proof, b.kind, lod))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut in_flight = buildings
        .iter()
        .filter(|(_, _, _, i)| i.pending.is_some() || i.retiring.is_some())
        .count();
    let mut order: Vec<_> = buildings
        .iter()
        .filter_map(|(entity, transform, building, instance)| {
            let distance = transform.translation.distance(camera.translation);
            // These owners cannot request early cache entries, cancel a pending
            // group, or change LOD. Preserve every actionable owner's original
            // distance/entity ordering, including non-finite distance handling.
            let settled_far = distance >= 130.0
                && building.lod == 2
                && instance.pending.is_none()
                && instance.retiring.is_none();
            (!settled_far).then_some((entity, distance))
        })
        .collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    for (entity, distance) in order {
        let Ok((_, _, mut b, mut i)) = buildings.get_mut(entity) else {
            continue;
        };
        if i.retiring.is_some() {
            continue;
        }
        let desired = if b.proof && distance < 45.0 {
            0
        } else {
            lod_for_distance(distance)
        };
        let desired = if (distance - 28.0).abs() <= 3.0 || (distance - 75.0).abs() <= 5.0 {
            b.lod
        } else {
            desired
        };
        if i.pending.is_some_and(|p| p.0 != desired) {
            commands.entity(i.pending.take().unwrap().1).despawn();
            in_flight -= 1;
        }
        // Cache early inside130m; cap actual concurrent prepared/retiring groups.
        if distance < 130.0 {
            for lod in 0..2 {
                if catalog
                    .request(&server, (b.proof, b.kind, lod), &pinned)
                    .is_some()
                {
                    pinned.insert((b.proof, b.kind, lod));
                }
            }
        }
        if desired == b.lod {
            continue;
        }
        if let Some((lod, pending)) = i.pending {
            let ready = instances
                .get(pending)
                .is_ok_and(|s| spawner.instance_is_ready(**s))
                && children.iter_descendants(pending).all(|e| {
                    parts.get(e).map_or(true, |(mesh, mat)| {
                        detail.as_ref().is_none_or(|d| d.material_ready(mat.0.id()))
                            && materials.get(&mat.0).is_some_and(|m| {
                                m.normal_map_texture.is_none()
                                    || meshes.get(&mesh.0).is_some_and(|m| {
                                        m.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
                                    })
                            })
                    })
                });
            if ready {
                let old = i.active;
                i.active = pending;
                i.pending = None;
                i.retiring = Some((b.lod, old));
                i.blend = 0.0;
                b.lod = lod;
                commands.entity(pending).insert(Visibility::Inherited);
                catalog.direct_crossfades += 1;
            }
        } else if in_flight < MAX_TRANSITIONS
            && let Some(handle) = catalog.request(&server, (b.proof, b.kind, desired), &pinned)
            && server.is_loaded_with_dependencies(handle.id())
        {
            i.pending = Some((desired, root(&mut commands, entity, handle, true)));
            in_flight += 1;
            pinned.insert((b.proof, b.kind, desired));
        }
    }
    catalog.transition_groups = in_flight;
    if !catalog.initial_instances_ready {
        catalog.initial_instances_ready = buildings.iter().all(|(_, _, _, i)| {
            instances
                .get(i.active)
                .is_ok_and(|s| spawner.instance_is_ready(**s))
        });
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn fade(
    mut commands: Commands,
    cameras: Query<&Transform, With<Camera3d>>,
    owners: Query<&Instance>,
    changed: Query<&Instance, Changed<Instance>>,
    ready: Query<Entity, With<FadePending>>,
    children: Query<&Children>,
    mut previous_overview: Local<Option<bool>>,
    mut work: Local<Vec<Entity>>,
    parts: Query<(
        Entity,
        &Part,
        Option<&crate::world_gen::architecture::render::TemporalFade>,
        Option<&VisibilityRange>,
    )>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let overview = camera.translation.y > 150.0;
    let end = if overview {
        19000.0..20000.0
    } else {
        650.0..750.0
    };
    work.clear();
    if *previous_overview != Some(overview) {
        work.extend(parts.iter().map(|(entity, ..)| entity));
        *previous_overview = Some(overview);
    } else {
        for owner in &changed {
            work.extend(children.iter_descendants(owner.active));
            if let Some((_, group)) = owner.retiring {
                work.extend(children.iter_descendants(group));
            }
        }
        for group in &ready {
            work.extend(children.iter_descendants(group));
        }
        work.sort_unstable();
        work.dedup();
    }
    for group in &ready {
        commands.entity(group).remove::<FadePending>();
    }
    for entity in work.iter().copied() {
        let Ok((_, part, temporal, range)) = parts.get(entity) else {
            continue;
        };
        let Ok(owner) = owners.get(part.owner) else {
            continue;
        };
        let retiring = owner.retiring.is_some_and(|(_, g)| g == part.group);
        let weight = if owner.active == part.group {
            owner.blend
        } else if retiring {
            1.0 - owner.blend
        } else {
            continue;
        };
        if weight >= 0.999 {
            let normal = VisibilityRange {
                end_margin: end.clone(),
                ..default()
            };
            if temporal.is_some() || range != Some(&normal) {
                commands
                    .entity(entity)
                    .remove::<crate::world_gen::architecture::render::TemporalFade>()
                    .insert(normal);
            }
        } else {
            commands
                .entity(entity)
                .insert(crate::world_gen::architecture::render::TemporalFade {
                    weight,
                    incoming: !retiring,
                });
        }
    }
}

#[cfg(test)]
mod sparse_tests {
    use super::*;
    use crate::world_gen::architecture::render::TemporalFade;

    fn fixture(app: &mut App) -> (Entity, Entity, Entity) {
        app.add_systems(Update, fade);
        app.world_mut()
            .spawn((Camera3d::default(), Transform::IDENTITY));
        let owner = app.world_mut().spawn_empty().id();
        let group = app.world_mut().spawn((ChildOf(owner), FadePending)).id();
        let part = app
            .world_mut()
            .spawn((
                ChildOf(group),
                Part { owner, group },
                VisibilityRange::abrupt(0., 0.),
            ))
            .id();
        app.world_mut().entity_mut(owner).insert(Instance {
            active: group,
            pending: None,
            retiring: None,
            blend: 1.,
        });
        (owner, group, part)
    }
    #[test]
    fn actual_world_asset_ready_observer_initializes_unchanged_owner() {
        use bevy::{
            asset::AssetApp, ecs::system::RunSystemOnce,
            world_serialization::WorldSerializationPlugin,
        };
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            WorldSerializationPlugin,
            TransformPlugin,
            BuildingSceneTypesPlugin,
        ))
        .init_asset::<Mesh>()
        .add_systems(Update, fade);
        app.world_mut()
            .spawn((Camera3d::default(), Transform::IDENTITY));
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::from_length(2.));
        let mut source = World::new();
        source.spawn((Mesh3d(mesh), Transform::IDENTITY, Visibility::Inherited));
        let asset = app
            .world()
            .resource::<AssetServer>()
            .add(WorldAsset::new(source));
        let owner = app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let owner = commands
                    .spawn((
                        BuildingInstance {
                            kind: 0,
                            lod: 2,
                            proof: false,
                        },
                        Transform::IDENTITY,
                        Visibility::Inherited,
                    ))
                    .id();
                let group = root(&mut commands, owner, asset.clone(), false);
                commands.entity(owner).insert(Instance {
                    active: group,
                    pending: None,
                    retiring: None,
                    blend: 1.,
                });
                owner
            })
            .unwrap();
        // Consume the owner's initial Changed tick before waiting for real instance readiness.
        app.update();
        for _ in 0..8 {
            app.update();
        }
        let group = app.world().get::<Instance>(owner).unwrap().active;
        assert!(
            app.world()
                .get::<bevy::world_serialization::WorldInstance>(group)
                .is_some()
        );
        let parts: Vec<_> = app
            .world_mut()
            .query::<(Entity, &Part)>()
            .iter(app.world())
            .filter(|(_, p)| p.owner == owner)
            .map(|(e, _)| e)
            .collect();
        assert_eq!(parts.len(), 1);
        assert_eq!(
            app.world()
                .get::<VisibilityRange>(parts[0])
                .unwrap()
                .end_margin,
            650.0..750.0
        );
        assert!(app.world().get::<FadePending>(group).is_none());
        assert!(
            app.world()
                .get::<super::super::distance::Bounds>(owner)
                .is_some()
        );
    }
    #[test]
    fn ready_parts_initialize_late_and_overview_updates_stable_owners() {
        let mut app = App::new();
        let (owner, group, part) = fixture(&mut app);
        app.update();
        assert_eq!(
            app.world().get::<VisibilityRange>(part).unwrap().end_margin,
            650.0..750.0
        );
        assert!(app.world().get::<FadePending>(group).is_none());
        app.update();
        let late = app
            .world_mut()
            .spawn((
                ChildOf(group),
                Part { owner, group },
                VisibilityRange::abrupt(0., 0.),
            ))
            .id();
        app.world_mut().entity_mut(group).insert(FadePending);
        app.update();
        assert_eq!(
            app.world().get::<VisibilityRange>(late).unwrap().end_margin,
            650.0..750.0
        );
        let camera = app
            .world_mut()
            .query_filtered::<Entity, With<Camera3d>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .y = 200.;
        app.update();
        for entity in [part, late] {
            assert_eq!(
                app.world()
                    .get::<VisibilityRange>(entity)
                    .unwrap()
                    .end_margin,
                19000.0..20000.0
            );
        }
    }
    #[test]
    fn paired_fades_and_pending_cancellation_keep_original_lifecycle() {
        let mut app = App::new();
        let (owner, old, outgoing) = fixture(&mut app);
        app.update();
        let incoming_group = app.world_mut().spawn((ChildOf(owner), FadePending)).id();
        let incoming = app
            .world_mut()
            .spawn((
                ChildOf(incoming_group),
                Part {
                    owner,
                    group: incoming_group,
                },
                VisibilityRange::abrupt(0., 0.),
            ))
            .id();
        app.world_mut().get_mut::<Instance>(owner).unwrap().pending = Some((0, incoming_group));
        app.update();
        // Hidden pending geometry must not acquire an active or retiring fade.
        assert!(app.world().get::<TemporalFade>(incoming).is_none());
        assert_eq!(
            app.world()
                .get::<VisibilityRange>(incoming)
                .unwrap()
                .end_margin,
            0.0..0.0
        );
        {
            let mut state = app.world_mut().get_mut::<Instance>(owner).unwrap();
            state.active = incoming_group;
            state.pending = None;
            state.retiring = Some((2, old));
            state.blend = 0.;
        }
        for blend in [0., 0.5, 0.998, 1.] {
            app.world_mut().get_mut::<Instance>(owner).unwrap().blend = blend;
            app.update();
            if blend < 0.999 {
                let fade = app.world().get::<TemporalFade>(incoming).unwrap();
                assert_eq!(fade.weight, blend);
                assert!(fade.incoming);
            } else {
                assert!(app.world().get::<TemporalFade>(incoming).is_none());
                assert_eq!(
                    app.world()
                        .get::<VisibilityRange>(incoming)
                        .unwrap()
                        .end_margin,
                    650.0..750.0
                );
            }
            if 1. - blend < 0.999 {
                let fade = app.world().get::<TemporalFade>(outgoing).unwrap();
                assert_eq!(fade.weight, 1. - blend);
                assert!(!fade.incoming);
            }
        }
        app.world_mut().despawn(old);
        app.world_mut().get_mut::<Instance>(owner).unwrap().retiring = None;
        let cancelled = app.world_mut().spawn((ChildOf(owner), FadePending)).id();
        app.world_mut().get_mut::<Instance>(owner).unwrap().pending = Some((1, cancelled));
        app.world_mut().despawn(cancelled);
        app.world_mut().get_mut::<Instance>(owner).unwrap().pending = None;
        app.update();
        assert!(app.world().get::<TemporalFade>(incoming).is_none());
    }
    #[test]
    fn settled_and_zero_delta_blends_do_not_mark_instances_changed() {
        fn step(mut commands: Commands, mut instances: Query<&mut Instance>) {
            for mut state in &mut instances {
                if let Some(old) = advance_blend(&mut state, 0.) {
                    commands.entity(old).despawn();
                }
            }
        }
        let mut app = App::new();
        app.add_systems(Update, step);
        let group = app.world_mut().spawn_empty().id();
        let owner = app
            .world_mut()
            .spawn(Instance {
                active: group,
                pending: None,
                retiring: None,
                blend: 1.,
            })
            .id();
        app.update();
        let before = app
            .world()
            .entity(owner)
            .get_ref::<Instance>()
            .unwrap()
            .last_changed();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            before,
            app.world()
                .entity(owner)
                .get_ref::<Instance>()
                .unwrap()
                .last_changed()
        );
        app.world_mut().get_mut::<Instance>(owner).unwrap().blend = 0.5;
        let paused = app
            .world()
            .entity(owner)
            .get_ref::<Instance>()
            .unwrap()
            .last_changed();
        app.update();
        app.update();
        assert_eq!(
            paused,
            app.world()
                .entity(owner)
                .get_ref::<Instance>()
                .unwrap()
                .last_changed()
        );
        let old = app.world_mut().spawn_empty().id();
        {
            let mut state = app.world_mut().get_mut::<Instance>(owner).unwrap();
            state.blend = 1.;
            state.retiring = Some((2, old));
        }
        app.update();
        assert!(app.world().get_entity(old).is_err());
        assert!(
            app.world()
                .get::<Instance>(owner)
                .unwrap()
                .retiring
                .is_none()
        );
    }
}
