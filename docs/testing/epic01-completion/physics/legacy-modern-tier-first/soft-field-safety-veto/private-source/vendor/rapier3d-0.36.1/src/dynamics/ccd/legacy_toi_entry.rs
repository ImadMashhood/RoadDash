// PRIVATE RESEARCH: Apache-2.0 Rapier0.31 TOIEntry adapted without changing
// historical pair travel admission, frozen-time motion or penetration semantics.
use super::legacy_heap::legacy_max_dist;
use super::sweeps::{pair_filtered_out_by_hooks, shape_never_ccd_swept, tier_allows};
use crate::dynamics::RigidBodySet;
use crate::dynamics::{RigidBody, RigidBodyHandle};
use crate::geometry::{Collider, ColliderHandle, ColliderSet};
use crate::math::{Real, Vector};
use crate::parry::bounding_volume::{Aabb, BoundingVolume};
use crate::pipeline::PhysicsHooks;
use parry::query::{NonlinearRigidMotion, QueryDispatcher, ShapeCastOptions};

#[derive(Copy, Clone, Debug)]
pub struct TOIEntry {
    pub toi: Real,
    pub origin1: bool,
    pub origin2: bool,
    pub c1: ColliderHandle,
    pub b1: Option<RigidBodyHandle>,
    pub c2: ColliderHandle,
    pub b2: Option<RigidBodyHandle>,
    // We call this "pseudo" intersection because this also
    // includes colliders pairs with mismatching solver_groups.
    pub is_pseudo_intersection_test: bool,
}

impl TOIEntry {
    fn new(
        toi: Real,
        origin1: bool,
        origin2: bool,
        c1: ColliderHandle,
        b1: Option<RigidBodyHandle>,
        c2: ColliderHandle,
        b2: Option<RigidBodyHandle>,
        is_pseudo_intersection_test: bool,
    ) -> Self {
        Self {
            toi,
            origin1,
            origin2,
            c1,
            b1,
            c2,
            b2,
            is_pseudo_intersection_test,
        }
    }

    #[profiling::function]
    pub fn try_from_colliders<QD: ?Sized + QueryDispatcher>(
        query_dispatcher: &QD,
        hooks: &dyn PhysicsHooks,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        ch1: ColliderHandle,
        ch2: ColliderHandle,
        co1: &Collider,
        co2: &Collider,
        rb1: Option<&RigidBody>,
        rb2: Option<&RigidBody>,
        frozen1: Option<Real>,
        frozen2: Option<Real>,
        start_time: Real,
        end_time: Real,
        smallest_contact_dist: Real,
    ) -> Option<Self> {
        assert!(start_time <= end_time);
        let [origin1, origin2] = eligible_origins(rb1, rb2, co1, co2);
        if !origin1 && !origin2 {
            return None;
        }
        // Match the allowed origin's hook orientation, including resweeps that
        // visit a previously frozen target's colliders in reverse order.
        let rejected = if origin1 {
            pair_filtered_out_by_hooks(
                hooks,
                bodies,
                colliders,
                co1,
                co2,
                ch1,
                ch2,
                co1.parent.as_ref()?.handle,
                co2.parent.map(|p| p.handle),
            )
        } else {
            pair_filtered_out_by_hooks(
                hooks,
                bodies,
                colliders,
                co2,
                co1,
                ch2,
                ch1,
                co2.parent.as_ref()?.handle,
                co1.parent.map(|p| p.handle),
            )
        };
        if rejected {
            return None;
        }

        // Conservative scratch candidate bounds: unlike the old live-BVH
        // endpoint union, this covers every rotation about the actual COM.
        // It only rejects pairs whose full historical paths cannot meet.
        if !motion_bound(co1, rb1, frozen1, end_time)
            .intersects(&motion_bound(co2, rb2, frozen2, end_time))
        {
            return None;
        }

        let linvel1 = frozen1.is_none() as u32 as Real
            * rb1
                .map(|b| b.ccd_vels.linvel)
                .unwrap_or(crate::math::Vector::ZERO);
        let linvel2 = frozen2.is_none() as u32 as Real
            * rb2
                .map(|b| b.ccd_vels.linvel)
                .unwrap_or(crate::math::Vector::ZERO);
        let angvel1 = frozen1.is_none() as u32 as Real
            * rb1
                .map(|b| b.ccd_vels.angvel)
                .unwrap_or(crate::math::Vector::ZERO);
        let angvel2 = frozen2.is_none() as u32 as Real
            * rb2
                .map(|b| b.ccd_vels.angvel)
                .unwrap_or(crate::math::Vector::ZERO);

        #[cfg(feature = "dim2")]
        let vel12 = (linvel2 - linvel1).length()
            + angvel1.abs() * rb1.map(|b| legacy_max_dist(b, colliders)).unwrap_or(0.0)
            + angvel2.abs() * rb2.map(|b| legacy_max_dist(b, colliders)).unwrap_or(0.0);
        #[cfg(feature = "dim3")]
        let vel12 = (linvel2 - linvel1).length()
            + angvel1.length() * rb1.map(|b| legacy_max_dist(b, colliders)).unwrap_or(0.0)
            + angvel2.length() * rb2.map(|b| legacy_max_dist(b, colliders)).unwrap_or(0.0);

        // We may be slightly over-conservative by taking the `max(0.0)` here.
        // But removing the `max` doesn't really affect performances so let's
        // keep it since more conservatism is good at this stage.
        let thickness = (co1.shape.0.ccd_thickness() + co2.shape.0.ccd_thickness())
            + smallest_contact_dist.max(0.0);
        let is_pseudo_intersection_test = co1.is_sensor()
            || co2.is_sensor()
            || !co1.flags.solver_groups.test(co2.flags.solver_groups);

        if (end_time - start_time) * vel12 < thickness {
            return None;
        }

        // Compute the TOI.
        let identity = NonlinearRigidMotion::identity();
        let mut motion1 = rb1.map(Self::body_motion).unwrap_or(identity);
        let mut motion2 = rb2.map(Self::body_motion).unwrap_or(identity);

        if let Some(t) = frozen1 {
            motion1.freeze(t);
        }

        if let Some(t) = frozen2 {
            motion2.freeze(t);
        }

        let motion_c1 = motion1.prepend(co1.parent.map(|p| p.pos_wrt_parent).unwrap_or(co1.pos.0));
        let motion_c2 = motion2.prepend(co2.parent.map(|p| p.pos_wrt_parent).unwrap_or(co2.pos.0));

        // println!("start_time: {}", start_time);

        // If this is just an intersection test (i.e. with sensors)
        // then we can stop the TOI search immediately if it starts with
        // a penetration because we don't care about the whether the velocity
        // at the impact is a separating velocity or not.
        // If the TOI search involves two non-sensor colliders then
        // we don't want to stop the TOI search at the first penetration
        // because the colliders may be in a separating trajectory.
        let stop_at_penetration = is_pseudo_intersection_test;

        const USE_NONLINEAR_SHAPE_CAST: bool = true;

        let toi = if USE_NONLINEAR_SHAPE_CAST {
            query_dispatcher
                .cast_shapes_nonlinear(
                    &motion_c1,
                    co1.shape.as_ref(),
                    &motion_c2,
                    co2.shape.as_ref(),
                    start_time,
                    end_time,
                    stop_at_penetration,
                )
                .ok()??
        } else {
            let pos12 = motion_c1
                .position_at_time(start_time)
                .inv_mul(&motion_c2.position_at_time(start_time));
            let vel12 = linvel2 - linvel1;
            let options = ShapeCastOptions::with_max_time_of_impact(end_time - start_time);
            let mut hit = query_dispatcher
                .cast_shapes(
                    &pos12,
                    vel12,
                    co1.shape.as_ref(),
                    co2.shape.as_ref(),
                    options,
                )
                .ok()??;
            hit.time_of_impact += start_time;
            hit
        };

        Some(Self::new(
            toi.time_of_impact,
            origin1,
            origin2,
            ch1,
            co1.parent.map(|p| p.handle),
            ch2,
            co2.parent.map(|p| p.handle),
            is_pseudo_intersection_test,
        ))
    }

    fn body_motion(rb: &RigidBody) -> NonlinearRigidMotion {
        if rb.ccd.ccd_active {
            NonlinearRigidMotion::new(
                rb.pos.position,
                rb.mprops.local_mprops.local_com,
                rb.ccd_vels.linvel,
                rb.ccd_vels.angvel,
            )
        } else {
            NonlinearRigidMotion::constant_position(rb.pos.next_position)
        }
    }
}

impl PartialOrd for TOIEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TOIEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (-self.toi)
            .partial_cmp(&(-other.toi))
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl PartialEq for TOIEntry {
    fn eq(&self, other: &Self) -> bool {
        self.toi == other.toi
    }
}

impl Eq for TOIEntry {}

fn motion_bound(co: &Collider, rb: Option<&RigidBody>, frozen: Option<Real>, end: Real) -> Aabb {
    let Some(rb) = rb else {
        return co.compute_aabb();
    };
    let Some(parent) = co.parent.as_ref() else {
        return co.compute_aabb();
    };
    if !rb.ccd.ccd_active {
        return co
            .shape
            .compute_aabb(&(rb.pos.next_position * parent.pos_wrt_parent));
    }
    let sphere = co.shape.compute_bounding_sphere(&parent.pos_wrt_parent);
    let radius = sphere.radius + (sphere.center - rb.mprops.local_mprops.local_com).length();
    let start = rb
        .pos
        .position
        .transform_point(rb.mprops.local_mprops.local_com);
    let stop = start + rb.ccd_vels.linvel * frozen.unwrap_or(end).min(end);
    Aabb::new(
        start.min(stop) - Vector::splat(radius),
        start.max(stop) + Vector::splat(radius),
    )
}

/// Current origin/target eligibility; it neither enables flags nor broadens tiers.
pub(super) fn eligible_origins(
    rb1: Option<&RigidBody>,
    rb2: Option<&RigidBody>,
    co1: &Collider,
    co2: &Collider,
) -> [bool; 2] {
    [
        rb1.is_some_and(|b| {
            b.is_dynamic()
                && b.is_enabled()
                && !b.is_sleeping()
                && b.ccd.ccd_active
                && !shape_never_ccd_swept(co1.shape.as_ref())
                && tier_allows(b, rb2, co2)
        }),
        rb2.is_some_and(|b| {
            b.is_dynamic()
                && b.is_enabled()
                && !b.is_sleeping()
                && b.ccd.ccd_active
                && !shape_never_ccd_swept(co2.shape.as_ref())
                && tier_allows(b, rb1, co1)
        }),
    ]
}
