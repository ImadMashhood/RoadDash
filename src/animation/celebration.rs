//! A finish-line gesture on the authored left arm, with the throttle hand planted.
use super::*;

pub(super) const DURATION: f32 = 0.90;

pub(super) fn pump(lib: &Library, base: Pose, elapsed: f32) -> Pose {
    let weight = motion::smoothstep(elapsed / 0.15)
        * (1. - motion::smoothstep((elapsed - 0.46) / (DURATION - 0.46)));
    if weight <= 0. {
        return base;
    }

    let mut raised = base;
    raised.held &= !1;
    raised.hands[0] = [0., 1.];
    let world = lib.world_pose(raised);
    let pulse = 1. - motion::smoothstep((elapsed - 0.23) / 0.17);
    let upper_direction = Vec3::new(0.80, 0.34 + 0.34 * pulse, -0.18).normalize();
    let forearm_direction = Vec3::new(-0.08, 0.95, 0.31).normalize();

    let upper =
        Quat::from_rotation_arc(world[7].rotation * Vec3::Y, upper_direction) * world[7].rotation;
    let forearm = upper * raised.rotations[8];
    let forearm = Quat::from_rotation_arc(forearm * Vec3::Y, forearm_direction) * forearm;
    raised.rotations[7] = (world[6].rotation.inverse() * upper).normalize();
    raised.rotations[8] = (upper.inverse() * forearm).normalize();
    base.blend(raised, weight)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fist_rises_beside_helmet_and_other_grip_stays_planted() {
        let lib = Library::default();
        let base = lib.key(2020);
        let lifted = pump(&lib, base, 0.18);
        let before = lib.world_pose(base);
        let after = lib.world_pose(lifted);
        assert!(after[9].translation.y > before[9].translation.y + 0.24);
        assert_eq!(lifted.hands[0], [0., 1.]);
        assert_eq!(lifted.held, base.held & !1);
        assert_eq!(after[13].translation, before[13].translation);
        assert_eq!(pump(&lib, base, DURATION).held, base.held);
    }
}
