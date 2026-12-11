//! One-step crossing-Cow obstruction response. No collider/force/rig mutation.
//! Stops this patrol clock for one skipped fixed step; solid fast impacts remain.
use super::*;
use bevy::ecs::system::SystemParam;
use bevy_rapier3d::{
    parry::{
        bounding_volume::{Aabb, BoundingVolume},
        query::NonlinearRigidMotion,
        shape::{Shape, SharedShape},
    },
    rapier::{
        dynamics::{RigidBodyPosition, RigidBodyType},
        geometry::Collider as RawCollider,
        math::Pose,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct Queries<'w, 's> {
    pub(super) context: ReadRapierContext<'w, 's>,
    timestep: Option<Res<'w, TimestepMode>>,
    parents: Query<'w, 's, (), With<ChildOf>>,
    owned: Query<'w, 's, (Entity, &'static crate::recovery::OwnedBody)>,
    npcs: Query<'w, 's, &'static crate::npc::Npc>,
    riders: Query<
        'w,
        's,
        (
            Entity,
            &'static crate::game::Rider,
            Option<&'static crate::vehicle::BikeState>,
            Option<&'static Collider>,
            Has<ColliderDisabled>,
            Has<RigidBodyDisabled>,
        ),
    >,
    cows: Query<'w, 's, Entity, With<crate::world_gen::hills::wildlife::CrossingCow>>,
}

/// Exact unchanged authored crossing point, support cache and yaw. Shared by
/// the real update and peer forecast; never reconstruct kinematic speed from
/// its last backend substep's often-zero velocity.
pub(super) fn cow_target(
    path: &Patrol,
    track: &Track,
    ground: Option<&crate::world_gen::hills::wildlife::CrossingGround>,
    elapsed: f32,
) -> Transform {
    let phase = (elapsed * path.speed / path.extent + path.phase).rem_euclid(4.);
    let f = if path.one_way {
        phase.rem_euclid(2.) - 1.
    } else if phase < 2. {
        phase - 1.
    } else {
        3. - phase
    };
    let p = path.center + path.axis * f * path.extent;
    let y = ground.map_or_else(
        || crate::world_gen::hills::crossing_support(track, p),
        |g| g.at(f),
    ) + 0.015;
    let direction = if path.one_way || phase < 2. { 1. } else { -1. };
    Transform::from_translation(p.with_y(y)).with_rotation(
        crate::world_gen::hills::wildlife::cattle_heading(path.axis * direction),
    )
}

pub(super) fn held_phase(path: &Patrol, dt: f32) -> Option<f32> {
    rr_core::wildlife::held_patrol_phase(path.phase, path.speed, path.extent, dt)
}

impl Queries<'_, '_> {
    pub(super) fn candidates(&self) -> Result<Vec<Entity>, &'static str> {
        let mut entities = BTreeSet::new();
        for (entity, owned) in &self.owned {
            if owned.kind == crate::recovery::BodyKind::Ragdoll {
                // Also query unknown ownership fail-closed, never infer a safe
                // gap merely because a current physical registry is missing.
                entities.insert(entity);
            }
        }
        for (entity, rider, bike, shape, collider_disabled, body_disabled) in &self.riders {
            if shape.is_none() || collider_disabled || body_disabled {
                continue;
            }
            let velocity = crate::npc::rider_impact_velocity(Some(rider), bike)
                .ok_or("missing rider collision velocity")?;
            if !velocity.is_finite() {
                return Err("nonfinite rider collision velocity");
            }
            if velocity.length() < rr_core::crash::NPC_KNOCKDOWN_SPEED {
                entities.insert(entity);
            }
        }
        for entity in &self.cows {
            entities.insert(entity);
        }
        Ok(entities.into_iter().collect())
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn allowed(
        &self,
        context: &RapierContext<'_>,
        cow: Entity,
        next: &Transform,
        cow_targets: &BTreeMap<Entity, Transform>,
        candidates: &[Entity],
        dt: f32,
    ) -> Result<bool, &'static str> {
        if !dt.is_finite() || dt <= 0. || next.scale != Vec3::ONE || !valid_transform(next) {
            return Err("invalid target/input clock");
        }
        if self.parents.contains(cow) {
            return Err("parented crossing root requires unsupported hierarchy forecast");
        }
        let current = collider(context, cow).ok_or("cow backend not ready")?;
        let body = current
            .parent()
            .and_then(|h| context.rigidbody_set.bodies.get(h))
            .ok_or("cow body absent")?;
        if !current.is_enabled()
            || current.is_sensor()
            || !body.is_enabled()
            || body.body_type() != RigidBodyType::KinematicPositionBased
        {
            return Err("unsupported crossing body policy");
        }
        let next_root = adapter_root_target(next)?;
        if context
            .colliders
            .collider_parent(context.rigidbody_set, cow)
            != Some(cow)
        {
            return Err("cow collider does not belong to its exact current root");
        }
        let clock = FrameClock::from_mode(self.timestep.as_deref(), dt)?;
        ordinary_rigid(current, body)?;
        let motion = target_motion(current, body, next_root, clock.first)?;
        let held = stationary_at(target_collider_pose(current, next_root)?)?;
        factory_leaf(current.shape())?;
        let mut envelopes = BTreeMap::new();
        for &entity in candidates {
            if entity == cow {
                continue;
            }
            let Some(other) = collider(context, entity) else {
                // An absent collider on an upright actor may be pending initial
                // backend sync. An entity with no physical shape is not proof
                // that the complete current world is safe to move through.
                return Err("candidate backend not ready");
            };
            let Some(other_body) = other
                .parent()
                .and_then(|h| context.rigidbody_set.bodies.get(h))
            else {
                return Err("candidate body absent");
            };
            if !other.is_enabled() || other.is_sensor() || !other_body.is_enabled() {
                continue;
            }
            let at = body.body_type();
            let bt = other_body.body_type();
            if !(current.active_collision_types().test(at, bt)
                || other.active_collision_types().test(at, bt))
                || !current.collision_groups().test(other.collision_groups())
            {
                continue;
            }
            // Solver groups only disable impulses in the SDK; solid contact
            // events remain relevant. Unsupported soft prediction cannot be
            // called clear, even if a later broad-phase bound would be disjoint.
            ordinary_rigid(other, other_body)?;
            let mut unknown_owner = false;
            let (peer, peer_after) = if self.cows.contains(entity) {
                if !self.npcs.get(entity).is_ok_and(crate::npc::Npc::active) {
                    return Err("active cow registry disagrees with enabled collider");
                }
                if other_body.body_type() != RigidBodyType::KinematicPositionBased
                    || context
                        .colliders
                        .collider_parent(context.rigidbody_set, entity)
                        != Some(entity)
                {
                    return Err("peer cow full root/kinematic policy mismatch");
                }
                let next = cow_targets.get(&entity).ok_or("peer cow target absent")?;
                if next.scale != Vec3::ONE || !valid_transform(next) {
                    return Err("invalid peer cow target");
                }
                if self.parents.contains(entity) {
                    return Err("parented peer cow requires unsupported hierarchy forecast");
                }
                let root = adapter_root_target(next)?;
                (
                    target_motion(other, other_body, root, clock.first)?,
                    stationary_at(target_collider_pose(other, root)?)?,
                )
            } else if let Ok((_, owned)) = self.owned.get(entity) {
                if other_body.body_type() != RigidBodyType::Dynamic
                    || context
                        .colliders
                        .collider_parent(context.rigidbody_set, entity)
                        != Some(entity)
                {
                    return Err("ragdoll registry does not match a current dynamic part body");
                }
                unknown_owner = !self.npcs.get(owned.owner).is_ok_and(|n| {
                    !n.active() && !n.retired_awaiting_clear && n.parts.contains(&entity)
                });
                let twist = twist_motion(other, other_body)?;
                (twist, continued(twist, clock.first)?)
            } else {
                if other_body.body_type() != RigidBodyType::Dynamic {
                    // The legacy assisted adapter authors its own kinematic
                    // target elsewhere. Preserve that control path; do not
                    // claim its zero last-substep velocity predicts its future.
                    continue;
                }
                if context
                    .colliders
                    .collider_parent(context.rigidbody_set, entity)
                    != Some(entity)
                {
                    return Err("slow rider collider root disagrees with backend");
                }
                let twist = twist_motion(other, other_body)?;
                (twist, continued(twist, clock.first)?)
            };
            let band = context
                .simulation
                .integration_parameters
                .prediction_distance()
                + current.contact_skin()
                + other.contact_skin();
            if !band.is_finite() || band < 0. {
                return Err("invalid canonical prediction band");
            }
            let envelope = match envelopes.entry(band.to_bits()) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(prediction_envelope(current.shape(), band)?)
                }
            };
            let other_hold = stationary(other)?;
            // The adapter completes the target in substep1, then retains the
            // exact target. Dynamic twist remains an explicit observation-only
            // forecast, not a promise about future force/solver response.
            for (first, after) in [(other_hold, other_hold), (peer, peer_after)] {
                for (a, other_motion, duration) in
                    [(motion, first, clock.first), (held, after, clock.remaining)]
                {
                    if segment_blocked(
                        &a,
                        envelope.as_ref(),
                        &other_motion,
                        other.shape(),
                        duration,
                    )? {
                        if unknown_owner {
                            return Err("blocking ragdoll owner/membership unknown");
                        }
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

fn collider<'a>(context: &'a RapierContext<'_>, entity: Entity) -> Option<&'a RawCollider> {
    context
        .colliders
        .entity2collider()
        .get(&entity)
        .and_then(|h| context.colliders.colliders.get(*h))
}
fn valid_pose(p: &Pose) -> bool {
    p.translation.is_finite() && p.rotation.is_finite() && p.rotation.is_normalized()
}
fn valid_transform(t: &Transform) -> bool {
    t.translation.is_finite() && t.rotation.is_finite() && t.rotation.is_normalized()
}
fn stationary(c: &RawCollider) -> Result<NonlinearRigidMotion, &'static str> {
    if !valid_pose(c.position()) {
        return Err("invalid collider pose");
    }
    Ok(NonlinearRigidMotion::new(
        *c.position(),
        Vec3::ZERO,
        Vec3::ZERO,
        Vec3::ZERO,
    ))
}
fn target_motion(
    c: &RawCollider,
    body: &bevy_rapier3d::rapier::dynamics::RigidBody,
    next_root: Pose,
    dt: f32,
) -> Result<NonlinearRigidMotion, &'static str> {
    if !valid_pose(c.position()) || !valid_pose(body.position()) || !valid_pose(&next_root) {
        return Err("invalid target/body pose");
    }
    if !dt.is_finite() || dt <= 0. {
        return Err("invalid substep clock");
    }
    let center = c.position().inverse() * body.center_of_mass();
    let velocity = RigidBodyPosition {
        position: *body.position(),
        next_position: next_root,
    }
    .interpolate_velocity(1. / dt, body.local_center_of_mass());
    if !center.is_finite() || !velocity.linvel.is_finite() || !velocity.angvel.is_finite() {
        return Err("invalid SDK target motion");
    }
    // Do not canonicalize quaternion hemisphere: the installed SDK does not.
    Ok(NonlinearRigidMotion::new(
        *c.position(),
        center,
        velocity.linvel,
        velocity.angvel,
    ))
}
/// The installed SyncBackend reads GlobalTransform.compute_transform(), not
/// the authored quaternion representation. Reproduce that read-only conversion
/// for supported unparented roots, retaining its actual sign/rounding choices.
fn adapter_root_target(authored: &Transform) -> Result<Pose, &'static str> {
    if authored.scale != Vec3::ONE || !valid_transform(authored) {
        return Err("invalid authored root target");
    }
    let actual_input = GlobalTransform::from(*authored).compute_transform();
    let pose = Pose::from_parts(actual_input.translation, actual_input.rotation);
    if !valid_pose(&pose) {
        return Err("invalid adapter-converted root target");
    }
    Ok(pose)
}
fn target_collider_pose(c: &RawCollider, root: Pose) -> Result<Pose, &'static str> {
    let local = c
        .position_wrt_parent()
        .ok_or("collider parent binding absent")?;
    let pose = root * *local;
    if !valid_pose(local) || !valid_pose(&pose) {
        return Err("invalid exact collider target binding");
    }
    Ok(pose)
}
fn stationary_at(pose: Pose) -> Result<NonlinearRigidMotion, &'static str> {
    if !valid_pose(&pose) {
        return Err("invalid exact held pose");
    }
    Ok(NonlinearRigidMotion::new(
        pose,
        Vec3::ZERO,
        Vec3::ZERO,
        Vec3::ZERO,
    ))
}
fn continued(m: NonlinearRigidMotion, elapsed: f32) -> Result<NonlinearRigidMotion, &'static str> {
    let pose = m.position_at_time(elapsed);
    if !valid_pose(&pose) {
        return Err("invalid continued dynamic forecast");
    }
    Ok(NonlinearRigidMotion::new(
        pose,
        m.local_center,
        m.linvel,
        m.angvel,
    ))
}
fn ordinary_rigid(
    c: &RawCollider,
    body: &bevy_rapier3d::rapier::dynamics::RigidBody,
) -> Result<(), &'static str> {
    if body.soft_ccd_prediction() != 0. || body.is_soft_frame() || c.deformable_mesh_ref().is_some()
    {
        return Err("unsupported soft prediction/deformable pair");
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct FrameClock {
    first: f32,
    remaining: f32,
}
impl FrameClock {
    fn from_mode(mode: Option<&TimestepMode>, input_dt: f32) -> Result<Self, &'static str> {
        let Some(TimestepMode::Fixed { dt, substeps }) = mode else {
            return Err("missing/unsupported fixed adapter clock");
        };
        if !dt.is_finite()
            || *dt <= 0.
            || !input_dt.is_finite()
            || input_dt.to_bits() != dt.to_bits()
            || *substeps == 0
        {
            return Err("inconsistent fixed adapter clock");
        }
        let first = *dt / *substeps as f32;
        let remaining = first * (*substeps - 1) as f32;
        if !first.is_finite() || first <= 0. || !remaining.is_finite() {
            return Err("invalid adapter substep duration");
        }
        Ok(Self { first, remaining })
    }
}
fn segment_blocked(
    a: &NonlinearRigidMotion,
    shape: &dyn Shape,
    b: &NonlinearRigidMotion,
    other: &dyn Shape,
    duration: f32,
) -> Result<bool, &'static str> {
    if !duration.is_finite() || duration < 0. {
        return Err("invalid segment clock");
    }
    if !swept_bounds(a, shape, duration)?.intersects(&swept_bounds(b, other, duration)?) {
        return Ok(false);
    }
    if duration == 0. {
        // One-substep mode still checks the exact authoritative endpoint.
        return bevy_rapier3d::parry::query::intersection_test(&a.start, shape, &b.start, other)
            .map(|hit| hit.intersecting)
            .map_err(|_| "unsupported exact endpoint pair");
    }
    let hit =
        bevy_rapier3d::parry::query::cast_shapes_nonlinear(a, shape, b, other, 0., duration, true)
            .map_err(|_| "unsupported full-shape pair")?;
    if hit.as_ref().is_some_and(|h| !h.time_of_impact.is_finite()) {
        return Err("nonfinite cast result");
    }
    Ok(hit.is_some())
}

fn twist_motion(
    c: &RawCollider,
    body: &bevy_rapier3d::rapier::dynamics::RigidBody,
) -> Result<NonlinearRigidMotion, &'static str> {
    if !valid_pose(c.position()) || !body.linvel().is_finite() || !body.angvel().is_finite() {
        return Err("invalid dynamic motion");
    }
    let center = c.position().inverse() * body.center_of_mass();
    if !center.is_finite() {
        return Err("invalid dynamic center");
    }
    Ok(NonlinearRigidMotion::new(
        *c.position(),
        center,
        body.linvel(),
        body.angvel(),
    ))
}

/// Exact Minkowski prediction envelope of the current Cow factory's actual
/// compound cuboid. No body or backend contact parameter is changed. Unknown
/// shapes fail closed instead of using a guessed body-sized proxy.
fn prediction_envelope(shape: &dyn Shape, band: f32) -> Result<SharedShape, &'static str> {
    if !band.is_finite() || band < 0. {
        return Err("invalid canonical prediction band");
    }
    let (pose, half) = factory_leaf(shape)?;
    Ok(SharedShape::compound(vec![(
        pose,
        SharedShape::round_cuboid(half.x, half.y, half.z, band),
    )]))
}
fn factory_leaf(shape: &dyn Shape) -> Result<(Pose, Vec3), &'static str> {
    let compound = shape.as_compound().ok_or("unexpected cow root shape")?;
    if compound.shapes().len() != 1 {
        return Err("unexpected cow root leaf count");
    }
    let (pose, leaf) = &compound.shapes()[0];
    let cube = leaf.as_cuboid().ok_or("unexpected cow root leaf shape")?;
    if !valid_pose(pose) || !cube.half_extents.is_finite() || cube.half_extents.min_element() <= 0.
    {
        return Err("invalid actual cow root shape");
    }
    Ok((*pose, cube.half_extents))
}

/// Broad-phase rejection only. A COM-radius enclosure contains all intermediate
/// rotations; endpoint AABBs alone would miss a rotating corner. Arithmetic is
/// rounded outward one representable value, not a gameplay clearance margin.
fn swept_bounds(
    m: &NonlinearRigidMotion,
    shape: &dyn Shape,
    dt: f32,
) -> Result<Aabb, &'static str> {
    let local = shape.compute_local_aabb();
    if !local.mins.is_finite() || !local.maxs.is_finite() || !m.local_center.is_finite() {
        return Err("invalid local shape bounds");
    }
    let ext = (local.mins - m.local_center)
        .abs()
        .max((local.maxs - m.local_center).abs());
    let radius = ((ext.x.next_up() + ext.y.next_up()).next_up() + ext.z.next_up()).next_up();
    let a = m.start * m.local_center;
    let b = a + m.linvel * dt;
    if !radius.is_finite() || !a.is_finite() || !b.is_finite() {
        return Err("invalid swept bounds");
    }
    let lo = a.min(b) - Vec3::splat(radius);
    let hi = a.max(b) + Vec3::splat(radius);
    let mins = Vec3::new(lo.x.next_down(), lo.y.next_down(), lo.z.next_down());
    let maxs = Vec3::new(hi.x.next_up(), hi.y.next_up(), hi.z.next_up());
    if !mins.is_finite() || !maxs.is_finite() {
        return Err("nonfinite swept bounds");
    }
    Ok(Aabb::new(mins, maxs))
}

#[cfg(test)]
mod tests;
