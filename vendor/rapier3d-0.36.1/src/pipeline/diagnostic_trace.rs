//! RoadDash opt-in serial diagnostics only; no solver state or settings writes.
//! Original diagnostic code under this crate's Apache-2.0 license.
use crate::dynamics::{
    ImpulseJointHandle, ImpulseJointSet, IntegrationParameters, RigidBodyHandle, RigidBodySet,
};
use crate::geometry::{ColliderSet, NarrowPhase};
use crate::math::{Pose, Real};
use core::{cell::Cell, fmt};
use std::sync::OnceLock;

const MAX_LINES: usize = 512;
const MAX_ADAPTER_SUBSTEPS: usize = 8;
const MAX_INNER_PASSES: usize = 4;
const MAX_PAIRS: usize = 4;
const MAX_MANIFOLDS: usize = 4;
const MAX_POINTS: usize = 4;
struct Config {
    enabled: bool,
    tick: u128,
    joint: ImpulseJointHandle,
}
fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let number = |key, fallback| {
            std::env::var(key)
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(fallback)
        };
        Config {
            enabled: std::env::var_os("ROADDASH_TRACE_JOINT_PHASES").is_some_and(|v| v == "1"),
            tick: u128::from(number("ROADDASH_TRACE_JOINT_TICK", 67)),
            joint: ImpulseJointHandle::from_raw_parts(
                number("ROADDASH_TRACE_JOINT_INDEX", 14),
                number("ROADDASH_TRACE_JOINT_GENERATION", 0),
            ),
        }
    })
}
#[derive(Copy, Clone)]
struct Label {
    elapsed_ns: u128,
    delta_ns: u128,
    tick: u128,
    adapter: usize,
    count: usize,
    inner: usize,
    endpoints: Option<[RigidBodyHandle; 2]>,
}
std::thread_local! {
    static CURRENT: Cell<Option<Label>> = const { Cell::new(None) };
    static BUDGET: Cell<usize> = const { Cell::new(0) };
    static TRUNCATED: Cell<bool> = const { Cell::new(false) };
}
fn log(args: fmt::Arguments<'_>) {
    BUDGET.with(|budget| {
        if budget.get() == 0 {
            if !TRUNCATED.with(|flag| flag.replace(true)) {
                std::eprintln!("RAGDOLL_JOINT_PHASE truncated=true max_lines={MAX_LINES}");
            }
        } else {
            budget.set(budget.get() - 1);
            std::eprintln!("RAGDOLL_JOINT_PHASE {args}");
        }
    });
}
/// Restores the previous diagnostic label when the adapter substep completes.
#[doc(hidden)]
pub struct AdapterGuard {
    previous: Option<Label>,
    active: bool,
}
impl Drop for AdapterGuard {
    fn drop(&mut self) {
        if self.active {
            CURRENT.with(|label| label.set(self.previous));
        }
    }
}
/// Labels an existing Fixed adapter call; disabled mode never initializes TLS.
/// The integer tick is valid only when elapsed is divisible by current Fixed delta.
#[doc(hidden)]
pub fn begin_adapter_substep(
    elapsed_ns: u128,
    delta_ns: u128,
    adapter: usize,
    count: usize,
) -> AdapterGuard {
    let c = config();
    if !c.enabled
        || delta_ns == 0
        || !elapsed_ns.is_multiple_of(delta_ns)
        || elapsed_ns / delta_ns != c.tick
        || adapter >= MAX_ADAPTER_SUBSTEPS
    {
        return AdapterGuard {
            previous: None,
            active: false,
        };
    }
    if adapter == 0 {
        BUDGET.with(|b| b.set(MAX_LINES));
        TRUNCATED.with(|v| v.set(false));
    }
    let label = Label {
        elapsed_ns,
        delta_ns,
        tick: c.tick,
        adapter,
        count,
        inner: 0,
        endpoints: None,
    };
    let previous = CURRENT.with(|current| current.replace(Some(label)));
    log(format_args!(
        "begin elapsed_ns={elapsed_ns} fixed_delta_ns={delta_ns} tick={} adapter_substep={adapter} adapter_count={count} selected_joint={:?} max_lines={MAX_LINES} max_inner_passes={MAX_INNER_PASSES}",
        c.tick, c.joint
    ));
    AdapterGuard {
        previous,
        active: true,
    }
}
fn active() -> Option<Label> {
    if !config().enabled {
        return None;
    }
    CURRENT.with(Cell::get)
}
/// Observes the selected joint at a SERIAL pipeline boundary only.
#[doc(hidden)]
pub(crate) fn phase(
    name: &str,
    inner: usize,
    params: &IntegrationParameters,
    bodies: &RigidBodySet,
    colliders: &ColliderSet,
    joints: &ImpulseJointSet,
    narrow: &NarrowPhase,
) {
    let Some(mut label) = active() else {
        return;
    };
    label.inner = inner;
    let joint = joints.get(config().joint);
    label.endpoints = joint.map(|j| [j.body1(), j.body2()]);
    CURRENT.with(|value| value.set(Some(label)));
    if inner > MAX_INNER_PASSES {
        if inner == MAX_INNER_PASSES + 1 {
            log(format_args!(
                "inner_pass_truncated=true phase={name} inner={inner}"
            ));
        }
        return;
    }
    let Some(j) = joint else {
        log(format_args!(
            "phase={name} tick={} adapter={} inner={inner} selected_joint={:?} missing=true",
            label.tick,
            label.adapter,
            config().joint
        ));
        return;
    };
    let (Some(parent), Some(child)) = (bodies.get(j.body1()), bodies.get(j.body2())) else {
        log(format_args!("phase={name} missing_body=true"));
        return;
    };
    let a = parent.pos.position * j.data.local_anchor1();
    let b = child.pos.position * j.data.local_anchor2();
    let na = parent.pos.next_position * j.data.local_anchor1();
    let nb = child.pos.next_position * j.data.local_anchor2();
    log(format_args!(
        "phase={name} elapsed_ns={} delta_ns={} tick={} adapter={}/{} inner={inner} dt={:?} joint={:?} joint_user_data={} body1={:?} body2={:?} coordinate={:?} local_anchor1={:?} local_anchor2={:?} current_anchor1={a:?} current_anchor2={b:?} current_error={:?} next_anchor1={na:?} next_anchor2={nb:?} next_error={:?} joint_impulses={:?}",
        label.elapsed_ns,
        label.delta_ns,
        label.tick,
        label.adapter,
        label.count,
        params.dt,
        config().joint,
        j.data.user_data,
        j.body1(),
        j.body2(),
        j.data.angular_coordinate_chart,
        j.data.local_anchor1(),
        j.data.local_anchor2(),
        (a - b).length(),
        (na - nb).length(),
        j.impulses
    ));
    for (handle, body) in [(j.body1(), parent), (j.body2(), child)] {
        log(format_args!(
            "phase={name} tick={} adapter={} inner={inner} body={handle:?} user_data={} current={:?} next={:?} velocity={:?} solved_motion_velocity={:?} sleeping={} ccd_enabled={} ccd_motion_active={} soft_prediction={:?}",
            label.tick,
            label.adapter,
            body.user_data,
            body.pos.position,
            body.pos.next_position,
            body.vels,
            body.ccd_vels,
            body.is_sleeping(),
            body.is_ccd_enabled(),
            body.is_ccd_active(),
            body.soft_ccd_prediction()
        ));
    }
    if name == "post_solver_pre_ccd" {
        log(format_args!(
            "phase={name} tick={} adapter={} inner={inner} integration_parameters={params:?}",
            label.tick, label.adapter
        ));
        for (handle, body) in [(j.body1(), parent), (j.body2(), child)] {
            let mut pair_count = 0usize;
            for collider in body.colliders() {
                for pair in narrow.contact_pairs_with(*collider) {
                    pair_count += 1;
                    if pair_count > MAX_PAIRS {
                        continue;
                    }
                    let first = pair.collider1 == *collider;
                    let other = if first {
                        pair.collider2
                    } else {
                        pair.collider1
                    };
                    let other_body = colliders
                        .get(other)
                        .and_then(|c| c.parent())
                        .and_then(|h| bodies.get(h));
                    log(format_args!(
                        "phase={name} body={handle:?} collider={collider:?} other={other:?} other_body_type={:?} active={} manifolds_total={} manifolds_emitted={}",
                        other_body.map(|b| b.body_type()),
                        pair.has_any_active_contact(),
                        pair.manifolds().len(),
                        pair.manifolds().len().min(MAX_MANIFOLDS)
                    ));
                    for (mi, m) in pair.manifolds().iter().take(MAX_MANIFOLDS).enumerate() {
                        let normal = if first { -m.data.normal } else { m.data.normal };
                        log(format_args!(
                            "phase={name} body={handle:?} other={other:?} manifold={mi} normal_toward_body={normal:?} subshape1={} subshape2={} solver_points_total={} solver_points_emitted={}",
                            m.subshape1,
                            m.subshape2,
                            m.data.solver_contacts.len(),
                            m.data.solver_contacts.len().min(MAX_POINTS)
                        ));
                        for point in m.data.solver_contacts.iter().take(MAX_POINTS) {
                            let (p1, p2) = m.data.solver_contact_world_points(point, bodies);
                            let id = point.contact_indices()[0] as usize;
                            let witness = m.points.get(id);
                            log(format_args!(
                                "phase={name} body={handle:?} other={other:?} manifold={mi} contact_id={id} world_p1={p1:?} world_p2={p2:?} signed_distance={:?} normal_impulse={:?} tangent_impulse={:?} warmstart_normal_impulse={:?} warmstart_tangent_impulse={:?} local_witness1={:?} local_witness2={:?}",
                                point.dist,
                                witness.map(|p| p.data.impulse),
                                witness.map(|p| p.data.tangent_impulse),
                                witness.map(|p| p.data.warmstart_impulse),
                                witness.map(|p| p.data.warmstart_tangent_impulse),
                                witness.map(|p| p.local_p1),
                                witness.map(|p| p.local_p2)
                            ));
                        }
                    }
                }
            }
            log(format_args!(
                "phase={name} body={handle:?} pairs_total={pair_count} pairs_emitted={} pairs_truncated={}",
                pair_count.min(MAX_PAIRS),
                pair_count.saturating_sub(MAX_PAIRS)
            ));
        }
    }
}
/// Retains only the selected endpoint's pre-clamp pose, only in the armed window.
#[doc(hidden)]
pub(crate) fn before_clamp(handle: RigidBodyHandle, pose: &Pose) -> Option<Pose> {
    let label = active()?;
    (label.inner <= MAX_INNER_PASSES && label.endpoints.is_some_and(|v| v.contains(&handle)))
        .then_some(*pose)
}
/// Logs the actual executed clamp; fraction is not inferred from a motion flag.
#[doc(hidden)]
pub(crate) fn after_clamp(handle: RigidBodyHandle, fraction: Real, before: &Pose, after: &Pose) {
    let Some(label) = active() else {
        return;
    };
    log(format_args!(
        "phase=actual_ccd_clamp tick={} adapter={} inner={} body={handle:?} fraction={fraction:?} pose_changed={} before={before:?} after={after:?} solid_target_not_retained_by_existing_result=true",
        label.tick,
        label.adapter,
        label.inner,
        before != after
    ));
}

#[derive(Clone, Copy)]
struct CastLabel {
    body: RigidBodyHandle,
    collider1: crate::geometry::ColliderHandle,
    collider2: crate::geometry::ColliderHandle,
    ordinal: usize,
}
std::thread_local! {
    static CAST: Cell<Option<CastLabel>> = const { Cell::new(None) };
    static CAST_SEQUENCE: Cell<usize> = const { Cell::new(0) };
}
/// Diagnostic-only lexical label; no cast inputs or outputs are changed.
pub(crate) struct CastGuard {
    previous: Option<CastLabel>,
    current: Option<CastLabel>,
}
impl Drop for CastGuard {
    fn drop(&mut self) {
        if self.current.is_some() {
            CAST.with(|value| value.set(self.previous));
        }
    }
}
/// Final accepted solid candidate identity, not a new collision result.
#[derive(Clone, Copy)]
pub(crate) struct CastWinner(CastLabel);
/// Labels only queries already executed on the serial traced endpoint bodies.
pub(crate) fn begin_cast(
    body: RigidBodyHandle,
    collider1: crate::geometry::ColliderHandle,
    collider2: crate::geometry::ColliderHandle,
    bound: Real,
    pseudo: bool,
    dt: Real,
    slop: Real,
    start: &Pose,
    end: &Pose,
    target: &crate::geometry::Collider,
    target_body: Option<&crate::dynamics::RigidBody>,
) -> CastGuard {
    let Some(label) = active().filter(|label| {
        label.inner <= MAX_INNER_PASSES
            && label
                .endpoints
                .is_some_and(|endpoints| endpoints.contains(&body))
    }) else {
        return CastGuard {
            previous: None,
            current: None,
        };
    };
    let ordinal = CAST_SEQUENCE.with(|value| {
        let next = value.get().saturating_add(1);
        value.set(next);
        next
    });
    let cast = CastLabel {
        body,
        collider1,
        collider2,
        ordinal,
    };
    let previous = CAST.with(|value| value.replace(Some(cast)));
    log(format_args!(
        "phase=cast_query tick={} adapter={} inner={} cast={ordinal} body={body:?} collider1={collider1:?} collider2={collider2:?} max_fraction={bound:?} pseudo={pseudo} dt={dt:?} linear_slop={slop:?} fast_collider_start={start:?} fast_collider_end={end:?} target_current_collider_pose={:?} target_shape_type={:?} target_user_data={} target_parent={:?} target_body_type={:?} cast_thread_scope=serial_current_thread",
        label.tick,
        label.adapter,
        label.inner,
        target.position(),
        target.shape().shape_type(),
        target.user_data,
        target.parent(),
        target_body.map(|body| body.body_type())
    ));
    CastGuard {
        previous,
        current: Some(cast),
    }
}
/// Reads the existing optimized cast result, including status-limited witnesses.
pub(crate) fn proxy_result(
    output: &crate::parry::query::sweep_toi::SweepToiOutput,
    bound: Real,
    slop: Real,
    pseudo: bool,
    branch: &str,
) {
    if !config().enabled {
        return;
    }
    let Some(cast) = CAST.with(Cell::get) else {
        return;
    };
    let defined = matches!(
        output.status,
        crate::parry::query::sweep_toi::SweepToiStatus::Hit
            | crate::parry::query::sweep_toi::SweepToiStatus::Failed
    );
    log(format_args!(
        "phase=cast_output cast={} body={:?} collider1={:?} collider2={:?} branch={branch} max_fraction={bound:?} linear_slop={slop:?} pseudo={pseudo} status={:?} fraction={:?} point={:?} normal={:?} witness_defined_by_status={defined} witness_finite={} failed_status_is_last_safe_not_proven_hit=true queried_result_not_final_winner=true",
        cast.ordinal,
        cast.body,
        cast.collider1,
        cast.collider2,
        output.status,
        output.fraction,
        output.point,
        output.normal,
        output.point.is_finite() && output.normal.is_finite()
    ));
}
/// Reads the already returned nonlinear result; raw witness frames are retained.
pub(crate) fn nonlinear_result(
    hit: &crate::parry::query::ShapeCastHit,
    fraction: Real,
    bound: Real,
    pseudo: bool,
) {
    if !config().enabled {
        return;
    }
    let Some(cast) = CAST.with(Cell::get) else {
        return;
    };
    log(format_args!(
        "phase=cast_output cast={} body={:?} collider1={:?} collider2={:?} branch=nonlinear max_fraction={bound:?} pseudo={pseudo} fraction={fraction:?} raw_shape_cast_hit={hit:?} witness_frame=raw_shape_cast_result queried_result_not_final_winner=true",
        cast.ordinal, cast.body, cast.collider1, cast.collider2
    ));
}
/// Observes an actual solid minimum update; pseudo results never become winners.
pub(crate) fn accepted_solid(
    guard: &CastGuard,
    previous: Real,
    accepted: Real,
) -> Option<CastWinner> {
    let cast = guard.current?;
    log(format_args!(
        "phase=cast_accepted_update cast={} body={:?} collider1={:?} collider2={:?} previous_fraction={previous:?} accepted_fraction={accepted:?} final_winner_not_yet_known=true",
        cast.ordinal, cast.body, cast.collider1, cast.collider2
    ));
    Some(CastWinner(cast))
}
/// Correlates the final existing body result with its last accepted solid update.
pub(crate) fn final_cast_winner(body: RigidBodyHandle, fraction: Real, winner: Option<CastWinner>) {
    let Some(label) = active().filter(|label| {
        label.inner <= MAX_INNER_PASSES
            && label
                .endpoints
                .is_some_and(|endpoints| endpoints.contains(&body))
    }) else {
        return;
    };
    if let Some(CastWinner(cast)) = winner {
        log(format_args!(
            "phase=cast_final_winner tick={} adapter={} inner={} cast={} body={body:?} collider1={:?} collider2={:?} fraction={fraction:?} parallel_sweep_worker_threads_not_observed=true",
            label.tick, label.adapter, label.inner, cast.ordinal, cast.collider1, cast.collider2
        ));
    } else {
        log(format_args!(
            "phase=cast_final_winner tick={} adapter={} inner={} body={body:?} fraction={fraction:?} no_accepted_solid_candidate_recorded=true parallel_sweep_worker_threads_not_observed=true",
            label.tick, label.adapter, label.inner
        ));
    }
}

/// Reads the existing target pose selected by the real cast path.
pub(crate) fn cast_target_pose(pose: &Pose) {
    if !config().enabled {
        return;
    }
    let Some(cast) = CAST.with(Cell::get) else {
        return;
    };
    log(format_args!(
        "phase=cast_target_pose cast={} body={:?} collider1={:?} collider2={:?} actual_target_pose={pose:?}",
        cast.ordinal, cast.body, cast.collider1, cast.collider2
    ));
}
