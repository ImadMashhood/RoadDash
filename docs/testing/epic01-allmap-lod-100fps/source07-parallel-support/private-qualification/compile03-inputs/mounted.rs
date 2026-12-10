//! Original mounted-cowboy ambience. The host owns physical contacts; all peers
//! derive the same bounded kinematic pose from the replicated race clock.
//! These are scenic walking mounts, not a replacement for either accepted rider rig.
use super::{HillsCowboy, HillsHorse, HillsSolid, Track, props::Model};
use crate::{game::Race, world::Obstacle};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

pub(crate) mod fall_presentation;
pub const COUNT: usize = 11;
const CROSSING_START: usize = 5;
const CROSSING_END: usize = 8;
const SITES: [(usize, f32, f32); COUNT] = [
    (0, 5520., 39.),
    (1, 6300., -110.),
    (0, 6860., 110.),
    (1, 7000., -110.),
    (0, 8460., 39.),
    (0, 6060., 0.),
    (1, 6820., 0.),
    (0, 7740., 0.),
    (0, 9550., 42.),
    (0, 10600., -46.),
    (0, 11600., 40.),
];
#[derive(Component)]
pub struct Mounted {
    pub index: usize,
    last_elapsed: f32,
    phase_delay: f32,
    cowboy_parts: Vec<Entity>,
    pub(super) support: std::sync::Arc<super::mounted_support::MountedSupport>,
}
#[derive(Component)]
pub struct MountedLimb {
    index: usize,
    leg: usize,
    lower: bool,
}
impl MountedLimb {
    pub fn binding(&self) -> (usize, usize, bool) {
        (self.index, self.leg, self.lower)
    }
}
#[derive(Component)]
pub struct MountedRiderLimb {
    index: usize,
    side: f32,
    lower: bool,
}
fn center(track: &Track, index: usize) -> (Vec3, Quat) {
    let (route, station, lane) = SITES[index];
    let (mut p, q) = track.sample_route(route, station, 0.);
    p -= q * Vec3::X * lane;
    let forward = (q * Vec3::Z).with_y(0.).normalize();
    (p, Quat::from_rotation_y(forward.x.atan2(forward.z)))
}
/// Reserve the complete swept horse envelope, including its turning radius.
pub(super) fn reserved(track: &Track, point: Vec3, radius: f32) -> bool {
    (0..COUNT).any(|i| {
        let (p, q) = center(track, i);
        let local = q.inverse() * (point - p);
        local.x.abs()
            < (if (CROSSING_START..CROSSING_END).contains(&i) {
                18.
            } else {
                9.
            } + radius)
            && local.z.abs() < 17. + radius
    })
}
fn phase(index: usize, elapsed: f32) -> f32 {
    elapsed.max(0.) * 0.08 + index as f32 * 1.17
}
fn crossing_cycle(index: usize, elapsed: f32) -> f32 {
    (elapsed.max(0.) * 0.04 + index as f32 * 0.17).rem_euclid(1.)
}
/// Absolute-clock evaluation means pause, restart and a late-joining guest do
/// not accumulate a different route phase. Road/shoulder collision is unchanged.
pub fn pose(track: &Track, index: usize, elapsed: f32) -> Transform {
    let (center, frame) = center(track, index);
    if (CROSSING_START..CROSSING_END).contains(&index) {
        // Pause at each side before a brisk, deterministic street crossing.
        // Both network peers evaluate the same absolute-clock position.
        let cycle = crossing_cycle(index, elapsed);
        let (across, direction) = if cycle < 0.2 {
            (-14., 1.)
        } else if cycle < 0.45 {
            (-14. + (cycle - 0.2) / 0.25 * 28., 1.)
        } else if cycle < 0.7 {
            (14., -1.)
        } else {
            (14. - (cycle - 0.7) / 0.3 * 28., -1.)
        };
        let mut p = center + frame * Vec3::new(across, 0., 0.);
        let heading = frame * Vec3::X * direction;
        let rotation = Quat::from_rotation_y(heading.x.atan2(heading.z));
        p.y = grounded_height(track, p, rotation, index);
        return Transform::from_translation(p).with_rotation(rotation);
    }
    let a = phase(index, elapsed);
    let mut p = center + frame * Vec3::new(6. * a.cos(), 0., 14. * a.sin());
    let direction = frame * Vec3::new(-6. * a.sin(), 0., 14. * a.cos());
    let rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
    p.y = grounded_height(track, p, rotation, index);
    Transform::from_translation(p).with_rotation(rotation)
}
fn leg_rotation(index: usize, leg: usize, lower: bool, elapsed: f32) -> Quat {
    // Four-beat walking order. Knees flex during swing; planted legs extend.
    let offset = [
        0.,
        std::f32::consts::PI,
        1.5 * std::f32::consts::PI,
        0.5 * std::f32::consts::PI,
    ][leg];
    let stride = (elapsed.max(0.) * 5.8 + index as f32 + offset).sin();
    Quat::from_rotation_x(if lower {
        -0.55 * stride.max(0.)
    } else {
        0.25 * stride
    })
}
/// The unchanged authored bind; one source for factory, animation, support and verification.
pub fn leg_bind(index: usize, leg: usize, elapsed: f32) -> (Transform, Transform) {
    let side = if leg.is_multiple_of(2) { -1. } else { 1. };
    let z = if leg < 2 { 0.64 } else { -0.64 };
    (
        Transform::from_xyz(side * 0.29, 1.02, z)
            .with_rotation(leg_rotation(index, leg, false, elapsed)),
        Transform::from_xyz(0., -0.48, 0.).with_rotation(leg_rotation(index, leg, true, elapsed)),
    )
}
pub(super) fn support_path_bounds(track: &Track, index: usize, radius: f32) -> (Vec2, Vec2) {
    let (center, frame) = center(track, index);
    let (x, z) = if (CROSSING_START..CROSSING_END).contains(&index) {
        (14., 0.)
    } else {
        (6., 14.)
    };
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for x in [-x, x] {
        for z in [-z, z] {
            let p = (center + frame * Vec3::new(x, 0., z)).xz();
            min = min.min(p);
            max = max.max(p);
        }
    }
    (
        (min - Vec2::splat(radius)).map(f32::next_down),
        (max + Vec2::splat(radius)).map(f32::next_up),
    )
}
pub fn pose_with_support(
    track: &Track,
    index: usize,
    elapsed: f32,
    support: &super::mounted_support::MountedSupport,
) -> Result<Transform, super::mounted_support::Error> {
    if index >= COUNT || !elapsed.is_finite() {
        return Err(super::mounted_support::Error::InvalidActor);
    }
    let mut result = pose(track, index, elapsed);
    result.translation.y = support.height(index, elapsed, result)?;
    Ok(result)
}
impl Mounted {
    pub(crate) fn cowboy_baseline_matches(&self, baseline: &[Entity]) -> bool {
        baseline.len() == 11 && self.cowboy_parts.as_slice() == baseline
    }
    pub(crate) fn register_cowboy_anatomy(
        &mut self,
        baseline: &[Entity],
        extra: &[Entity],
    ) -> bool {
        if !self.cowboy_baseline_matches(baseline)
            || extra.len() != 5
            || extra
                .iter()
                .enumerate()
                .any(|(i, e)| baseline.contains(e) || extra[..i].contains(e))
        {
            return false;
        }
        self.cowboy_parts.extend_from_slice(extra);
        true
    }
    pub(crate) fn take_cowboy_parts(&mut self) -> Vec<Entity> {
        std::mem::take(&mut self.cowboy_parts)
    }
    pub fn support(&self) -> &super::mounted_support::MountedSupport {
        &self.support
    }
    pub fn phase_time(&self, race_elapsed: f32) -> f32 {
        race_elapsed - self.phase_delay
    }
}
pub(crate) fn lower_leg_collider() -> Collider {
    Collider::compound(vec![
        (
            -Vec3::Y * 0.22,
            Quat::IDENTITY,
            Collider::cuboid(0.07, 0.22, 0.08),
        ),
        (
            Vec3::new(0., -0.43, 0.04),
            Quat::IDENTITY,
            Collider::cuboid(0.12, 0.08, 0.17),
        ),
    ])
}
fn lower_leg_model(hide: [f32; 3]) -> Model {
    let mut lower = Model::default();
    lower.rod(Vec3::ZERO, -Vec3::Y * 0.43, 0.065, hide);
    lower.ellipsoid(
        Vec3::new(0., -0.43, 0.04),
        Vec3::new(0.12, 0.08, 0.17),
        [0.075, 0.05, 0.035],
        0.,
    );
    lower
}
pub(super) fn support_foot_mesh() -> Mesh {
    lower_leg_model([1.; 3]).mesh()
}

fn rider_leg_rotation(index: usize, side: f32, lower: bool, elapsed: f32) -> Quat {
    let weight = if (CROSSING_START..CROSSING_END).contains(&index) {
        let cycle = crossing_cycle(index, elapsed);
        // Blend the motion in and out as the horse leaves or reaches the verge.
        let walk = |start: f32, end: f32| ((cycle - start).min(end - cycle) * 50.).clamp(0., 1.);
        walk(0.2, 0.45).max(walk(0.7, 1.))
    } else {
        1.
    };
    let sway = (elapsed.max(0.) * 5.8 + index as f32).sin() * side * weight;
    Quat::from_rotation_x(sway * if lower { -0.22 } else { 0.12 })
}
fn surface_height(track: &Track, x: f32, z: f32, index: usize) -> f32 {
    if (CROSSING_START..CROSSING_END).contains(&index) {
        let (route, station, _) = SITES[index];
        super::geometry::crossing_support(track, route, Vec3::new(x, 0., z), station)
    } else {
        super::geometry::ground_height(track, x, z)
    }
}
fn grounded_height(track: &Track, position: Vec3, rotation: Quat, index: usize) -> f32 {
    // The feet have to clear the rendered triangles at all four hoof positions.
    (0..4)
        .map(|leg| {
            let x = if leg % 2 == 0 { -0.29 } else { 0.29 };
            let z = if leg < 2 { 0.64 } else { -0.64 };
            let hoof = position + rotation * Vec3::new(x, 0., z);
            surface_height(track, hoof.x, hoof.z, index) - 0.03
        })
        .fold(f32::NEG_INFINITY, f32::max)
}
fn horse_surface(index: usize) -> (Model, Vec<f32>) {
    let mut weights = Vec::new();
    let mut m = Model::default();
    let hide = if index.is_multiple_of(2) {
        [0.35, 0.16, 0.075]
    } else {
        [0.64, 0.45, 0.25]
    };
    let dark = [0.085, 0.055, 0.035];
    let leather = [0.20, 0.095, 0.04];
    m.ellipsoid(Vec3::new(0., 1.35, 0.), Vec3::new(0.42, 0.46, 1.), hide, 0.);
    weights.resize(m.positions().len(), 0.);
    m.rod(
        Vec3::new(0., 1.45, 0.55),
        Vec3::new(0., 2.08, 0.85),
        0.27,
        hide,
    );
    weights.extend(m.positions()[weights.len()..].iter().map(|p| {
        (((*p - Vec3::new(0., 1.45, 0.55)).dot(Vec3::new(0., 2.08 - 1.45, 0.85 - 0.55)))
            / Vec3::new(0., 2.08 - 1.45, 0.85 - 0.55).length_squared())
        .clamp(0., 1.)
    }));
    m.ellipsoid(
        Vec3::new(0., 2.1, 1.08),
        Vec3::new(0.23, 0.24, 0.48),
        hide,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 1.98, 1.46),
        Vec3::new(0.23, 0.17, 0.20),
        dark,
        0.,
    );
    for side in [-1., 1.] {
        m.rod(
            Vec3::new(side * 0.15, 2.25, 0.85),
            Vec3::new(side * 0.19, 2.56, 0.82),
            0.065,
            hide,
        );
        m.ellipsoid(
            Vec3::new(side * 0.218, 2.18, 1.1),
            Vec3::splat(0.035),
            [0.025, 0.02, 0.018],
            0.,
        );
    }
    weights.resize(m.positions().len(), 1.);
    m.rod(
        Vec3::new(0., 1.95, 0.67),
        Vec3::new(0., 1.45, 0.30),
        0.12,
        dark,
    );
    weights.extend(m.positions()[weights.len()..].iter().map(|p| {
        (((*p - Vec3::new(0., 1.45, 0.30)).dot(Vec3::new(0., 1.95 - 1.45, 0.67 - 0.30)))
            / Vec3::new(0., 1.95 - 1.45, 0.67 - 0.30).length_squared())
        .clamp(0., 1.)
    }));
    m.rod(
        Vec3::new(0., 1.55, -0.95),
        Vec3::new(0., 0.55, -1.2),
        0.10,
        dark,
    );
    m.ellipsoid(
        Vec3::new(0., 1.76, -0.10),
        Vec3::new(0.48, 0.14, 0.48),
        leather,
        0.,
    );
    weights.resize(m.positions().len(), 0.);
    (m, weights)
}
fn body(index: usize) -> Model {
    let mut m = horse_surface(index).0;
    let dark = [0.085, 0.055, 0.035];
    let leather = [0.20, 0.095, 0.04];
    // Seated cowboy silhouette: bent thighs around saddle, boots in stirrups,
    // upright shirt, bent elbows to reins, head and unmistakable broad brim.
    let shirt = if index.is_multiple_of(2) {
        [0.62, 0.19, 0.10]
    } else {
        [0.18, 0.36, 0.46]
    };
    let skin = [0.66, 0.43, 0.28];
    m.ellipsoid(
        Vec3::new(0., 2.08, -0.13),
        Vec3::new(0.29, 0.36, 0.19),
        shirt,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.62, -0.08),
        Vec3::new(0.15, 0.20, 0.15),
        skin,
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.82, -0.08),
        Vec3::new(0.37, 0.045, 0.29),
        [0.72, 0.56, 0.32],
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.91, -0.08),
        Vec3::new(0.18, 0.12, 0.16),
        [0.72, 0.56, 0.32],
        0.,
    );
    m.ellipsoid(
        Vec3::new(0., 2.62, 0.075),
        Vec3::new(0.035, 0.05, 0.045),
        skin,
        0.,
    );
    for side in [-1., 1.] {
        m.ellipsoid(
            Vec3::new(side * 0.055, 2.68, 0.053),
            Vec3::new(0.018, 0.014, 0.014),
            dark,
            0.,
        );
    }
    for side in [-1., 1.] {
        m.rod(
            Vec3::new(side * 0.27, 2.31, -0.1),
            Vec3::new(side * 0.33, 2.08, 0.15),
            0.085,
            shirt,
        );
        m.rod(
            Vec3::new(side * 0.33, 2.08, 0.15),
            Vec3::new(side * 0.17, 2.01, 0.48),
            0.065,
            shirt,
        );
        m.ellipsoid(
            Vec3::new(side * 0.17, 2.01, 0.48),
            Vec3::splat(0.075),
            skin,
            0.,
        );
        m.rod(
            Vec3::new(side * 0.17, 2.01, 0.48),
            Vec3::new(side * 0.24, 2.02, 1.32),
            0.016,
            leather,
        );
    }
    m
}
/// Startup transaction on the EXISTING visible standing geometry. No dummy
/// draw, new mesh handle/entity, pose change or capture/readiness wait.
fn queue_standing_identity_skin(commands: &mut Commands, roots: Vec<Entity>) {
    commands.queue(move |world: &mut World| {
        apply_standing_identity_skin(world, &roots);
    });
}
fn apply_standing_identity_skin(world: &mut World, roots: &[Entity]) -> bool {
    use bevy::mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    };
    if roots.is_empty()
        || roots.len() > COUNT
        || roots
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != roots.len()
        || !world.contains_resource::<Assets<Mesh>>()
        || !world.contains_resource::<Assets<SkinnedMeshInverseBindposes>>()
    {
        return false;
    }
    let Some(entries): Option<Vec<_>> = roots
        .iter()
        .map(|root| {
            if world.get::<SkinnedMesh>(*root).is_some() {
                return None;
            }
            world
                .get::<Mesh3d>(*root)
                .map(|mesh| (*root, mesh.0.clone()))
        })
        .collect()
    else {
        return false;
    };
    // Validate every current generation/handle before any mutation, so missing
    // headless assets leave the original plain factory path wholly unchanged.
    let meshes = world.resource::<Assets<Mesh>>();
    for (_, handle) in &entries {
        let Some(mesh) = meshes.get(handle) else {
            return false;
        };
        if mesh.count_vertices() == 0
            || mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
            || mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
        {
            return false;
        }
        let count = mesh.count_vertices();
        if !matches!(mesh.attribute(Mesh::ATTRIBUTE_POSITION),Some(VertexAttributeValues::Float32x3(v)) if v.len()==count)
            || !matches!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL),Some(VertexAttributeValues::Float32x3(v)) if v.len()==count)
            || !matches!(mesh.attribute(Mesh::ATTRIBUTE_COLOR),Some(VertexAttributeValues::Float32x4(v)) if v.len()==count)
            || !matches!(mesh.attribute(Mesh::ATTRIBUTE_UV_0),Some(VertexAttributeValues::Float32x2(v)) if v.len()==count)
        {
            return false;
        }
    }
    let inverse = world
        .resource_mut::<Assets<SkinnedMeshInverseBindposes>>()
        .add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY]));
    let mut seen = Vec::new();
    for (_, handle) in &entries {
        if seen.contains(&handle.id()) {
            continue;
        }
        seen.push(handle.id());
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mut mesh = meshes
            .get_mut(handle)
            .expect("startup preflighted existing mesh; exclusive world transaction");
        let count = mesh.count_vertices();
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(vec![[0; 4]; count]),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1., 0., 0., 0.]; count]);
    }
    for (root, _) in entries {
        // SkinnedMesh.joints is a reference, not a ChildOf parent link. Installed
        // shader uses this root global * identity INSTEAD of mesh model global.
        world.entity_mut(root).insert(SkinnedMesh {
            inverse_bindposes: inverse.clone(),
            joints: vec![root],
        });
    }
    true
}
#[cfg(test)]
mod standing_identity_tests;

/// Called during world startup, before the first Rapier synchronization.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &Track,
    support: std::sync::Arc<super::mounted_support::MountedSupport>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.88,
        ..default()
    });
    commands.insert_resource(fall_presentation::prebuild(meshes, material.clone()));
    let rider_legs = [-1., 1.].map(|side| {
        let hip = Vec3::new(side * 0.16, 1.85, -0.1);
        let knee = Vec3::new(side * 0.48, 1.52, 0.23);
        let ankle = Vec3::new(side * 0.46, 1.02, 0.12);
        let denim = [0.13, 0.18, 0.24];
        let mut thigh = Model::default();
        thigh.rod(Vec3::ZERO, knee - hip, 0.12, denim);
        let mut shin = Model::default();
        shin.rod(Vec3::ZERO, ankle - knee, 0.095, denim);
        shin.ellipsoid(
            ankle - knee + Vec3::new(0., -0.02, 0.10),
            Vec3::new(0.12, 0.09, 0.22),
            [0.30, 0.17, 0.08],
            0.,
        );
        (
            side,
            hip,
            knee - hip,
            meshes.add(thigh.mesh()),
            meshes.add(shin.mesh()),
        )
    });
    let mut standing_roots = Vec::with_capacity(COUNT);
    for index in 0..COUNT {
        let root = commands
            .spawn((
                Name::new(format!("Hills mounted cowboy {index}")),
                Mounted {
                    index,
                    last_elapsed: 0.,
                    phase_delay: 0.,
                    cowboy_parts: Vec::new(),
                    support: support.clone(),
                },
                crate::npc::Npc::new(
                    crate::npc::NpcKind::Cow,
                    pose_with_support(track, index, 0., &support)
                        .expect("validated mounted support"),
                ),
                HillsHorse,
                HillsCowboy,
                HillsSolid,
                Obstacle,
                Mesh3d(meshes.add(body(index).mesh())),
                MeshMaterial3d(material.clone()),
                pose_with_support(track, index, 0., &support).expect("validated mounted support"),
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![
                    (
                        Vec3::new(0., 1.34, 0.),
                        Quat::IDENTITY,
                        Collider::cuboid(0.41, 0.44, 0.98),
                    ),
                    (
                        Vec3::new(0., 1.91, 0.85),
                        Quat::IDENTITY,
                        Collider::cuboid(0.25, 0.41, 0.55),
                    ),
                    (
                        Vec3::new(0., 2.35, -0.1),
                        Quat::IDENTITY,
                        Collider::capsule_y(0.33, 0.19),
                    ),
                ]),
                Friction::coefficient(0.65),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
            ))
            .id();
        standing_roots.push(root);
        for (side, hip, knee, thigh, shin) in &rider_legs {
            let thigh = commands
                .spawn((
                    MountedRiderLimb {
                        index,
                        side: *side,
                        lower: false,
                    },
                    Mesh3d(thigh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(*hip)
                        .with_rotation(rider_leg_rotation(index, *side, false, 0.)),
                    ChildOf(root),
                ))
                .id();
            commands.spawn((
                MountedRiderLimb {
                    index,
                    side: *side,
                    lower: true,
                },
                Mesh3d(shin.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(*knee)
                    .with_rotation(rider_leg_rotation(index, *side, true, 0.)),
                ChildOf(thigh),
            ));
        }
        for leg in 0..4 {
            let hide = if index.is_multiple_of(2) {
                [0.35, 0.16, 0.075]
            } else {
                [0.64, 0.45, 0.25]
            };
            let mut upper = Model::default();
            upper.rod(Vec3::ZERO, -Vec3::Y * 0.48, 0.085, hide);
            let joint = commands
                .spawn((
                    MountedLimb {
                        index,
                        leg,
                        lower: false,
                    },
                    Mesh3d(meshes.add(upper.mesh())),
                    MeshMaterial3d(material.clone()),
                    leg_bind(index, leg, 0.).0,
                    Collider::compound(vec![(
                        -Vec3::Y * 0.24,
                        Quat::IDENTITY,
                        Collider::cuboid(0.085, 0.24, 0.085),
                    )]),
                ))
                .id();
            let lower = lower_leg_model(hide);
            let hoof = commands
                .spawn((
                    MountedLimb {
                        index,
                        leg,
                        lower: true,
                    },
                    Mesh3d(meshes.add(lower.mesh())),
                    MeshMaterial3d(material.clone()),
                    leg_bind(index, leg, 0.).1,
                    lower_leg_collider(),
                ))
                .id();
            commands.entity(joint).add_child(hoof);
            commands.entity(root).add_child(joint);
        }
    }
    queue_standing_identity_skin(commands, standing_roots);
}
/// Same-tick immutable inputs, captured in the original ECS iteration order.
struct HeightRequest {
    index: usize,
    elapsed: f32,
    base: Transform,
    support: std::sync::Arc<super::mounted_support::MountedSupport>,
    entity: Entity,
    teleport: bool,
}

fn support_heights(
    requests: &[HeightRequest],
    pool: Option<&bevy::tasks::TaskPool>,
) -> Vec<Result<f32, super::mounted_support::Error>> {
    // Headless Apps may have no initialized ComputeTaskPool. Empty/single
    // batches also have no independent work to distribute.
    let Some(pool) = pool.filter(|_| requests.len() > 1) else {
        return requests
            .iter()
            .map(|request| {
                request
                    .support
                    .height(request.index, request.elapsed, request.base)
            })
            .collect();
    };
    let mut completed = pool.scope(|scope| {
        for (order, request) in requests.iter().enumerate() {
            let (index, elapsed, base, support) = (
                request.index,
                request.elapsed,
                request.base,
                &request.support,
            );
            // Only immutable support arithmetic executes on workers. Track,
            // terrain TLS, phase clocks, ECS and Commands remain on the caller.
            scope.spawn(async move { (order, support.height(index, elapsed, base)) });
        }
    });
    completed.sort_unstable_by_key(|(order, _)| *order);
    completed.into_iter().map(|(_, height)| height).collect()
}

#[cfg(test)]
#[derive(Resource)]
pub(crate) struct HeightPoolOverride(Option<std::sync::Arc<bevy::tasks::TaskPool>>);

/// Schedule in FixedUpdate after Gameplay and before PhysicsSet::SyncBackend.
/// This also runs for guests, whose race elapsed is supplied by host snapshots.
#[allow(clippy::too_many_arguments)]
pub(crate) fn update(
    mut commands: Commands,
    race: Res<Race>,
    track: Res<Track>,
    online: Option<Res<crate::online::Online>>,
    mut roots: Query<
        (Entity, &mut Mounted, &crate::npc::Npc, &mut Transform),
        Without<MountedLimb>,
    >,
    mut limbs: Query<(&MountedLimb, &mut Transform), Without<Mounted>>,
    mut support: Local<super::terrain_cache::RuntimeCache>,
    coverage: Option<Res<super::mounted_support::Coverage>>,
    mut invalid_support: Local<bool>,
    #[cfg(test)] height_pool_override: Option<Res<HeightPoolOverride>>,
) {
    if *invalid_support || coverage.as_ref().is_some_and(|coverage| !coverage.passed) {
        return;
    }
    // Track edits cannot make an immutable scene index valid on the following
    // tick merely because Changed<Track> clears. A new app owns a fresh latch.
    if track.is_changed()
        && let Some((_, mounted, _, _)) = roots
            .iter()
            .find(|(_, mounted, _, _)| !mounted.support.matches_track(&track))
    {
        *invalid_support = true;
        error!(
            "mounted support scene does not match changed Track for {}; support updates disabled",
            mounted.index
        );
        return;
    }
    // Network mounts retain the absolute replicated clock until their paused
    // path phase is part of the protocol. A local delay must not drift peers.
    let offline = online.as_ref().is_none_or(|online| online.lobby.is_none());
    let mut failed = [false; COUNT];
    let pool = bevy::tasks::ComputeTaskPool::try_get().map(|pool| &**pool);
    #[cfg(test)]
    let pool = height_pool_override
        .as_ref()
        .map_or(pool, |override_| override_.0.as_deref());
    support.sample(&track, track.is_changed(), || {
        let mut requests = Vec::with_capacity(COUNT);
        for (entity, mut mounted, npc, _) in &mut roots {
            let restarted = race.elapsed < mounted.last_elapsed;
            let resumed_online = !offline && mounted.phase_delay > 0.;
            if restarted || !offline {
                mounted.phase_delay = 0.;
            } else if !npc.active() {
                mounted.phase_delay += race.elapsed - mounted.last_elapsed;
            }
            mounted.last_elapsed = race.elapsed;
            if !npc.active() {
                continue;
            }
            let elapsed = race.elapsed - mounted.phase_delay;
            // pose_with_support validates these before its Track lookup.
            // height performs the identical validation before any query.
            let base = if mounted.index < COUNT && elapsed.is_finite() {
                pose(&track, mounted.index, elapsed)
            } else {
                Transform::IDENTITY
            };
            requests.push(HeightRequest {
                index: mounted.index,
                elapsed,
                base,
                support: mounted.support.clone(),
                entity,
                teleport: restarted || resumed_online,
            });
        }
        let heights = support_heights(&requests, pool);
        for (request, height) in requests.iter().zip(heights) {
            let next = match height {
                Ok(height) => Transform {
                    translation: request.base.translation.with_y(height),
                    ..request.base
                },
                Err(error) => {
                    failed[request.index] = true;
                    error!("mounted support failed for {}: {error:?}", request.index);
                    continue;
                }
            };
            if let Ok((_, _, _, mut transform)) = roots.get_mut(request.entity) {
                if request.teleport {
                    crate::environment::teleport_kinematic(&mut commands, request.entity, next);
                }
                *transform = next;
            }
        }
    });
    let mut delays = [0.; COUNT];
    for (_, mounted, _, _) in &roots {
        delays[mounted.index] = mounted.phase_delay;
    }
    for (limb, mut transform) in &mut limbs {
        if failed[limb.index] {
            continue;
        }
        let (upper, lower) = leg_bind(limb.index, limb.leg, race.elapsed - delays[limb.index]);
        transform.rotation = if limb.lower {
            lower.rotation
        } else {
            upper.rotation
        };
    }
}
pub(crate) fn animate_rider_legs(
    race: Res<Race>,
    mounts: Query<&Mounted>,
    mut limbs: Query<(&MountedRiderLimb, &mut Transform)>,
) {
    let mut delays = [0.; COUNT];
    for mounted in &mounts {
        delays[mounted.index] = mounted.phase_delay;
    }
    for (limb, mut transform) in &mut limbs {
        transform.rotation = rider_leg_rotation(
            limb.index,
            limb.side,
            limb.lower,
            race.elapsed - delays[limb.index],
        );
    }
}
/// The horse uses the existing quadruped knockdown; its rider gets a separate
/// humanoid body (baseline11/anatomical16) and returns only when the horse's
/// occupancy check passes. Its part registry stays separate from the horse.
pub fn sync_cowboy_ragdolls(
    mut commands: Commands,
    mut mounts: Query<(Entity, &mut Mounted, &crate::npc::Npc, &Transform)>,
    velocities: Query<&Velocity>,
) {
    for (entity, mut mounted, npc, transform) in &mut mounts {
        if npc.active() || npc.retired_awaiting_clear {
            if !mounted.cowboy_parts.is_empty() {
                commands
                    .entity(entity)
                    .remove::<crate::biomechanics::PhysicalRig>();
            }
            for part in mounted.take_cowboy_parts() {
                commands.entity(part).despawn();
            }
        } else if !npc.parts.is_empty() && mounted.cowboy_parts.is_empty() {
            let velocity = npc
                .parts
                .first()
                .and_then(|part| velocities.get(*part).ok())
                .map_or(Vec3::ZERO, |v| v.linear);
            mounted.cowboy_parts = crate::recovery::humanoid_with_prop_physical(
                &mut commands,
                entity,
                4,
                transform.translation + Vec3::Y * 0.53,
                transform.rotation,
                velocity,
                None,
            );
        }
    }
}
#[cfg(all(test, feature = "netplay"))]
pub(crate) fn install_retirement_test_fixture(world: &mut World, owner: Entity) {
    world.entity_mut(owner).insert(Mounted {
        index: 5,
        last_elapsed: 0.,
        phase_delay: 0.,
        cowboy_parts: Vec::new(),
        support: tests::support_for_tests(),
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn support_for_tests()
    -> std::sync::Arc<super::super::mounted_support::MountedSupport> {
        let track = Track::hills().unwrap();
        let world = World::new();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let art = crate::world::Art {
            props: None,
            models: None,
            cube: Handle::default(),
            sphere: Handle::default(),
            wheel: Handle::default(),
            dark: Handle::default(),
            metal: Handle::default(),
            white: Handle::default(),
            colors: vec![],
            helmets: vec![],
            bike_colors: vec![],
        };
        super::super::geometry::spawn(
            &mut Commands::new(&mut queue, &world),
            &mut meshes,
            &mut materials,
            &art,
            &track,
            &mut super::super::Census::default(),
            None,
        )
    }

    #[test]
    fn rider_legs_flex_in_opposition_and_stop_during_crossing_waits() {
        let first = rider_leg_rotation(0, 1., false, 0.27);
        let opposite = rider_leg_rotation(0, -1., false, 0.27);
        let shin = rider_leg_rotation(0, 1., true, 0.27);
        assert!(first.angle_between(Quat::IDENTITY) > 0.1);
        assert!(first.angle_between(opposite.inverse()) < 0.001);
        assert!(shin.angle_between(first) > 0.3);
        let crossing = CROSSING_START;
        let wait = (1.1 - crossing as f32 * 0.17) / 0.04;
        assert_eq!(rider_leg_rotation(crossing, 1., true, wait), Quat::IDENTITY);
    }

    #[test]
    fn captured_desert_hoof_stays_clear_after_actual_adapter_rotation_projection() {
        let track = Track::hills().unwrap();
        let support = support_for_tests();
        // Actual native mount9 row2/tick158, not an easier replacement scene.
        let elapsed = f32::from_bits(0x3ea22224);
        assert_eq!(elapsed, 0.316_666_72_f32);
        let base = pose(&track, 9, elapsed);
        let placed = pose_with_support(&track, 9, elapsed, &support).unwrap();
        assert_eq!(placed.translation.x, base.translation.x);
        assert_eq!(placed.translation.z, base.translation.z);
        assert_eq!(
            placed.rotation, base.rotation,
            "support must not change yaw"
        );
        // This is the exact conversion in the installed adapter's
        // KinematicPositionBased sync, not a fresh quaternion normalization.
        let target = GlobalTransform::from(placed).compute_transform();
        let written_back = Transform {
            translation: target.translation,
            rotation: target.rotation,
            // Rapier writeback preserves the original ECS Transform scale.
            scale: placed.scale,
        };
        assert!(
            support.rendered_foot_deficit(9, elapsed, placed).unwrap() <= 0.,
            "the requested actual four-foot graph must remain clear"
        );
        assert!(
            support
                .rendered_foot_deficit(9, elapsed, written_back)
                .unwrap()
                <= 0.,
            "the actual adapter-projected four-foot graph penetrates terrain"
        );
    }

    #[test]
    fn mounted_patrols_stay_grounded_clear_of_both_roads_and_inside_reserved_envelopes() {
        let track = Track::hills().unwrap();
        for i in 0..COUNT {
            for tick in 0..640 {
                let t = pose(&track, i, tick as f32 / 8.);
                assert!(reserved(&track, t.translation, 0.));
                assert!(
                    (t.translation.y - grounded_height(&track, t.translation, t.rotation, i)).abs()
                        < 0.001
                );
                if !(CROSSING_START..CROSSING_END).contains(&i) {
                    assert!(track.scenery_fits(t.translation, 2., 3.));
                }
                let next = pose(&track, i, tick as f32 / 8. + 1. / 60.);
                assert!(next.translation.distance(t.translation) < 0.10);
            }
        }
    }
    #[test]
    fn clock_driven_mounts_pause_restart_and_match_late_guest_snapshots() {
        fn app() -> (App, Entity, Entity) {
            let mut app = App::new();
            app.insert_resource(Track::hills().unwrap())
                .insert_resource(Race::default())
                .add_systems(FixedUpdate, update);
            let root = app
                .world_mut()
                .spawn((
                    Mounted {
                        index: 2,
                        last_elapsed: 0.,
                        phase_delay: 0.,
                        cowboy_parts: Vec::new(),
                        support: support_for_tests(),
                    },
                    crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::default()),
                    Transform::default(),
                ))
                .id();
            let limb = app
                .world_mut()
                .spawn((
                    MountedLimb {
                        index: 2,
                        leg: 0,
                        lower: false,
                    },
                    Transform::default(),
                ))
                .id();
            (app, root, limb)
        }
        let (mut host, root, limb) = app();
        host.world_mut().run_schedule(FixedUpdate);
        let start = *host.world().get::<Transform>(root).unwrap();
        for step in 1..=50 {
            host.world_mut().resource_mut::<Race>().elapsed = step as f32 * 0.25;
            host.world_mut().run_schedule(FixedUpdate);
        }
        let moving = *host.world().get::<Transform>(root).unwrap();
        let gait = *host.world().get::<Transform>(limb).unwrap();
        assert!(moving.translation.distance(start.translation) > 1.);
        host.world_mut().resource_mut::<Race>().phase = crate::game::Phase::Paused;
        for _ in 0..3 {
            host.world_mut().run_schedule(FixedUpdate);
        }
        assert_eq!(*host.world().get::<Transform>(root).unwrap(), moving);
        assert_eq!(*host.world().get::<Transform>(limb).unwrap(), gait);
        let (mut guest, remote, remote_limb) = app();
        guest.world_mut().resource_mut::<Race>().elapsed = 12.5;
        guest.world_mut().run_schedule(FixedUpdate);
        assert_eq!(*guest.world().get::<Transform>(remote).unwrap(), moving);
        assert_eq!(*guest.world().get::<Transform>(remote_limb).unwrap(), gait);
        host.world_mut().resource_mut::<Race>().elapsed = 0.;
        host.world_mut().run_schedule(FixedUpdate);
        assert_eq!(*host.world().get::<Transform>(root).unwrap(), start);
    }
    #[test]
    fn changed_track_mismatch_stays_latched_after_change_flag_clears() {
        #[derive(Resource, Default)]
        struct Changes(Vec<bool>);
        fn observe(track: Res<Track>, mut changes: ResMut<Changes>) {
            changes.0.push(track.is_changed());
        }
        let support = support_for_tests();
        let mut app = App::new();
        app.insert_resource(Track::hills().unwrap())
            .insert_resource(Race::default())
            .init_resource::<Changes>()
            .add_systems(FixedUpdate, (observe, update).chain());
        let mut actors = Vec::new();
        for index in [2, 3] {
            actors.push(
                app.world_mut()
                    .spawn((
                        Mounted {
                            index,
                            last_elapsed: 0.,
                            phase_delay: 0.,
                            cowboy_parts: Vec::new(),
                            support: support.clone(),
                        },
                        crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::default()),
                        Transform::default(),
                    ))
                    .id(),
            );
            actors.push(
                app.world_mut()
                    .spawn((
                        MountedLimb {
                            index,
                            leg: 0,
                            lower: false,
                        },
                        Transform::default(),
                    ))
                    .id(),
            );
        }
        app.world_mut().run_schedule(FixedUpdate);
        app.world_mut().resource_mut::<Race>().elapsed = 0.5;
        app.world_mut().run_schedule(FixedUpdate);
        let before: Vec<_> = actors
            .iter()
            .map(|&e| *app.world().get::<Transform>(e).unwrap())
            .collect();
        let original = app.world().resource::<Track>().points[0];
        app.world_mut().resource_mut::<Track>().points[0].y += 1.;
        for elapsed in [1., 1.5, 2., 3.] {
            app.world_mut().resource_mut::<Race>().elapsed = elapsed;
            app.world_mut().run_schedule(FixedUpdate);
            for (&entity, expected) in actors.iter().zip(&before) {
                assert_eq!(app.world().get::<Transform>(entity).unwrap(), expected);
            }
        }
        // These are actual Res change observations in the same schedule as
        // update, rather than a synthetic helper pretending the flag cleared.
        assert_eq!(
            app.world().resource::<Changes>().0,
            [true, false, true, false, false, false]
        );
        // Restoring input does not implicitly revive a faulted immutable index.
        app.world_mut().resource_mut::<Track>().points[0] = original;
        app.world_mut().resource_mut::<Race>().elapsed = 4.;
        app.world_mut().run_schedule(FixedUpdate);
        for (&entity, expected) in actors.iter().zip(&before) {
            assert_eq!(app.world().get::<Transform>(entity).unwrap(), expected);
        }
    }

    #[test]
    fn mounted_hit_creates_quadruped_and_cowboy_bodies_then_cleans_up() {
        let mut app = crate::game::tests::simulation();
        app.world_mut().resource_mut::<Race>().phase = crate::game::Phase::Racing;
        let transform = Transform::from_xyz(5000., 8., 5000.);
        let mount = app
            .world_mut()
            .spawn((
                Mounted {
                    index: 0,
                    last_elapsed: 0.,
                    phase_delay: 0.,
                    cowboy_parts: Vec::new(),
                    support: support_for_tests(),
                },
                crate::npc::Npc::new(crate::npc::NpcKind::Cow, transform),
                transform,
                Visibility::Visible,
                RigidBody::KinematicPositionBased,
                Collider::cuboid(0.5, 1., 1.),
            ))
            .id();
        app.world_mut()
            .write_message(crate::combat::NpcHit(mount, Vec3::X * 12., false));
        app.update();
        assert_eq!(
            app.world()
                .get::<crate::npc::Npc>(mount)
                .unwrap()
                .parts
                .len(),
            10
        );
        assert_eq!(
            app.world()
                .get::<Mounted>(mount)
                .unwrap()
                .cowboy_parts
                .len(),
            11
        );
        assert_eq!(
            *app.world().get::<Visibility>(mount).unwrap(),
            Visibility::Hidden
        );
        assert!(app.world().get::<RigidBodyDisabled>(mount).is_some());
        app.world_mut()
            .get_mut::<crate::npc::Npc>(mount)
            .unwrap()
            .elapsed = 19.;
        app.update();
        assert!(app.world().get::<crate::npc::Npc>(mount).unwrap().active());
        assert!(
            app.world()
                .get::<Mounted>(mount)
                .unwrap()
                .cowboy_parts
                .is_empty()
        );
        assert_eq!(
            *app.world().get::<Visibility>(mount).unwrap(),
            Visibility::Visible
        );
        assert!(app.world().get::<RigidBodyDisabled>(mount).is_none());
    }

    #[test]
    fn anatomical_and_baseline_mounted_batches_register_and_retire_separately() {
        use crate::recovery::{BodyKind, OwnedBody};
        use bevy::ecs::system::RunSystemOnce;
        for anatomical in [false, true] {
            let mut app = crate::game::tests::simulation();
            app.world_mut()
                .resource_mut::<crate::biomechanics::Settings>()
                .enabled = anatomical;
            app.insert_resource(Track::hills().unwrap());
            app.world_mut().resource_mut::<Race>().phase = crate::game::Phase::Racing;
            let support = support_for_tests();
            let transform =
                pose_with_support(app.world().resource::<Track>(), 5, 0., &support).unwrap();
            let owner = app
                .world_mut()
                .spawn((
                    Mounted {
                        index: 5,
                        last_elapsed: 0.,
                        phase_delay: 0.,
                        cowboy_parts: Vec::new(),
                        support,
                    },
                    crate::npc::Npc::new(crate::npc::NpcKind::Cow, transform),
                    transform,
                    Visibility::Visible,
                    RigidBody::KinematicPositionBased,
                    Collider::cuboid(0.5, 1., 1.),
                ))
                .id();
            app.world_mut()
                .write_message(crate::combat::NpcHit(owner, Vec3::X * 12., false));
            app.update();
            // Exercise the production initializer explicitly as well; its Segment
            // filter must make a second call idempotent after scheduled upgrade.
            crate::biomechanics::initialize(app.world_mut());
            let horse = app
                .world()
                .get::<crate::npc::Npc>(owner)
                .unwrap()
                .parts
                .clone();
            let cowboy = app
                .world()
                .get::<Mounted>(owner)
                .unwrap()
                .cowboy_parts
                .clone();
            assert_eq!(horse.len(), 10);
            assert_eq!(cowboy.len(), if anatomical { 16 } else { 11 });
            let horse_set: std::collections::BTreeSet<_> = horse.iter().copied().collect();
            let cowboy_set: std::collections::BTreeSet<_> = cowboy.iter().copied().collect();
            assert_eq!(horse_set.len(), horse.len());
            assert_eq!(cowboy_set.len(), cowboy.len());
            assert!(horse_set.is_disjoint(&cowboy_set));
            for parts in [&horse, &cowboy] {
                for (i, &entity) in parts.iter().enumerate() {
                    let body = app.world().get::<OwnedBody>(entity).unwrap();
                    assert_eq!(body.owner, owner);
                    assert!(body.kind == BodyKind::Ragdoll);
                    if let Some(joint) = app.world().get::<ImpulseJoint>(entity) {
                        assert!(parts.contains(&joint.parent));
                    } else {
                        assert_eq!(i, 0);
                    }
                }
            }
            if anatomical {
                let rig = &app
                    .world()
                    .get::<crate::biomechanics::PhysicalRig>(owner)
                    .unwrap()
                    .0;
                assert_eq!(rig.as_slice(), cowboy.as_slice());
                for (i, &e) in cowboy.iter().enumerate() {
                    assert_eq!(
                        app.world()
                            .get::<crate::biomechanics::Segment>(e)
                            .unwrap()
                            .part,
                        i
                    );
                    if let Some(parent) = crate::biomechanics::specs()[i].parent {
                        assert_eq!(
                            app.world().get::<ImpulseJoint>(e).unwrap().parent,
                            cowboy[parent]
                        );
                    }
                }
            } else {
                assert!(
                    app.world()
                        .get::<crate::biomechanics::PhysicalRig>(owner)
                        .is_none()
                );
            }
            let all: std::collections::BTreeSet<_> =
                horse_set.union(&cowboy_set).copied().collect();
            let actual: std::collections::BTreeSet<_> = app
                .world_mut()
                .query::<(Entity, &OwnedBody)>()
                .iter(app.world())
                .filter_map(|(e, b)| (b.owner == owner && b.kind == BodyKind::Ragdoll).then_some(e))
                .collect();
            assert_eq!(actual, all);
            // Ordinary18-second lifecycle and occupancy restoration, no timer or
            // part deletion injection. Both registries must retire completely.
            for _ in 0..1250 {
                app.update();
                if app.world().get::<crate::npc::Npc>(owner).unwrap().active()
                    && app
                        .world()
                        .get::<Mounted>(owner)
                        .unwrap()
                        .cowboy_parts
                        .is_empty()
                {
                    break;
                }
            }
            assert!(app.world().get::<crate::npc::Npc>(owner).unwrap().active());
            assert!(
                app.world()
                    .get::<Mounted>(owner)
                    .unwrap()
                    .cowboy_parts
                    .is_empty()
            );
            assert!(
                app.world()
                    .get::<crate::biomechanics::PhysicalRig>(owner)
                    .is_none()
            );
            assert!(all.iter().all(|&e| app.world().get_entity(e).is_err()));
            assert!(app.world().get::<ColliderDisabled>(owner).is_none());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_none());
            assert_eq!(
                *app.world().get::<Visibility>(owner).unwrap(),
                Visibility::Visible
            );
            app.update();
            app.world_mut()
                .run_system_once(move |context: ReadRapierContext| {
                    let ctx = context.single().unwrap();
                    assert!(
                        all.iter()
                            .all(|e| !ctx.colliders.entity2collider().contains_key(e)
                                && !ctx.rigidbody_set.entity2body().contains_key(e))
                    );
                })
                .unwrap();
        }
    }

    #[test]
    fn offline_knockdown_pauses_mount_path_and_online_keeps_shared_clock() {
        for networked in [false, true] {
            let mut app = App::new();
            app.insert_resource(Track::hills().unwrap())
                .insert_resource(Race::default())
                .add_systems(FixedUpdate, update);
            if networked {
                app.insert_resource(crate::online::Online {
                    lobby: Some(crate::online::LobbyView {
                        code: String::new(),
                        public: false,
                        host: true,
                        map: crate::online::OnlineMap::Hills,
                        players: Vec::new(),
                        countdown: None,
                    }),
                    ..default()
                });
            }
            let mount = app
                .world_mut()
                .spawn((
                    Mounted {
                        index: CROSSING_START,
                        last_elapsed: 0.,
                        phase_delay: 0.,
                        cowboy_parts: Vec::new(),
                        support: support_for_tests(),
                    },
                    crate::npc::Npc::new(crate::npc::NpcKind::Cow, Transform::IDENTITY),
                    Transform::IDENTITY,
                ))
                .id();
            app.world_mut().resource_mut::<Race>().elapsed = 4.;
            app.world_mut().run_schedule(FixedUpdate);
            let before = *app.world().get::<Transform>(mount).unwrap();
            app.world_mut()
                .get_mut::<crate::npc::Npc>(mount)
                .unwrap()
                .parts
                .push(mount);
            for tick in 1..=1200 {
                app.world_mut().resource_mut::<Race>().elapsed = 4. + tick as f32 / 60.;
                app.world_mut().run_schedule(FixedUpdate);
            }
            app.world_mut()
                .get_mut::<crate::npc::Npc>(mount)
                .unwrap()
                .parts
                .clear();
            app.world_mut().resource_mut::<Race>().elapsed += 1. / 60.;
            app.world_mut().run_schedule(FixedUpdate);
            let resumed = *app.world().get::<Transform>(mount).unwrap();
            let elapsed = if networked {
                24. + 1. / 60.
            } else {
                4. + 1. / 60.
            };
            let expected = pose_with_support(
                app.world().resource::<Track>(),
                CROSSING_START,
                elapsed,
                app.world().get::<Mounted>(mount).unwrap().support(),
            )
            .unwrap();
            assert!(resumed.translation.distance(expected.translation) < 0.001);
            if !networked {
                assert!(resumed.translation.distance(before.translation) < 0.10);
            }
            app.world_mut().resource_mut::<Race>().elapsed = 0.;
            app.world_mut().run_schedule(FixedUpdate);
            assert_eq!(
                *app.world().get::<Transform>(mount).unwrap(),
                pose_with_support(
                    app.world().resource::<Track>(),
                    CROSSING_START,
                    0.,
                    app.world().get::<Mounted>(mount).unwrap().support()
                )
                .unwrap()
            );
        }
    }
    #[test]
    fn blocked_standing_retires_both_real_rigs_once_and_does_not_recreate_cowboy() {
        use crate::recovery::OwnedBody;
        for anatomical in [false, true] {
            let mut app = crate::game::tests::simulation();
            app.world_mut()
                .resource_mut::<crate::biomechanics::Settings>()
                .enabled = anatomical;
            app.insert_resource(Track::hills().unwrap());
            app.world_mut().resource_mut::<Race>().phase = crate::game::Phase::Racing;
            let support = support_for_tests();
            let transform =
                pose_with_support(app.world().resource::<Track>(), 5, 0., &support).unwrap();
            let owner = app
                .world_mut()
                .spawn((
                    Mounted {
                        index: 5,
                        last_elapsed: 0.,
                        phase_delay: 0.,
                        cowboy_parts: Vec::new(),
                        support,
                    },
                    crate::npc::Npc::new(crate::npc::NpcKind::Cow, transform),
                    transform,
                    Visibility::Visible,
                    RigidBody::KinematicPositionBased,
                    Collider::cuboid(0.5, 1., 1.),
                ))
                .id();
            app.world_mut()
                .write_message(crate::combat::NpcHit(owner, Vec3::X * 12., false));
            app.update();
            app.update();
            let horse = app
                .world()
                .get::<crate::npc::Npc>(owner)
                .unwrap()
                .parts
                .clone();
            let cowboy = app
                .world()
                .get::<Mounted>(owner)
                .unwrap()
                .cowboy_parts
                .clone();
            assert_eq!(horse.len(), 10);
            assert_eq!(cowboy.len(), if anatomical { 16 } else { 11 });
            let spawn = app.world().get::<crate::npc::Npc>(owner).unwrap().spawn;
            let blocker = app
                .world_mut()
                .spawn((
                    RigidBody::Fixed,
                    Collider::cuboid(1.5, 1.5, 1.5),
                    Transform::from_translation(spawn.translation + Vec3::Y),
                ))
                .id();
            for _ in 0..900 {
                app.update();
            }
            assert!(
                !app.world()
                    .get::<crate::npc::Npc>(owner)
                    .unwrap()
                    .retired_awaiting_clear
            );
            assert!(
                !app.world()
                    .get::<crate::npc::Npc>(owner)
                    .unwrap()
                    .parts
                    .is_empty()
            );
            for _ in 0..300 {
                app.update();
            }
            let npc = app.world().get::<crate::npc::Npc>(owner).unwrap();
            assert!(npc.retired_awaiting_clear && !npc.active() && npc.parts.is_empty());
            assert!(
                horse
                    .iter()
                    .chain(&cowboy)
                    .all(|&e| app.world().get_entity(e).is_err())
            );
            assert!(
                app.world()
                    .get::<Mounted>(owner)
                    .unwrap()
                    .cowboy_parts
                    .is_empty()
            );
            assert!(
                app.world()
                    .get::<crate::biomechanics::PhysicalRig>(owner)
                    .is_none()
            );
            for _ in 0..90 {
                app.update();
                assert!(
                    app.world()
                        .get::<Mounted>(owner)
                        .unwrap()
                        .cowboy_parts
                        .is_empty()
                );
                assert_eq!(
                    app.world_mut()
                        .query::<&OwnedBody>()
                        .iter(app.world())
                        .filter(|b| b.owner == owner)
                        .count(),
                    0
                );
            }
            app.world_mut().despawn(blocker);
            for _ in 0..60 {
                app.update();
                if app.world().get::<crate::npc::Npc>(owner).unwrap().active() {
                    break;
                }
            }
            assert!(app.world().get::<crate::npc::Npc>(owner).unwrap().active());
            app.world_mut()
                .write_message(crate::combat::NpcHit(owner, Vec3::X * 12., false));
            app.update();
            app.update();
            assert_eq!(
                app.world()
                    .get::<crate::npc::Npc>(owner)
                    .unwrap()
                    .parts
                    .len(),
                10
            );
            assert_eq!(
                app.world()
                    .get::<Mounted>(owner)
                    .unwrap()
                    .cowboy_parts
                    .len(),
                if anatomical { 16 } else { 11 }
            );
        }
    }
}

#[cfg(test)]
#[path = "mounted_parallel_tests.rs"]
mod parallel_tests;
