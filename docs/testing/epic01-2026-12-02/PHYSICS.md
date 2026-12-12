# Epic 01 crash and recovery pass — 2026-12-02

This stream addresses the physical adapter portion of RFU-ENGINE-02 and
V2-01-007. No requirement is marked complete by this report. REG-RAGDOLL-01
(#68), REG-STATIC-01 (#83), V2-01-005/006/008 and native/human acceptance remain
separate gates.

## Integrated correction

Both the anatomical muscle state machine and selected velocity-muscle controller
used `Query<&RigidBody>` on the *contact collider entity* to recognize fixed
support. Metropolis intentionally emits immutable standalone collision chunks
without a `RigidBody` component. The old predicate therefore discarded their
real upward contacts. A fixed body's child collider had the same problem.

The shared `biomechanics::fixed_support` adapter now reads the synchronized
Rapier collider and its owning body. Standalone non-sensor colliders and
colliders attached to fixed bodies provide support. Dynamic/kinematic bodies,
sensors and missing backend colliders do not. Existing upward-normal, actual
solver-contact and nearby-core-probe requirements are retained.

No anatomy, joint, mass, collider, damping, motor, muscle budget, solver,
momentum or eleven-body-baseline setting changed. The correction allows the
existing bounded muscle policy to observe real resident terrain support.

## Regression coverage

- Backend classification fixture covers standalone fixed terrain, fixed-body
  child colliders, dynamic and both kinematic parent types, sensors and an entity
  without a collider.
- A second prone-slide fixture uses bodyless ground, matching Metropolis's
  collision representation. It requires real support, a recovery attempt and
  guide activity, with unchanged work/attempt bounds and finite velocities.
- Existing explicit-fixed-ground, wall-only, momentum/work and baseline tests
  remain enabled. Both tracked parity assertions remain unchanged.

## Baseline blocker reproduction

The pre-edit cached library test executable reproduced both known failures:

| Test | Observed result |
| --- | --- |
| `wall_impact_and_high_speed_ejection_remain_bounded` | Static wall passes (0.008089 m anchor error, 0.045158 rad excess); high-speed ejection fails (0.166241 m, 0.190463 rad). Both finite and all sixteen bodies eventually sleep. |
| `standalone_static_chunks_keep_contact_ccd_and_support_trajectories` | Contact/support assertions run, but peak trajectory divergence is 1.611353 m translation, 2.058868 rad rotation, 5.325401 m/s linear and 6.971045 rad/s angular. |

The existing issue37 report documents lab-only old-default/PGS/CCD/SoftCcd
experiments. None restores both accepted physical controls. The current locked
Rapier 0.36.1 backend with bevy_rapier3d 0.37.0 still has no supported selective per-body opt-out for the
new automatic fixed-collider CCD sweep. This pass does not substitute tuning,
remove collision, add explicit bodies throughout the map, or relax trajectory
assertions to mask those failures.

## Source-built verification

`cargo test --locked --lib biomechanics:: -- --nocapture` rebuilt the source
and ran 24 tests: **23 passed, one known failure** (#68). Both new regressions
pass; the high-ejection and wall measurements exactly match the pre-edit
control values above. Log: [retained output](logs/physics-focused.txt).

The source-built library executable was then run with the
`standalone_static_chunks_keep_contact_ccd_and_support_trajectories` filter:
**known failure #83 reproduces with identical peak divergences**.
Log: [retained output](logs/static-parity.txt). Neither existing blocker is resolved.

The source-built `models::tests::` suite passed **13/13**, including both rig
paths' 180-tick visual/physical differential trajectories (zero maximum position
error), complete crash/run/remount cleanup, bind chains and distal joints.
Log: [retained output](logs/models-focused.txt).

Final integrated workspace/lab/native verification is owned by the parent pass;
no native, hardware, full-course or subjective acceptance is claimed here.
