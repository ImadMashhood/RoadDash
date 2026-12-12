//! Reject whole distant facade owners before per-mesh camera/shadow checks.
//! Ready/retiring groups keep their independent visibility and collision.
use super::BuildingInstance;
use bevy::{camera::primitives::MeshAabb, prelude::*};
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct Pending(pub Entity);

#[derive(Component, Clone, Copy)]
pub(super) struct Bounds {
    min: Vec3,
    max: Vec3,
}
#[derive(Component, Clone, Copy)]
pub(super) struct WorldBounds(Bounds);

#[allow(clippy::type_complexity)]
pub(super) fn cache_world_bounds(
    mut commands: Commands,
    owners: Query<
        (Entity, &GlobalTransform, &Bounds),
        (
            With<BuildingInstance>,
            Or<(
                Changed<GlobalTransform>,
                Changed<Bounds>,
                Without<WorldBounds>,
            )>,
        ),
    >,
) {
    for (entity, transform, bounds) in &owners {
        commands
            .entity(entity)
            .insert(WorldBounds(bounds.transformed(transform)));
    }
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        }
    }
    fn point(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    fn transformed(self, transform: &GlobalTransform) -> Self {
        let mut world = Self::empty();
        for x in [self.min.x, self.max.x] {
            for y in [self.min.y, self.max.y] {
                for z in [self.min.z, self.max.z] {
                    world.point(transform.transform_point(Vec3::new(x, y, z)));
                }
            }
        }
        world
    }
    fn outside(self, camera: Vec3, end: f32) -> bool {
        self.min.is_finite()
            && self.max.is_finite()
            && camera.distance_squared(camera.clamp(self.min, self.max)) > (end + 2.).powi(2)
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn prepare(
    mut commands: Commands,
    pending: Query<(Entity, &Pending)>,
    owners: Query<(&GlobalTransform, Option<&Bounds>), With<BuildingInstance>>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &GlobalTransform)>,
    meshes: Res<Assets<Mesh>>,
    mut merged: Local<HashMap<Entity, Bounds>>,
) {
    merged.clear();
    for (root, pending) in &pending {
        let Ok((owner, previous)) = owners.get(pending.0) else {
            continue;
        };
        let inverse = owner.affine().inverse();
        let mut next = previous.copied().unwrap_or_else(Bounds::empty);
        let mut complete = true;
        let mut count = 0;
        for child in children.iter_descendants(root) {
            let Ok((mesh, transform)) = parts.get(child) else {
                continue;
            };
            let Some(aabb) = meshes.get(&mesh.0).and_then(MeshAabb::get_aabb) else {
                complete = false;
                break;
            };
            // Include the mesh origin too: VisibilityRange can use either its
            // origin or AABB. Never hide geometry while either is still in range.
            next.point(inverse.transform_point3(transform.translation()));
            let relative = GlobalTransform::from(inverse * transform.affine());
            let local = Bounds {
                min: aabb.min().into(),
                max: aabb.max().into(),
            };
            let local = local.transformed(&relative);
            next.point(local.min);
            next.point(local.max);
            count += 1;
        }
        if complete && count > 0 {
            let combined = merged.entry(pending.0).or_insert(next);
            combined.point(next.min);
            combined.point(next.max);
            commands.entity(root).remove::<Pending>();
        }
    }
    for (owner, bounds) in merged.drain() {
        commands.entity(owner).insert(bounds);
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn cull(
    cameras: Query<&GlobalTransform, With<crate::game::ChaseCamera>>,
    pending: Query<&Pending>,
    mut owners: Query<
        (
            Entity,
            &GlobalTransform,
            &Bounds,
            Option<&WorldBounds>,
            &mut Visibility,
            Option<&super::stream::Instance>,
        ),
        With<BuildingInstance>,
    >,
) {
    let Ok(camera) = cameras.single() else { return };
    let position = camera.translation();
    // Exactly the existing City Run mesh ranges, including the overview path.
    let end = if position.y > 150. { 20_000. } else { 750. };
    for (entity, transform, bounds, cached, mut visibility, instance) in &mut owners {
        let outside = instance.is_none_or(super::stream::Instance::settled)
            && !pending.iter().any(|p| p.0 == entity)
            && cached
                .map_or_else(|| bounds.transformed(transform), |world| world.0)
                .outside(position, end);
        visibility.set_if_neq(if outside {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_groups_merge_actual_mesh_bounds_in_owner_space() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .add_systems(Update, prepare);
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::new(10., 20., 8.));
        let owner = app
            .world_mut()
            .spawn((
                BuildingInstance {
                    kind: 0,
                    lod: 2,
                    proof: false,
                },
                GlobalTransform::from_translation(Vec3::X * 1000.),
            ))
            .id();
        let mut roots = vec![];
        for x in [900., 1100.] {
            let root = app.world_mut().spawn((Pending(owner), ChildOf(owner))).id();
            app.world_mut().spawn((
                Mesh3d(mesh.clone()),
                ChildOf(root),
                GlobalTransform::from_translation(Vec3::new(x, 10., 0.)),
            ));
            roots.push(root);
        }
        app.update();
        let bounds = app.world().get::<Bounds>(owner).unwrap();
        assert_eq!(bounds.min, Vec3::new(-105., 0., -4.));
        assert_eq!(bounds.max, Vec3::new(105., 20., 4.));
        assert!(
            roots
                .iter()
                .all(|root| app.world().get::<Pending>(*root).is_none())
        );
        assert!(app.world().resource::<Assets<Mesh>>().get(&mesh).is_some());
    }

    #[test]
    fn whole_geometry_and_nonuniform_transforms_determine_distance() {
        let bounds = Bounds {
            min: Vec3::new(-40., 0., -3.),
            max: Vec3::new(40., 20., 3.),
        };
        let pose = GlobalTransform::from(
            Transform::from_xyz(800., 0., 0.)
                .with_rotation(Quat::from_rotation_y(0.7))
                .with_scale(Vec3::new(2., 1., 3.)),
        );
        let world = bounds.transformed(&pose);
        assert!(!world.outside(Vec3::ZERO, 750.));
        assert!(world.outside(Vec3::new(-100., 0., 0.), 750.));
        // Every corner lies in the conservative world box after rotation/scale.
        for x in [bounds.min.x, bounds.max.x] {
            for y in [bounds.min.y, bounds.max.y] {
                for z in [bounds.min.z, bounds.max.z] {
                    let p = pose.transform_point(Vec3::new(x, y, z));
                    assert!(p.cmpge(world.min).all() && p.cmple(world.max).all());
                }
            }
        }
    }

    #[test]
    fn pending_groups_fail_open_and_overview_restores_distant_owners() {
        let mut app = App::new();
        app.add_systems(Update, cull);
        let camera = app
            .world_mut()
            .spawn((crate::game::ChaseCamera, GlobalTransform::IDENTITY))
            .id();
        let owner = app
            .world_mut()
            .spawn((
                BuildingInstance {
                    kind: 0,
                    lod: 2,
                    proof: false,
                },
                GlobalTransform::from_translation(Vec3::new(1000., 0., 0.)),
                Bounds {
                    min: Vec3::ZERO,
                    max: Vec3::splat(10.),
                },
                Visibility::Inherited,
                bevy_rapier3d::prelude::Collider::cuboid(5., 5., 5.),
            ))
            .id();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Hidden
        );
        let pending = app.world_mut().spawn(Pending(owner)).id();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Inherited
        );
        app.world_mut().despawn(pending);
        app.world_mut()
            .entity_mut(camera)
            .insert(GlobalTransform::from_translation(Vec3::Y * 200.));
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Inherited
        );
        assert!(
            app.world()
                .get::<bevy_rapier3d::prelude::Collider>(owner)
                .is_some()
        );
    }
}

#[cfg(test)]
mod cached_tests {
    use super::*;
    #[test]
    fn exact_world_bounds_cache_changes_only_after_actual_owner_changes() {
        let mut app = App::new();
        app.add_systems(Update, (cache_world_bounds, cull).chain());
        app.world_mut()
            .spawn((crate::game::ChaseCamera, GlobalTransform::IDENTITY));
        let bounds = Bounds {
            min: Vec3::new(-40., 0., -3.),
            max: Vec3::new(40., 20., 3.),
        };
        let pose = GlobalTransform::from(
            Transform::from_xyz(800., 0., 0.)
                .with_rotation(Quat::from_rotation_y(0.7))
                .with_scale(Vec3::new(2., 1., 3.)),
        );
        let owner = app
            .world_mut()
            .spawn((
                BuildingInstance {
                    kind: 0,
                    lod: 2,
                    proof: false,
                },
                pose,
                bounds,
                Visibility::Inherited,
            ))
            .id();
        app.update();
        let expected = bounds.transformed(&pose);
        let actual = app.world().get::<WorldBounds>(owner).unwrap().0;
        assert_eq!(actual.min, expected.min);
        assert_eq!(actual.max, expected.max);
        let before = app
            .world()
            .entity(owner)
            .get_ref::<WorldBounds>()
            .unwrap()
            .last_changed();
        app.update();
        app.update();
        assert_eq!(
            before,
            app.world()
                .entity(owner)
                .get_ref::<WorldBounds>()
                .unwrap()
                .last_changed()
        );
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Inherited
        );
        let moved = GlobalTransform::from_translation(Vec3::X * 2000.);
        app.world_mut().entity_mut(owner).insert(moved);
        app.update();
        assert_eq!(
            app.world().get::<WorldBounds>(owner).unwrap().0.min,
            bounds.transformed(&moved).min
        );
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Hidden
        );
        let extended = Bounds {
            min: Vec3::new(-1500., 0., 0.),
            max: Vec3::splat(10.),
        };
        app.world_mut().entity_mut(owner).insert(extended);
        app.update();
        assert_eq!(
            app.world().get::<WorldBounds>(owner).unwrap().0.min,
            extended.transformed(&moved).min
        );
        assert_eq!(
            *app.world().get::<Visibility>(owner).unwrap(),
            Visibility::Inherited
        );
    }
}
