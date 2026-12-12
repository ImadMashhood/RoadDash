//! Opt-in verifier only. Exact sampled gait poses; no continuous-gait certificate.
use super::*;

#[derive(Clone, Copy)]
enum Binding {
    Root,
    Upper { leg: usize },
    Lower { leg: usize },
}
struct Leaf {
    entity: Entity,
    binding: Binding,
    node_to_backend: Transform,
    child: Transform,
    shape: Collider,
    path: Vec<usize>,
    policy: Value,
}
pub(super) struct Capture {
    target: Entity,
    index: usize,
    leaves: Vec<Leaf>,
    captured_phase: f32,
    rows: Vec<Value>,
}
fn as_transform(p: &bevy_rapier3d::rapier::math::Pose) -> Transform {
    Transform::from_translation(p.translation).with_rotation(p.rotation)
}
fn checked_pose(t: &Transform) -> bool {
    t.translation.is_finite()
        && t.rotation.is_finite()
        && t.rotation.is_normalized()
        && t.scale == Vec3::ONE
}
/// Derived f32 affine products may decompose to scale 0.99999994 even when
/// every authored local is exactly unscaled. After proving that authored chain,
/// retain its derived translation/rotation as a query rigid pose; never use the
/// decomposition's numerical scale as an authored-scale measurement.
fn rigid_from_derived(decomposed: Transform) -> Result<Transform, String> {
    let rigid = Transform {
        scale: Vec3::ONE,
        ..decomposed
    };
    checked_pose(&rigid)
        .then_some(rigid)
        .ok_or("invalid derived rigid pose".into())
}
fn check_authored_chain(world: &World, root: Entity, entity: Entity) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut current = entity;
    loop {
        if !seen.insert(current) {
            return Err("authored binding hierarchy cycle".into());
        }
        let local = world
            .get::<Transform>(current)
            .ok_or("authored local Transform absent")?;
        if !checked_pose(local) {
            return Err("invalid or scaled AUTHORED binding local".into());
        }
        if current == root {
            if world.get::<ChildOf>(current).is_some() {
                return Err("mounted root has uncaptured ancestor".into());
            }
            return Ok(());
        }
        current = world
            .get::<ChildOf>(current)
            .ok_or("authored binding root absent")?
            .parent();
    }
}
fn check_future_locals(
    binding: Binding,
    index: usize,
    elapsed: f32,
    root: &Transform,
) -> Result<(), String> {
    if !elapsed.is_finite() || !checked_pose(root) {
        return Err("invalid/scaled future authored root".into());
    }
    match binding {
        Binding::Root => {}
        Binding::Upper { leg } => {
            if !checked_pose(&mounted::leg_bind(index, leg, elapsed).0) {
                return Err("invalid/scaled future upper local".into());
            }
        }
        Binding::Lower { leg } => {
            let (upper, lower) = mounted::leg_bind(index, leg, elapsed);
            if !checked_pose(&upper) || !checked_pose(&lower) {
                return Err("invalid/scaled future leg local".into());
            }
        }
    }
    Ok(())
}
fn node_global(binding: Binding, index: usize, elapsed: f32, root: Transform) -> GlobalTransform {
    let root = GlobalTransform::from(root);
    match binding {
        Binding::Root => root,
        Binding::Upper { leg } => root.mul_transform(mounted::leg_bind(index, leg, elapsed).0),
        Binding::Lower { leg } => {
            let (upper, lower) = mounted::leg_bind(index, leg, elapsed);
            // Exact same f32 parent-first propagation as production/support.
            root.mul_transform(upper).mul_transform(lower)
        }
    }
}

fn pair_policy(ctx: &RapierContext<'_>, a: Entity, b: Entity) -> Result<(bool, Value), String> {
    use bevy_rapier3d::rapier::dynamics::RigidBodyType;
    let collider = |entity| {
        ctx.colliders
            .entity2collider()
            .get(&entity)
            .and_then(|handle| ctx.colliders.colliders.get(*handle))
    };
    let a = collider(a).ok_or("current original collider vanished")?;
    let b = collider(b).ok_or("current blocker collider vanished")?;
    let body_type = |c: &bevy_rapier3d::rapier::geometry::Collider| {
        c.parent()
            .and_then(|handle| ctx.rigidbody_set.bodies.get(handle))
            .map_or(RigidBodyType::Fixed, |body| body.body_type())
    };
    let at = body_type(a);
    let bt = body_type(b);
    // Exact Rapier narrow_phase/pair_update OR of BOTH original flags.
    let types_enabled =
        a.active_collision_types().test(at, bt) || b.active_collision_types().test(at, bt);
    let groups_enabled = a.collision_groups().test(b.collision_groups());
    let disabled_kinematic_fixed = at.is_kinematic()
        && bt.is_fixed()
        && !types_enabled
        && a.is_enabled()
        && b.is_enabled()
        && !a.is_sensor()
        && !b.is_sensor();
    Ok((
        disabled_kinematic_fixed,
        json!({"actor_body_type":format!("{at:?}"),"other_body_type":format!("{bt:?}"),
        "actor_active_collision_types":a.active_collision_types().bits(),"other_active_collision_types":b.active_collision_types().bits(),
        "both_sides_type_test_or":types_enabled,"collision_group_pair_test":groups_enabled,
        "solver_group_pair_test":a.solver_groups().test(b.solver_groups()),
        "actor_groups":format!("{:?}",a.collision_groups()),"other_groups":format!("{:?}",b.collision_groups()),
        "actor_sensor":a.is_sensor(),"other_sensor":b.is_sensor(),"actor_enabled":a.is_enabled(),"other_enabled":b.is_enabled(),
        "exact_backend_disabled_kinematic_fixed":disabled_kinematic_fixed}),
    ))
}
fn authored_hoof_shape_matches(
    child: Transform,
    actual: &dyn bevy_rapier3d::parry::shape::Shape,
) -> bool {
    // Bind to unchanged factory geometry, not just a role/path label.
    let authored = mounted::lower_leg_collider();
    let Some((pose, shape)) = authored.raw.as_compound().and_then(|c| c.shapes().get(1)) else {
        return false;
    };
    let (Some(actual), Some(expected)) = (actual.as_cuboid(), shape.as_cuboid()) else {
        return false;
    };
    child == as_transform(pose) && actual.half_extents == expected.half_extents
}
fn known_padding_leaf(leaf: &Leaf) -> bool {
    matches!(leaf.binding, Binding::Lower { .. })
        && leaf.path == [1]
        && authored_hoof_shape_matches(leaf.child, leaf.shape.raw.as_ref())
}
fn current_padding_leaf_matches(ctx: &RapierContext<'_>, leaf: &Leaf) -> bool {
    if !known_padding_leaf(leaf) {
        return false;
    }
    let Some(collider) = ctx
        .colliders
        .entity2collider()
        .get(&leaf.entity)
        .and_then(|handle| ctx.colliders.colliders.get(*handle))
    else {
        return false;
    };
    let Some((pose, shape)) = collider
        .shape()
        .as_compound()
        .and_then(|c| c.shapes().get(1))
    else {
        return false;
    };
    // Recheck CURRENT backend shape as well: a stale captured descriptor cannot
    // certify a later collider override with a familiar semantic role.
    authored_hoof_shape_matches(as_transform(pose), shape.as_ref())
}

fn classify_padding(
    world: &World,
    ctx: &RapierContext<'_>,
    leaf: &Leaf,
    other: Entity,
    captured_ground: &BTreeSet<Entity>,
    rendered_deficits: &[f64],
) -> Result<(bool, Value), String> {
    let (disabled_pair, policy) = pair_policy(ctx, leaf.entity, other)?;
    let classified = current_padding_leaf_matches(ctx, leaf)
        && world.get::<crate::world::Ground>(other).is_some()
        && captured_ground.contains(&other)
        && !rendered_deficits.is_empty()
        && rendered_deficits.iter().all(|d| d.is_finite() && *d <= 0.)
        && disabled_pair;
    Ok((classified, policy))
}
fn retained_after_padding(
    world: &World,
    ctx: &RapierContext<'_>,
    leaf: &Leaf,
    other: Entity,
    captured_ground: &BTreeSet<Entity>,
) -> bool {
    // Only called after actual rendered proof at both endpoints. Every other
    // collider stays in the second full-volume sweep, including non-Ground.
    !current_padding_leaf_matches(ctx, leaf)
        || world.get::<crate::world::Ground>(other).is_none()
        || !captured_ground.contains(&other)
        || !pair_policy(ctx, leaf.entity, other).is_ok_and(|(disabled, _)| disabled)
}
fn strict_sweep_after_padding(
    world: &World,
    ctx: &RapierContext<'_>,
    leaf: &Leaf,
    from: &Transform,
    to: &Transform,
    captured_ground: &BTreeSet<Entity>,
    foreign: &impl Fn(Entity, &bevy_rapier3d::rapier::geometry::Collider) -> bool,
) -> Option<(Entity, bevy_rapier3d::geometry::ShapeCastHit)> {
    let strict = |entity, collider: &bevy_rapier3d::rapier::geometry::Collider| {
        foreign(entity, collider)
            && retained_after_padding(world, ctx, leaf, entity, captured_ground)
    };
    sweep(
        ctx,
        from,
        to,
        &leaf.shape,
        QueryFilter::default().exclude_sensors().predicate(&strict),
    )
}

impl Capture {
    pub(super) fn new(world: &mut World, target: Entity) -> Result<Self, String> {
        let mounted = world
            .get::<mounted::Mounted>(target)
            .ok_or("mounted descriptor absent")?;
        let index = mounted.index;
        let captured_phase = mounted.phase_time(world.resource::<Race>().elapsed);
        let root = *world
            .get::<Transform>(target)
            .ok_or("mounted root Transform absent")?;
        if !checked_pose(&root) {
            return Err("invalid/scaled mounted root".into());
        }
        let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
        let read = parameters
            .get(world)
            .map_err(|e| format!("phase capture context {e}"))?;
        let ctx = read.single().map_err(|_| "phase capture context absent")?;
        let mut leaves = vec![];
        let mut rows = vec![];
        for (entity, handle) in ctx.colliders.entity2collider() {
            if ctx
                .colliders
                .collider_parent(ctx.rigidbody_set, *entity)
                .unwrap_or(*entity)
                != target
            {
                continue;
            }
            let c = ctx
                .colliders
                .colliders
                .get(*handle)
                .ok_or("current captured collider absent")?;
            if !c.is_enabled() || c.is_sensor() {
                return Err(format!("disabled/sensor mounted collider {entity:?}"));
            }
            let binding = if *entity == target {
                Binding::Root
            } else {
                let (actor, leg, lower) = world
                    .get::<mounted::MountedLimb>(*entity)
                    .ok_or("unclassified mounted collider")?
                    .binding();
                if actor != index || leg >= 4 {
                    return Err("mounted role owner/index mismatch".into());
                }
                let parent = world
                    .get::<ChildOf>(*entity)
                    .ok_or("mounted collider parent absent")?
                    .parent();
                if lower {
                    let (p_actor, p_leg, p_lower) = world
                        .get::<mounted::MountedLimb>(parent)
                        .ok_or("lower limb parent role absent")?
                        .binding();
                    if p_actor != actor
                        || p_leg != leg
                        || p_lower
                        || world.get::<ChildOf>(parent).map(ChildOf::parent) != Some(target)
                    {
                        return Err("lower limb hierarchy differs from authored binding".into());
                    }
                    Binding::Lower { leg }
                } else {
                    if parent != target {
                        return Err("upper limb parent differs from root".into());
                    }
                    Binding::Upper { leg }
                }
            };
            check_authored_chain(world, target, *entity)?;
            let current_node = if *entity == target {
                GlobalTransform::from(root)
            } else {
                *world
                    .get::<GlobalTransform>(*entity)
                    .ok_or("actual collider GlobalTransform absent")?
            };
            // Local authoring was checked above, before affine decomposition.
            rigid_from_derived(current_node.compute_transform())?;
            let actual = as_transform(c.position());
            if !checked_pose(&actual) {
                return Err("invalid backend collider pose".into());
            }
            let node_to_backend =
                rigid_from_derived(GlobalTransform::from(actual).reparented_to(&current_node))?;
            let groups = c.collision_groups();
            let solver = c.solver_groups();
            let policy = json!({"backend_collider":entity.to_bits(),"backend_handle":format!("{handle:?}"),
                "memberships":groups.memberships.bits(),"filter":groups.filter.bits(),"group_test_mode":format!("{:?}",groups.test_mode),
                "solver_memberships":solver.memberships.bits(),"solver_filter":solver.filter.bits(),"solver_test_mode":format!("{:?}",solver.test_mode),
                "active_collision_types":c.active_collision_types().bits(),"active_hooks":c.active_hooks().bits(),"active_events":c.active_events().bits(),
                "enabled":c.is_enabled(),"sensor":c.is_sensor(),"body_handle":c.parent().map(|h|format!("{h:?}")),
                "body_type":c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).map(|b|format!("{:?}",b.body_type())),
                "policy_origin":"actual current backend collider; no root/default inheritance",
                "ecs_active_collision_override":world.get::<ActiveCollisionTypes>(*entity).map(|v|format!("{v:?}"))});
            check_future_locals(binding, index, captured_phase, &root)?;
            let predicted = rigid_from_derived(
                node_global(binding, index, captured_phase, root)
                    .mul_transform(node_to_backend)
                    .compute_transform(),
            )?;
            rows.push(json!({"entity":entity.to_bits(),"binding":match binding{Binding::Root=>"root",Binding::Upper{..}=>"upper_leg",Binding::Lower{..}=>"lower_leg"},
                "captured_phase":captured_phase,"actual_backend_pose":pose_json(&actual),"predicted_same_phase":pose_json(&predicted),
                "same_phase_position_error":predicted.translation.distance(actual.translation),"same_phase_rotation_dot":predicted.rotation.dot(actual.rotation).abs(),"policy":policy}));
            let mut flat = vec![];
            let mut provenance = vec![];
            flatten_query_shape(
                c.shared_shape(),
                Vec3::ZERO,
                Quat::IDENTITY,
                &mut vec![],
                &mut flat,
                &mut provenance,
            )?;
            for ((translation, rotation, shape), source) in flat.into_iter().zip(provenance) {
                let path = source["source_compound_child_path"]
                    .as_array()
                    .ok_or("leaf path absent")?
                    .iter()
                    .map(|n| n.as_u64().map(|n| n as usize).ok_or("invalid leaf path"))
                    .collect::<Result<Vec<_>, _>>()?;
                leaves.push(Leaf {
                    entity: *entity,
                    binding,
                    node_to_backend,
                    child: Transform::from_translation(translation).with_rotation(rotation),
                    shape,
                    path,
                    policy: policy.clone(),
                });
            }
        }
        if leaves.len() != 15 {
            return Err(format!("mounted actual leaf census {} !=15", leaves.len()));
        }
        Ok(Self {
            target,
            index,
            leaves,
            captured_phase,
            rows,
        })
    }
    fn leaf_pose(&self, leaf: &Leaf, root: Transform, elapsed: f32) -> Result<Transform, String> {
        check_future_locals(leaf.binding, self.index, elapsed, &root)?;
        if !checked_pose(&leaf.node_to_backend) || !checked_pose(&leaf.child) {
            return Err("invalid/scaled captured leaf local".into());
        }
        rigid_from_derived(
            node_global(leaf.binding, self.index, elapsed, root)
                .mul_transform(leaf.node_to_backend)
                .mul_transform(leaf.child)
                .compute_transform(),
        )
    }
    pub(super) fn aggregate_at(&self, root: Transform, elapsed: f32) -> Result<Collider, String> {
        let mut leaves = Vec::new();
        for leaf in &self.leaves {
            let world = self.leaf_pose(leaf, root, elapsed)?;
            leaves.push((
                root.rotation.inverse() * (world.translation - root.translation),
                root.rotation.inverse() * world.rotation,
                leaf.shape.clone(),
            ));
        }
        Ok(Collider::compound(leaves))
    }
    pub(super) fn check(
        &self,
        world: &mut World,
        owner: Entity,
        path: &[Transform],
        times: &[f32],
        rows: &mut Vec<Value>,
    ) -> Result<(), String> {
        if path.len() != times.len() || path.is_empty() {
            return Err("phase path/time mismatch".into());
        }
        let mount = world
            .get::<mounted::Mounted>(self.target)
            .ok_or("current mounted descriptor missing")?;
        if mount.index != self.index
            || mount.phase_time(world.resource::<Race>().elapsed).to_bits()
                != self.captured_phase.to_bits()
        {
            return Err("mounted phase changed since capture".into());
        }
        for leaf in &self.leaves {
            check_authored_chain(world, self.target, leaf.entity)?;
        }
        let support = mount.support();
        if !support.matches_track(world.resource::<Track>()) {
            return Err("mounted support belongs to another Track".into());
        }
        let coverage = world
            .get_resource::<crate::world_gen::hills::mounted_support::Coverage>()
            .ok_or("actual Ground coverage audit absent")?;
        if !coverage.passed || !coverage.errors.is_empty() {
            return Err("actual Ground coverage audit failed".into());
        }
        let mut render_triangle_hash = 0xcbf29ce484222325u64;
        for triangle in support.foot_triangles() {
            for point in triangle {
                for bits in point.to_array().map(f32::to_bits) {
                    for byte in bits.to_le_bytes() {
                        render_triangle_hash ^= u64::from(byte);
                        render_triangle_hash = render_triangle_hash.wrapping_mul(0x100000001b3);
                    }
                }
            }
        }
        rows.push(json!({"ground_coverage_audit":coverage,"support_sources":support.sources(),
            "full_render_triangle_fnv1a64":render_triangle_hash,"hash_scope":"identity guard, not cryptographic certification",
            "actual_render_lower_leg_triangle_count":support.foot_triangles().len(),
            "render_geometry_source":"production mounted::lower_leg_model exact complete triangle buffer used by support index; includes shin and hoof, no analytic ellipsoid proxy"}));
        let captured_ground: BTreeSet<_> = support
            .sources()
            .iter()
            .filter_map(|source| source.entity)
            .collect();
        let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
        let read = parameters
            .get(world)
            .map_err(|e| format!("phase query context {e}"))?;
        let ctx = read.single().map_err(|_| "phase query context absent")?;
        rows.push(json!({"per_phase_binding_capture":self.rows,"leaves":self.leaves.len(),"claim":"discrete same-production gait/root support; segments retain full volumes but continuous articulated trajectory unproven"}));
        let foreign = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
            let root = ctx
                .colliders
                .collider_parent(ctx.rigidbody_set, e)
                .unwrap_or(e);
            root != owner && root != self.target
        };
        let mut first_error = None;
        let mut blockers_total = 0usize;
        for (sample, root) in path.iter().enumerate() {
            let phase = times[sample];
            let mounted = world
                .get::<mounted::Mounted>(self.target)
                .ok_or("mounted descriptor vanished")?;
            let deficit = mounted
                .support()
                .rendered_foot_deficit(self.index, phase, *root)
                .map_err(|e| format!("full rendered-foot proof {e:?}"))?;
            let leaf_frames=self.leaves.iter().map(|leaf|self.leaf_pose(leaf,*root,phase).map(|at|json!({
                "entity":leaf.entity.to_bits(),"subshape_path":leaf.path,"future_world_pose":pose_json(&at)}))).collect::<Result<Vec<_>,_>>()?;
            let rendered_frames=(0..4).map(|leg|json!({"leg":leg,"future_lower_mesh_world_pose":pose_json(&node_global(Binding::Lower{leg},self.index,phase,*root).compute_transform())})).collect::<Vec<_>>();
            rows.push(json!({"actor":"animal","sample":sample,"effective_phase":phase,"supported_root_pose":pose_json(root),
                "future_leaf_frames":leaf_frames,"future_render_lower_leg_frames":rendered_frames,"full_rendered_lower_leg_deficit":deficit,
                "source":"same production leg_bind / supported root; exact captured collider paths and complete source render triangles"}));
            for leaf in &self.leaves {
                let at = self.leaf_pose(leaf, *root, phase)?;
                let known_hoof = known_padding_leaf(leaf);
                let mut blockers = vec![];
                ctx.intersect_shape(
                    at.translation,
                    at.rotation,
                    leaf.shape.raw.as_ref(),
                    QueryFilter::default().exclude_sensors().predicate(&foreign),
                    |e, _| {
                        blockers.push(e);
                        true
                    },
                );
                for other in blockers {
                    blockers_total += 1;
                    let (classified_padding, pair) =
                        classify_padding(world, &ctx, leaf, other, &captured_ground, &[deficit])?;
                    if blockers_total <= 64 {
                        rows.push(json!({"actor":"animal","sample":sample,"phase":phase,"leaf_entity":leaf.entity.to_bits(),"subshape_path":leaf.path,
                            "leaf_pose":pose_json(&at),"leaf_policy":leaf.policy,"pair_policy":pair,"blocker":blocker_metadata(world,&ctx,other),
                            "actual_full_box_overlap":true,"known_authored_hoof_leaf":known_hoof,"full_rendered_lower_leg_deficit":deficit,
                            "classification":if classified_padding{"known_hoof_hitbox_overlap_disabled_backend_pair_rendered_geometry_clear_at_this_phase"}else{"strict_volume_blocked"},
                            "classification_scope":"original collider remains overlapping; no empty-volume/continuous-render claim"}));
                    }
                    if !classified_padding {
                        first_error.get_or_insert_with(||format!("animal phase{sample} original leaf {:?}/{:?} overlaps{other:?}; strict enabled/nonfoot/foreign collision",leaf.entity,leaf.path));
                    }
                }
                if let (Some(next_root), Some(next_phase)) =
                    (path.get(sample + 1), times.get(sample + 1))
                {
                    let next = self.leaf_pose(leaf, *next_root, *next_phase)?;
                    if let Some((other, hit)) = sweep(
                        &ctx,
                        &at,
                        &next,
                        &leaf.shape,
                        QueryFilter::default().exclude_sensors().predicate(&foreign),
                    ) {
                        blockers_total += 1;
                        let next_deficit = mounted
                            .support()
                            .rendered_foot_deficit(self.index, *next_phase, *next_root)
                            .map_err(|e| format!("next-phase rendered-foot proof {e:?}"))?;
                        let (classified_padding, pair) = classify_padding(
                            world,
                            &ctx,
                            leaf,
                            other,
                            &captured_ground,
                            &[deficit, next_deficit],
                        )?;
                        if blockers_total <= 64 {
                            rows.push(json!({"actor":"animal","segment":sample,"leaf_entity":leaf.entity.to_bits(),"subshape_path":leaf.path,"leaf_policy":leaf.policy,
                            "from":pose_json(&at),"to":pose_json(&next),"failed_sweep":failed_sweep_diagnostic(world,&ctx,other,&hit,&at,&next,&leaf.shape),
                            "motion_scope":"endpoint rigid interpolation; actual intermediate production gait not certified","pair_policy":pair,
                            "render_lower_leg_deficit_from":deficit,"render_lower_leg_deficit_to":next_deficit,
                            "classification":if classified_padding{"known_hoof_box_sweep_disabled_backend_pair_endpoints_render_clear"}else{"strict_full_volume_BLOCKED"},
                            "note":"no claim of empty collision volume or continuous rendered triangle clearance"}));
                        }
                        if !classified_padding {
                            first_error.get_or_insert_with(|| {
                                format!(
                                    "animal phase segment{sample} full leaf sweep blocked {other:?}"
                                )
                            });
                        }
                        if classified_padding
                            && let Some((obstruction, strict_hit)) = strict_sweep_after_padding(
                                world,
                                &ctx,
                                leaf,
                                &at,
                                &next,
                                &captured_ground,
                                &foreign,
                            )
                        {
                            blockers_total += 1;
                            if blockers_total <= 64 {
                                rows.push(json!({"actor":"animal","segment":sample,"leaf_entity":leaf.entity.to_bits(),"subshape_path":leaf.path,
                                    "after_classified_disabled_ground_hit":true,"failed_sweep":failed_sweep_diagnostic(world,&ctx,obstruction,&strict_hit,&at,&next,&leaf.shape),
                                    "admission":"strict other geometry BLOCKED; prior ground padding cannot mask later obstruction"}));
                            }
                            first_error.get_or_insert_with(||format!("animal segment{sample} later full leaf obstruction {obstruction:?}"));
                        }
                    }
                }
            }
        }
        rows.push(json!({"phase_checks":path.len(),"observed_blocker_records":blockers_total,"records_truncated":blockers_total.saturating_sub(64),"continuous_gait_certificate":false,
            "scope":"strict original nonfoot/foreign volumes; only known hoof-vs-actual-covered-Ground/backend-disabled pairs classified separately; sampled articulation and endpoint rigid sweeps, no continuous rendered clearance claim"}));
        first_error.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests;

/// Current backend leaf geometry, using the same descriptive hoof/Ground rules
/// as preflight. No forecast/frozen aggregate and no blanket Ground exclusion.
pub(super) fn live_static_clear(
    world: &mut World,
    root: Entity,
    rows: &mut Vec<Value>,
) -> Result<(), String> {
    let capture = Capture::new(world, root)?;
    let mounted = world
        .get::<mounted::Mounted>(root)
        .ok_or("live mounted descriptor absent")?;
    let actual_root = *world
        .get::<Transform>(root)
        .ok_or("live mounted root absent")?;
    let phase = mounted.phase_time(world.resource::<Race>().elapsed);
    let support = mounted.support();
    let coverage = world
        .get_resource::<crate::world_gen::hills::mounted_support::Coverage>()
        .ok_or("live Ground coverage absent")?;
    if !coverage.passed
        || !coverage.errors.is_empty()
        || !support.matches_track(world.resource::<Track>())
    {
        return Err("live mounted Ground source coverage invalid".into());
    }
    let deficit = support
        .rendered_foot_deficit(mounted.index, phase, actual_root)
        .map_err(|error| format!("live rendered-foot proof {error:?}"))?;
    let captured_ground: BTreeSet<_> = support
        .sources()
        .iter()
        .filter_map(|source| source.entity)
        .collect();
    let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
    let read = parameters
        .get(world)
        .map_err(|error| format!("live leaf context {error}"))?;
    let ctx = read.single().map_err(|_| "live leaf context absent")?;
    let mut failure = None;
    for leaf in &capture.leaves {
        if let Err(error) =
            live_leaf_static_clear(world, &ctx, leaf, root, &captured_ground, deficit, rows)
        {
            failure.get_or_insert(error);
        }
    }
    failure.map_or(Ok(()), Err)
}
fn live_leaf_static_clear(
    world: &World,
    ctx: &RapierContext<'_>,
    leaf: &Leaf,
    root: Entity,
    captured_ground: &BTreeSet<Entity>,
    deficit: f64,
    rows: &mut Vec<Value>,
) -> Result<(), String> {
    let mut failure = None;
    let current = ctx
        .colliders
        .entity2collider()
        .get(&leaf.entity)
        .and_then(|handle| ctx.colliders.colliders.get(*handle))
        .ok_or("live original collider absent")?;
    let at = rigid_from_derived(
        GlobalTransform::from(as_transform(current.position()))
            .mul_transform(leaf.child)
            .compute_transform(),
    )?;
    let mut hits = Vec::new();
    ctx.intersect_shape(
        at.translation,
        at.rotation,
        leaf.shape.raw.as_ref(),
        QueryFilter::only_fixed().exclude_sensors(),
        |entity, _| {
            hits.push(entity);
            true
        },
    );
    for other in hits {
        let (padding, pair) =
            classify_padding(world, ctx, leaf, other, captured_ground, &[deficit])?;
        if rows.len() < 64 {
            rows.push(json!({"fixed_tick":world.resource::<SimulationClock>().ticks,
                    "source":"actual current backend per-leaf static query","root":root.to_bits(),
                    "leaf_entity":leaf.entity.to_bits(),"subshape_path":leaf.path,"actual_leaf_pose":pose_json(&at),
                    "blocker":blocker_metadata(world,ctx,other),"pair_policy":pair,
                    "full_rendered_lower_leg_deficit":deficit,"full_box_overlap":true,
                    "classification":if padding{"known_hoof_padding_disabled_pair_render_geometry_clear"}else{"strict_static_volume_blocked"}}));
        }
        if !padding {
            failure.get_or_insert_with(||format!("actual animated leaf {:?}/{:?} static/Ground intersection at root{root:?}: {other:?}",leaf.entity,leaf.path));
        }
    }
    failure.map_or(Ok(()), Err)
}
