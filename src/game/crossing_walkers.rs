//! Current solid crossing-walker observations, separate from vehicle patrols.
use super::*;
use crate::world_gen::metropolis::pedestrians::CrossingWalker;
use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Motion {
    Stationary,
    Observed(Vec3),
    Uncertain,
}
struct Sample {
    tick: u64,
    dt: f32,
    position: Vec3,
    start: Vec3,
    end: Vec3,
    active: bool,
    started: u32,
    completed: u32,
}
pub(super) struct Snapshot {
    pub owner: Entity,
    pub pose: Transform,
    pub collider: Collider,
    pub motion: Motion,
    path: [Vec3; 2],
}
#[derive(Default)]
pub struct History {
    previous: HashMap<Entity, Sample>,
    next: HashMap<Entity, Sample>,
    elapsed: Option<f32>,
}
impl History {
    pub(super) fn snapshot<'a>(
        &mut self,
        tick: u64,
        dt: f32,
        elapsed: f32,
        active: bool,
        walkers: impl Iterator<
            Item = (
                Entity,
                &'a Transform,
                &'a Collider,
                Option<&'a Velocity>,
                &'a CrossingWalker,
            ),
        >,
    ) -> Vec<Snapshot> {
        if !active {
            self.previous.clear();
            self.next.clear();
            self.elapsed = None;
            return Vec::new();
        }
        if self.elapsed.is_some_and(|old| elapsed < old) {
            self.previous.clear();
        }
        self.elapsed = Some(elapsed);
        self.next.clear();
        let mut snapshots = Vec::new();
        for (owner, pose, collider, reported, walker) in walkers {
            let motion = if !walker.active {
                Motion::Stationary
            } else {
                self.previous
                    .get(&owner)
                    .and_then(|old| {
                        if old.tick.checked_add(1) != Some(tick)
                            || old.dt.to_bits() != dt.to_bits()
                            || !old.active
                            || old.started != walker.started
                            || old.completed != walker.completed
                            || old.start != walker.start
                            || old.end != walker.end
                            || !dt.is_finite()
                            || dt <= 0.
                            || !pose.translation.is_finite()
                            || !old.position.is_finite()
                            || reported.is_none_or(|v| !v.linear.is_finite())
                        {
                            return None;
                        }
                        let delta = pose.translation - old.position;
                        // Kinematic writeback can report zero after a moved target.
                        // Use only adjacent completed-step displacement, not Patrol
                        // phase or an invented velocity. Reject teleports; the error
                        // allowance is derived from the two stored f32 coordinates.
                        let ulp = |x: f32| x.abs().next_up() - x.abs();
                        let rounding = Vec2::new(
                            ulp(pose.translation.x) + ulp(old.position.x),
                            ulp(pose.translation.z) + ulp(old.position.z),
                        )
                        .length();
                        let bound =
                            (rr_core::pedestrian_crossing::WALK_SPEED * dt).next_up() + rounding;
                        let distance = delta.xz().length();
                        let velocity = delta / dt;
                        (distance > 0.
                            && bound.is_finite()
                            && distance <= bound
                            && velocity.is_finite())
                        .then_some(Motion::Observed(velocity))
                    })
                    .unwrap_or(Motion::Uncertain)
            };
            snapshots.push(Snapshot {
                owner,
                pose: *pose,
                collider: collider.clone(),
                motion,
                path: [walker.start, walker.end],
            });
            self.next.insert(
                owner,
                Sample {
                    tick,
                    dt,
                    position: pose.translation,
                    start: walker.start,
                    end: walker.end,
                    active: walker.active,
                    started: walker.started,
                    completed: walker.completed,
                },
            );
        }
        std::mem::swap(&mut self.previous, &mut self.next);
        snapshots.sort_by_key(|snapshot| snapshot.owner.to_bits());
        snapshots
    }
}
fn axis_bounds(collider: &Collider, rotation: Quat, axis: Vec3) -> (f32, f32) {
    let frame = Quat::from_rotation_y(-axis.x.atan2(axis.z));
    let pose = bevy_rapier3d::rapier::math::Pose::from_parts(Vec3::ZERO, frame * rotation);
    let bounds = collider.raw.compute_aabb(&pose);
    (
        (bounds.mins.z + bounds.maxs.z) * 0.5,
        (bounds.maxs.z - bounds.mins.z) * 0.5,
    )
}
impl Snapshot {
    pub fn forecast(
        &self,
        owner: Entity,
        origin: Vec3,
        lane: f32,
        forward: Vec3,
        lateral: Vec3,
    ) -> Option<rr_core::traffic_avoidance::Car> {
        let delta = self.pose.translation - origin;
        if self.owner == owner
            || delta.xz().length_squared() > 350.0_f32.powi(2)
            || delta.y.abs() > 4.
        {
            return None;
        }
        let ((gap, half_length), (across, half_width), velocity) = match self.motion {
            Motion::Stationary | Motion::Observed(_) => {
                let (center_forward, length) =
                    axis_bounds(&self.collider, self.pose.rotation, forward);
                let (center_lateral, width) =
                    axis_bounds(&self.collider, self.pose.rotation, lateral);
                (
                    (delta.dot(forward) + center_forward, length),
                    (delta.dot(lateral) + center_lateral, width),
                    match self.motion {
                        Motion::Observed(v) => v,
                        _ => Vec3::ZERO,
                    },
                )
            }
            Motion::Uncertain => {
                // No current-motion certificate: occupy the authored path union
                // current actual footprint, rather than calling zero Velocity a
                // future-clearance proof. Shape reach encloses every orientation.
                let bounds = self.collider.raw.compute_local_aabb();
                let reach = bounds.mins.abs().max(bounds.maxs.abs()).length();
                let span = |axis: Vec3| {
                    let a = (self.path[0] - origin).dot(axis);
                    let b = (self.path[1] - origin).dot(axis);
                    let c = delta.dot(axis);
                    let lo = a.min(b).min(c);
                    let hi = a.max(b).max(c);
                    ((lo + hi) * 0.5, (hi - lo) * 0.5 + reach)
                };
                (span(forward), span(lateral), Vec3::ZERO)
            }
        };
        Some(rr_core::traffic_avoidance::Car {
            gap,
            lane: lane + across,
            speed: velocity.dot(forward),
            lateral_speed: velocity.dot(lateral),
            lateral_goal: None,
            half_width,
            half_length,
        })
    }
}

#[cfg(test)]
#[path = "crossing_walkers_tests.rs"]
mod tests;
