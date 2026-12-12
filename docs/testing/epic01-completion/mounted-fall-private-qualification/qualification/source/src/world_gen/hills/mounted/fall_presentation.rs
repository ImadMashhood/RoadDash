//! Client-only horse continuity over the unchanged Cow10 physical control.
use super::*;
use bevy::mesh::{
    VertexAttributeValues,
    skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
};

#[derive(Resource)]
pub(crate) struct Library {
    palettes: [Vec<Handle<Mesh>>; 2],
    material: Handle<StandardMaterial>,
}
fn leg_bodies(leg: usize) -> (usize, usize) {
    // Cow front is +X, horse front is +Z. Proper semantic correspondence,
    // not a rotation of either physical rig or the authored horse mesh.
    let upper = [8, 6, 4, 2][leg];
    (upper, upper + 1)
}
fn skin(mut mesh: Mesh, joints: Vec<[u16; 4]>, weights: Vec<[f32; 4]>) -> Mesh {
    assert_eq!(mesh.count_vertices(), joints.len());
    assert_eq!(joints.len(), weights.len());
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(joints),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    mesh
}
fn upper_weights(y: f32, upper: usize, lower: usize) -> ([u16; 4], [f32; 4]) {
    let t = (-y / 0.48).clamp(0., 1.);
    if t <= 0.5 {
        ([0, upper as u16, 0, 0], [1. - 2. * t, 2. * t, 0., 0.])
    } else {
        (
            [upper as u16, lower as u16, 0, 0],
            [2. - 2. * t, 2. * t - 1., 0., 0.],
        )
    }
}
/// Called only from the existing mounted Startup geometry factory.
pub(super) fn prebuild(meshes: &mut Assets<Mesh>, material: Handle<StandardMaterial>) -> Library {
    let palettes = std::array::from_fn(|index| {
        let hide = if index == 0 {
            [0.35, 0.16, 0.075]
        } else {
            [0.64, 0.45, 0.25]
        };
        let (model, head_weights) = super::horse_surface(index);
        let count = head_weights.len();
        let body = skin(
            model.mesh(),
            vec![[0, 1, 0, 0]; count],
            head_weights
                .into_iter()
                .map(|h| [1. - h, h, 0., 0.])
                .collect(),
        );
        let mut result = vec![meshes.add(body)];
        for leg in 0..4 {
            let (upper, lower) = leg_bodies(leg);
            let mut model = Model::default();
            model.rod(Vec3::ZERO, -Vec3::Y * 0.48, 0.085, hide);
            let (joints, weights) = model
                .positions()
                .iter()
                .map(|p| upper_weights(p.y, upper, lower))
                .unzip();
            result.push(meshes.add(skin(model.mesh(), joints, weights)));
            let model = super::lower_leg_model(hide);
            let count = model.positions().len();
            result.push(meshes.add(skin(
                model.mesh(),
                vec![[lower as u16, 0, 0, 0]; count],
                vec![[1., 0., 0., 0.]; count],
            )));
        }
        result
    });
    Library { palettes, material }
}
fn physical_bind(origin: Transform) -> Vec<Mat4> {
    crate::npc::cow_specs()
        .iter()
        .map(|(p, _, _, _)| {
            Transform::from_translation(origin.translation + origin.rotation * *p)
                .with_rotation(origin.rotation)
                .to_matrix()
        })
        .collect()
}
fn piece_bind(origin: Transform, limbs: &[(Transform, Transform); 4]) -> Vec<Mat4> {
    let root = origin.to_matrix();
    let mut pieces = vec![root];
    for &(upper, lower) in limbs {
        pieces.push(root * upper.to_matrix());
        pieces.push(root * upper.to_matrix() * lower.to_matrix());
    }
    pieces
}
/// All matrices map original authored vertices; no physical transform writes.
fn inverse_binds(bodies: &[Mat4], piece: Mat4) -> Vec<Mat4> {
    bodies.iter().map(|b| b.inverse() * piece).collect()
}
#[derive(Component)]
pub(crate) struct HorseFallSkin {
    pub owner: Entity,
    pub bodies: Vec<Entity>,
}
pub(crate) type LimbLocals<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MountedLimb,
        &'static Transform,
        &'static ChildOf,
    ),
>;
pub(crate) fn current_bindings(
    owner: Entity,
    index: usize,
    query: &LimbLocals<'_, '_>,
) -> Option<[(Transform, Transform); 4]> {
    let mut upper: [Option<(Entity, Transform)>; 4] = [None; 4];
    let mut lower: [Option<(Entity, Transform, Entity)>; 4] = [None; 4];
    for (entity, limb, transform, parent) in query.iter() {
        let (actor, leg, is_lower) = limb.binding();
        if actor != index {
            continue;
        }
        if leg >= 4
            || transform.scale != Vec3::ONE
            || !transform.is_finite()
            || !transform.rotation.is_normalized()
        {
            return None;
        }
        if is_lower {
            if lower[leg]
                .replace((entity, *transform, parent.parent()))
                .is_some()
            {
                return None;
            }
        } else {
            if parent.parent() != owner || upper[leg].replace((entity, *transform)).is_some() {
                return None;
            }
        }
    }
    let mut result = [(Transform::IDENTITY, Transform::IDENTITY); 4];
    for leg in 0..4 {
        let (u, upper) = upper[leg]?;
        let (_, lower, parent) = lower[leg]?;
        if parent != u {
            return None;
        }
        result[leg] = (upper, lower);
    }
    Some(result)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn attach(
    commands: &mut Commands,
    library: &Library,
    binds: &mut Assets<SkinnedMeshInverseBindposes>,
    owner: Entity,
    bodies: &[Entity],
    origin: Transform,
    index: usize,
    limbs: &[(Transform, Transform); 4],
) -> bool {
    if bodies.len() != 10
        || bodies
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != 10
        || limbs
            .iter()
            .flat_map(|(a, b)| [a, b])
            .any(|t| !t.is_finite() || t.scale != Vec3::ONE || !t.rotation.is_normalized())
        || index >= COUNT
        || !origin.is_finite()
        || origin.scale != Vec3::ONE
        || !origin.rotation.is_normalized()
    {
        return false;
    }
    let rest = physical_bind(origin);
    let pieces = piece_bind(origin, limbs);
    if rest.len() != 10 || rest.iter().chain(pieces.iter()).any(|m| !m.is_finite()) {
        return false;
    }
    let mut drivers = Vec::with_capacity(10);
    for &body in bodies {
        let driver = commands
            .spawn((Transform::IDENTITY, Visibility::default()))
            .id();
        crate::runtime::attach_visuals(commands, body, &[driver]);
        drivers.push(driver);
    }
    for (mesh, piece) in library.palettes[index % 2].iter().zip(pieces) {
        let inverse_bindposes = binds.add(SkinnedMeshInverseBindposes::from(inverse_binds(
            &rest, piece,
        )));
        let skin = commands
            .spawn((
                Name::new("mounted horse-only fall skin"),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(library.material.clone()),
                Transform::IDENTITY,
                Visibility::default(),
                // World-skinned vertices may leave the original mesh AABB during
                // a fall. Bounded nine skins deliberately bypass only visual
                // frustum culling; no collider or world visibility rule changes.
                bevy::camera::visibility::NoFrustumCulling,
                SkinnedMesh {
                    inverse_bindposes,
                    joints: drivers.clone(),
                },
                HorseFallSkin {
                    owner,
                    bodies: bodies.to_vec(),
                },
            ))
            .id();
        commands.entity(drivers[0]).add_child(skin);
    }
    true
}
#[cfg(test)]
mod tests;
