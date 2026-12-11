//! Authored prop presentation. Physical owners and the accepted ragdoll are never modified.
use bevy::{
    asset::io::AssetSourceBuilder, camera::visibility::NoFrustumCulling,
    mesh::skinning::SkinnedMesh, prelude::*, transform::helper::TransformHelper,
};
use rr_content::props::{Catalog, Prop};
use std::collections::{HashMap, HashSet};

mod lod;

pub const JSON: &str = include_str!("../content/props.json");
pub fn register_assets(app: &mut App) {
    let packaged = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("assets/props")));
    let source = packaged.filter(|p| p.is_dir()).unwrap_or_else(|| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("art/props/mesh_assets")
    });
    app.register_asset_source(
        "props",
        AssetSourceBuilder::platform_default(&source.to_string_lossy(), None),
    );
}

pub struct PropArt {
    pub catalog: Catalog,
    pub server: Option<AssetServer>,
}
impl PropArt {
    pub fn load(server: &AssetServer) -> Option<Self> {
        (std::env::var("ROADDASH_LEGACY_PROPS").as_deref() != Ok("1")).then(|| Self {
            catalog: Catalog::from_json(JSON).expect("validated visual props"),
            server: Some(server.clone()),
        })
    }
    fn scene(&self, path: String) -> Handle<WorldAsset> {
        self.server
            .as_ref()
            .map(|s| s.load(path))
            .unwrap_or_default()
    }
    pub fn named(&self, name: &str) -> &Prop {
        self.catalog
            .records
            .iter()
            .find(|p| p.name == name)
            .expect("known prop name")
    }
    pub fn choose(&self, builder: &str, seed: usize) -> &Prop {
        let count = self
            .catalog
            .records
            .iter()
            .filter(|p| p.builder == builder)
            .count();
        self.catalog
            .records
            .iter()
            .filter(|p| p.builder == builder)
            .nth(seed % count)
            .expect("known semantic prop builder")
    }
    pub fn visual(
        &self,
        commands: &mut Commands,
        prop: &Prop,
        transform: Transform,
        family: &'static str,
    ) -> Entity {
        self.visual_with_range(commands, prop, transform, family, None)
    }
    fn visual_with_range(
        &self,
        commands: &mut Commands,
        prop: &Prop,
        transform: Transform,
        family: &'static str,
        range: Option<bevy::camera::visibility::VisibilityRange>,
    ) -> Entity {
        let owner = commands
            .spawn((
                Name::new(format!("prop {} / {}", prop.id, prop.name)),
                transform,
                Visibility::default(),
            ))
            .id();
        let active = lod::group(
            commands,
            owner,
            self.scene(format!("props://{}#Scene0", prop.files[2])),
            false,
        );
        let mut lod_range = LodRange::for_builder(&prop.builder);
        if let Some(range) = &range {
            lod_range.limit = range.end_margin.end;
        }
        commands.entity(owner).insert(PropVisual {
            id: prop.id.clone(),
            files: prop.files.clone(),
            lod: 2,
            lod_range,
            family,
            active,
            pending: None,
            range,
        });
        owner
    }
    pub(crate) fn fitted_transform(
        prop: &Prop,
        base: Vec3,
        rotation: Quat,
        size: Vec3,
    ) -> Transform {
        let scale = size / Vec3::from_array(prop.size);
        let offset = Vec3::new(
            -prop.center[0],
            prop.size[1] * 0.5 - prop.center[1],
            -prop.center[2],
        ) * scale;
        Transform::from_translation(base + rotation * offset)
            .with_rotation(rotation)
            .with_scale(scale)
    }
    pub fn fitted(
        &self,
        commands: &mut Commands,
        prop: &Prop,
        base: Vec3,
        rotation: Quat,
        size: Vec3,
        family: &'static str,
    ) -> Entity {
        self.visual(
            commands,
            prop,
            Self::fitted_transform(prop, base, rotation, size),
            family,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn fitted_with_range(
        &self,
        commands: &mut Commands,
        prop: &Prop,
        base: Vec3,
        rotation: Quat,
        size: Vec3,
        family: &'static str,
        range: bevy::camera::visibility::VisibilityRange,
    ) -> Entity {
        self.visual_with_range(
            commands,
            prop,
            Self::fitted_transform(prop, base, rotation, size),
            family,
            Some(range),
        )
    }
    pub fn vehicle_model(&self, seed: usize) -> &Prop {
        self.catalog
            .traffic_vehicle(seed)
            .expect("known original traffic model")
    }
    pub fn vehicle(&self, commands: &mut Commands, seed: usize) -> Entity {
        let p = self.vehicle_model(seed);
        self.fitted(
            commands,
            p,
            crate::vehicle_profiles::FIT_BASE,
            Quat::IDENTITY,
            crate::vehicle_profiles::FIT_SIZE,
            "traffic",
        )
    }
    pub fn skin(&self, commands: &mut Commands, prop: &Prop, drivers: &[Entity]) -> Entity {
        assert_eq!(prop.bones, drivers.len());
        commands
            .spawn((
                Name::new(format!("prop actor skin {}", prop.name)),
                WorldAssetRoot(self.scene(format!("props://{}#Scene0", prop.skin_files[0]))),
                Transform::IDENTITY,
                Visibility::default(),
                ActorBinding {
                    drivers: drivers.to_vec(),
                    files: prop.skin_files.clone(),
                    lod: 0,
                },
                ActorAppearance(prop.name.clone()),
            ))
            .id()
    }
}
#[derive(Component)]
pub struct PropVisual {
    pub id: String,
    files: [String; 3],
    lod: usize,
    lod_range: LodRange,
    pub family: &'static str,
    active: Entity,
    pending: Option<(usize, Entity)>,
    range: Option<bevy::camera::visibility::VisibilityRange>,
}
#[derive(Clone, Copy)]
struct LodRange {
    high: f32,
    middle: f32,
    limit: f32,
}
impl LodRange {
    fn for_builder(builder: &str) -> Self {
        let (high, middle, limit) = match builder {
            "broadleaf" | "conifer" | "bare_tree" | "palm" => (27., 76., 470.),
            "rock_cluster" | "rubble_pile" | "shrub" | "stump" | "log_stack" => (23., 65., 350.),
            _ => (32., 95., 500.),
        };
        Self {
            high,
            middle,
            limit,
        }
    }

    fn select(self, current: usize, distance_squared: f32) -> Option<usize> {
        let next = if distance_squared < self.high.powi(2) {
            0
        } else if distance_squared < self.middle.powi(2) {
            1
        } else {
            2
        };
        let change = match (current, next) {
            (0, next) if next > 0 => distance_squared > (self.high + 4.).powi(2),
            (1, 0) => distance_squared < (self.high - 4.).powi(2),
            (1, 2) => distance_squared > (self.middle + 10.).powi(2),
            (2, next) if next < 2 => distance_squared < (self.middle - 10.).powi(2),
            _ => false,
        };
        change.then_some(next)
    }
}

// Cosmetic lease: the already ready scene is never parented to a retiring body.
#[derive(Component)]
struct CowSkinLease {
    owner: Entity,
    original_parent: Entity,
    original_local: Transform,
    original_visibility: Visibility,
    original_drivers: Vec<Entity>,
    bodies: Vec<Entity>,
    ragdoll_drivers: Vec<Entity>,
    scene: bevy::asset::AssetId<WorldAsset>,
    instance: bevy::world_serialization::InstanceId,
    invalid_reported: bool,
}

#[derive(Resource, Default)]
struct CowSkinLeaseIndex(HashMap<Entity, Entity>);

/// Read-only visual attribution for the existing NPC or an exact member of its
/// current physical batch. This adds no physical ownership/body components.
pub(crate) fn leased_cow_skin_root(world: &World, member: Entity) -> Option<Entity> {
    let owner = world
        .get::<crate::recovery::OwnedBody>(member)
        .map_or(member, |body| body.owner);
    let root = *world.get_resource::<CowSkinLeaseIndex>()?.0.get(&owner)?;
    let lease = world.get::<CowSkinLease>(root)?;
    let binding = world.get::<ActorBinding>(root)?;
    if lease.owner != owner
        || lease.invalid_reported
        || (member != owner && lease.bodies.first() != Some(&member))
        || binding.drivers != lease.ragdoll_drivers
        || binding.drivers.len() != 10
    {
        return None;
    }
    let npc = world.get::<crate::npc::Npc>(owner)?;
    if npc.kind != crate::npc::NpcKind::Cow
        || npc.parts != lease.bodies
        || world.get::<crate::environment::Cow>(owner).is_none()
        || world.get::<ChildOf>(lease.original_parent)?.parent() != owner
        || world.get::<WorldAssetRoot>(root)?.id() != lease.scene
        || **world.get::<bevy::world_serialization::WorldInstance>(root)? != lease.instance
        || !world
            .get_resource::<bevy::world_serialization::WorldInstanceSpawner>()?
            .instance_is_ready(lease.instance)
    {
        return None;
    }
    for (&driver, &body) in binding.drivers.iter().zip(&lease.bodies) {
        let parent = world.get::<ChildOf>(driver)?.parent();
        if world.get::<crate::runtime::VisualRoot>(parent)?.owner != body
            || world.get::<ChildOf>(parent)?.parent() != body
            || world.get::<crate::recovery::OwnedBody>(body)?.owner != owner
        {
            return None;
        }
    }
    Some(root)
}

pub(crate) fn cow_scene_ready(world: &World, root: Entity) -> bool {
    let Some(scene) = world.get::<WorldAssetRoot>(root) else {
        return false;
    };
    let Some(instance) = world.get::<bevy::world_serialization::WorldInstance>(root) else {
        return false;
    };
    if !world
        .get_resource::<AssetServer>()
        .is_some_and(|server| server.is_loaded_with_dependencies(scene.id()))
        || !world
            .get_resource::<bevy::world_serialization::WorldInstanceSpawner>()
            .is_some_and(|spawner| spawner.instance_is_ready(**instance))
    {
        return false;
    }
    let Some(meshes) = world.get_resource::<Assets<Mesh>>() else {
        return false;
    };
    let Some(materials) = world.get_resource::<Assets<StandardMaterial>>() else {
        return false;
    };
    let Some(binds) =
        world.get_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
    else {
        return false;
    };
    let mut stack = vec![root];
    let mut count = 0;
    let mut visited = 0;
    while let Some(entity) = stack.pop() {
        visited += 1;
        if visited > 4096 {
            return false;
        }
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter());
        }
        let Some(mesh) = world.get::<Mesh3d>(entity) else {
            continue;
        };
        let Some(material) = world.get::<MeshMaterial3d<StandardMaterial>>(entity) else {
            return false;
        };
        let Some(geometry) = meshes.get(&mesh.0) else {
            return false;
        };
        let Some(material_asset) = materials.get(&material.0) else {
            return false;
        };
        if world
            .get_resource::<crate::material_detail::Queue>()
            .is_some_and(|queue| !queue.material_ready(material.0.id()))
            || (material_asset.normal_map_texture.is_some()
                && !geometry.contains_attribute(Mesh::ATTRIBUTE_TANGENT))
        {
            return false;
        }
        let Some(skin) = world.get::<SkinnedMesh>(entity) else {
            return false;
        };
        if skin.joints.len() != 10
            || binds
                .get(&skin.inverse_bindposes)
                .is_none_or(|bind| bind.len() != 10)
        {
            return false;
        }
        let mut distinct = HashSet::new();
        for (index, &joint) in skin.joints.iter().enumerate() {
            if !distinct.insert(joint)
                || world
                    .get::<bevy_rapier3d::prelude::RigidBody>(joint)
                    .is_some()
                || world.get::<Transform>(joint).is_none()
                || !world
                    .get::<Name>(joint)
                    .is_some_and(|name| name.as_str() == format!("prop_visual_joint_{index}"))
            {
                return false;
            }
            // The actual joint must belong to this scene, not a similarly named foreign rig.
            let mut ancestor = joint;
            let mut owned = false;
            for _ in 0..64 {
                let Some(parent) = world.get::<ChildOf>(ancestor) else {
                    break;
                };
                ancestor = parent.parent();
                if ancestor == root {
                    owned = true;
                    break;
                }
            }
            if !owned {
                return false;
            }
        }
        count += 1;
    }
    count != 0
}

fn lease_cow_skin(
    world: &mut World,
    bodies: &[Entity],
    drivers: &[Entity],
    appearance: &str,
    files: &[String],
) -> Result<Entity, &'static str> {
    use bevy_rapier3d::prelude::*;
    let Some(&body) = bodies.first() else {
        return Err("missing cow torso");
    };
    let Some(owner) = world
        .get::<crate::recovery::OwnedBody>(body)
        .map(|owned| owned.owner)
    else {
        return Err("missing physical owner");
    };
    if bodies.len() != 10
        || drivers.len() != 10
        || !world
            .get::<crate::npc::Npc>(owner)
            .is_some_and(|npc| npc.kind == crate::npc::NpcKind::Cow && npc.parts == bodies)
        || world.get::<crate::environment::Cow>(owner).is_none()
        || !world
            .get::<ActorAppearance>(owner)
            .is_some_and(|a| a.0 == appearance)
        || bodies.iter().copied().collect::<HashSet<_>>().len() != 10
        || bodies.iter().any(|&entity| {
            !world
                .get::<crate::recovery::OwnedBody>(entity)
                .is_some_and(|owned| owned.owner == owner)
        })
    {
        return Err("cow owner/physical registry mismatch");
    }
    let mut distinct_drivers = HashSet::new();
    for (&driver, &physical) in drivers.iter().zip(bodies) {
        let Some(parent) = world.get::<ChildOf>(driver).map(ChildOf::parent) else {
            return Err("missing visual driver parent");
        };
        if !distinct_drivers.insert(driver)
            || world.get::<Transform>(driver).is_none()
            || world.get::<RigidBody>(driver).is_some()
            || world.get::<Collider>(driver).is_some()
            || !world
                .get::<crate::runtime::VisualRoot>(parent)
                .is_some_and(|visual| visual.owner == physical)
            || !world
                .get::<ChildOf>(parent)
                .is_some_and(|p| p.parent() == physical)
        {
            return Err("foreign physical visual driver");
        }
    }
    let mut query = world.query::<(Entity, &ActorBinding, &ChildOf)>();
    let candidates: Vec<_> = query
        .iter(world)
        .filter_map(|(root, binding, parent)| {
            let parent = parent.parent();
            (binding.files == files
                && binding.drivers.len() == 10
                && world.get::<CowSkinLease>(root).is_none()
                && world.get::<RigidBody>(root).is_none()
                && world
                    .get::<crate::runtime::VisualRoot>(parent)
                    .is_some_and(|visual| visual.owner == owner)
                && world
                    .get::<ChildOf>(parent)
                    .is_some_and(|p| p.parent() == owner)
                && binding.drivers.iter().all(|&driver| {
                    world
                        .get::<ChildOf>(driver)
                        .is_some_and(|p| p.parent() == owner)
                        && world.get::<Transform>(driver).is_some()
                        && world.get::<RigidBody>(driver).is_none()
                        && world.get::<Collider>(driver).is_none()
                }))
            .then_some((root, parent))
        })
        .collect();
    if candidates.len() != 1 {
        return Err("expected one original cow skin");
    }
    let (root, original_parent) = candidates[0];
    if !cow_scene_ready(world, root) {
        return Err("original cow scene not actually ready/compatible");
    }
    let Some(original_local) = world.get::<Transform>(root).copied() else {
        return Err("missing original skin pose");
    };
    let Some(original_visibility) = world.get::<Visibility>(root).copied() else {
        return Err("missing original skin visibility");
    };
    let scene = world
        .get::<WorldAssetRoot>(root)
        .ok_or("missing scene")?
        .id();
    let instance = **world
        .get::<bevy::world_serialization::WorldInstance>(root)
        .ok_or("missing instance")?;
    let original_binding = world.get::<ActorBinding>(root).ok_or("missing binding")?;
    let original_drivers = original_binding.drivers.clone();
    let lod = original_binding.lod;
    if original_drivers
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .len()
        != 10
    {
        return Err("duplicate original driver");
    }
    world
        .get_mut::<ActorBinding>(root)
        .ok_or("missing binding")?
        .drivers = drivers.to_vec();
    world
        .entity_mut(root)
        .remove::<ChildOf>()
        .insert(CowSkinLease {
            owner,
            original_parent,
            original_local,
            original_visibility,
            original_drivers,
            bodies: bodies.to_vec(),
            ragdoll_drivers: drivers.to_vec(),
            scene,
            instance,
            invalid_reported: false,
        });
    world.init_resource::<CowSkinLeaseIndex>();
    world
        .resource_mut::<CowSkinLeaseIndex>()
        .0
        .insert(owner, root);
    debug!(
        ?owner,
        ?root,
        ?scene,
        ?instance,
        lod,
        ?bodies,
        ?drivers,
        "Cow ready skin leased"
    );
    Ok(root)
}

/// Queue attachment at the ordinary Update presentation boundary. A validated
/// lease creates no new asset request, scene root or instance. Legacy/non-original
/// callers retain the original fresh-skin path; they do not claim lease success.
pub(crate) fn cow_skin_or_lease(
    commands: &mut Commands,
    props: &PropArt,
    name: &str,
    bodies: &[Entity],
    drivers: Vec<Entity>,
) {
    let prop = props.named(name);
    assert_eq!(prop.bones, drivers.len());
    let files = prop.skin_files.clone();
    let appearance = prop.name.clone();
    let server = props.server.clone();
    let bodies = bodies.to_vec();
    commands.queue(move |world: &mut World| {
        match lease_cow_skin(world, &bodies, &drivers, &appearance, &files) {
            Ok(_) => return,
            Err(reason) => debug!("Cow ready-skin lease unavailable: {reason}; retaining legacy fresh presentation path"),
        }
        if bodies.iter().any(|&body| world.get_entity(body).is_err()) { return; }
        let handle = server.as_ref().map(|server| server.load(format!("props://{}#Scene0",files[0]))).unwrap_or_default();
        let root = world.spawn((Name::new(format!("prop actor skin {appearance}")),WorldAssetRoot(handle),Transform::IDENTITY,Visibility::default(),ActorBinding { drivers, files, lod:0 },ActorAppearance(appearance))).id();
        world.entity_mut(bodies[0]).add_child(root);
    });
}

#[allow(clippy::type_complexity)]
fn reconcile_cow_skin_leases(
    mut commands: Commands,
    mut index: Option<ResMut<CowSkinLeaseIndex>>,
    mut roots: Query<(
        Entity,
        &mut CowSkinLease,
        &mut ActorBinding,
        Option<&WorldAssetRoot>,
        Option<&bevy::world_serialization::WorldInstance>,
    )>,
    npcs: Query<&crate::npc::Npc>,
    alive: Query<()>,
) {
    if let Some(index) = index.as_deref_mut() {
        index.0.retain(|owner, root| {
            alive.contains(*owner)
                && roots
                    .get(*root)
                    .is_ok_and(|(_, lease, ..)| lease.owner == *owner)
        });
    }
    for (root, mut lease, mut binding, scene, instance) in &mut roots {
        let Ok(npc) = npcs.get(lease.owner) else {
            commands.entity(root).despawn();
            continue;
        };
        if !alive.contains(lease.original_parent) {
            if let Some(index) = index.as_deref_mut() {
                index.0.remove(&lease.owner);
            }
            commands.entity(root).despawn();
            continue;
        }
        if scene.is_none_or(|scene| scene.id() != lease.scene)
            || instance.is_none_or(|instance| **instance != lease.instance)
        {
            if !lease.invalid_reported {
                error!("Leased cow skin scene identity changed: {root:?}");
                lease.invalid_reported = true;
                if let Some(index) = index.as_deref_mut() {
                    index.0.remove(&lease.owner);
                }
            }
            commands.entity(root).insert(Visibility::Hidden);
            continue;
        }
        if npc.active() || npc.retired_awaiting_clear {
            if lease.original_drivers.iter().any(|&e| !alive.contains(e)) {
                if let Some(index) = index.as_deref_mut() {
                    index.0.remove(&lease.owner);
                }
                commands.entity(root).despawn();
                continue;
            }
            binding.drivers.clone_from(&lease.original_drivers);
            debug!(owner = ?lease.owner, ?root, scene = ?lease.scene, instance = ?lease.instance,
                lod = binding.lod, original_parent = ?lease.original_parent,
                retired_awaiting_clear = npc.retired_awaiting_clear,
                drivers = ?binding.drivers, "Cow ready skin return queued (standing or retired hidden owner)");
            if let Some(index) = index.as_deref_mut() {
                index.0.remove(&lease.owner);
            }
            commands
                .entity(root)
                .insert((
                    ChildOf(lease.original_parent),
                    lease.original_local,
                    // Retired is a normal hidden wait stage. An explicit Visible
                    // child must not bypass the still-hidden original NPC owner.
                    if npc.retired_awaiting_clear && lease.original_visibility != Visibility::Hidden
                    {
                        Visibility::Inherited
                    } else {
                        lease.original_visibility
                    },
                ))
                .remove::<CowSkinLease>();
        } else if npc.parts != lease.bodies
            || binding.drivers != lease.ragdoll_drivers
            || binding.drivers.iter().any(|&e| !alive.contains(e))
        {
            if !lease.invalid_reported {
                error!("Leased cow skin lost downed visual drivers: {root:?}");
                lease.invalid_reported = true;
                if let Some(index) = index.as_deref_mut() {
                    index.0.remove(&lease.owner);
                }
            }
            commands.entity(root).insert(Visibility::Hidden);
        }
    }
}

#[allow(clippy::type_complexity)]
fn position_leased_cow_skins(
    leases: Query<(Entity, &ActorBinding, &CowSkinLease)>,
    mut transforms: ParamSet<(
        TransformHelper,
        Query<
            &mut Transform,
            (
                With<CowSkinLease>,
                Without<bevy_rapier3d::prelude::RigidBody>,
            ),
        >,
    )>,
    mut updates: Local<Vec<(Entity, Transform)>>,
) {
    updates.clear();
    {
        let helper = transforms.p0();
        for (root, binding, lease) in &leases {
            if lease.invalid_reported {
                continue;
            }
            if let Some(&driver) = binding.drivers.first()
                && let Ok(displayed) = helper.compute_global_transform(driver)
            {
                updates.push((root, displayed.compute_transform()));
            }
        }
    }
    let mut poses = transforms.p1();
    for (entity, pose) in updates.drain(..) {
        if let Ok(mut local) = poses.get_mut(entity) {
            *local = pose;
        }
    }
}

#[derive(Component, Clone)]
pub struct ActorAppearance(pub String);
#[derive(Component)]
pub(crate) struct ActorBinding {
    drivers: Vec<Entity>,
    files: Vec<String>,
    lod: usize,
}
impl ActorBinding {
    pub(crate) fn snapshot(&self) -> (&[Entity], &str) {
        (&self.drivers, &self.files[self.lod])
    }
}
#[derive(Resource, Default)]
struct SceneCache(HashMap<String, Handle<WorldAsset>>);
#[derive(Resource, Default)]
pub struct PropStats {
    pub rendered: usize,
    pub skins: usize,
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn drive_actor_skins(
    mut commands: Commands,
    bindings: Query<(Entity, &ActorBinding, &Visibility)>,
    children: Query<&Children>,
    skins: Query<(&SkinnedMesh, Option<&NoFrustumCulling>)>,
    parents: Query<&ChildOf>,
    mut transforms: ParamSet<(
        TransformHelper,
        Query<&mut Transform, Without<bevy_rapier3d::prelude::RigidBody>>,
    )>,
    mut updates: Local<Vec<(Entity, Transform)>>,
    mut seen: Local<HashSet<Entity>>,
) {
    updates.clear();
    {
        let helper = transforms.p0();
        for (root, binding, visible) in &bindings {
            if *visible == Visibility::Hidden {
                continue;
            }
            seen.clear();
            for child in children.iter_descendants(root) {
                let Ok((skin, no_culling)) = skins.get(child) else {
                    continue;
                };
                if no_culling.is_none() {
                    commands.entity(child).insert(NoFrustumCulling);
                }
                for (&joint, &driver) in skin.joints.iter().zip(&binding.drivers) {
                    if !seen.insert(joint) {
                        continue;
                    }
                    assert!(
                        !binding.drivers.contains(&joint),
                        "visual skin cannot write authoritative drivers"
                    );
                    let Ok(world) = helper.compute_global_transform(driver) else {
                        continue;
                    };
                    let Ok(parent) = parents.get(joint) else {
                        continue;
                    };
                    let Ok(parent_world) = helper.compute_global_transform(parent.parent()) else {
                        continue;
                    };
                    updates.push((
                        joint,
                        Transform::from_matrix(
                            parent_world.to_matrix().inverse() * world.to_matrix(),
                        ),
                    ));
                }
            }
        }
    }
    let mut query = transforms.p1();
    for (joint, pose) in updates.drain(..) {
        if let Ok(mut t) = query.get_mut(joint) {
            *t = pose;
        }
    }
}

#[allow(clippy::type_complexity)]
fn actor_lods(
    server: Res<AssetServer>,
    mut cache: ResMut<SceneCache>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut actors: Query<(
        &GlobalTransform,
        &mut ActorBinding,
        &mut WorldAssetRoot,
        &mut Visibility,
        Option<&CowSkinLease>,
    )>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for (transform, mut binding, mut scene, mut visible, lease) in &mut actors {
        let distance = transform.translation().distance(camera.translation());
        visible.set_if_neq(
            if distance > 250.0 || lease.is_some_and(|lease| lease.invalid_reported) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
        if lease.is_some() {
            continue;
        }
        let next = if distance > 90.0 {
            1
        } else if distance < 70.0 {
            0
        } else {
            binding.lod
        };
        if next != binding.lod {
            let path = format!("props://{}#Scene0", binding.files[next]);
            let handle = cache
                .0
                .entry(path.clone())
                .or_insert_with(|| server.load(path))
                .clone();
            if server.is_loaded_with_dependencies(handle.id()) {
                scene.0 = handle;
                binding.lod = next;
            }
        }
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PropLods;
pub struct PropPlugin;

#[allow(clippy::too_many_arguments)]
fn record_native_intake(
    mut exits: MessageReader<AppExit>,
    track: Res<crate::track::Track>,
    art: Res<crate::world::Art>,
    props: Query<&PropVisual>,
    actors: Query<&ActorAppearance, With<ActorBinding>>,
    skins: Query<&SkinnedMesh>,
) {
    if exits.read().next().is_none()
        || !std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--world-survey" | "--actor-smoke-test" | "--smoke-test"
            )
        })
    {
        return;
    }
    let Some(art) = &art.props else { return };
    let mut ids = std::collections::BTreeSet::new();
    let mut families = std::collections::BTreeMap::new();
    for p in &props {
        ids.insert(p.id.clone());
        *families.entry(p.family).or_insert(0) += 1;
    }
    for a in &actors {
        ids.insert(art.named(&a.0).id.clone());
    }
    let folder = std::path::Path::new("docs/testing/props-in-game");
    std::fs::create_dir_all(folder).expect("native prop evidence folder");
    let report = serde_json::json!({"track":track.definition.id,"selected_ids":ids,"families":families,"actor_bindings":actors.iter().count(),"loaded_skinned_meshes_including_riders":skins.iter().count(),"production_art_approval":false});
    std::fs::write(
        folder.join(format!("native-{}.json", track.definition.id.as_str())),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .expect("native prop evidence");
}
#[derive(Component)]
struct StyledHuman;
#[derive(Resource, Default)]
struct HumanStyleCache {
    meshes: HashMap<AssetId<Mesh>, Handle<Mesh>>,
    materials: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
}
#[allow(clippy::type_complexity)]
fn style_humans(
    mut commands: Commands,
    bindings: Query<(Entity, &ActorBinding)>,
    children: Query<&Children>,
    mut visuals: Query<
        (&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>),
        (With<SkinnedMesh>, Without<StyledHuman>),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<HumanStyleCache>,
) {
    for (root, binding) in &bindings {
        if binding.drivers.len() != 11 {
            continue;
        } // Cow presentation is unchanged.
        for entity in children.iter_descendants(root) {
            let Ok((mut mesh, mut material)) = visuals.get_mut(entity) else {
                continue;
            };
            let mesh_id = mesh.0.id();
            let material_id = material.0.id();
            let Some(source_mesh) = meshes.get(mesh_id) else {
                continue;
            };
            let Some(source_material) = materials.get(material_id) else {
                continue;
            };
            let mut new_mesh = source_mesh.clone();
            let mut new_material = source_material.clone();
            let replacement = cache
                .meshes
                .entry(mesh_id)
                .or_insert_with(|| {
                    new_mesh.duplicate_vertices();
                    new_mesh.compute_flat_normals();
                    meshes.add(new_mesh)
                })
                .clone();
            let finish = cache
                .materials
                .entry(material_id)
                .or_insert_with(|| {
                    new_material.metallic = 0.;
                    new_material.perceptual_roughness = 0.95;
                    new_material.reflectance = 0.12;
                    new_material.normal_map_texture = None;
                    materials.add(new_material)
                })
                .clone();
            mesh.0 = replacement;
            material.0 = finish;
            commands.entity(entity).insert(StyledHuman);
        }
    }
}
impl Plugin for PropPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<SkinnedMesh>()
            .init_resource::<SceneCache>()
            .init_resource::<PropStats>()
            .init_resource::<HumanStyleCache>()
            .add_systems(
                Update,
                reconcile_cow_skin_leases
                    .after(crate::npc::attach_pending)
                    .before(PropLods),
            )
            .add_systems(Update, style_humans.after(PropLods))
            .add_systems(Update, (lod::update, actor_lods).chain().in_set(PropLods))
            .add_systems(
                PostUpdate,
                lod::visibility
                    .after(bevy::transform::TransformSystems::Propagate)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            )
            .add_systems(Last, record_native_intake)
            .add_systems(
                PostUpdate,
                (position_leased_cow_skins, drive_actor_skins)
                    .chain()
                    .after(crate::runtime::interpolate_visuals)
                    .before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

pub fn dress_city(commands: &mut Commands, art: &PropArt, city: &rr_content::city::CityPlan) {
    use bevy_rapier3d::prelude::*;
    let mut index = 0;
    for chunk in &city.chunks {
        for (name, center, size, _) in &chunk.boxes {
            let center = Vec3::from_array(*center);
            let size = Vec3::from_array(*size);
            match name.as_str() {
                "trunk" => {
                    let tree = art.choose(
                        if index % 4 == 0 {
                            "conifer"
                        } else {
                            "broadleaf"
                        },
                        index,
                    );
                    art.fitted(
                        commands,
                        tree,
                        Vec3::new(center.x, 0.16, center.z),
                        Quat::IDENTITY,
                        Vec3::new(2.2, 5.3, 2.2),
                        "tree",
                    );
                    index += 1;
                }
                "lamp" => {
                    let lamp = art.choose("street_lamp", index);
                    art.fitted(
                        commands,
                        lamp,
                        center - Vec3::Y * size.y / 2.0,
                        Quat::from_rotation_y(if center.x > 0.0 {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            -std::f32::consts::FRAC_PI_2
                        }),
                        Vec3::new(0.6, size.y, 0.9),
                        "lamp",
                    );
                }
                _ => {}
            }
        }
    }
    for socket in crate::world_gen::city::props::sockets(&city.config) {
        let prop = art.choose(socket.builder, socket.seed);
        let visual = art.fitted(
            commands,
            prop,
            Vec3::ZERO,
            Quat::IDENTITY,
            socket.size,
            "furniture",
        );
        let owner = commands
            .spawn((
                Name::new(format!("sidewalk {}", prop.name)),
                Transform::from_translation(socket.position).with_rotation(socket.rotation),
                Visibility::default(),
                RigidBody::Fixed,
                crate::world::Obstacle,
                Collider::compound(vec![(
                    Vec3::Y * socket.size.y / 2.0,
                    Quat::IDENTITY,
                    Collider::cuboid(
                        socket.size.x / 2.0,
                        socket.size.y / 2.0,
                        socket.size.z / 2.0,
                    ),
                )]),
                Friction::coefficient(0.7),
            ))
            .id();
        commands.entity(owner).add_child(visual);
    }
}

pub(crate) fn vehicle_is_pickup(seed: usize) -> bool {
    rr_content::props::traffic_builder(seed) == "pickup"
}

#[cfg(test)]
mod cow_lease_tests {
    use super::*;
    use bevy::{
        asset::AssetApp,
        ecs::system::RunSystemOnce,
        mesh::skinning::SkinnedMeshInverseBindposes,
        world_serialization::{WorldInstance, WorldSerializationPlugin},
    };
    use bevy_rapier3d::prelude::*;

    struct Fixture {
        app: App,
        owner: Entity,
        root: Entity,
        original_parent: Entity,
        bodies: Vec<Entity>,
        downed_drivers: Vec<Entity>,
    }
    fn fixture(lod: usize, ready: bool) -> Fixture {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            WorldSerializationPlugin,
            TransformPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .register_type::<Transform>()
        .register_type::<GlobalTransform>()
        .register_type::<bevy::transform::components::TransformTreeChanged>()
        .register_type::<Visibility>()
        .register_type::<InheritedVisibility>()
        .register_type::<ViewVisibility>()
        .register_type::<Name>()
        .register_type::<Children>()
        .register_type::<ChildOf>()
        .register_type::<Mesh3d>()
        .register_type::<MeshMaterial3d<StandardMaterial>>()
        .register_type::<SkinnedMesh>()
        .add_systems(Update, reconcile_cow_skin_leases)
        .add_systems(
            PostUpdate,
            (position_leased_cow_skins, drive_actor_skins)
                .chain()
                .before(bevy::transform::TransformSystems::Propagate),
        );
        let owner = app
            .world_mut()
            .spawn((
                crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                crate::environment::Cow,
                ActorAppearance("COWA2".into()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        let frames: Vec<_> = [Vec3::Y, Vec3::new(1.25, 1.25, 0.)]
            .into_iter()
            .chain([-0.7, 0.7].into_iter().flat_map(|x| {
                [-0.32, 0.32]
                    .into_iter()
                    .flat_map(move |z| [0.55, 0.15].into_iter().map(move |y| Vec3::new(x, y, z)))
            }))
            .collect();
        let original_drivers: Vec<_> = frames
            .iter()
            .map(|&position| {
                app.world_mut()
                    .spawn((
                        Transform::from_translation(position),
                        Visibility::Inherited,
                        ChildOf(owner),
                    ))
                    .id()
            })
            .collect();
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Mesh::from(Cuboid::new(0.2, 0.2, 0.2)));
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let binds = app
            .world_mut()
            .resource_mut::<Assets<SkinnedMeshInverseBindposes>>()
            .add(SkinnedMeshInverseBindposes::from(
                frames
                    .iter()
                    .map(|p| Mat4::from_translation(-*p))
                    .collect::<Vec<_>>(),
            ));
        let mut scene = World::new();
        let joints: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(i, &position)| {
                scene
                    .spawn((
                        Name::new(format!("prop_visual_joint_{i}")),
                        Transform::from_translation(position),
                        Visibility::Inherited,
                    ))
                    .id()
            })
            .collect();
        scene.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            SkinnedMesh {
                inverse_bindposes: binds,
                joints,
            },
            Transform::IDENTITY,
            Visibility::Inherited,
        ));
        // Transform inserts this actual required marker into the source World.
        // TransformPlugin alone does not register its reflection in this small App.
        assert!(
            scene
                .components()
                .get_id(std::any::TypeId::of::<
                    bevy::transform::components::TransformTreeChanged,
                >())
                .is_some()
        );
        {
            let registry = app.world().resource::<AppTypeRegistry>().read();
            for archetype in scene.archetypes().iter() {
                // Match WorldAsset::write_to_world_with: resource archetypes
                // (including the framework IsResource marker) are separate.
                if archetype.is_empty() || archetype.contains(bevy::ecs::resource::IS_RESOURCE) {
                    continue;
                }
                for id in archetype.components() {
                    let component = scene.components().get_info(*id).unwrap();
                    let ty = component.type_id().unwrap();
                    if ty
                        == std::any::TypeId::of::<bevy::ecs::entity_disabling::DefaultQueryFilters>(
                        )
                    {
                        continue;
                    }
                    assert!(
                        registry.get(ty).is_some(),
                        "actual scene component missing reflection: {:?} ({ty:?})",
                        component.name()
                    );
                }
            }
        }
        // Real in-memory WorldAsset through AssetServer: the ordinary SpawnScene
        // schedule creates/remaps the actual instance and actual skin entities.
        let scene_handle = app
            .world()
            .resource::<AssetServer>()
            .add(WorldAsset::new(scene));
        let original_parent = app
            .world_mut()
            .spawn((
                crate::runtime::VisualRoot { owner },
                Transform::IDENTITY,
                Visibility::Inherited,
                ChildOf(owner),
            ))
            .id();
        let root = app
            .world_mut()
            .spawn((
                WorldAssetRoot(scene_handle),
                ActorBinding {
                    drivers: original_drivers,
                    files: vec!["memory-high".into(), "memory-low".into()],
                    lod,
                },
                Transform::IDENTITY,
                Visibility::Inherited,
                ChildOf(original_parent),
            ))
            .id();
        let bodies = app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                crate::npc::cow_ragdoll_physical(
                    &mut commands,
                    owner,
                    &Transform::from_xyz(4., 5., 6.),
                    Vec3::new(2., 0., 3.),
                    Some("COWA2"),
                )
            })
            .unwrap();
        app.world_mut()
            .get_mut::<crate::npc::Npc>(owner)
            .unwrap()
            .parts = bodies.clone();
        // This isolated fixture owns its presentation; don't invoke unrelated Art attachment.
        app.world_mut()
            .entity_mut(bodies[0])
            .remove::<crate::npc::PendingCow>();
        let downed_drivers = bodies
            .iter()
            .map(|&body| {
                app.world_mut()
                    .run_system_once(move |mut commands: Commands| {
                        let driver = commands
                            .spawn((Transform::IDENTITY, Visibility::Inherited))
                            .id();
                        crate::runtime::attach_visuals(&mut commands, body, &[driver]);
                        driver
                    })
                    .unwrap()
            })
            .collect();
        if ready {
            let mut loaded = false;
            for _ in 0..64 {
                app.update();
                if cow_scene_ready(app.world(), root) {
                    loaded = true;
                    break;
                }
            }
            assert!(
                loaded,
                "actual scene did not become ready in bounded updates"
            );
        }
        Fixture {
            app,
            owner,
            root,
            original_parent,
            bodies,
            downed_drivers,
        }
    }
    fn physical_snapshot(world: &World, bodies: &[Entity]) -> Vec<String> {
        bodies
            .iter()
            .map(|&e| {
                format!(
                    "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
                    world.get::<Transform>(e),
                    world.get::<RigidBody>(e),
                    world.get::<Collider>(e),
                    world.get::<Velocity>(e),
                    world.get::<ColliderMassProperties>(e),
                    world.get::<Damping>(e),
                    world.get::<ImpulseJoint>(e),
                    world.get::<Friction>(e),
                    world.get::<Restitution>(e)
                )
            })
            .collect()
    }
    fn lease(f: &mut Fixture) -> Result<Entity, &'static str> {
        lease_cow_skin(
            f.app.world_mut(),
            &f.bodies,
            &f.downed_drivers,
            "COWA2",
            &["memory-high".into(), "memory-low".into()],
        )
    }
    fn root_count(world: &mut World) -> usize {
        world.query::<&WorldAssetRoot>().iter(world).count()
    }
    #[test]
    fn real_ready_instances_both_lods_retarget_restore_without_scene_or_physical_mutation() {
        for lod in 0..2 {
            let mut f = fixture(lod, true);
            let id = **f.app.world().get::<WorldInstance>(f.root).unwrap();
            let handle = f.app.world().get::<WorldAssetRoot>(f.root).unwrap().id();
            let roots = root_count(f.app.world_mut());
            let original = f
                .app
                .world()
                .get::<ActorBinding>(f.root)
                .unwrap()
                .drivers
                .clone();
            let snapshot = physical_snapshot(f.app.world(), &f.bodies);
            assert_eq!(lease(&mut f), Ok(f.root));
            assert!(f.app.world().get::<ChildOf>(f.root).is_none());
            assert_eq!(leased_cow_skin_root(f.app.world(), f.owner), Some(f.root));
            assert_eq!(
                leased_cow_skin_root(f.app.world(), f.bodies[0]),
                Some(f.root)
            );
            for &limb in &f.bodies[1..] {
                assert_eq!(
                    leased_cow_skin_root(f.app.world(), limb),
                    None,
                    "old scene belonged to torso, never to arbitrary limbs"
                );
            }
            let foreign = f
                .app
                .world_mut()
                .spawn((
                    Transform::IDENTITY,
                    crate::recovery::OwnedBody {
                        owner: f.owner,
                        kind: crate::recovery::BodyKind::Ragdoll,
                    },
                ))
                .id();
            assert_eq!(leased_cow_skin_root(f.app.world(), foreign), None);
            f.app.world_mut().despawn(foreign);
            assert_eq!(
                f.app.world().get::<ActorBinding>(f.root).unwrap().drivers,
                f.downed_drivers
            );
            f.app.update();
            assert_eq!(physical_snapshot(f.app.world(), &f.bodies), snapshot);
            assert_eq!(f.app.world().get::<ActorBinding>(f.root).unwrap().lod, lod);
            assert_eq!(**f.app.world().get::<WorldInstance>(f.root).unwrap(), id);
            assert_eq!(
                f.app.world().get::<WorldAssetRoot>(f.root).unwrap().id(),
                handle
            );
            assert_eq!(root_count(f.app.world_mut()), roots);
            assert!(cow_scene_ready(f.app.world(), f.root));
            let displayed = *f
                .app
                .world()
                .get::<GlobalTransform>(f.downed_drivers[0])
                .unwrap();
            assert_eq!(
                *f.app.world().get::<GlobalTransform>(f.root).unwrap(),
                displayed
            );
            let mut skins = f.app.world_mut().query::<&SkinnedMesh>();
            let joints = skins.iter(f.app.world()).next().unwrap().joints.clone();
            for (&joint, &driver) in joints.iter().zip(&f.downed_drivers) {
                let a = f.app.world().get::<GlobalTransform>(joint).unwrap();
                let b = f.app.world().get::<GlobalTransform>(driver).unwrap();
                assert!(
                    (a.translation() - b.translation()).length() < 1e-5,
                    "actual current joint must follow actual displayed body driver"
                );
            }
            // Real fixed retirement applies before the next Update. The leased
            // root survives because it is not a child of physical body0.
            for &body in &f.bodies {
                f.app.world_mut().despawn(body);
            }
            assert!(f.app.world().get_entity(f.root).is_ok());
            f.app
                .world_mut()
                .get_mut::<crate::npc::Npc>(f.owner)
                .unwrap()
                .parts
                .clear();
            f.app.update();
            assert!(f.app.world().get::<CowSkinLease>(f.root).is_none());
            assert!(
                !f.app
                    .world()
                    .resource::<CowSkinLeaseIndex>()
                    .0
                    .contains_key(&f.owner)
            );
            assert_eq!(
                f.app.world().get::<ChildOf>(f.root).unwrap().parent(),
                f.original_parent
            );
            assert_eq!(
                f.app.world().get::<ActorBinding>(f.root).unwrap().drivers,
                original
            );
            assert_eq!(
                *f.app.world().get::<Transform>(f.root).unwrap(),
                Transform::IDENTITY
            );
            assert_eq!(**f.app.world().get::<WorldInstance>(f.root).unwrap(), id);
            assert_eq!(root_count(f.app.world_mut()), roots);
        }
    }
    #[test]
    fn instance_not_spawned_and_actual_corrupt_joint_are_rejected_without_detach() {
        let mut f = fixture(0, false);
        assert!(lease(&mut f).is_err());
        assert_eq!(
            f.app.world().get::<ChildOf>(f.root).unwrap().parent(),
            f.original_parent
        );
        for _ in 0..64 {
            f.app.update();
            if cow_scene_ready(f.app.world(), f.root) {
                break;
            }
        }
        assert!(cow_scene_ready(f.app.world(), f.root));
        let mut query = f.app.world_mut().query::<&SkinnedMesh>();
        let joint = query.iter(f.app.world()).next().unwrap().joints[9];
        f.app
            .world_mut()
            .entity_mut(joint)
            .insert(Name::new("foreign_joint"));
        assert!(lease(&mut f).is_err());
        assert_eq!(
            f.app.world().get::<ChildOf>(f.root).unwrap().parent(),
            f.original_parent
        );
        assert!(f.app.world().get::<CowSkinLease>(f.root).is_none());
    }
    #[test]
    fn foreign_downed_driver_and_actual_unprepared_normal_mesh_decline_lease() {
        let mut f = fixture(0, true);
        let original = f.downed_drivers[0];
        f.downed_drivers[0] = f.app.world_mut().spawn(Transform::IDENTITY).id();
        assert!(lease(&mut f).is_err());
        f.downed_drivers[0] = original;
        let mut query = f
            .app
            .world_mut()
            .query::<&MeshMaterial3d<StandardMaterial>>();
        let material = query.iter(f.app.world()).next().unwrap().0.clone();
        f.app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .get_mut(&material)
            .unwrap()
            .normal_map_texture = Some(Handle::default());
        assert!(
            lease(&mut f).is_err(),
            "actual normal-mapped mesh without tangents must stay ineligible"
        );
        assert_eq!(
            f.app.world().get::<ChildOf>(f.root).unwrap().parent(),
            f.original_parent
        );
        assert!(f.app.world().get::<CowSkinLease>(f.root).is_none());
    }

    #[test]
    fn owner_destruction_retires_detached_skin_without_index_reuse_rebind() {
        let mut f = fixture(1, true);
        assert!(lease(&mut f).is_ok());
        let old_owner = f.owner;
        f.app.world_mut().despawn(old_owner);
        let replacement = f
            .app
            .world_mut()
            .spawn((
                crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                Transform::IDENTITY,
            ))
            .id();
        assert_ne!(old_owner, replacement);
        assert!(f.app.world().get_entity(f.root).is_ok());
        f.app.update();
        assert!(f.app.world().get_entity(f.root).is_err());
        assert!(f.app.world().get_entity(replacement).is_ok());
    }
    #[test]
    fn normal_retired_stage_returns_ready_skin_hidden_without_missing_driver_fault() {
        let mut f = fixture(1, true);
        let original = f
            .app
            .world()
            .get::<ActorBinding>(f.root)
            .unwrap()
            .drivers
            .clone();
        let instance = **f.app.world().get::<WorldInstance>(f.root).unwrap();
        assert!(lease(&mut f).is_ok());
        for &body in &f.bodies {
            f.app.world_mut().despawn(body);
        }
        {
            let mut npc = f
                .app
                .world_mut()
                .get_mut::<crate::npc::Npc>(f.owner)
                .unwrap();
            npc.parts.clear();
            npc.retired_awaiting_clear = true;
        }
        f.app.update();
        assert!(
            !f.app
                .world()
                .get::<crate::npc::Npc>(f.owner)
                .unwrap()
                .active()
        );
        assert!(f.app.world().get::<CowSkinLease>(f.root).is_none());
        assert_eq!(
            f.app.world().get::<ChildOf>(f.root).unwrap().parent(),
            f.original_parent
        );
        assert_eq!(
            f.app.world().get::<ActorBinding>(f.root).unwrap().drivers,
            original
        );
        assert_ne!(
            *f.app.world().get::<Visibility>(f.root).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            *f.app.world().get::<Visibility>(f.owner).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            **f.app.world().get::<WorldInstance>(f.root).unwrap(),
            instance
        );
        assert!(
            !f.app
                .world()
                .resource::<CowSkinLeaseIndex>()
                .0
                .contains_key(&f.owner)
        );
        for _ in 0..3 {
            f.app.update();
            assert!(f.app.world().get::<CowSkinLease>(f.root).is_none());
        }
        f.app
            .world_mut()
            .get_mut::<crate::npc::Npc>(f.owner)
            .unwrap()
            .retired_awaiting_clear = false;
        f.app
            .world_mut()
            .entity_mut(f.owner)
            .insert((Transform::from_xyz(3., 4., 5.), Visibility::Visible));
        f.app.update();
        let mut query = f.app.world_mut().query::<&SkinnedMesh>();
        let joints = query.iter(f.app.world()).next().unwrap().joints.clone();
        for (&joint, &driver) in joints.iter().zip(&original) {
            assert!(
                (f.app
                    .world()
                    .get::<GlobalTransform>(joint)
                    .unwrap()
                    .translation()
                    - f.app
                        .world()
                        .get::<GlobalTransform>(driver)
                        .unwrap()
                        .translation())
                .length()
                    < 1e-5
            );
        }
    }
}
