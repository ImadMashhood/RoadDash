//! Placement of the real standing capsule. Surface overlap alone cannot detect
//! the interior of a hollow, closed building mesh, so authored envelope volume
//! is checked independently of detail visibility and collision representation.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RejectedShapeKind {
    StandingIntersection,
    ActualContact,
    ActualSweep,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RejectedShapeQuery {
    pub entity: Entity,
    pub kind: RejectedShapeKind,
}
#[derive(Default)]
struct RejectionCollector {
    enabled: bool,
    failed: bool,
    queries: Vec<RejectedShapeQuery>,
}
impl RejectionCollector {
    fn record(&mut self, entity: Entity, kind: RejectedShapeKind) {
        if !self.enabled {
            return;
        }
        let query = RejectedShapeQuery { entity, kind };
        if self.queries.contains(&query) {
            return;
        }
        if self.queries.len() >= 128 {
            self.failed = true;
        } else {
            self.queries.push(query);
        }
    }
    fn unsupported(&mut self) {
        if self.enabled {
            self.failed = true;
        }
    }
}
pub(super) struct PlacementObservation {
    pub center: Option<Vec3>,
    pub rejected: Vec<RejectedShapeQuery>,
    pub reliable: bool,
}

thread_local! {
    static FAILURE_TRACE: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}
static REJECTED_TRACES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::BTreeMap<Entity, Vec<String>>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::BTreeMap::new()));

fn begin_capture() {
    if std::env::var_os("ROADDASH_CAPTURE_STANDUP_FAILURE").is_some() {
        FAILURE_TRACE.with(|trace| *trace.borrow_mut() = Some(Vec::new()));
    }
}

fn finish_capture(owner: Entity, rejected: bool) {
    let lines = FAILURE_TRACE.with(|trace| trace.borrow_mut().take());
    if let Some(lines) = lines
        && let Ok(mut traces) = REJECTED_TRACES.lock()
    {
        traces.remove(&owner);
        if rejected {
            if traces.len() >= 32
                && let Some(first) = traces.keys().next().copied()
            {
                traces.remove(&first);
            }
            traces.insert(owner, lines);
        }
    }
}

pub(super) fn emit_failure(owner: Entity) {
    if let Ok(mut traces) = REJECTED_TRACES.lock()
        && let Some(lines) = traces.remove(&owner)
    {
        eprintln!(
            "STANDUP terminal_failure owner={owner:?} buffered_lines={}",
            lines.len()
        );
        for line in lines {
            eprintln!("{line}");
        }
    }
}

pub(super) fn trace_line(args: std::fmt::Arguments<'_>) {
    let buffered = FAILURE_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        if let Some(lines) = trace.as_mut() {
            if lines.len() < 192 {
                let mut line = args.to_string();
                if line.len() > 4096 {
                    let mut end = 4096;
                    while !line.is_char_boundary(end) {
                        end -= 1;
                    }
                    line.truncate(end);
                }
                lines.push(line);
            }
            true
        } else {
            false
        }
    });
    if !buffered {
        eprintln!("{args}");
    }
}

pub(super) fn trace_at(height: f32) -> bool {
    (std::env::var_os("ROADDASH_TRACE_STANDUP").is_some()
        || FAILURE_TRACE.with(|trace| trace.borrow().is_some()))
        && std::env::var("ROADDASH_TRACE_STANDUP_MIN_Y")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .is_none_or(|minimum| height >= minimum)
}

/// Metadata only: never format a mesh/heightfield's complete vertex payload.
fn trace_blocker(context: &RapierContext<'_>, entity: Entity) {
    let Some(collider) = context
        .colliders
        .entity2collider()
        .get(&entity)
        .and_then(|handle| context.colliders.colliders.get(*handle))
    else {
        trace_line(format_args!(
            "STANDUP blocker entity={entity:?} missing_backend_collider"
        ));
        return;
    };
    let body_type = collider
        .parent()
        .and_then(|handle| context.rigidbody_set.bodies.get(handle))
        .map(|body| body.body_type());
    trace_line(format_args!(
        "STANDUP blocker entity={entity:?} world_pose={:?} shape_type={:?} world_aabb={:?} parent_body_type={body_type:?}",
        collider.position(),
        collider.shape().shape_type(),
        collider.compute_aabb()
    ));
}

fn enclosed(
    track: &Track,
    center: Vec3,
    slice: Option<&crate::world_gen::hills::city_slice::CitySlice>,
) -> bool {
    let (source, point, only) = if let Some(city) = &track.metropolis {
        (city.as_ref(), center, None)
    } else if let Some(slice) = slice.filter(|_| track.is_hills()) {
        let source = Track::hills_city_source_track();
        let Some(city) = &source.metropolis else {
            return false;
        };
        let point = center + Track::hills_city_source_origin() - Vec3::Y * 8.;
        (city.as_ref(), point, Some(slice))
    } else {
        return false;
    };
    source.buildings.iter().any(|building| {
        if only.is_some_and(|slice| !slice.source_building_ids.contains(&building.id))
            || !rr_core::recovery::inside_closed_footprint(
                point.xz().to_array(),
                &building.shape.rings,
            )
        {
            return false;
        }
        // These are the exact resident envelope roof and foundation levels,
        // independent of model LOD/readiness. A valid rooftop foot stays above
        // the roof and must never be rejected by a two-dimensional footprint.
        let roof = building
            .shape
            .vertices()
            .map(|[x, z]| {
                let local = if only.is_some() {
                    Vec2::new(x, z) - Track::hills_city_source_origin().xz()
                } else {
                    Vec2::new(x, z)
                };
                track.terrain_height(local.x, local.y)
            })
            .fold(f32::NEG_INFINITY, f32::max)
            + 0.12
            + building.height;
        let foundation = track.terrain_height(center.x, center.z) - 0.8;
        center.y - 0.93 < roof - 0.01 && center.y + 0.93 > foundation
    })
}

/// Admit a conservative prone envelope above the actual starting support.
/// Initial overlap is allowed only as verified shallow support-plane contact;
/// walls/curbs/ceilings remain in every query, including the vertical rise.
fn prone_start(
    context: &RapierContext<'_>,
    torso: Vec3,
    rotation: Quat,
    prone: &Collider,
    support: (Vec3, Vec3),
    filter: QueryFilter<'_>,
) -> Option<Vec3> {
    let (surface, normal) = support;
    let axis = rotation * Vec3::Y;
    let extent = 0.28 + 0.65 * axis.dot(normal).abs();
    let rise = ((extent + 0.03 - (torso - surface).dot(normal)) / normal.y).max(0.);
    if rise <= f32::EPSILON {
        return Some(torso);
    }
    let mut overlaps = Vec::new();
    context.intersect_shape(torso, rotation, prone.raw.as_ref(), filter, |entity, _| {
        overlaps.push(entity);
        true
    });
    for entity in overlaps {
        let only_entity = |other, _: &bevy_rapier3d::rapier::geometry::Collider| other == entity;
        let (_, hit) = context.cast_shape(
            torso,
            rotation,
            -normal,
            prone.raw.as_ref(),
            ShapeCastOptions {
                max_time_of_impact: f32::EPSILON,
                stop_at_penetration: true,
                ..default()
            },
            QueryFilter::default()
                .exclude_sensors()
                .predicate(&only_entity),
        )?;
        let details = hit.details?;
        if details.normal1.y < std::f32::consts::FRAC_1_SQRT_2
            || (details.witness1 - surface).dot(normal).abs() > 0.03
        {
            return None;
        }
    }
    // Separating initial floor penetration is the only admitted initial overlap.
    // A second hit during the rise, including a shared-mesh wall, still blocks.
    if context
        .cast_shape(
            torso,
            rotation,
            Vec3::Y,
            prone.raw.as_ref(),
            ShapeCastOptions {
                max_time_of_impact: rise,
                stop_at_penetration: false,
                ..default()
            },
            filter,
        )
        .is_some()
    {
        return None;
    }
    let start = torso + Vec3::Y * rise;
    let mut blocked = false;
    context.intersect_shape(start, rotation, prone.raw.as_ref(), filter, |_, _| {
        blocked = true;
        false
    });
    (!blocked).then_some(start)
}

/// Certify all geometry, including swept endpoints, against one verified
/// support half-space. Uncertain/nonfinite bounds retain ordinary collision tests.
fn support_certificate(
    body_bounds: &bevy_rapier3d::parry::bounding_volume::Aabb,
    movement: Vec3,
    support: (Vec3, Vec3),
    obstacle_bounds: &bevy_rapier3d::parry::bounding_volume::Aabb,
) -> bool {
    let (surface, normal) = support;
    let plane = surface.dot(normal);
    let minimum = ((body_bounds.mins + body_bounds.maxs) * 0.5).dot(normal)
        - ((body_bounds.maxs - body_bounds.mins) * 0.5).dot(normal.abs());
    let swept_minimum = minimum.min(minimum + movement.dot(normal));
    let numeric_tolerance = f32::EPSILON * surface.length().max(1.);
    let maximum = ((obstacle_bounds.mins + obstacle_bounds.maxs) * 0.5).dot(normal)
        + ((obstacle_bounds.maxs - obstacle_bounds.mins) * 0.5).dot(normal.abs());
    movement.is_finite()
        && surface.is_finite()
        && normal.is_finite()
        && minimum.is_finite()
        && numeric_tolerance.is_finite()
        && numeric_tolerance <= 0.03
        && plane.is_finite()
        && swept_minimum.is_finite()
        && maximum.is_finite()
        && swept_minimum >= plane - 0.03 + numeric_tolerance
        && maximum <= plane + numeric_tolerance
}

/// Check one exact translated body against every solid. Only shallow contact on
/// the verified support plane, or a strictly separating initial contact, is valid.
#[allow(clippy::too_many_arguments)]
fn actual_contacts_clear(
    context: &RapierContext<'_>,
    body: &bevy_rapier3d::rapier::geometry::Collider,
    offset: Vec3,
    movement: Option<Vec3>,
    support: (Vec3, Vec3),
    own_wreck: Option<Entity>,
    first_leg: bool,
    filter: QueryFilter<'_>,
    collector: &mut RejectionCollector,
) -> bool {
    let mut pose = *body.position();
    pose.translation += offset;
    let mut overlaps = Vec::new();
    context.intersect_shape(
        pose.translation,
        pose.rotation,
        body.shape(),
        filter,
        |entity, _| {
            overlaps.push(entity);
            true
        },
    );
    for entity in overlaps {
        let Some(other) = context
            .colliders
            .entity2collider()
            .get(&entity)
            .and_then(|handle| context.colliders.colliders.get(*handle))
        else {
            collector.unsupported();
            return false;
        };
        if Some(entity) != own_wreck
            && support_certificate(
                &body.shape().compute_aabb(&pose),
                movement.unwrap_or(Vec3::ZERO),
                support,
                &other.compute_aabb(),
            )
        {
            continue;
        }
        let contact_result = bevy_rapier3d::parry::query::contact(
            &pose,
            body.shape(),
            other.position(),
            other.shape(),
            0.03,
        );
        let Ok(Some(contact)) = contact_result else {
            collector.unsupported();
            if trace_at(body.position().translation.y) {
                trace_blocker(context, entity);
                trace_line(format_args!(
                    "ACTUAL_ROUTE no_contact entity={entity:?} body={:?} offset={offset:?} movement={movement:?} result={contact_result:?}",
                    body.position()
                ));
            }
            return false;
        };
        if contact.dist > 0. {
            continue;
        }
        let floor = Some(entity) != own_wreck
            && contact.dist >= -0.03
            && contact.normal2.y >= std::f32::consts::FRAC_1_SQRT_2
            && (contact.point2 - support.0).dot(support.1).abs() <= 0.03;
        let separating = contact.dist >= -0.03
            && movement.is_some_and(|delta| contact.normal2.dot(delta) > f32::EPSILON);
        let initial_own_wreck_exit = Some(entity) == own_wreck
            && first_leg
            && offset == Vec3::ZERO
            && movement.is_some_and(|delta| contact.normal2.dot(delta) > f32::EPSILON);
        if !floor && !separating && !initial_own_wreck_exit {
            if contact.dist.is_finite()
                && contact.normal2.is_finite()
                && contact.point1.is_finite()
                && contact.point2.is_finite()
            {
                collector.record(entity, RejectedShapeKind::ActualContact);
            } else {
                collector.unsupported();
            }
            if trace_at(body.position().translation.y) {
                trace_blocker(context, entity);
                trace_line(format_args!(
                    "ACTUAL_ROUTE contact_block entity={entity:?} body={:?} offset={offset:?} movement={movement:?} support={support:?} contact={contact:?}",
                    body.position()
                ));
            }
            return false;
        }
    }
    true
}

/// GJK can report a time-zero floor approach for a tangential contact. Prove
/// that whole collider/whole swept shape analytically instead of trusting that
/// noisy normal. A shared floor/wall compound cannot satisfy this half-space proof.
#[allow(clippy::too_many_arguments)]
fn actual_sweep_clear(
    context: &RapierContext<'_>,
    body: &bevy_rapier3d::rapier::geometry::Collider,
    offset: Vec3,
    movement: Vec3,
    support: (Vec3, Vec3),
    own_wreck: Option<Entity>,
    filter: QueryFilter<'_>,
    collector: &mut RejectionCollector,
) -> bool {
    let pose = body.position();
    let start = pose.translation + offset;
    let mut world_pose = *pose;
    world_pose.translation = start;
    let bounds = body.shape().compute_aabb(&world_pose);
    let mut initial_overlaps = Vec::new();
    context.intersect_shape(start, pose.rotation, body.shape(), filter, |entity, _| {
        initial_overlaps.push(entity);
        true
    });
    let checked = |entity, collider: &bevy_rapier3d::rapier::geometry::Collider| {
        if filter
            .predicate
            .is_some_and(|predicate| !predicate(entity, collider))
        {
            return false;
        }
        if Some(entity) != own_wreck
            && initial_overlaps.contains(&entity)
            && support_certificate(&bounds, movement, support, &collider.compute_aabb())
        {
            return false;
        }
        true
    };
    let checked_filter = QueryFilter {
        predicate: Some(&checked),
        ..filter
    };
    let hit = context.cast_shape(
        start,
        pose.rotation,
        movement.normalize(),
        body.shape(),
        ShapeCastOptions {
            max_time_of_impact: movement.length(),
            stop_at_penetration: false,
            ..default()
        },
        checked_filter,
    );
    if let Some((entity, hit)) = &hit {
        if matches!(
            hit.status,
            bevy_rapier3d::parry::query::ShapeCastStatus::Converged
                | bevy_rapier3d::parry::query::ShapeCastStatus::PenetratingOrWithinTargetDist
        ) && hit.time_of_impact.is_finite()
        {
            collector.record(*entity, RejectedShapeKind::ActualSweep);
        } else {
            collector.unsupported();
        }
    }
    if trace_at(pose.translation.y)
        && let Some((entity, hit)) = &hit
    {
        trace_blocker(context, *entity);
        trace_line(format_args!(
            "ACTUAL_ROUTE cast_block entity={entity:?} body={pose:?} offset={offset:?} movement={movement:?} hit={hit:?}"
        ));
    }
    hit.is_none()
}

/// A conservative capsule may overlap a wreck above a real flat prone rig.
/// Validate its actual owned shapes: support-relative egress, then raise. This only
/// admits a route; it never edits a body pose, collider, force or wreck.
#[allow(clippy::too_many_arguments)]
#[cfg(test)]
fn actual_prone_escape(
    context: &RapierContext<'_>,
    torso: Vec3,
    center: Vec3,
    original_support: (Vec3, Vec3),
    destination_support: (Vec3, Vec3),
    own_ragdoll: &impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
    filter: QueryFilter<'_>,
) -> bool {
    actual_prone_escape_clearance(
        context,
        torso,
        center,
        original_support,
        destination_support,
        own_ragdoll,
        own_wreck,
        0.,
        filter,
    )
}

#[allow(clippy::too_many_arguments)]
fn actual_prone_escape_clearance(
    context: &RapierContext<'_>,
    torso: Vec3,
    center: Vec3,
    original_support: (Vec3, Vec3),
    destination_support: (Vec3, Vec3),
    own_ragdoll: &impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
    clearance: f32,
    filter: QueryFilter<'_>,
) -> bool {
    actual_prone_escape_clearance_observed(
        context,
        torso,
        center,
        original_support,
        destination_support,
        own_ragdoll,
        own_wreck,
        clearance,
        filter,
        &mut RejectionCollector::default(),
    )
}
#[allow(clippy::too_many_arguments)]
fn actual_prone_escape_clearance_observed(
    context: &RapierContext<'_>,
    torso: Vec3,
    center: Vec3,
    original_support: (Vec3, Vec3),
    destination_support: (Vec3, Vec3),
    own_ragdoll: &impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
    clearance: f32,
    filter: QueryFilter<'_>,
    collector: &mut RejectionCollector,
) -> bool {
    let bodies: Vec<_> = context
        .colliders
        .entity2collider()
        .iter()
        .filter(|(entity, _)| own_ragdoll(**entity))
        .filter_map(|(_, handle)| context.colliders.colliders.get(*handle))
        .collect();
    if bodies.is_empty() || bodies.len() > 16 {
        collector.unsupported();
        return false;
    }
    let Some([up, travel, raise]) = rr_core::recovery::support_relative_standup_clearance_route(
        torso.to_array(),
        center.to_array(),
        original_support.0.y,
        destination_support.0.y,
        clearance,
    ) else {
        return false;
    };
    let up = Vec3::from_array(up);
    let travel = Vec3::from_array(travel);
    let raise = Vec3::from_array(raise);
    for body in bodies {
        let mut offset = Vec3::ZERO;
        for (leg, (movement, start_support, end_support)) in [
            (up, original_support, original_support),
            (travel, original_support, destination_support),
            (raise, destination_support, destination_support),
        ]
        .into_iter()
        .skip(usize::from(clearance == 0.))
        .enumerate()
        {
            if !actual_contacts_clear(
                context,
                body,
                offset,
                Some(movement),
                start_support,
                own_wreck,
                leg == 0,
                filter,
                collector,
            ) {
                return false;
            }
            if movement.length_squared() > f32::EPSILON
                && !actual_sweep_clear(
                    context,
                    body,
                    offset,
                    movement,
                    start_support,
                    own_wreck,
                    filter,
                    collector,
                )
            {
                return false;
            }
            offset += movement;
            if !actual_contacts_clear(
                context,
                body,
                offset,
                None,
                end_support,
                own_wreck,
                false,
                filter,
                collector,
            ) {
                return false;
            }
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn actual_prone_escape_observed(
    context: &RapierContext<'_>,
    torso: Vec3,
    center: Vec3,
    original_support: (Vec3, Vec3),
    destination_support: (Vec3, Vec3),
    own_ragdoll: &impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
    filter: QueryFilter<'_>,
    collector: &mut RejectionCollector,
) -> bool {
    actual_prone_escape_clearance_observed(
        context,
        torso,
        center,
        original_support,
        destination_support,
        own_ragdoll,
        own_wreck,
        0.,
        filter,
        collector,
    )
}

/// A malformed backend rotation cannot supply meaningful contact normals. Use
/// the math library's unit-quaternion predicate; never normalize or repair a pose.
fn grounding_pose_valid(pose: &bevy_rapier3d::rapier::math::Pose) -> bool {
    pose.translation.is_finite() && pose.rotation.is_finite() && pose.rotation.is_normalized()
}

/// A current solver contact may support a foot even when the independent closest
/// feature is a side face. Match its exact geometric point/impulse, then rebuild
/// both anchors and the external normal from CURRENT collider/subshape poses.
/// Stored world anchors/normal/impulse alone cannot certify a moved fixed surface.
fn current_fixed_solver_support(
    context: &RapierContext<'_>,
    foot_entity: Entity,
    foot: &bevy_rapier3d::rapier::geometry::Collider,
    external_fixed: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
) -> bool {
    use bevy_rapier3d::rapier::math::Pose;
    for pair in context.contact_pairs_with(foot_entity) {
        if !pair.has_any_active_contact() {
            continue;
        }
        let first = pair.collider1() == Some(foot_entity);
        let other_entity = if first {
            pair.collider2()
        } else {
            pair.collider1()
        };
        let Some(other_entity) = other_entity else {
            continue;
        };
        let Some(other) = context
            .colliders
            .entity2collider()
            .get(&other_entity)
            .and_then(|handle| context.colliders.colliders.get(*handle))
        else {
            continue;
        };
        if !external_fixed(other_entity, other) {
            continue;
        }
        let (collider1, collider2) = if first { (foot, other) } else { (other, foot) };
        for manifold in pair.manifolds() {
            if manifold.num_solver_contacts() == 0 {
                continue;
            }
            let sub1 = manifold
                .raw
                .subshape_pos1()
                .copied()
                .unwrap_or(Pose::IDENTITY);
            let sub2 = manifold
                .raw
                .subshape_pos2()
                .copied()
                .unwrap_or(Pose::IDENTITY);
            if !grounding_pose_valid(&sub1) || !grounding_pose_valid(&sub2) {
                continue;
            }
            let current1 = *collider1.position() * sub1;
            let current2 = *collider2.position() * sub2;
            if !grounding_pose_valid(&current1) || !grounding_pose_valid(&current2) {
                continue;
            }
            let outward = if first {
                current2.rotation * manifold.local_n2()
            } else {
                current1.rotation * manifold.local_n1()
            };
            if !outward.is_finite()
                || !outward.is_normalized()
                || outward.y < std::f32::consts::FRAC_1_SQRT_2
            {
                continue;
            }
            for solver in manifold.solver_contacts() {
                let Some(geometric) = manifold.point(solver.contact_id() as usize) else {
                    continue;
                };
                if !geometric.impulse().is_finite()
                    || geometric.impulse() <= 0.
                    || !geometric.dist().is_finite()
                    || geometric.dist() < -0.03
                    || geometric.dist() > 0.03
                    || !solver.dist().is_finite()
                    || solver.dist() < -0.03
                    || solver.dist() > 0.03
                    || !geometric.local_p1().is_finite()
                    || !geometric.local_p2().is_finite()
                {
                    continue;
                }
                let point1 = current1.transform_point(geometric.local_p1());
                let point2 = current2.transform_point(geometric.local_p2());
                if point1.is_finite() && point2.is_finite() && point1.distance(point2) <= 0.03 {
                    return true;
                }
            }
        }
    }
    false
}

/// Narrow eligibility for caching a rejected original ray. Two actual feet (or
/// the baseline's two lower-leg boxes) must touch external fixed geometry while
/// the complete backend rig is resting. Strict geometry admits only nonpositive
/// gaps; the separate solver branch requires the same current point's positive
/// impulse and recomputed current anchors. No cached Pilot/support flag is used.
/// The archived fixed-pose control still uses the unchanged geometric branch.
fn grounded_start(
    context: &RapierContext<'_>,
    owner: Entity,
    own_ragdoll: &impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
) -> bool {
    let parts: Vec<_> = context
        .colliders
        .entity2collider()
        .iter()
        .filter(|(entity, _)| own_ragdoll(**entity))
        .filter_map(|(entity, handle)| {
            context
                .colliders
                .colliders
                .get(*handle)
                .map(|shape| (*entity, shape))
        })
        .collect();
    let foot_halves = match parts.len() {
        11 => [
            crate::human::SPECS[8].1 * 0.5,
            crate::human::SPECS[10].1 * 0.5,
        ],
        16 => {
            let specs = crate::biomechanics::specs();
            [specs[14].size * 0.5, specs[15].size * 0.5]
        }
        _ => return false,
    };
    if foot_halves
        .iter()
        .any(|half| !half.is_finite() || !half.cmpgt(Vec3::ZERO).all())
        || foot_halves[0] != foot_halves[1]
    {
        // Current bilateral specs are identical; unsupported/asymmetric future
        // authoring fails closed instead of silently treating one foot as both.
        return false;
    }
    // The physical foot boxes are identical on both sides. Match the accepted
    // authoring spec, never collider iteration order or a guessed Entity index.
    let mut feet = Vec::new();
    for (entity, part) in &parts {
        if part.is_sensor() || !part.is_enabled() || !grounding_pose_valid(part.position()) {
            return false;
        }
        let Some(body) = part
            .parent()
            .and_then(|h| context.rigidbody_set.bodies.get(h))
        else {
            return false;
        };
        if !body.is_enabled() || !grounding_pose_valid(body.position())
            || (!body.is_dynamic() && !body.is_fixed())
            || !body.linvel().is_finite() || !body.angvel().is_finite()
            // Existing shared resting_fixed_support limits, not new tuning.
            || body.linvel().length() >= 0.05 || body.angvel().length() >= 0.1
        {
            return false;
        }
        if part
            .shape()
            .as_cuboid()
            .is_some_and(|shape| foot_halves.iter().all(|half| shape.half_extents == *half))
        {
            feet.push((*entity, *part));
        }
    }
    if feet.len() != 2 {
        return false;
    }
    let external_fixed = |entity: Entity, other: &bevy_rapier3d::rapier::geometry::Collider| {
        let parent = context
            .colliders
            .collider_parent(context.rigidbody_set, entity)
            .unwrap_or(entity);
        entity != owner
            && parent != owner
            && !own_ragdoll(entity)
            && !own_ragdoll(parent)
            && Some(entity) != own_wreck
            && Some(parent) != own_wreck
            && !other.is_sensor()
            && other.is_enabled()
            && grounding_pose_valid(other.position())
            && other.parent().is_none_or(|handle| {
                context
                    .rigidbody_set
                    .bodies
                    .get(handle)
                    .is_some_and(|body| {
                        body.is_enabled()
                            && body.is_fixed()
                            && grounding_pose_valid(body.position())
                    })
            })
    };
    for (foot_entity, foot) in feet {
        let mut supported = false;
        context.intersect_shape(
            foot.position().translation,
            foot.position().rotation,
            foot.shape(),
            QueryFilter::default()
                .exclude_sensors()
                .predicate(&external_fixed),
            |_, other| {
                let contact = bevy_rapier3d::parry::query::contact(
                    foot.position(),
                    foot.shape(),
                    other.position(),
                    other.shape(),
                    0.03,
                );
                if let Ok(Some(contact)) = contact {
                    // normal2 is the external shape's outward world normal,
                    // pointing toward this owned foot. Existing shallow budget.
                    supported |= contact.dist.is_finite()
                        && contact.dist >= -0.03
                        && contact.dist <= 0.
                        && contact.point1.is_finite()
                        && contact.point2.is_finite()
                        && contact.normal1.is_finite()
                        && contact.normal2.is_finite()
                        && contact.normal2.y >= std::f32::consts::FRAC_1_SQRT_2;
                }
                !supported
            },
        );
        if !supported {
            supported = current_fixed_solver_support(context, foot_entity, foot, &external_fixed);
        }
        if !supported {
            return false;
        }
    }
    true
}

fn clearance_mode() -> Option<bool> {
    match std::env::var("ROADDASH_PRONE_CLEARANCE").as_deref() {
        Ok("query") => Some(false),
        Ok("compare") => Some(true),
        _ => None,
    }
}
fn first_clearance_query(owner: Entity, wreck: Option<Entity>) -> bool {
    static SEEN: std::sync::LazyLock<
        std::sync::Mutex<std::collections::BTreeSet<(Entity, Entity)>>,
    > = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::BTreeSet::new()));
    let Some(wreck) = wreck else {
        return false;
    };
    let Ok(mut seen) = SEEN.lock() else {
        return false;
    };
    seen.len() < 64 && seen.insert((owner, wreck))
}

/// Return the unchanged original centre if valid, otherwise the first nearby
/// supported standing volume reachable by a swept prone-body envelope. Never
/// return a point across a solid wall or relocate the wreck to manufacture reach.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn place(
    context: &RapierContext<'_>,
    track: &Track,
    torso: Vec3,
    rotation: Quat,
    owner: Entity,
    slice: Option<&crate::world_gen::hills::city_slice::CitySlice>,
    own_ragdoll: impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
) -> Option<Vec3> {
    place_inner(
        context,
        track,
        torso,
        rotation,
        owner,
        slice,
        own_ragdoll,
        own_wreck,
        &mut RejectionCollector::default(),
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn place_observed(
    context: &RapierContext<'_>,
    track: &Track,
    torso: Vec3,
    rotation: Quat,
    owner: Entity,
    slice: Option<&crate::world_gen::hills::city_slice::CitySlice>,
    own_ragdoll: impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
) -> PlacementObservation {
    let mut collector = RejectionCollector {
        enabled: true,
        ..default()
    };
    let center = place_inner(
        context,
        track,
        torso,
        rotation,
        owner,
        slice,
        own_ragdoll,
        own_wreck,
        &mut collector,
    );
    PlacementObservation {
        center,
        rejected: collector.queries,
        reliable: !collector.failed,
    }
}
#[allow(clippy::too_many_arguments)]
fn place_inner(
    context: &RapierContext<'_>,
    track: &Track,
    torso: Vec3,
    rotation: Quat,
    owner: Entity,
    slice: Option<&crate::world_gen::hills::city_slice::CitySlice>,
    own_ragdoll: impl Fn(Entity) -> bool,
    own_wreck: Option<Entity>,
    collector: &mut RejectionCollector,
) -> Option<Vec3> {
    begin_capture();
    let trace = trace_at(torso.y);
    if trace {
        trace_line(format_args!(
            "STANDUP begin owner={owner:?} torso={torso:?} rotation={rotation:?} own_wreck={own_wreck:?}"
        ));
        for (entity, handle) in context.colliders.entity2collider() {
            if (own_ragdoll(*entity) || Some(*entity) == own_wreck)
                && let Some(body) = context.colliders.colliders.get(*handle)
            {
                trace_line(format_args!(
                    "STANDUP owned entity={entity:?} pose={:?} shape={:?}",
                    body.position(),
                    body.shape().as_typed_shape()
                ));
            }
        }
    }
    let predicate = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
        entity != owner && !own_ragdoll(entity)
    };
    let filter = QueryFilter::default()
        .exclude_sensors()
        .predicate(&predicate);
    let support_filter =
        QueryFilter::from(QueryFilterFlags::EXCLUDE_DYNAMIC | QueryFilterFlags::EXCLUDE_SENSORS)
            .predicate(&predicate);
    let standing = Collider::capsule_y(0.65, 0.28);
    let prone = Collider::capsule_y(0.65, 0.28);
    let prone_rotation = rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let clearance_mode = clearance_mode();
    let mut clearance_candidates = Vec::new();
    let mut original_support = None;
    let mut route_start = None;
    let mut grounded = None;
    for [x, z] in rr_core::recovery::standup_offsets() {
        let point = torso + rotation * Vec3::new(x, 0., z);
        let Some((_, hit)) = context.cast_ray_and_get_normal(
            point + Vec3::Y * 0.2,
            Vec3::NEG_Y,
            4.,
            true,
            support_filter,
        ) else {
            if trace {
                trace_line(format_args!(
                    "STANDUP candidate x={x} z={z} no_support point={point:?}"
                ));
            }
            continue;
        };
        if trace {
            trace_line(format_args!(
                "STANDUP candidate x={x} z={z} point={point:?} hit={hit:?}"
            ));
        }
        if hit.normal.y < std::f32::consts::FRAC_1_SQRT_2 {
            continue;
        }
        let floor = point.y + 0.2 - hit.time_of_impact;
        if point.y - floor > 1.6 {
            if x == 0.
                && z == 0.
                && *grounded
                    .get_or_insert_with(|| grounded_start(context, owner, &own_ragdoll, own_wreck))
            {
                // Only preserve an origin-plane input for the existing route
                // checks. The over-height original standing candidate remains
                // rejected, as do ALL over-height neighboring candidates.
                original_support = Some((Vec3::new(point.x, floor, point.z), hit.normal));
            }
            continue;
        }
        if x == 0. && z == 0. {
            original_support = Some((Vec3::new(point.x, floor, point.z), hit.normal));
        }
        // Preserve the old two additions exactly for original-position parity.
        let center = Vec3::new(point.x, floor + 0.03, point.z) + Vec3::Y * 0.95;
        if enclosed(track, center, slice) {
            continue;
        }
        let mut blocked = false;
        context.intersect_shape(
            center,
            rotation,
            standing.raw.as_ref(),
            filter,
            |entity, _| {
                if trace {
                    trace_blocker(context, entity);
                    trace_line(format_args!("STANDUP standing_hit entity={entity:?}"));
                }
                collector.record(entity, RejectedShapeKind::StandingIntersection);
                blocked = true;
                false
            },
        );
        if blocked {
            if trace {
                trace_line(format_args!("STANDUP standing_block center={center:?}"));
            }
            continue;
        }
        if x != 0. || z != 0. {
            let Some(support) = original_support else {
                continue;
            };
            let capsule_clear = route_start
                .get_or_insert_with(|| {
                    prone_start(context, torso, prone_rotation, &prone, support, filter)
                })
                .is_some_and(|start| {
                    let delta = center - start;
                    context
                        .cast_shape(
                            start,
                            prone_rotation,
                            delta.normalize_or_zero(),
                            prone.raw.as_ref(),
                            ShapeCastOptions {
                                max_time_of_impact: delta.length(),
                                stop_at_penetration: true,
                                ..default()
                            },
                            filter,
                        )
                        .is_none()
                });
            if !capsule_clear
                && !actual_prone_escape_observed(
                    context,
                    torso,
                    center,
                    support,
                    (Vec3::new(point.x, floor, point.z), hit.normal),
                    &own_ragdoll,
                    own_wreck,
                    filter,
                    collector,
                )
            {
                if clearance_mode.is_some() && clearance_candidates.len() < 32 {
                    clearance_candidates.push((
                        center,
                        support,
                        (Vec3::new(point.x, floor, point.z), hit.normal),
                    ));
                }
                continue;
            }
        }
        if trace {
            trace_line(format_args!("STANDUP admitted center={center:?}"));
        }
        finish_capture(owner, false);
        return Some(center);
    }
    if let Some(admit) = clearance_mode
        && first_clearance_query(owner, own_wreck)
    {
        let actual_owned_shapes = context
            .colliders
            .entity2collider()
            .keys()
            .filter(|entity| own_ragdoll(**entity))
            .count();
        for (index, (center, support, destination)) in clearance_candidates.into_iter().enumerate()
        {
            let pose = bevy_rapier3d::rapier::math::Pose::from_parts(center, rotation);
            let gap = if grounding_pose_valid(&pose) {
                standing.raw.compute_aabb(&pose).mins.y - destination.0.y
            } else {
                f32::NAN
            };
            eprintln!(
                "PRONE_CLEARANCE_QUERY phase=begin owner={owner:?} wreck={own_wreck:?} mode={} candidate={index} torso={torso:?} center={center:?} floor={} gap={gap} actual_owned_shapes={actual_owned_shapes}",
                if admit { "compare" } else { "query" },
                destination.0.y
            );
            let qualified = grounding_pose_valid(&pose)
                && gap.is_finite()
                && gap > 0.
                && actual_prone_escape_clearance(
                    context,
                    torso,
                    center,
                    support,
                    destination,
                    &own_ragdoll,
                    own_wreck,
                    gap,
                    filter,
                );
            let unix_ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .map(|time| time.as_nanos());
            eprintln!(
                "PRONE_CLEARANCE_QUERY phase=result unix_ns={unix_ns:?} owner={owner:?} wreck={own_wreck:?} mode={} candidate={index} torso={torso:?} center={center:?} floor={} gap={gap} actual_owned_shapes={actual_owned_shapes} qualified={qualified} scope=once_per_full_owner_wreck_generation_original_search_failed",
                if admit { "compare" } else { "query" },
                destination.0.y
            );
            if qualified && admit {
                finish_capture(owner, false);
                return Some(center);
            }
        }
    }
    if trace {
        trace_line(format_args!("STANDUP rejected torso={torso:?}"));
    }
    finish_capture(owner, true);
    None
}

#[cfg(test)]
mod tests;
