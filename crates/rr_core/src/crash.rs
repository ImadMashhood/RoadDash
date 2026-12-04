//! Explicit arcade collision policy. Units are metres/second, not displayed km/h.
//! This speed-loss rule is a design choice, not a two-body Newtonian solution.
/// Existing minimum total world-space source speed for an NPC collision knockdown.
/// This is NOT relative/normal closing speed or displayed km/h.
pub const NPC_KNOCKDOWN_SPEED: f32 = 5.;

pub fn retained_speed(rider_speed: f32, object_speed: f32) -> f32 {
    if !rider_speed.is_finite() || !object_speed.is_finite() {
        return 0.0;
    }
    (rider_speed.max(0.0) - object_speed.abs()).max(0.0)
}

/// Retain the existing arcade longitudinal speed loss while transferring
/// the moving object's signed lateral velocity at a crossing.
/// Vertical collision response stays with gravity and the contact solver.
pub fn moving_impact_velocity(incoming: [f32; 3], object: [f32; 3]) -> [f32; 3] {
    if incoming.iter().chain(object.iter()).any(|v| !v.is_finite()) {
        return [0.; 3];
    }
    let speed = incoming[0].hypot(incoming[2]);
    if speed <= f32::EPSILON {
        return [object[0], incoming[1].min(0.), object[2]];
    }
    let direction = [incoming[0] / speed, incoming[2] / speed];
    let along = object[0] * direction[0] + object[2] * direction[1];
    let retained = retained_speed(speed, object[0].hypot(object[2]));
    [
        direction[0] * retained + object[0] - direction[0] * along,
        incoming[1].min(0.),
        direction[1] * retained + object[2] - direction[1] * along,
    ]
}

/// Stationary civilian shares the incoming velocity without creating kinetic energy.
pub fn shared_speed_fraction(source_mass: f32, target_mass: f32) -> f32 {
    if !source_mass.is_finite() || !target_mass.is_finite() || source_mass <= 0.0 {
        return 0.0;
    }
    source_mass / (source_mass + target_mass.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requested_120_40_cases_retain_80_without_reversing() {
        for other in [-40.0_f32, 40.0] {
            assert!((retained_speed(120.0 / 3.6, other / 3.6) * 3.6 - 80.0).abs() < 0.001);
        }
        assert_eq!(retained_speed(10.0, 20.0), 0.0);
        assert_eq!(retained_speed(10.0, 0.0), 10.0);
        assert_eq!(retained_speed(f32::NAN, 0.0), 0.0);
    }
    #[test]
    fn moving_contact_uses_signed_velocity_and_preserves_crossing_motion() {
        let response = moving_impact_velocity([0., 0., 120. / 3.6], [0., 0., -60. / 3.6]);
        assert!((response[2] * 3.6 - 60.).abs() < 0.001);
        assert_eq!(
            moving_impact_velocity([0., -3., 20.], [5., 0., 0.]),
            [5., -3., 15.]
        );
        assert_eq!(
            moving_impact_velocity([0., 0., 10.], [0., 0., -20.]),
            [0., 0., 0.]
        );
        assert_eq!(moving_impact_velocity([f32::NAN, 0., 0.], [0.; 3]), [0.; 3]);
    }

    #[test]
    fn civilian_transfer_dissipates_instead_of_duplicating_energy() {
        for source in [200.0, 300.0] {
            for target in [56.5, 363.0] {
                let ratio = shared_speed_fraction(source, target);
                assert!((source + target) * ratio * ratio <= source);
            }
        }
    }
}
