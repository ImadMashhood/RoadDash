//! Independent numerical comparison helpers, never default handling/physics.
//! Reference facts/provenance: docs/research/ORIGINAL_CRASH_CALCULATIONS.md and
//! docs/testing/epic01-completion/REFERENCE_CALIBRATION.md. No reference source,
//! retail tables, native binary bytes or SI tuning are embedded here.
pub mod drive;

use crate::original_crash::{self, ContactClass, Entry, Motion};
use serde::Serialize;

pub const SPEC_WORDS: usize = 89;
#[derive(Clone, Debug)]
pub struct BikeSpec {
    words: [i32; SPEC_WORDS],
}
impl BikeSpec {
    pub fn from_words(words: [i32; SPEC_WORDS]) -> Self {
        Self { words }
    }
    /// Native object initializer copies words7..82 into0x1c4..0x2f3.
    /// This accessor names a verified file/object layout, not a game-state ABI.
    pub fn copied_field(&self, object_offset: usize) -> Option<i32> {
        let offset = object_offset.checked_sub(0x1c4)?;
        (offset % 4 == 0 && offset / 4 < 76).then(|| self.words[7 + offset / 4])
    }
    pub fn native_mass(&self) -> i32 {
        self.words[6]
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CalibratedSpec {
    pub native_mass: i32,
    pub effective_weight: i32,
    pub throttle_force: i32,
    pub brake_force: i32,
    pub drive_target: i32,
    pub brake_target: i32,
    pub drive_rise: i32,
    pub drive_return: i32,
    pub brake_rise: i32,
    pub brake_return: i32,
    pub steer_rise: i32,
    pub steer_return: i32,
    pub steer_rise_ticks: i32,
    pub steer_return_ticks: i32,
}
/// Native integer spec-to-rider calibration. All products/additions wrap to
///32bits, divisions truncate toward zero. Invalid divisors returnNone: the
/// actual x86 path faults there; a guessed synthetic zero is not retail parity.
/// Inputs/outputs are original channels, never kilograms/newtons/metres.
pub fn calibrate(spec: &BikeSpec, rider_value: i32) -> Option<CalibratedSpec> {
    let field = |offset| spec.copied_field(offset);
    let mass = spec.native_mass();
    let reference_weight = mass.wrapping_add(75);
    let effective_weight = reference_weight.wrapping_add(rider_value.wrapping_sub(75) / 8);
    let steering_weight = mass.wrapping_add(rider_value / 4);
    let force = |coefficient: i32| coefficient.wrapping_mul(reference_weight).wrapping_mul(256);
    let throttle_force = force(field(0x250)?);
    let brake_force = force(field(0x26c)?);
    let drive_target = throttle_force.checked_div(effective_weight)?;
    let brake_target = brake_force.checked_div(effective_weight)?;
    let ramp = |target: i32, parameter: i32| target.checked_div(parameter.min(15));
    let steer = |parameter: i32| {
        parameter
            .wrapping_mul(reference_weight)
            .checked_div(steering_weight)
    };
    let steer_rise = steer(field(0x2a0)?)?;
    let steer_return = steer(field(0x2a4)?)?;
    Some(CalibratedSpec {
        native_mass: mass,
        effective_weight,
        throttle_force,
        brake_force,
        drive_target,
        brake_target,
        drive_rise: ramp(drive_target, field(0x254)?)?,
        drive_return: ramp(drive_target, field(0x258)?)?,
        brake_rise: ramp(brake_target, field(0x270)?)?,
        brake_return: ramp(brake_target, field(0x274)?)?,
        steer_rise,
        steer_return,
        steer_rise_ticks: 0x2e00_i32.checked_div(steer_rise)?,
        steer_return_ticks: 0x2e00_i32.checked_div(steer_return)?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GeometryRoute {
    LowRideOver,
    Contact(ContactClass),
}
/// Caller owns native geometry/previous-position reconstruction. Strictly
/// contained bounds are explicit, avoiding guessed native width-to-SI scales.
pub fn strictly_contains(outer: [i32; 2], inner: [i32; 2]) -> bool {
    outer[0] <= outer[1] && inner[0] <= inner[1] && outer[0] < inner[0] && inner[1] < outer[1]
}
pub fn geometry_route(other_height: i32, contained: bool, car: bool) -> Option<GeometryRoute> {
    if other_height < 0 {
        return None;
    }
    Some(if other_height < 8192 {
        GeometryRoute::LowRideOver
    } else if !contained {
        GeometryRoute::Contact(ContactClass::Glance)
    } else if !car && other_height < 10240 {
        GeometryRoute::Contact(ContactClass::Bike)
    } else {
        GeometryRoute::Contact(ContactClass::Tall)
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CrashCaller {
    ConditionKnockout,
    UnarmedKnockout,
    SpeedGap,
    Wall,
    Traction,
}
impl CrashCaller {
    pub fn entry(self) -> Entry {
        match self {
            Self::ConditionKnockout => Entry::Damage,
            Self::UnarmedKnockout => Entry::Punch,
            Self::SpeedGap => Entry::SpeedGap,
            Self::Wall => Entry::Wall,
            Self::Traction => Entry::Traction,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PairDeltas {
    pub first: Motion,
    pub second: Motion,
}
/// One ordered native separation, with an exactly reciprocal stored delta.
/// This is the pre-elasticity separation stage, NOT a complete traffic contact
/// tail or a Newtonian impulse. Never recompute a second mass-weighted delta.
pub fn ordered_pair(
    first: Motion,
    second: Motion,
    masses: [i32; 2],
    selected_axes: [bool; 3],
    second_static: bool,
) -> Option<PairDeltas> {
    let a = [first.forward, first.lateral, first.vertical];
    let b = [second.forward, second.lateral, second.vertical];
    let mut d = [0; 3];
    for i in 0..3 {
        // Validate the masses even when no axis is selected.
        let delta =
            original_crash::separation_delta(a[i], b[i], masses[0], masses[1], second_static)?;
        if selected_axes[i] {
            d[i] = delta;
        }
    }
    let first = Motion {
        forward: d[0],
        lateral: d[1],
        vertical: d[2],
    };
    Some(PairDeltas {
        first,
        second: first.opposite(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn synthetic() -> BikeSpec {
        let mut words = [0; SPEC_WORDS];
        words[6] = 100;
        for (offset, value) in [
            (0x250, 2),
            (0x26c, -3),
            (0x254, 3),
            (0x258, 5),
            (0x270, 4),
            (0x274, 6),
            (0x2a0, 32),
            (0x2a4, 16),
        ] {
            words[7 + (offset - 0x1c4) / 4] = value;
        }
        BikeSpec::from_words(words)
    }
    #[test]
    fn independent_synthetic_spec_has_exact_signed_integer_calibration() {
        let c = calibrate(&synthetic(), 75).unwrap();
        assert_eq!((c.native_mass, c.effective_weight), (100, 175));
        assert_eq!((c.throttle_force, c.brake_force), (89600, -134400));
        assert_eq!((c.drive_target, c.brake_target), (512, -768));
        assert_eq!(
            (c.drive_rise, c.drive_return, c.brake_rise, c.brake_return),
            (170, 102, -192, -128)
        );
        assert_eq!(
            (
                c.steer_rise,
                c.steer_return,
                c.steer_rise_ticks,
                c.steer_return_ticks
            ),
            (47, 23, 250, 512)
        );
        let lighter = calibrate(&synthetic(), 50).unwrap();
        assert_eq!(lighter.effective_weight, 172); // -25/8 truncates, not floor.
        assert!(synthetic().copied_field(0x1c5).is_none());
        assert!(synthetic().copied_field(0x2f4).is_none());
        assert!(calibrate(&BikeSpec::from_words([0; 89]), 75).is_none());
    }
    #[test]
    fn native_geometry_boundaries_and_entry_callers_remain_distinct() {
        assert_eq!(
            geometry_route(8191, true, true),
            Some(GeometryRoute::LowRideOver)
        );
        assert_eq!(
            geometry_route(8192, false, true),
            Some(GeometryRoute::Contact(ContactClass::Glance))
        );
        assert_eq!(
            geometry_route(10239, true, false),
            Some(GeometryRoute::Contact(ContactClass::Bike))
        );
        assert_eq!(
            geometry_route(10240, true, false),
            Some(GeometryRoute::Contact(ContactClass::Tall))
        );
        assert_eq!(
            geometry_route(8192, true, true),
            Some(GeometryRoute::Contact(ContactClass::Tall))
        );
        assert!(!strictly_contains([-10, 10], [-10, 9]));
        assert!(strictly_contains([-10, 10], [-9, 9]));
        assert_eq!(geometry_route(-1, true, false), None);
        assert_eq!(
            CrashCaller::UnarmedKnockout
                .entry()
                .apply(Motion::default())
                .0
                .forward,
            -80
        );
        assert_eq!(
            CrashCaller::Wall
                .entry()
                .apply(Motion::default())
                .0
                .vertical,
            80
        );
        assert_eq!(
            CrashCaller::Traction.entry().apply(Motion::default()),
            (Motion::default(), Motion::default())
        );
    }
    #[test]
    fn reciprocal_pair_preserves_order_quantization_and_axis_selection() {
        let a = Motion {
            forward: 12000,
            lateral: 20,
            vertical: -20,
        };
        let b = Motion {
            forward: 4000,
            lateral: -10,
            vertical: 10,
        };
        let d = ordered_pair(a, b, [256, 1800], [true, false, false], false).unwrap();
        assert_eq!(d.first.forward, -14007);
        assert_eq!(d.second, d.first.opposite());
        assert_eq!((d.first.lateral, d.first.vertical), (0, 0));
        let reversed = ordered_pair(b, a, [1800, 256], [true, false, false], false).unwrap();
        assert_eq!(reversed.first.forward, 1992);
        assert_ne!(d.first.forward, reversed.second.forward);
        let static_pair = ordered_pair(a, b, [256, 1800], [true, false, false], true).unwrap();
        assert_eq!(static_pair.first.forward, -8000);
        assert!(ordered_pair(a, b, [0, 1800], [false; 3], false).is_none());
    }
}
