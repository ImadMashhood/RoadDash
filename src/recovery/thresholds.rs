//! Validated runtime contact thresholds and bounded pre-impact observations.
use super::*;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct LandingObservation {
    pub tick: u64,
    pub racer: usize,
    pub support: u64,
    pub incoming: [f32; 3],
    pub support_velocity: [f32; 3],
    pub support_normal: [f32; 3],
    pub normal_closing_mps: f32,
    pub downward_relative_mps: f32,
    pub physical_or_ballistic: bool,
    pub crash: bool,
}
#[derive(Resource)]
pub struct CrashThresholds {
    pub policy: rr_core::crash_thresholds::Policy,
    observations: VecDeque<LandingObservation>,
}
impl Default for CrashThresholds {
    fn default() -> Self {
        let config = std::env::var_os("ROADDASH_CRASH_THRESHOLDS")
            .and_then(|path| {
                match std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|json| rr_content::crash_thresholds::Config::from_json(&json))
                {
                    Ok(config) => Some(config),
                    Err(error) => {
                        warn!(
                            "Crash thresholds {:?}: {error}; using validated defaults",
                            path
                        );
                        None
                    }
                }
            })
            .unwrap_or_else(rr_content::crash_thresholds::Config::builtin);
        Self {
            policy: config.policy(),
            observations: VecDeque::with_capacity(128),
        }
    }
}
impl CrashThresholds {
    pub fn observations(&self) -> impl Iterator<Item = &LandingObservation> {
        self.observations.iter()
    }
    pub(super) fn record(&mut self, observation: LandingObservation) {
        if self.observations.len() == 128 {
            self.observations.pop_front();
        }
        if std::env::var_os("ROADDASH_TRACE_CONTACTS").is_some() {
            eprintln!("landing-contact {observation:?}");
        }
        self.observations.push_back(observation);
    }
}

/// Require backend-authenticated upward solver contact. A swept wall, ordinary
/// wheel-support ray or inferred model bounds cannot authorize a landing crash.
pub(super) fn support_contact(
    context: &RapierContext<'_>,
    bike: Entity,
    support: Entity,
    incoming: Vec3,
    support_velocity: Vec3,
    policy: rr_core::crash_thresholds::Policy,
) -> Option<(Vec3, f32)> {
    let pair = context.contact_pair(bike, support)?;
    if !pair.has_any_active_contact() {
        return None;
    }
    pair.manifolds()
        .filter(|m| m.num_solver_contacts() > 0)
        .filter_map(|m| {
            let up = m.normal()
                * if pair.collider1() == Some(bike) {
                    -1.
                } else {
                    1.
                };
            policy
                .landing_closing(
                    incoming.to_array(),
                    support_velocity.to_array(),
                    up.to_array(),
                    true,
                )
                .map(|closing| (up, closing))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests;
