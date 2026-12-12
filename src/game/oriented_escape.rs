//! Bounded actual-shape admission for AI departure from a blocked turn.
use super::*;
use bevy_rapier3d::parry::{
    query,
    shape::{Shape, SharedShape},
};
use rr_core::escape::oriented::{MAX_DISTANCE, turn_angle};
use rr_core::escape::{ActionFeedback, Command};
pub(super) struct Admission {
    pub go: bool,
    pub feedback: ActionFeedback,
}
impl Admission {
    fn original(go: bool) -> Self {
        Self {
            go,
            feedback: ActionFeedback::Original,
        }
    }
    fn checked(go: bool) -> Self {
        Self {
            go,
            feedback: if go {
                ActionFeedback::Accepted
            } else {
                ActionFeedback::Rejected
            },
        }
    }
}
const MAX_COLLIDERS: usize = 64;
#[derive(Clone, Copy)]
struct ContactBudget {
    prediction: f32,
    own_skin: f32,
    other_max_skin: f32,
}
impl ContactBudget {
    fn broad(self) -> f32 {
        self.prediction + self.own_skin + self.other_max_skin
    }
}
#[derive(Clone, Copy)]
struct GlobalContactParameters {
    prediction: f32,
    other_max_skin: f32,
}
impl GlobalContactParameters {
    fn actual(ctx: &RapierContext<'_>) -> Option<Self> {
        let prediction = ctx.simulation.integration_parameters.prediction_distance();
        if !prediction.is_finite() || prediction < 0. {
            return None;
        }
        let mut other_max_skin = 0f32;
        for (_, other) in ctx.colliders.colliders.iter() {
            if !other.is_enabled() || other.is_sensor() {
                continue;
            }
            let skin = other.contact_skin();
            if !skin.is_finite() || skin < 0. {
                return None;
            }
            other_max_skin = other_max_skin.max(skin);
        }
        Some(Self {
            prediction,
            other_max_skin,
        })
    }
}
#[derive(Clone, Copy, Default)]
enum ParameterRead {
    #[default]
    Unread,
    Invalid,
    Ready(GlobalContactParameters),
}
/// One immutable physics-context parameter snapshot per drive-system call.
/// Construct locally for that call; never retain across ticks or contexts.
#[derive(Default)]
pub(super) struct ContactParameters {
    state: ParameterRead,
    #[cfg(test)]
    scans: usize,
}
impl ContactParameters {
    fn for_owner(
        &mut self,
        ctx: &RapierContext<'_>,
        ego: &bevy_rapier3d::rapier::geometry::Collider,
    ) -> Option<ContactBudget> {
        let own_skin = ego.contact_skin();
        if !own_skin.is_finite() || own_skin < 0. {
            return None;
        }
        if matches!(self.state, ParameterRead::Unread) {
            #[cfg(test)]
            {
                self.scans += 1;
            }
            self.state = match GlobalContactParameters::actual(ctx) {
                Some(global) => ParameterRead::Ready(global),
                None => ParameterRead::Invalid,
            };
        }
        let ParameterRead::Ready(global) = self.state else {
            return None;
        };
        let budget = ContactBudget {
            prediction: global.prediction,
            own_skin,
            other_max_skin: global.other_max_skin,
        };
        // Keep the original per-owner arithmetic order and overflow rejection.
        budget.broad().is_finite().then_some(budget)
    }
}
fn guard_shape(shape: &dyn Shape, budget: f32, depth: usize) -> Option<SharedShape> {
    if !budget.is_finite() || budget < 0. || depth > 8 {
        return None;
    }
    if let Some(cuboid) = shape.as_cuboid() {
        let h = cuboid.half_extents;
        return Some(SharedShape::round_cuboid(h.x, h.y, h.z, budget));
    }
    let compound = shape.as_compound()?;
    let mut children = Vec::new();
    for (pose, child) in compound.shapes() {
        children.push((*pose, guard_shape(child.as_ref(), budget, depth + 1)?));
    }
    Some(SharedShape::compound(children))
}

fn motion_clear(
    ctx: &RapierContext<'_>,
    shape: &dyn Shape,
    motion: &query::NonlinearRigidMotion,
    travel_bound: f32,
    filter: QueryFilter<'_>,
    budget: ContactBudget,
) -> bool {
    let pose = motion.start;
    if !pose.translation.is_finite()
        || !pose.rotation.is_normalized()
        || !travel_bound.is_finite()
        || !(0. ..=MAX_DISTANCE).contains(&travel_bound)
    {
        return false;
    }
    let local = shape.compute_local_aabb();
    let reach = local.mins.abs().max(local.maxs.abs()).length();
    if !reach.is_finite() {
        return false;
    }
    let extent = Vec3::splat(travel_bound + reach + budget.broad());
    let bounds = bevy::shape::Aabb3d {
        min: (pose.translation - extent).into(),
        max: (pose.translation + extent).into(),
    };
    ctx.with_query_pipeline(filter, |pipeline| {
        let mut count = 0;
        for (_, other) in pipeline.intersect_aabb_conservative(bounds) {
            count += 1;
            if count > MAX_COLLIDERS {
                return false;
            }
            let fixed = query::NonlinearRigidMotion::constant_position(*other.position());
            match query::cast_shapes_nonlinear(motion, shape, &fixed, other.shape(), 0., 1., true) {
                Ok(None) => {}
                Ok(Some(_)) | Err(_) => return false,
            }
            let margin = budget.prediction + budget.own_skin + other.contact_skin();
            if !margin.is_finite() || margin < 0. {
                return false;
            }
            if margin > 0. {
                let Some(guard) = guard_shape(shape, margin, 0) else {
                    return false;
                };
                match query::cast_shapes_nonlinear(
                    motion,
                    guard.as_ref(),
                    &fixed,
                    other.shape(),
                    0.,
                    1.,
                    true,
                ) {
                    Ok(None) => {}
                    Ok(Some(_)) | Err(_) => return false,
                }
            }
        }
        true
    })
}
fn positive_obstruction(
    ctx: &RapierContext<'_>,
    shape: &dyn Shape,
    motion: &query::NonlinearRigidMotion,
    filter: QueryFilter<'_>,
    budget: ContactBudget,
) -> bool {
    let pose = motion.start;
    let local = shape.compute_local_aabb();
    let reach = local.mins.abs().max(local.maxs.abs()).length();
    if !pose.translation.is_finite() || !pose.rotation.is_normalized() || !reach.is_finite() {
        return false;
    }
    let extent = Vec3::splat(reach + budget.broad());
    let bounds = bevy::shape::Aabb3d {
        min: (pose.translation - extent).into(),
        max: (pose.translation + extent).into(),
    };
    ctx.with_query_pipeline(filter, |pipeline| {
        let mut count = 0;
        let mut blocked = false;
        for (_, other) in pipeline.intersect_aabb_conservative(bounds) {
            count += 1;
            if count > MAX_COLLIDERS {
                return false;
            }
            let fixed = query::NonlinearRigidMotion::constant_position(*other.position());
            match query::cast_shapes_nonlinear(motion, shape, &fixed, other.shape(), 0., 1., true) {
                Ok(None) => {}
                Ok(Some(_)) => blocked = true,
                Err(_) => return false,
            }
            let margin = budget.prediction + budget.own_skin + other.contact_skin();
            if !margin.is_finite() || margin < 0. {
                return false;
            }
            if margin > 0. {
                let Some(guard) = guard_shape(shape, margin, 0) else {
                    return false;
                };
                match query::cast_shapes_nonlinear(
                    motion,
                    guard.as_ref(),
                    &fixed,
                    other.shape(),
                    0.,
                    1.,
                    true,
                ) {
                    Ok(None) => {}
                    Ok(Some(_)) => blocked = true,
                    Err(_) => return false,
                }
            }
        }
        blocked
    })
}
fn angle(from: Vec3, to: [f32; 2]) -> Option<f32> {
    turn_angle([from.x, from.z], to)
}
fn supports(
    ctx: &RapierContext<'_>,
    motion: &query::NonlinearRigidMotion,
    length: f32,
    owner: Entity,
    is_ground: &impl Fn(Entity) -> bool,
) -> bool {
    let samples = (length / 3.).ceil().max(1.) as usize; // Existing escapegrid3m, no new widening.
    for i in 0..=samples {
        let pose = motion.position_at_time(i as f32 / samples as f32);
        let predicate = |e, _: &bevy_rapier3d::rapier::geometry::Collider| is_ground(e);
        for z in [-0.78, 0.78] {
            let origin = pose.translation + pose.rotation * Vec3::new(0., 0.9, z);
            let Some((_, hit)) = ctx.cast_ray_and_get_normal(
                origin,
                Vec3::NEG_Y,
                1.35,
                true,
                QueryFilter::default()
                    .exclude_rigid_body(owner)
                    .exclude_sensors()
                    .predicate(&predicate),
            ) else {
                return false;
            };
            if (pose.rotation * Vec3::Y).dot(hit.normal) < 0.2 {
                return false;
            }
        }
    }
    true
}
// Query failure cannot authorize a new action or an unchecked handoff from
// an existing departure. Original actions remain original when none is active.
fn unresolved_query(memory: &mut rr_core::escape::Memory, fallback: [f32; 2], go: bool) -> bool {
    let permitted = memory.oriented.on_unavailable_query(go);
    if memory.oriented.departing {
        memory.heading = Some(fallback);
    }
    permitted
}
fn unresolved_admission(
    memory: &mut rr_core::escape::Memory,
    fallback: [f32; 2],
    go: bool,
) -> Admission {
    let owned = memory.oriented.departing;
    let go = unresolved_query(memory, fallback, go);
    Admission {
        go,
        feedback: if owned {
            ActionFeedback::Rejected
        } else {
            ActionFeedback::Original
        },
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn admit(
    ctx: &RapierContext<'_>,
    parameters: &mut ContactParameters,
    track: &Track,
    owner: Entity,
    route: usize,
    progress: f32,
    grounded: bool,
    fallback_heading: [f32; 2],
    goal: Option<[f32; 2]>,
    memory: &mut rr_core::escape::Memory,
    command: &Command,
    filter: QueryFilter<'_>,
    is_ground: impl Fn(Entity) -> bool,
) -> Admission {
    let go = command.original_go;
    let reverse = command.reverse;
    memory.oriented.synchronize(owner.to_bits(), goal, reverse);
    let continuation = command.continuation
        && memory
            .oriented
            .continuation_for(owner.to_bits(), goal, reverse);
    if reverse {
        return Admission::original(go);
    }
    let Some(handle) = ctx.colliders.entity2collider().get(&owner) else {
        return unresolved_admission(memory, fallback_heading, go);
    };
    let Some(body) = ctx.colliders.colliders.get(*handle) else {
        return unresolved_admission(memory, fallback_heading, go);
    };
    let Some(contact_budget) = parameters.for_owner(ctx, body) else {
        return unresolved_admission(memory, fallback_heading, go);
    };
    let pose = *body.position();
    let heading = (pose.rotation * Vec3::Z).with_y(0.).normalize_or_zero();
    let hold = Some(heading.xz().to_array());
    let Some(goal) = goal else {
        memory.oriented.clear();
        return Admission::original(go);
    };
    let delta = Vec2::from_array(goal) - pose.translation.xz();
    let distance = delta.length();
    let Some(direct_angle) = angle(heading, delta.to_array()) else {
        return unresolved_admission(memory, fallback_heading, go);
    };
    let direct =
        query::NonlinearRigidMotion::new(pose, Vec3::ZERO, Vec3::ZERO, Vec3::Y * direct_angle);
    let rotation_clear = motion_clear(ctx, body.shape(), &direct, 0., filter, contact_budget);
    // Existing original actions stay unchanged unless this owner is already
    // departing, or a real queried obstacle positively blocks the desired turn.
    if rotation_clear && !memory.oriented.departing {
        return Admission::original(go);
    }
    if !rotation_clear && !positive_obstruction(ctx, body.shape(), &direct, filter, contact_budget)
    {
        return unresolved_admission(memory, heading.xz().to_array(), go);
    }
    let chord = distance.min(3.);
    if !grounded
        || !pose.translation.is_finite()
        || !pose.rotation.is_normalized()
        || !distance.is_finite()
        || distance > MAX_DISTANCE
        || distance <= f32::EPSILON
        || !(go || continuation)
    {
        memory.heading = hold;
        return if go || continuation {
            Admission::checked(false)
        } else {
            Admission::original(false)
        };
    }
    let straight = query::NonlinearRigidMotion::new(pose, Vec3::ZERO, heading * chord, Vec3::ZERO);
    let motion = if rotation_clear {
        query::NonlinearRigidMotion::new(pose, Vec3::ZERO, heading * chord, Vec3::Y * direct_angle)
    } else {
        straight
    };
    let end = motion.position_at_time(1.).translation;
    let goal3 = Vec3::new(goal[0], pose.translation.y, goal[1]);
    let (end_station, _, _) = track.project_route(route, end, progress);
    let (goal_station, _, _) = track.project_route(route, goal3, progress);
    let safe = end.is_finite()
        && end_station >= progress
        && end_station <= goal_station.min(progress + 22.)
        && motion_clear(ctx, body.shape(), &motion, chord, filter, contact_budget)
        && supports(ctx, &motion, chord, owner, &is_ground);
    if !safe {
        memory.heading = hold;
        return Admission::checked(false);
    }
    // Checked ownership survives handoff until the original planner resumes.
    memory.oriented.on_step_accepted(rotation_clear, go);
    if !rotation_clear {
        memory.heading = hold;
    }
    Admission::checked(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy_rapier3d::{
        plugin::context::{
            RapierContextColliders, RapierContextJoints, RapierContextSimulation,
            RapierRigidBodySet,
        },
        rapier::geometry::{Collider as RawCollider, ColliderBuilder},
    };
    #[derive(Default)]
    struct ParameterWorld {
        simulation: RapierContextSimulation,
        colliders: RapierContextColliders,
        joints: RapierContextJoints,
        rigidbody_set: RapierRigidBodySet,
    }
    impl ParameterWorld {
        fn context(&self) -> RapierContext<'_> {
            RapierContext {
                simulation: &self.simulation,
                colliders: &self.colliders,
                joints: &self.joints,
                rigidbody_set: &self.rigidbody_set,
            }
        }
    }
    fn parameter_owner(skin: f32) -> RawCollider {
        ColliderBuilder::cuboid(0.36, 0.28, 1.05)
            .contact_skin(skin)
            .build()
    }
    #[test]
    fn actual_context_parameter_scan_is_lazy_and_shared_between_distinct_owners() {
        let mut world = ParameterWorld::default();
        let first = world.colliders.colliders.insert(parameter_owner(0.01));
        let second = world.colliders.colliders.insert(parameter_owner(0.03));
        world.colliders.colliders.insert(parameter_owner(0.13));
        world.colliders.colliders.insert(
            ColliderBuilder::ball(1.)
                .sensor(true)
                .contact_skin(f32::NAN)
                .build(),
        );
        world.colliders.colliders.insert(
            ColliderBuilder::ball(1.)
                .enabled(false)
                .contact_skin(-1.)
                .build(),
        );
        let ctx = world.context();
        let mut parameters = ContactParameters::default();
        assert_eq!(parameters.scans, 0);
        for (owner, skin) in [(first, 0.01), (second, 0.03), (first, 0.01)] {
            let budget = parameters
                .for_owner(&ctx, ctx.colliders.colliders.get(owner).unwrap())
                .unwrap();
            assert_eq!(
                budget.prediction,
                ctx.simulation.integration_parameters.prediction_distance()
            );
            assert_eq!(budget.own_skin, skin);
            assert_eq!(budget.other_max_skin, 0.13);
            assert_eq!(
                budget.broad().to_bits(),
                (budget.prediction + skin + 0.13).to_bits()
            );
            assert_eq!(parameters.scans, 1);
        }
    }
    #[test]
    fn empty_actual_context_has_zero_other_skin_and_owner_failures_do_not_poison_shared_data() {
        let world = ParameterWorld::default();
        let ctx = world.context();
        let mut parameters = ContactParameters::default();
        assert!(
            parameters
                .for_owner(&ctx, &parameter_owner(f32::NAN))
                .is_none()
        );
        assert_eq!(parameters.scans, 0);
        for skin in [0., 0.4] {
            let budget = parameters.for_owner(&ctx, &parameter_owner(skin)).unwrap();
            assert_eq!(budget.own_skin, skin);
            assert_eq!(budget.other_max_skin, 0.);
            assert_eq!(parameters.scans, 1);
        }
        let mut overflow_world = ParameterWorld::default();
        overflow_world
            .simulation
            .integration_parameters
            .normalized_prediction_distance = f32::MAX;
        let mut overflow_parameters = ContactParameters::default();
        assert!(
            overflow_parameters
                .for_owner(&overflow_world.context(), &parameter_owner(f32::MAX))
                .is_none()
        );
        let normal = overflow_parameters
            .for_owner(&overflow_world.context(), &parameter_owner(0.))
            .unwrap();
        assert_eq!(normal.prediction, f32::MAX);
        assert_eq!(normal.broad(), f32::MAX);
        assert_eq!(overflow_parameters.scans, 1);
    }
    #[test]
    fn invalid_actual_global_parameters_are_read_once_and_rejected_for_every_owner() {
        for (prediction, skin) in [(f32::NAN, 0.1), (-0.1, 0.1), (0.02, f32::NAN), (0.02, -0.1)] {
            let mut world = ParameterWorld::default();
            world
                .simulation
                .integration_parameters
                .normalized_prediction_distance = prediction;
            world.colliders.colliders.insert(parameter_owner(skin));
            let ctx = world.context();
            let mut parameters = ContactParameters::default();
            for owner_skin in [0., 0.03] {
                assert!(
                    parameters
                        .for_owner(&ctx, &parameter_owner(owner_skin))
                        .is_none()
                );
                assert_eq!(parameters.scans, 1);
            }
        }
    }
    #[test]
    fn a_new_drive_call_recomputes_actual_changed_and_previously_invalid_parameters() {
        let mut world = ParameterWorld::default();
        world
            .simulation
            .integration_parameters
            .normalized_prediction_distance = 0.02;
        let obstacle = world.colliders.colliders.insert(parameter_owner(0.04));
        let owner = parameter_owner(0.01);
        {
            let mut call = ContactParameters::default();
            let budget = call.for_owner(&world.context(), &owner).unwrap();
            assert_eq!((budget.prediction, budget.other_max_skin), (0.02, 0.04));
            assert_eq!(call.scans, 1);
        }
        world
            .colliders
            .colliders
            .get_mut(obstacle)
            .unwrap()
            .set_contact_skin(f32::NAN);
        {
            let mut call = ContactParameters::default();
            assert!(call.for_owner(&world.context(), &owner).is_none());
            assert_eq!(call.scans, 1);
        }
        world
            .colliders
            .colliders
            .get_mut(obstacle)
            .unwrap()
            .set_contact_skin(0.17);
        world
            .simulation
            .integration_parameters
            .normalized_prediction_distance = 0.07;
        {
            let mut call = ContactParameters::default();
            let budget = call.for_owner(&world.context(), &owner).unwrap();
            assert_eq!((budget.prediction, budget.other_max_skin), (0.07, 0.17));
            assert_eq!(call.scans, 1);
        }
    }
    #[test]
    fn missing_backend_body_stops_active_departure_without_changing_original_control() {
        let mut app = crate::game::tests::simulation();
        let owner = app.world_mut().spawn_empty().id();
        app.world_mut()
            .run_system_once(move |read: ReadRapierContext, track: Res<Track>| {
                let ctx = read.single().unwrap();
                let mut parameters = ContactParameters::default();
                for active in [false, true] {
                    let mut memory = rr_core::escape::Memory::default();
                    memory
                        .oriented
                        .synchronize(owner.to_bits(), Some([0., 10.]), false);
                    memory.oriented.departing = active;
                    memory.heading = Some([1., 0.]);
                    let mut planning_budget = 1;
                    let _ = memory
                        .command_with_goals(
                            owner.to_bits(),
                            10.1,
                            [0., 0.],
                            0.,
                            [0., 1.],
                            || [[0., 10.]; 3],
                            false,
                            &mut planning_budget,
                            |_| true,
                            |_, _| true,
                        )
                        .unwrap();
                    memory.oriented.departing = active;
                    let command = memory
                        .command_with_goals(
                            owner.to_bits(),
                            0.,
                            [0., 0.],
                            0.,
                            [0., 1.],
                            || [[0., 10.]; 3],
                            false,
                            &mut planning_budget,
                            |_| true,
                            |_, _| true,
                        )
                        .unwrap();
                    memory.heading = Some([1., 0.]);
                    let permitted = admit(
                        &ctx,
                        &mut parameters,
                        &track,
                        owner,
                        0,
                        0.,
                        true,
                        [0., 1.],
                        Some([0., 10.]),
                        &mut memory,
                        &command,
                        QueryFilter::default(),
                        |_| false,
                    );
                    assert_eq!(permitted.go, !active);
                    assert_eq!(
                        permitted.feedback,
                        if active {
                            ActionFeedback::Rejected
                        } else {
                            ActionFeedback::Original
                        }
                    );
                    assert_eq!(
                        memory.heading,
                        Some(if active { [0., 1.] } else { [1., 0.] })
                    );
                    assert_eq!(memory.oriented.departing, active);
                }
            })
            .unwrap();
    }
    #[test]
    fn unsupported_guard_cannot_authorize_continued_departure() {
        let unsupported = SharedShape::ball(1.);
        assert!(guard_shape(unsupported.as_ref(), 0.02, 0).is_none());
        let mut memory = rr_core::escape::Memory::default();
        memory.oriented.departing = true;
        assert!(!unresolved_query(&mut memory, [0., 1.], true));
        assert_eq!(memory.heading, Some([0., 1.]));
        assert!(memory.oriented.departing);
    }
    #[test]
    fn actual_positive_gap_prediction_band_is_not_misreported_as_clear() {
        let mut app = crate::game::tests::simulation();
        app.insert_resource(crate::vehicle::VehiclePhysicsAdapter::Dynamic);
        let owner = app
            .world_mut()
            .spawn((
                Rider::new(4),
                Recovery::default(),
                Transform::from_xyz(20., 10., 20.),
                Visibility::Visible,
                recovery::bike_body(),
            ))
            .id();
        app.world_mut()
            .run_system_once(crate::vehicle::attach)
            .unwrap();
        let prediction = app
            .world_mut()
            .run_system_once(|read: ReadRapierContext| {
                read.single()
                    .unwrap()
                    .simulation
                    .integration_parameters
                    .prediction_distance()
            })
            .unwrap();
        assert!(prediction.is_finite() && prediction > 0.);
        crate::verification::query_warmup::install(&mut app);
        assert!(!crate::verification::query_warmup::ready(app.world_mut()).unwrap());
        app.update();
        assert!(crate::verification::query_warmup::ready(app.world_mut()).unwrap());
        let aabb = app
            .world_mut()
            .run_system_once(move |read: ReadRapierContext| {
                let ctx = read.single().unwrap();
                ctx.colliders
                    .colliders
                    .get(*ctx.colliders.entity2collider().get(&owner).unwrap())
                    .unwrap()
                    .compute_aabb()
            })
            .unwrap();
        let wall = app
            .world_mut()
            .spawn((
                Collider::cuboid(0.01, 2., 2.),
                Transform::from_xyz(
                    aabb.maxs.x + prediction * 0.5 + 0.01,
                    (aabb.mins.y + aabb.maxs.y) * 0.5,
                    (aabb.mins.z + aabb.maxs.z) * 0.5,
                ),
            ))
            .id();
        app.update();
        app.world_mut()
            .run_system_once(move |read: ReadRapierContext| {
                let ctx = read.single().unwrap();
                let ego = ctx
                    .colliders
                    .colliders
                    .get(*ctx.colliders.entity2collider().get(&owner).unwrap())
                    .unwrap();
                let other = ctx
                    .colliders
                    .colliders
                    .get(*ctx.colliders.entity2collider().get(&wall).unwrap())
                    .unwrap();
                let motion = query::NonlinearRigidMotion::constant_position(*ego.position());
                let fixed = query::NonlinearRigidMotion::constant_position(*other.position());
                assert!(matches!(
                    query::cast_shapes_nonlinear(
                        &motion,
                        ego.shape(),
                        &fixed,
                        other.shape(),
                        0.,
                        1.,
                        true
                    ),
                    Ok(None)
                ));
                let contact = query::contact(
                    ego.position(),
                    ego.shape(),
                    other.position(),
                    other.shape(),
                    prediction,
                )
                .unwrap()
                .unwrap();
                assert!(
                    contact.dist > 0.,
                    "positive-gap prediction control must remain nonpenetrating"
                );
                let mut parameters = ContactParameters::default();
                let budget = parameters.for_owner(&ctx, ego).unwrap();
                assert!(
                    !motion_clear(
                        &ctx,
                        ego.shape(),
                        &motion,
                        0.,
                        QueryFilter::default().exclude_rigid_body(owner),
                        budget
                    ),
                    "rawgeometricNone cannot stand in for actual solver prediction-band admission"
                );
            })
            .unwrap();
    }
}
