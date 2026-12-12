//! Authored thresholds separate combat balance from condition and physical rig
//! settings. Ordinary three-direct-hit admission is a compatibility invariant.
use serde::Deserialize;
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub ordinary_direct_hits: u8,
    pub police_direct_hits: u8,
    pub bad_landing_enabled: bool,
    pub bad_landing_closing_mps: f32,
    pub support_normal_y: f32,
}
impl Config {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let c: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if c.version != 1
            || c.ordinary_direct_hits != 3
            || !(1..=3).contains(&c.police_direct_hits)
            || !c.bad_landing_closing_mps.is_finite()
            || !(50. / 3.6..=100. / 3.6).contains(&c.bad_landing_closing_mps)
            || !c.support_normal_y.is_finite()
            || !(std::f32::consts::FRAC_1_SQRT_2..=1.).contains(&c.support_normal_y)
        {
            return Err("invalid crash threshold policy / ordinary three-hit invariant".into());
        }
        Ok(c)
    }
    pub fn policy(&self) -> rr_core::crash_thresholds::Policy {
        rr_core::crash_thresholds::Policy {
            police_direct_hits: self.police_direct_hits,
            bad_landing_enabled: self.bad_landing_enabled,
            bad_landing_closing_mps: self.bad_landing_closing_mps,
            support_normal_y: self.support_normal_y,
        }
    }
    pub fn builtin() -> Self {
        Self::from_json(include_str!("../../../content/crash_thresholds.json"))
            .expect("validated crash thresholds")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn production_thresholds_preserve_accepted_limits_and_reject_unsafe_authoring() {
        assert_eq!(
            Config::builtin().policy(),
            rr_core::crash_thresholds::Policy::ACCEPTED
        );
        for (field, value) in [
            ("ordinary_direct_hits", 2.),
            ("police_direct_hits", 0.),
            ("police_direct_hits", 4.),
            ("bad_landing_closing_mps", 11.),
            ("support_normal_y", 0.5),
            ("version", 2.),
        ] {
            let mut json: serde_json::Value =
                serde_json::from_str(include_str!("../../../content/crash_thresholds.json"))
                    .unwrap();
            json[field] = if matches!(
                field,
                "ordinary_direct_hits" | "police_direct_hits" | "version"
            ) {
                (value as u64).into()
            } else {
                value.into()
            };
            assert!(Config::from_json(&json.to_string()).is_err(), "{field}");
        }
    }
}
