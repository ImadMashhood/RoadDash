//! Shared support admission for a rig resting on verified fixed contacts.

/// `upward_fixed_contact` must come from an active, nonsensor fixed-surface
/// solver contact passing the configured support-normal threshold. A ray or an
/// owned-body contact alone is insufficient. Preserve the established resting
/// speed/spin limits used by the muscle controller.
pub(super) fn resting_fixed_support(
    upward_fixed_contact: bool,
    max_linear_speed: f32,
    max_angular_speed: f32,
) -> bool {
    upward_fixed_contact && max_linear_speed < 0.05 && max_angular_speed < 0.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biomechanics::specs;
    use bevy::prelude::*;

    #[test]
    fn captured_windows_settled_limb_support_survives_missed_core_probes() {
        // Source83 Windows default/offline CI captured the same fully sleeping
        // pose: all16 linear/angular speeds0; actual fixed-floor solver contacts
        // on parts3/4/14/15. Core contacts were with other rig bodies.
        let cores = [
            (
                0,
                0.49961087,
                Quat::from_xyzw(0.23615584, 0.14885953, 0.56292313, 0.7779389),
            ),
            (
                2,
                0.37730065,
                Quat::from_xyzw(0.106155604, 0.31782156, 0.568319, 0.75148785),
            ),
            (
                11,
                0.436781,
                Quat::from_xyzw(0.20435801, 0.24412014, 0.5788878, 0.7506877),
            ),
        ];
        for (part, y, rotation) in cores {
            let half = specs()[part].size * 0.5;
            let extent = (rotation * Vec3::X).y.abs() * half.x
                + (rotation * Vec3::Y).y.abs() * half.y
                + (rotation * Vec3::Z).y.abs() * half.z;
            assert!(
                y > extent + 0.08,
                "captured core{part} was outside the existing probe"
            );
        }
        let normals = [
            Vec3::new(0., 0.99999994, 0.),
            Vec3::new(0., 1., 3.2875338e-5),
            Vec3::Y,
            Vec3::Y,
        ];
        let normal_y = crate::biomechanics::velocity::Tuning::default()
            .0
            .support_normal_y;
        let upward = normals.into_iter().any(|n| n.y >= normal_y);
        assert!(resting_fixed_support(upward, 0., 0.));
    }

    #[test]
    fn wall_airborne_and_moving_rigs_cannot_use_resting_support() {
        let normal_y = crate::biomechanics::velocity::Tuning::default()
            .0
            .support_normal_y;
        assert!(!resting_fixed_support(Vec3::X.y >= normal_y, 0., 0.));
        assert!(!resting_fixed_support(false, 0., 0.));
        assert!(!resting_fixed_support(true, 0.05, 0.));
        assert!(!resting_fixed_support(true, 0., 0.1));
        assert!(!resting_fixed_support(true, f32::NAN, 0.));
        assert!(!resting_fixed_support(true, 0., f32::NAN));
    }
}
