// PRIVATE RESEARCH: Apache-2.0 Rapier0.31 CCD control flow adapted to current APIs.
// Original source/archive/license hashes recorded in EXPERIMENT.json. This
// GLOBAL scene compatibility path is not a per-body isolation mechanism.
use super::legacy_toi_entry::{TOIEntry, eligible_origins};
use crate::alloc_prelude::*;
use crate::dynamics::{IntegrationParameters, IslandManager, RigidBodyHandle, RigidBodySet};
use crate::geometry::{BroadPhaseBvh, ColliderParent, ColliderSet, CollisionEvent, NarrowPhase};
use crate::math::Real;
use crate::parry::utils::SortedPair;
use crate::pipeline::EventHandler;
use crate::pipeline::PhysicsHooks;
use crate::prelude::{ActiveEvents, CollisionEventFlags};
use parry::utils::hashmap::HashMap;
use std::collections::BinaryHeap;

#[allow(dead_code)] // Preserve the historical after-end reference outcome.
pub enum PredictedImpacts {
    Impacts {
        frozen: HashMap<RigidBodyHandle, Real>,
        sensor_events: Vec<(
            crate::geometry::ColliderHandle,
            crate::geometry::ColliderHandle,
        )>,
    },
    Unsupported(&'static str),
    ImpactsAfterEndTime(Real),
    NoImpacts,
}

/// Continuous Collision Detection solver that prevents fast objects from tunneling through geometry.
///
/// CCD (Continuous Collision Detection) solves the "tunneling problem" where fast-moving objects
/// pass through thin walls because they move more than the wall's thickness in one timestep.
///
/// ## How it works
///
/// 1. Detects which bodies are moving fast enough to potentially tunnel
/// 2. Predicts where/when they would impact during the timestep
/// 3. Clamps their motion to stop just before impact
/// 4. Next frame, normal collision detection handles the contact
///
/// ## When to use CCD
///
/// Enable CCD on bodies that:
/// - Move very fast (bullets, projectiles)
/// - Are small and hit thin geometry
/// - Must NEVER pass through walls (gameplay-critical)
///
/// **Cost**: More expensive than regular collision detection. Only use when needed!
///
/// Enable via `RigidBodyBuilder::ccd_enabled(true)` or `body.enable_ccd(true)`.
#[derive(Clone, Default)]
#[cfg_attr(feature = "serde-serialize", derive(Serialize, Deserialize))]
pub struct LegacyHeapSolver;

impl LegacyHeapSolver {
    /// Initializes a new CCD solver

    /// Apply motion-clamping to the bodies affected by the given `impacts`.
    ///
    /// The `impacts` should be the result of a previous call to `self.predict_next_impacts`.
    pub fn clamp_motions(
        &self,
        dt: Real,
        bodies: &mut RigidBodySet,
        colliders: &ColliderSet,
        impacts: &PredictedImpacts,
    ) {
        if let PredictedImpacts::Impacts { frozen: tois, .. } = impacts {
            for (handle, toi) in tois {
                let rb = bodies.index_mut_internal(*handle);
                let local_com = &rb.mprops.local_mprops.local_com;

                let min_toi = (rb.ccd.ccd_thickness
                    * 0.15
                    * crate::utils::inv(
                        rb.ccd_vels.linvel.length()
                            + rb.ccd_vels.angvel.length() * legacy_max_dist(rb, colliders),
                    ))
                .min(dt);
                // println!(
                //     "Min toi: {}, Toi: {}, thick: {}, max_vel: {}",
                //     min_toi,
                //     toi,
                //     rb.ccd.ccd_thickness,
                //     rb.ccd.max_point_velocity(&rb.integrated_vels)
                // );
                let new_pos = rb
                    .ccd_vels
                    .integrate(toi.max(min_toi), &rb.pos.position, local_com);
                rb.pos.next_position = new_pos;
            }
        }
    }

    pub fn emit_sensor_events(
        &self,
        impacts: &PredictedImpacts,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        events: &dyn EventHandler,
    ) {
        if let PredictedImpacts::Impacts { sensor_events, .. } = impacts {
            for &(c1, c2) in sensor_events {
                events.handle_collision_event(
                    bodies,
                    colliders,
                    CollisionEvent::Started(c1, c2, CollisionEventFlags::SENSOR),
                    None,
                );
                events.handle_collision_event(
                    bodies,
                    colliders,
                    CollisionEvent::Stopped(c1, c2, CollisionEventFlags::SENSOR),
                    None,
                );
            }
        }
    }

    /// Outputs the set of bodies as well as their first time-of-impact event.
    #[profiling::function]
    pub fn predict_impacts_at_next_positions(
        &mut self,
        params: &IntegrationParameters,
        islands: &IslandManager,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        _broad_phase: &mut BroadPhaseBvh,
        narrow_phase: &NarrowPhase,
        _events: &dyn EventHandler,
        hooks: &dyn PhysicsHooks,
    ) -> PredictedImpacts {
        let dt = params.dt;
        let mut frozen = HashMap::<_, Real>::default();
        let mut all_toi = BinaryHeap::new();
        let mut pairs_seen = HashMap::default();
        let mut min_overstep = dt;

        let dispatcher = narrow_phase.query_dispatcher();

        /*
         *
         * First, collect all TOIs.
         *
         */
        // TODO: don't iterate through all the colliders.
        for handle in islands.active_bodies() {
            let rb1 = &bodies[handle];

            if rb1.ccd.ccd_active {
                for ch1 in &rb1.colliders.0 {
                    let co1 = &colliders[*ch1];

                    for (ch2, _) in colliders.iter_enabled() {
                        if *ch1 == ch2 {
                            // Ignore self-intersection.
                            continue;
                        }

                        let candidate = &colliders[ch2];
                        let target_body = candidate.parent.and_then(|p| bodies.get(p.handle));
                        if !eligible_origins(Some(rb1), target_body, co1, candidate)[0] {
                            continue;
                        }
                        if pairs_seen
                            .insert(
                                SortedPair::new(ch1.into_raw_parts().0, ch2.into_raw_parts().0),
                                (),
                            )
                            .is_none()
                        {
                            let co1 = &colliders[*ch1];
                            let co2 = &colliders[ch2];

                            let bh1 = co1.parent.map(|p| p.handle);
                            let bh2 = co2.parent.map(|p| p.handle);

                            // Ignore self-intersections and apply groups filter.
                            if bh1 == bh2
                                || !co1.flags.collision_groups.test(co2.flags.collision_groups)
                            {
                                continue;
                            }

                            let smallest_dist = narrow_phase
                                .contact_pair(*ch1, ch2)
                                .and_then(|p| p.find_deepest_contact())
                                .map(|c| c.1.dist)
                                .unwrap_or(0.0);

                            let rb1 = bh1.map(|h| &bodies[h]);
                            let rb2 = bh2.map(|h| &bodies[h]);

                            if let Some(toi) = TOIEntry::try_from_colliders(
                                dispatcher,
                                hooks,
                                bodies,
                                colliders,
                                *ch1,
                                ch2,
                                co1,
                                co2,
                                rb1,
                                rb2,
                                None,
                                None,
                                0.0,
                                // NOTE: we use dt here only once we know that
                                // there is at least one TOI before dt.
                                min_overstep,
                                smallest_dist,
                            ) {
                                if toi.toi > dt {
                                    min_overstep = min_overstep.min(toi.toi);
                                } else {
                                    min_overstep = dt;
                                    all_toi.push(toi);
                                }
                            }
                        }
                    }
                }
            }
        }

        /*
         *
         * If the smallest TOI is outside of the time interval, return.
         *
         */
        if min_overstep == dt && all_toi.is_empty() {
            return PredictedImpacts::NoImpacts;
        } else if min_overstep > dt {
            return PredictedImpacts::ImpactsAfterEndTime(min_overstep);
        }

        // NOTE: all fixed bodies (and kinematic bodies?) should be considered as "frozen", this
        // may avoid some resweeps.
        let mut pseudo_intersections_to_check = vec![];

        while let Some(toi) = all_toi.pop() {
            assert!(toi.toi <= dt);

            let rb1 = toi.b1.and_then(|b| bodies.get(b));
            let rb2 = toi.b2.and_then(|b| bodies.get(b));

            let mut colliders_to_check = Vec::new();
            let should_freeze1 = toi.origin1
                && rb1.is_some()
                && rb1.unwrap().ccd.ccd_active
                && !frozen.contains_key(&toi.b1.unwrap());
            let should_freeze2 = toi.origin2
                && rb2.is_some()
                && rb2.unwrap().ccd.ccd_active
                && !frozen.contains_key(&toi.b2.unwrap());

            if !should_freeze1 && !should_freeze2 {
                continue;
            }

            if toi.is_pseudo_intersection_test {
                // NOTE: this test is redundant with the previous `if !should_freeze && ...`
                //       but let's keep it to avoid tricky regressions if we end up swapping both
                //       `if` for some reason in the future.
                if should_freeze1 || should_freeze2 {
                    // This is only an intersection so we don't have to freeze and there is no
                    // need to resweep. However, we will need to see if we have to generate
                    // intersection events, so push the TOI for further testing.
                    pseudo_intersections_to_check.push(toi);
                }
                continue;
            }

            if should_freeze1 {
                let _ = frozen.insert(toi.b1.unwrap(), toi.toi);
                colliders_to_check.extend_from_slice(&rb1.unwrap().colliders.0);
            }

            if should_freeze2 {
                let _ = frozen.insert(toi.b2.unwrap(), toi.toi);
                colliders_to_check.extend_from_slice(&rb2.unwrap().colliders.0);
            }

            let start_time = toi.toi;

            // NOTE: the 1 and 2 indices (e.g., `ch1`, `ch2`) below are unrelated to the
            //       ones we used above.
            for ch1 in &colliders_to_check {
                let co1 = &colliders[*ch1];

                for (ch2, _) in colliders.iter_enabled() {
                    let co2 = &colliders[ch2];

                    let bh1 = co1.parent.map(|p| p.handle);
                    let bh2 = co2.parent.map(|p| p.handle);

                    // Ignore self-intersection and apply groups filter.
                    if bh1 == bh2 || !co1.flags.collision_groups.test(co2.flags.collision_groups) {
                        continue;
                    }

                    let frozen1 = bh1.and_then(|h| frozen.get(&h));
                    let frozen2 = bh2.and_then(|h| frozen.get(&h));

                    let rb1 = bh1.and_then(|h| bodies.get(h));
                    let rb2 = bh2.and_then(|h| bodies.get(h));

                    if (frozen1.is_some() || !rb1.map(|b| b.ccd.ccd_active).unwrap_or(false))
                        && (frozen2.is_some() || !rb2.map(|b| b.ccd.ccd_active).unwrap_or(false))
                    {
                        // We already did a resweep.
                        continue;
                    }

                    let smallest_dist = narrow_phase
                        .contact_pair(*ch1, ch2)
                        .and_then(|p| p.find_deepest_contact())
                        .map(|c| c.1.dist)
                        .unwrap_or(0.0);

                    if let Some(toi) = TOIEntry::try_from_colliders(
                        dispatcher,
                        hooks,
                        bodies,
                        colliders,
                        *ch1,
                        ch2,
                        co1,
                        co2,
                        rb1,
                        rb2,
                        frozen1.copied(),
                        frozen2.copied(),
                        start_time,
                        dt,
                        smallest_dist,
                    ) {
                        all_toi.push(toi);
                    }
                }
            }
        }

        for (handle, toi) in &frozen {
            let rb = &bodies[*handle];
            let speed = rb.ccd_vels.linvel.length()
                + rb.ccd_vels.angvel.length() * legacy_max_dist(rb, colliders);
            let min_toi = (rb.ccd.ccd_thickness * 0.15 * crate::utils::inv(speed)).min(dt);
            if min_toi > *toi {
                return PredictedImpacts::Unsupported(
                    "historical_min_progress_exceeds_frozen_cutoff",
                );
            }
            if !rb
                .ccd_vels
                .integrate(
                    toi.max(min_toi),
                    &rb.pos.position,
                    &rb.mprops.local_mprops.local_com,
                )
                .is_finite()
            {
                return PredictedImpacts::Unsupported("nonfinite_historical_clamp_pose");
            }
        }

        let mut sensor_events = Vec::new();
        let mut emitted_sensor_pairs = HashMap::default();
        for toi in pseudo_intersections_to_check {
            // See if the intersection is still active once the bodies
            // reach their final positions.
            // - If the intersection is still active, don't report it yet. It will be
            //   reported by the narrow-phase at the next timestep/substep.
            // - If the intersection isn't active anymore, and it wasn't intersecting
            //   before, then we need to generate one interaction-start and one interaction-stop
            //   events because it will never be detected by the narrow-phase because of tunneling.
            let co1 = &colliders[toi.c1];
            let co2 = &colliders[toi.c2];
            // Current strict-before-solid-cutoff sensor semantics, independent
            // of equal-time heap ordering. Min-progress conflicts fell back above.
            let before_cutoff = (toi.origin1
                && toi
                    .b1
                    .is_some_and(|h| toi.toi < frozen.get(&h).copied().unwrap_or(dt)))
                || (toi.origin2
                    && toi
                        .b2
                        .is_some_and(|h| toi.toi < frozen.get(&h).copied().unwrap_or(dt)));
            if !before_cutoff {
                continue;
            }

            if !co1.is_sensor() && !co2.is_sensor() {
                // TODO: this happens if we found a TOI between two non-sensor
                //       colliders with mismatching solver_flags. It is not clear
                //       what we should do in this case: we could report a
                //       contact started/contact stopped event for example. But in
                //       that case, what contact pair should be pass to these events?
                // For now we just ignore this special case. Let's wait for an actual
                // use-case to come up before we determine what we want to do here.
                continue;
            }

            let co_next_pos1 = if let Some(b1) = toi.b1 {
                let co_parent1: &ColliderParent = co1.parent.as_ref().unwrap();
                let rb1 = &bodies[b1];
                let local_com1 = &rb1.mprops.local_mprops.local_com;
                let frozen1 = frozen.get(&b1);
                let pos1 = frozen1
                    .map(|t| rb1.ccd_vels.integrate(*t, &rb1.pos.position, local_com1))
                    .unwrap_or(rb1.pos.next_position);
                pos1 * co_parent1.pos_wrt_parent
            } else {
                co1.pos.0
            };

            let co_next_pos2 = if let Some(b2) = toi.b2 {
                let co_parent2: &ColliderParent = co2.parent.as_ref().unwrap();
                let rb2 = &bodies[b2];
                let local_com2 = &rb2.mprops.local_mprops.local_com;
                let frozen2 = frozen.get(&b2);
                let pos2 = frozen2
                    .map(|t| rb2.ccd_vels.integrate(*t, &rb2.pos.position, local_com2))
                    .unwrap_or(rb2.pos.next_position);
                pos2 * co_parent2.pos_wrt_parent
            } else {
                co2.pos.0
            };

            let prev_coll_pos12 = co1.pos.inv_mul(&co2.pos);
            let next_coll_pos12 = co_next_pos1.inv_mul(&co_next_pos2);

            let intersect_before = dispatcher
                .intersection_test(&prev_coll_pos12, co1.shape.as_ref(), co2.shape.as_ref())
                .is_ok_and(|hit| hit.intersecting);

            let intersect_after = dispatcher
                .intersection_test(&next_coll_pos12, co1.shape.as_ref(), co2.shape.as_ref())
                .is_ok_and(|hit| hit.intersecting);

            if !intersect_before
                && !intersect_after
                && (co1.flags.active_events | co2.flags.active_events)
                    .contains(ActiveEvents::COLLISION_EVENTS)
            {
                let key = SortedPair::new(toi.c1.into_raw_parts().0, toi.c2.into_raw_parts().0);
                if emitted_sensor_pairs.insert(key, ()).is_none() {
                    sensor_events.push((toi.c1, toi.c2));
                }
            }
        }

        PredictedImpacts::Impacts {
            frozen,
            sensor_events,
        }
    }
}

/// Historical body-origin bound, not Modern COM max_extent.
pub(super) fn legacy_max_dist(rb: &crate::dynamics::RigidBody, colliders: &ColliderSet) -> Real {
    rb.colliders()
        .iter()
        .filter_map(|h| colliders.get(*h))
        .filter_map(|co| {
            co.parent().and_then(|_| co.parent.as_ref()).map(|parent| {
                let sphere = co.shape.compute_bounding_sphere(&parent.pos_wrt_parent);
                sphere.center.length() + sphere.radius
            })
        })
        .fold(0.0, Real::max)
}

pub(super) fn enabled(bodies: &RigidBodySet) -> bool {
    bodies.iter().any(|(_, body)| {
        body.is_enabled()
            && body.ccd.compatibility == crate::dynamics::CcdCompatibility::LegacyHeapModernTier
    })
}
