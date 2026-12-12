//! Opt-in passive first-failed-standing observation; no policy/physical writes.
use super::*;
use crate::biomechanics::{Brain, Muscle, PhysicalRig, Segment, velocity};
use bevy::ecs::system::SystemParam;
use serde_json::{Value, json};
use std::sync::OnceLock;

const MAX_OWNERS: usize = 64;
const MAX_PARTS: usize = 32;
fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(terminal_snapshot::enabled)
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    owner: Entity,
    torso: Option<Entity>,
    wreck: Option<Entity>,
}
#[derive(Clone, Copy)]
struct Entry {
    key: Key,
    captured: bool,
    excluded_logged: bool,
}
struct Seen {
    entries: [Option<Entry>; MAX_OWNERS],
    overflow_logged: bool,
}
impl Default for Seen {
    fn default() -> Self {
        Self {
            entries: [None; MAX_OWNERS],
            overflow_logged: false,
        }
    }
}
impl Seen {
    fn slot(&mut self, key: Key) -> Option<&mut Entry> {
        let index = self
            .entries
            .iter()
            .position(|e| e.is_some_and(|e| e.key.owner == key.owner))
            .or_else(|| self.entries.iter().position(Option::is_none))?;
        if self.entries[index].is_none_or(|e| e.key != key) {
            self.entries[index] = Some(Entry {
                key,
                captured: false,
                excluded_logged: false,
            });
        }
        self.entries[index].as_mut()
    }
}
#[derive(SystemParam)]
/// Read-only capture inputs; diagnostics cache is Local, never an ECS resource.
pub struct Capture<'w, 's> {
    rigs: Query<'w, 's, &'static PhysicalRig>,
    parts: Query<
        'w,
        's,
        (
            &'static Segment,
            Option<&'static Muscle>,
            Option<&'static ImpulseJoint>,
        ),
    >,
    brains: Query<'w, 's, (&'static Brain, &'static velocity::Pilot)>,
    tuning: Option<Res<'w, velocity::Tuning>>,
    settings: Option<Res<'w, crate::biomechanics::Settings>>,
    seen: Local<'s, Seen>,
}
fn id(e: Entity) -> Value {
    json!({"entity":format!("{e:?}"),"bits":e.to_bits()})
}
fn pose(p: &bevy_rapier3d::rapier::math::Pose) -> Value {
    json!({"translation":p.translation.to_array(),"rotation_xyzw":p.rotation.to_array(),"finite":p.translation.is_finite()&&p.rotation.is_finite()})
}
fn backend_joint(context: &RapierContext<'_>, entity: Entity) -> Value {
    let Some(handle) = context.joints.entity2impulse_joint().get(&entity) else {
        return json!({"missing":true});
    };
    let Some(j) = context.joints.impulse_joints.get(*handle) else {
        return json!({"handle":format!("{handle:?}"),"missing":true});
    };
    let d = &j.data;
    let limits: Vec<_> = d
        .limits
        .iter()
        .map(|l| json!({"min":l.min,"max":l.max,"impulse":l.impulse}))
        .collect();
    let motors:Vec<_>=d.motors.iter().map(|m|json!({"target_velocity":m.target_vel,"target_position":m.target_pos,"stiffness":m.stiffness,"damping":m.damping,"max_force":m.max_force,"impulse":m.impulse,"model":format!("{:?}",m.model)})).collect();
    json!({"handle":format!("{handle:?}"),"body1":{"handle":format!("{:?}",j.body1()),"entity":context.rigidbody_set.rigid_body_entity(j.body1()).map(id)},
        "body2":{"handle":format!("{:?}",j.body2()),"entity":context.rigidbody_set.rigid_body_entity(j.body2()).map(id)},
        "local_frame1":pose(&d.local_frame1),"local_frame2":pose(&d.local_frame2),
        "locked_axes":d.locked_axes.bits(),"limit_axes":d.limit_axes.bits(),"motor_axes":d.motor_axes.bits(),"coupled_axes":d.coupled_axes.bits(),
        "coordinate_chart":format!("{:?}",d.angular_coordinate_chart),"limits":limits,"motors":motors,
        "softness_debug":format!("{:?}",d.softness),"contacts_enabled":d.contacts_enabled,"enabled":format!("{:?}",d.enabled),
        "joint_impulses":(0..6).map(|i|j.impulses[i]).collect::<Vec<_>>()})
}
pub(super) struct Inputs {
    pub(super) clock: terminal_snapshot::Observation,
    pub(super) foot: Vec2,
    pub(super) rider_id: usize,
    pub(super) fixed_delta: f32,
}
impl Capture<'_, '_> {
    pub(super) fn observe(
        &mut self,
        context: Option<&RapierContext<'_>>,
        owner: Entity,
        recovery: &Recovery,
        owned: &Query<&OwnedBody>,
        inputs: Inputs,
    ) {
        let Inputs {
            clock: observation,
            foot,
            rider_id,
            fixed_delta,
        } = inputs;
        if !enabled() {
            return;
        }
        let key = Key {
            owner,
            torso: recovery.torso,
            wreck: recovery.wreck,
        };
        let Some(entry) = self.seen.slot(key) else {
            if !self.seen.overflow_logged {
                self.seen.overflow_logged = true;
                eprintln!(
                    "RECOVERY_FIRST_FAILURE_STATE {}",
                    json!({"event":"owner_capacity","capacity":MAX_OWNERS,"complete":false})
                );
            }
            return;
        };
        if entry.captured {
            return;
        }
        let brain = recovery.torso.and_then(|root| self.brains.get(root).ok());
        let configuration = self.tuning.as_ref().map(|t| &t.0);
        let rig = self.rigs.get(owner).ok();
        let inputs_available = context.is_some() && rig.is_some() && self.settings.is_some();
        let live = brain.zip(configuration).is_some_and(|((_, p), c)| {
            let life = c.policy.brace_seconds
                + f32::from(c.policy.max_attempts)
                    * (c.policy.attempt_seconds + c.policy.retry_seconds)
                + 1.;
            p.state.age.is_finite()
                && p.state.work.is_finite()
                && p.state.age < life
                && p.state.work < c.policy.max_work_j
        });
        if !live || !inputs_available {
            if !entry.excluded_logged {
                entry.excluded_logged = true;
                eprintln!(
                    "RECOVERY_FIRST_FAILURE_STATE {}",
                    json!({"event":"failed_attempt_not_live","owner":id(owner),"torso":recovery.torso.map(id),"wreck":recovery.wreck.map(id),"fixed_tick":observation.fixed_tick,"fixed_elapsed_s":observation.fixed_elapsed,"race_elapsed_s":observation.race_elapsed,"reason":"missing authentic inputs or existing age/work lifecycle exhausted; no ledger reset","live_budget":live,"backend_context_present":context.is_some(),"physical_rig_present":rig.is_some(),"settings_present":self.settings.is_some(),"pilot_debug":brain.map(|(_,p)|format!("{:?}",p.state))})
                );
            }
            return;
        }
        entry.captured = true;
        let (brain, pilot) = brain.expect("live checked exact current Brain/Pilot");
        let c = configuration.expect("live checked authentic tuning");
        let life = c.policy.brace_seconds
            + f32::from(c.policy.max_attempts)
                * (c.policy.attempt_seconds + c.policy.retry_seconds)
            + 1.;
        let mapping: Vec<_> = rig
            .map(|r| {
                r.0.iter()
                    .copied()
                    .enumerate()
                    .map(|(part, e)| json!({"part":part,"entity":id(e)}))
                    .collect()
            })
            .unwrap_or_default();
        eprintln!(
            "RECOVERY_FIRST_FAILURE_STATE {}",
            json!({"event":"first_live_failed_standing","schema":1,
            "owner":id(owner),"torso":recovery.torso.map(id),"wreck":recovery.wreck.map(id),"fixed_tick":observation.fixed_tick,
            "fixed_clock_source":"optional SimulationClock; null is unknown, not reconstructed","fixed_elapsed_s":observation.fixed_elapsed,"race_elapsed_s":observation.race_elapsed,
            "recovery_elapsed_s":recovery.elapsed,"fixed_delta_s":fixed_delta,"observation_phase":"recover Gameplay Falling: place=None before watch.failed; BEFORE current muscles/velocity update; backend/ledger are latest completed fixed physics/drive, not current-tick postphysics",
            "muscle_relevant_current_controls":{"rider_id":rider_id,"foot":foot.to_array()},
            "crash_key":"full owner/torso/wreck Entity generations; re-emitted only for a new key","physical_rig":mapping,
            "physical_rig_mapping_consistent":rig.is_some_and(|r|r.0.iter().enumerate().all(|(part,e)|owned.get(*e).is_ok_and(|b|b.owner==owner&&b.kind==BodyKind::Ragdoll)&&self.parts.get(*e).is_ok_and(|(s,_,_)|s.part==part))),
            "brain":{"control_debug":format!("{:?}",brain.control),"targets":brain.targets.map(|q|q.to_array()),"targets_finite":brain.targets.iter().all(|q|q.is_finite()),"supported":brain.supported,"roll_assisted":brain.roll_assisted,"frontal_release":brain.frontal_release},
            "pilot":{"state_debug":format!("{:?}",pilot.state),"phase":format!("{:?}",pilot.state.phase),"age_s":pilot.state.age,"work_j":pilot.state.work,"attempts":pilot.state.attempts,"direction":pilot.state.direction,
                "live_window_definition":"positive original lifetime/work only; actual Rest/attempt/cooldown state is captured and may forbid activity, never granted or reset","lifecycle_limit_s":life,"remaining_lifecycle_s":life-pilot.state.age,"remaining_work_j":c.policy.max_work_j-pilot.state.work,"supported":pilot.supported,"supine":pilot.supine,"guide_blocked":pilot.guide_blocked,
                "impulses":pilot.impulses,"guide_impulses":pilot.guide_impulses,
                "private_history":"state_debug includes actual elapsed/best/cooldown/progress/quiet; not inferred or reset"},
            "policy":{"brace_seconds":c.policy.brace_seconds,"roll_max_speed":c.policy.roll_max_speed,"roll_max_spin":c.policy.roll_max_spin,"attempt_seconds":c.policy.attempt_seconds,"retry_seconds":c.policy.retry_seconds,"max_attempts":c.policy.max_attempts,"max_work_j":c.policy.max_work_j,"power_w":c.policy.power_w},
            "drive":{"frequency":c.frequency,"damping":c.damping,"max_torque":c.max_torque,"max_rate":c.max_rate,"max_delta_rate":c.max_delta_rate,"support_normal_y":c.support_normal_y,"guide_torque":c.guide_torque,"guide_rate":c.guide_rate},
            "standup_watch_debug":format!("{:?}",recovery.standup_watch),
            "limits":{"parts":MAX_PARTS,"owner_slots":MAX_OWNERS,"joints_per_part":1},
            "continuation_limits":["No private island/solver graph/integrator caches or full engine serialization; public joint/limit/motor impulses retained below","Contact warmstarts, message-reader cursors and previous fixed-step controls are not reconstructable from this snapshot","A restarted equal-state experiment must disclose fresh solver/contact caches; no exact native continuation claim","Last-rejected placement buffer is older/untimestamped; first-failure observation is labelled separately"]})
        );
        if let Some(settings) = &self.settings {
            let a = &settings.config.activation;
            let joints:Vec<_>=settings.config.joints.iter().take(MAX_PARTS).map(|j|json!({"name":j.name,"limits":j.limits,"rest":j.rest,"brace":j.brace,"hinge":j.hinge,"passive_k":j.passive_k,"passive_d":j.passive_d,"active_k":j.active_k,"active_d":j.active_d,"passive_torque":j.passive_torque,"active_torque":j.active_torque})).collect();
            eprintln!(
                "RECOVERY_FIRST_FAILURE_STATE {}",
                json!({"event":"authored_settings","owner":id(owner),"enabled":settings.enabled,"masses":settings.config.masses,"substeps":settings.config.physics_substeps,"extra_solver_iterations":settings.config.extra_solver_iterations,"linear_damping":settings.config.linear_damping,"angular_damping":settings.config.angular_damping,"joints":joints,"joints_total":settings.config.joints.len(),"joints_truncated":settings.config.joints.len().saturating_sub(MAX_PARTS),
                "activation":{"riding":a.riding,"bracing":a.bracing,"ejection":a.ejection,"tumbling":a.tumbling,"impact_seconds":a.impact_seconds,"ejection_seconds":a.ejection_seconds,"tumbling_fade_seconds":a.tumbling_fade_seconds,"settle_seconds":a.settle_seconds,"resting_linear":a.resting_linear,"resting_angular":a.resting_angular}})
            );
        }
        if let Some(context) = context {
            let requested: std::collections::BTreeSet<_> = recovery
                .parts
                .iter()
                .copied()
                .chain(rig.into_iter().flat_map(|r| r.0))
                .collect();
            eprintln!(
                "RECOVERY_FIRST_FAILURE_STATE {}",
                json!({"event":"integration_parameters","owner":id(owner),"actual_debug":format!("{:?}",context.simulation.integration_parameters)})
            );
            for entity in requested.iter().take(MAX_PARTS) {
                let direct_owned = owned.get(*entity).ok();
                let state = self.parts.get(*entity).ok();
                let body = context
                    .rigidbody_set
                    .entity2body()
                    .get(entity)
                    .and_then(|h| context.rigidbody_set.bodies.get(*h));
                eprintln!(
                    "RECOVERY_FIRST_FAILURE_STATE {}",
                    json!({"event":"part_controller_joint","owner":id(owner),"entity":id(*entity),"ownership_valid":direct_owned.is_some_and(|b|b.owner==owner&&b.kind==BodyKind::Ragdoll),
                    "part":state.map(|(s,_,_)|s.part),"muscle":state.and_then(|(_,m,_)|m).map(|m|json!({"activation":m.activation,"target_xyzw":m.target.to_array(),"finite":m.activation.is_finite()&&m.target.is_finite()})),
                    "ecs_joint_parent":state.and_then(|(_,_,j)|j).map(|j|id(j.parent)),"ecs_joint_data_debug":state.and_then(|(_,_,j)|j).map(|j|format!("{:?}",j.data)),
                    "backend_joint":backend_joint(context,*entity),
                    "backend_body":body.map(|b|json!({"pose":pose(b.position()),"next_pose":pose(b.next_position()),"linear_velocity":b.linvel().to_array(),"angular_velocity":b.angvel().to_array(),"mass":b.mass(),"mass_properties_debug":format!("{:?}",b.mass_properties()),"sleeping":b.is_sleeping(),"linear_damping":b.linear_damping(),"angular_damping":b.angular_damping(),"additional_solver_iterations":b.additional_solver_iterations(),"hard_ccd_enabled":b.is_ccd_enabled(),"soft_ccd_prediction":b.soft_ccd_prediction(),"compatibility":format!("{:?}",b.ccd_compatibility())}))})
                );
            }
            eprintln!(
                "RECOVERY_FIRST_FAILURE_STATE {}",
                json!({"event":"parts_end","owner":id(owner),"total":requested.len(),"emitted":requested.len().min(MAX_PARTS),"truncated":requested.len().saturating_sub(MAX_PARTS)})
            );
        }
        terminal_snapshot::emit_first_failure(context, owner, recovery, owned, observation);
    }
}
