//! Original-style contact classes, independent of physics/rendering.
//! Geometry/SI thresholds are explicit modern adapters, not native position units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Low,
    Bike,
    Tall,
    Glance,
}
/// Matches the original low -> containment -> bike/tall routing order.
pub fn classify(low: bool, contained: bool, tall: bool) -> Class {
    if low {
        Class::Low
    } else if !contained {
        Class::Glance
    } else if tall {
        Class::Tall
    } else {
        Class::Bike
    }
}
/// Conservative modern low-obstacle calibration. Fallen rider/bike state is
/// classified separately; only actually low geometry is suspension support.
pub const LOW_HEIGHT_M: f32 = 0.8;
/// Vertical-only arcade lift on a standing civilian or recovering rider.
/// No launch for parking-speed touches; cap the unobstructed rise below 0.85 m.
pub fn ride_over_velocity(closing: f32) -> Option<f32> {
    (closing.is_finite() && closing >= 3.0).then(|| (2.8 + closing * 0.035).min(4.0))
}
/// Downed bodies and wrecks get twice the standing target's hop height
/// in an unobstructed arc (v squared / 2g).
pub fn downed_ride_over_velocity(closing: f32) -> Option<f32> {
    ride_over_velocity(closing).map(|v| v * std::f32::consts::SQRT_2)
}
/// User-selected upright rear-hit knockoff threshold (SI units).
pub const REAR_KNOCKOFF_MPS: f32 = 60.0 / 3.6;
/// Perfectly inelastic normal-speed exchange: preserves pair momentum, dissipates energy.
pub fn shared_normal_speed(a: f32, b: f32, mass_a: f32, mass_b: f32) -> f32 {
    (a * mass_a + b * mass_b) / (mass_a + mass_b)
}
pub fn low_geometry(bottom: f32, top: f32, road: f32) -> bool {
    bottom.is_finite()
        && top.is_finite()
        && road.is_finite()
        && top >= bottom
        && top - bottom <= LOW_HEIGHT_M
        && top <= road + LOW_HEIGHT_M
        && bottom >= road - 0.25
}
/// Keep the accepted 50 km/h direct impact gate; low bodies and side glances
/// never enter that gate. Exact native damage/6001-unit parity stays separate.
pub fn wipeout(class: Class, closing: f32) -> bool {
    matches!(class, Class::Bike | Class::Tall) && closing.is_finite() && closing >= 50.0 / 3.6
}
/// Low-speed traffic touches remain solid contacts, not scripted rider ejections.
/// Vehicle impact threshold18km/h; wall and upright-rider thresholds stay separate.
pub fn vehicle_wipeout(closing: f32) -> bool {
    closing.is_finite() && closing >= 5.
}
/// Measured approach, independent of crash policy and retained ground speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleApproach {
    Rear,
    Oncoming,
    Side,
    Grazing,
    Stopped,
}

/// The normal points from the rider into the contacted surface. SI world
/// velocities must be sampled before solver response, never from scalar speed.
pub fn vehicle_approach(
    incoming: [f32; 3],
    object: [f32; 3],
    normal: [f32; 3],
) -> (VehicleApproach, f32) {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[2] * b[2];
    let relative = [incoming[0] - object[0], 0., incoming[2] - object[2]];
    let closing = dot(relative, normal).max(0.);
    let relative_speed = dot(relative, relative).sqrt();
    let own_speed = dot(incoming, incoming).sqrt();
    let other_speed = dot(object, object).sqrt();
    let kind = if closing < relative_speed * 0.25 || closing <= 0. {
        VehicleApproach::Grazing
    } else if dot(incoming, normal).abs() < own_speed * 0.7 {
        VehicleApproach::Side
    } else if other_speed < 0.25 {
        VehicleApproach::Stopped
    } else {
        let alignment = dot(incoming, object) / (own_speed * other_speed).max(0.001);
        if alignment > 0.7 {
            VehicleApproach::Rear
        } else if alignment < -0.7 {
            VehicleApproach::Oncoming
        } else {
            VehicleApproach::Side
        }
    };
    (kind, closing)
}

/// Once balance has been lost, a substantial solid contact interrupts the
/// mounted sequence. This is not a new crash threshold for ordinary riding.
pub fn interrupts_stagger(closing: f32) -> bool {
    closing.is_finite() && closing >= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vehicle_touches_require_meaningful_closing_speed() {
        for v in [0., 0.5 / 3.6, 2., -8., f32::NAN] {
            assert!(!vehicle_wipeout(v));
        }
        assert!(vehicle_wipeout(5.));
        assert!(vehicle_wipeout(30.));
    }
    #[test]
    fn ride_over_is_bounded_and_requires_closing_motion() {
        for v in [f32::NAN, -20.0, 0.0, 2.9] {
            assert!(ride_over_velocity(v).is_none());
        }
        for v in [3.0, 15.0, 75.0, 200.0] {
            let up = ride_over_velocity(v).unwrap();
            assert!((0.4..0.85).contains(&(up * up / (2.0 * 9.81))));
        }
    }
    #[test]
    fn low_precedes_containment_and_cannot_force_a_wipeout() {
        for contained in [false, true] {
            for tall in [false, true] {
                for speed in [0.0, 1.0, 15.0, 60.0] {
                    let c = classify(true, contained, tall);
                    assert_eq!(c, Class::Low);
                    assert!(!wipeout(c, speed));
                }
            }
        }
    }
    #[test]
    fn glances_push_and_direct_hits_use_closing_speed() {
        assert_eq!(classify(false, false, true), Class::Glance);
        assert!(!wipeout(Class::Glance, 60.0));
        assert!(!wipeout(Class::Bike, 0.0));
        assert!(!wipeout(Class::Tall, 3.0));
        assert!(wipeout(Class::Bike, 50.0 / 3.6));
        assert!(!wipeout(Class::Tall, -30.0));
    }
    #[test]
    fn airborne_or_tall_shapes_are_not_low_support() {
        assert!(low_geometry(0.0, 0.4, 0.0));
        assert!(!low_geometry(2.0, 2.4, 0.0));
        assert!(!low_geometry(0.0, 1.6, 0.0));
        assert!(!low_geometry(0.0, f32::NAN, 0.0));
    }
}

#[cfg(test)]
mod rear_tests {
    use super::*;
    #[test]
    fn rear_exchange_conserves_momentum_and_dissipates_energy() {
        for (a, b, ma, mb) in [
            (30.0, 20.0, 250.0, 300.0),
            (20.0, 20.0, 280.0, 280.0),
            (60.0, 5.0, 250.0, 270.0),
        ] {
            let v = shared_normal_speed(a, b, ma, mb);
            assert!(((ma + mb) * v - (ma * a + mb * b)).abs() < 0.002);
            assert!((ma + mb) * v * v <= ma * a * a + mb * b * b + 0.002);
            assert!((b..=a).contains(&v));
        }
        assert!((REAR_KNOCKOFF_MPS * 3.6 - 60.0).abs() < 1e-4);
    }
}

#[cfg(test)]
mod measured_vehicle_tests {
    use super::*;
    #[test]
    fn world_velocity_closing_and_approach_are_distinct() {
        for (other, normal, expected, closing_kmh) in [
            (
                [0., 0., 60. / 3.6],
                [0., 0., 1.],
                VehicleApproach::Rear,
                40.,
            ),
            (
                [0., 0., -60. / 3.6],
                [0., 0., 1.],
                VehicleApproach::Oncoming,
                160.,
            ),
            ([0.; 3], [0., 0., 1.], VehicleApproach::Stopped, 100.),
            ([-10., 0., 0.], [1., 0., 0.], VehicleApproach::Side, 36.),
            ([0.; 3], [1., 0., 0.], VehicleApproach::Grazing, 0.),
        ] {
            let (kind, closing) = vehicle_approach([0., 0., 100. / 3.6], other, normal);
            assert_eq!(kind, expected);
            assert!((closing * 3.6 - closing_kmh).abs() < 0.001);
        }
    }
    #[test]
    fn parallel_side_door_contact_is_side_even_with_aligned_world_velocities() {
        let (kind, closing) = vehicle_approach([5., 0., 30.], [0., 0., 30.], [1., 0., 0.]);
        assert_eq!(kind, VehicleApproach::Side);
        assert_eq!(closing, 5.);
    }
    #[test]
    fn loss_of_balance_contact_gate_rejects_rest_and_invalid_samples() {
        for closing in [0., 0.99, -2., f32::NAN, f32::INFINITY] {
            assert!(!interrupts_stagger(closing));
        }
        assert!(interrupts_stagger(1.));
        assert!(!vehicle_wipeout(1.));
        assert!(!wipeout(Class::Tall, 1.));
    }
}

#[cfg(test)]
mod polish_tests {
    use super::*;
    #[test]
    fn downed_hop_doubles_height_with_a_bounded_vertical_response() {
        for speed in [3.0, 8.0, 20.0, 60.0] {
            let upright = ride_over_velocity(speed).unwrap();
            let downed = downed_ride_over_velocity(speed).unwrap();
            assert!((downed.powi(2) / upright.powi(2) - 2.).abs() < 1e-5);
        }
        assert!(downed_ride_over_velocity(2.9).is_none());
    }
}

/// Classify an actual upright-bike contact using signed height and relative descent.
/// The return value identifies whether the second rider is the descending upper one.
pub fn rider_landing(height: f32, first_vertical: f32, second_vertical: f32) -> Option<bool> {
    let second_higher = height > 0.;
    let (upper, lower) = if second_higher {
        (second_vertical, first_vertical)
    } else {
        (first_vertical, second_vertical)
    };
    (height.abs() >= 0.42 && upper < -0.8 && upper - lower <= -1.3).then_some(second_higher)
}

#[cfg(test)]
mod rider_landing_tests {
    use super::rider_landing;
    #[test]
    fn upper_descending_contact_is_distinct_from_side_and_rising_contact() {
        assert_eq!(rider_landing(0.56, 0., -3.), Some(true));
        assert_eq!(rider_landing(-0.9, -3., 0.), Some(false));
        assert_eq!(rider_landing(0.25, 0., -3.), None);
        assert_eq!(rider_landing(0.9, 0., 3.), None);
        assert_eq!(rider_landing(0.9, 3., 0.), None);
    }
}

/// Propose a nonnegative support-gap estimate ONLY after independent actual
/// whole-body clearance AND qualified current Ground support were observed.
/// A finite negative query-root offset is not physical penetration depth.
/// Clamping it proposes a height; this NEVER certifies a safe destination or
/// motion. The adapter must still perform unchanged actual pose/path checks.
pub fn assisted_existing_clearance(
    root: f32,
    support: f64,
    actual_body_clear: bool,
    current_ground_qualified: bool,
) -> Option<f64> {
    let estimate = f64::from(root) - support;
    (actual_body_clear
        && current_ground_qualified
        && root.is_finite()
        && support.is_finite()
        && estimate.is_finite())
    .then(|| estimate.max(0.))
}
/// Existing local +0.7/1.2 envelope and unchanged0.35 climb, measured from
/// actual physical support. Outward rounding is at most one representable step.
pub const ASSISTED_LOCAL_MAX_RISE: f32 = 0.35;

pub fn assisted_local_supported_height(root: f32, gap: f64, support: f64) -> Option<f32> {
    let desired = support + gap;
    if !root.is_finite() || !gap.is_finite() || gap < 0. || !desired.is_finite() {
        return None;
    }
    let mut height = desired as f32;
    if f64::from(height) < desired {
        height = height.next_up();
    }
    let rise = f64::from(height) - f64::from(root);
    (height.is_finite()
        && rise <= f64::from(ASSISTED_LOCAL_MAX_RISE)
        && rise >= f64::from(0.7f32) - f64::from(1.2f32))
    .then_some(height)
}

#[cfg(test)]
mod surf03_checked_reference_tests {
    use super::*;
    #[test]
    fn actual_clear_and_qualified_reference_proposes_but_does_not_certify() {
        let root = 104.19828796386719f32;
        let support = 104.19829976558685f64;
        assert_eq!(
            assisted_existing_clearance(root, support, true, true),
            Some(0.)
        );
        assert_eq!(
            assisted_existing_clearance(root, support, false, true),
            None
        );
        assert_eq!(
            assisted_existing_clearance(root, support, true, false),
            None
        );
        let positive =
            assisted_existing_clearance(104.19841766357422, 104.1984035372734, true, true).unwrap();
        assert_eq!(positive, 0.000014126300811767578);
    }
    #[test]
    fn invalid_and_unverified_reference_never_generates_a_height_estimate() {
        for root in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(assisted_existing_clearance(root, 0., true, true), None);
        }
        for support in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(assisted_existing_clearance(0., support, true, true), None);
        }
        assert_eq!(assisted_existing_clearance(1., 0., false, false), None);
    }
    #[test]
    fn signed_reference_proposal_retains_exact_local_step_bounds() {
        assert_eq!(
            assisted_local_supported_height(0., 0., f64::from(0.35f32)),
            Some(0.35)
        );
        assert_eq!(
            assisted_local_supported_height(0., 0., f64::from(0.35f32.next_up())),
            None
        );
        assert_eq!(assisted_local_supported_height(0., 0., -0.5), Some(-0.5));
        assert_eq!(
            assisted_local_supported_height(0., 0., f64::from((-0.5f32).next_down().next_down())),
            None
        );
        assert_eq!(assisted_local_supported_height(0., -1., 0.), None);
        assert_eq!(assisted_local_supported_height(0., 0., f64::NAN), None);
    }
}

/// Exact stationary request in the physical SDK frame. This never certifies
/// Ground, a body endpoint, or movement; the adapter still queries each tick.
pub fn assisted_stationary_query_request(
    current_position: [f32; 3],
    current_q: [f32; 4],
    requested_position: [f32; 3],
    requested_q: [f32; 4],
) -> bool {
    current_position
        .into_iter()
        .chain(current_q)
        .chain(requested_position)
        .chain(requested_q)
        .all(f32::is_finite)
        && current_position[0].to_bits() == requested_position[0].to_bits()
        && current_position[2].to_bits() == requested_position[2].to_bits()
        && current_q.map(f32::to_bits) == requested_q.map(f32::to_bits)
}
/// Clip an anchored ROOT-reference observation start to a subset of the original
/// current-root window. All rounding is downward in range, never a metric skin.
pub fn assisted_anchored_query_range(current: f32, origin: f32, shift_y: f32) -> Option<f32> {
    if !current.is_finite() || !origin.is_finite() || !shift_y.is_finite() {
        return None;
    }
    let fresh = current + 0.7f32;
    let shifted_anchor = origin - shift_y;
    let shifted_fresh = fresh - shift_y;
    if !fresh.is_finite() || origin > fresh || shifted_anchor > shifted_fresh {
        return None;
    }
    let bound = f64::from(1.2f32)
        .min(f64::from(origin) - (f64::from(current) - 0.5))
        .min(f64::from(origin) - (f64::from(fresh) - f64::from(1.2f32)))
        .min(f64::from(shifted_anchor) - (f64::from(shifted_fresh) - f64::from(1.2f32)));
    if !bound.is_finite() || bound <= 0. {
        return None;
    }
    let mut maximum = bound as f32;
    if f64::from(maximum) > bound {
        maximum = maximum.next_down();
    }
    (maximum.is_finite() && maximum > 0. && maximum <= 1.2 && f64::from(maximum) <= bound)
        .then_some(maximum)
}
#[cfg(test)]
mod surf07_origin_tests {
    use super::*;
    #[test]
    fn moving_or_one_bit_changed_request_cannot_be_stationary() {
        let p = [-378.88965, 104.23866, 9413.563];
        let q = [0., 0., 0., 1.];
        assert!(assisted_stationary_query_request(p, q, p, q));
        let mut moved = p;
        moved[0] = moved[0].next_up();
        assert!(!assisted_stationary_query_request(p, q, moved, q));
        let mut rotated = q;
        rotated[1] = f32::from_bits(1);
        assert!(!assisted_stationary_query_request(p, q, p, rotated));
        assert!(!assisted_stationary_query_request(
            p,
            q,
            [f32::NAN, 0., 0.],
            q
        ));
    }
    #[test]
    fn range_is_a_subset_of_reference_and_actual_shifted_windows() {
        for current in [-1000., -1., 0., 1., 104.23866271972656, 10000.] {
            let origin = current + 0.65;
            if let Some(m) = assisted_anchored_query_range(current, origin, 0.040000021) {
                let fresh = current + 0.7f32;
                assert!(m <= 1.2);
                assert!(f64::from(origin) - f64::from(m) >= f64::from(current) - 0.5);
                assert!(f64::from(origin) - f64::from(m) >= f64::from(fresh) - f64::from(1.2f32));
                assert!(
                    f64::from(origin - 0.040000021) - f64::from(m)
                        >= f64::from(fresh - 0.040000021) - f64::from(1.2f32)
                );
            }
            assert_eq!(
                assisted_anchored_query_range(current, (current + 0.7f32).next_up(), 0.),
                None
            );
        }
        assert_eq!(assisted_anchored_query_range(f32::NAN, 0., 0.), None);
        assert_eq!(assisted_anchored_query_range(100., 90., 0.), None);
    }
}
