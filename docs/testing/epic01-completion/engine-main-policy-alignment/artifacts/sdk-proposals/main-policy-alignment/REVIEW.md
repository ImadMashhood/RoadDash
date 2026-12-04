# Proposed G: align the existing main anatomy buffer policy

**UNAPPLIED and UNCOMPILED as an SDK derivative.** Base is immutable E (`bab914de…`, binary `0c877c08…`), not the F observation copy. Patch: `existing-main-policy-only.patch`; exact pins are in `PROPOSAL_PINS.json`. No application, ROOT vendor/target, original historical source or frozen binary has been changed.

## Why this is policy alignment, not a bad-cast repair

The truthful F packet proves passive observation and exact replay of four **valid upstream** anatomy contact/buffer results. No bad cast is demonstrated. Main's already-approved `CertifiedBufferSeparation` intentionally declines some such buffered results when it can certify that the actual entire supported Cuboid motion remains strictly separated from the fixed Cuboid. This admits positive geometric clearance even when it lies inside the upstream slop band; it is not a new margin, a query fix, or a claim that the upstream Hit is erroneous.

Main `sweeps.rs`, `band_certificate.rs`, rigid-body policy and anatomy selector are byte-identical to frozen D0, whose actual SDK lab reference is already calibrated. An unchanged source-extracted execution of the exact pinned pure module (`92998b46…`) certifies the positive-Y plane for all three captured Cuboid inputs (two at update 45, one at 68), over each full incoming interval and the explicit raw endpoint. The linked native Rotation is `glam::f32::sse2::quat::Quat`, alignment 16; SSE2 is enabled, FMA disabled, and both endpoint quaternions pass the actual normalization check. Capsule 57 is unsupported by the existing Cuboid guard and retains upstream handling.

`CAPTURED_BINDING_CHECKS.json` separates direct facts from omissions. All recorded body/sweep c1/c2/q1/q2 and target poses match bitwise; the sweep local center is numerically zero. The F recorder did not directly export every per-query parent/local-COM/count/fixed-next/hard-flag binding. Source and creation evidence are not mislabeled as direct execution of main's guard. The pure function check is not a runtime policy call.

## Exact file scope (9 existing files + 1 new file)

| File | Purpose |
|---|---|
| `vendor/rapier3d-0.36.1/src/dynamics/rigid_body_components.rs` | Existing main enum; Modern default; per-body policy field with defaulted serde handling |
| `vendor/rapier3d-0.36.1/src/dynamics/rigid_body.rs` | Existing setter/getter, builder field/default/selection and propagation into the built body |
| `vendor/rapier3d-0.36.1/src/dynamics/mod.rs` | Existing read-only coverage-counter export for qualification |
| `vendor/rapier3d-0.36.1/src/dynamics/ccd/mod.rs` | Exact existing architecture-gated pure module and coverage export |
| `vendor/rapier3d-0.36.1/src/dynamics/ccd/sweeps.rs` | Only main policy context forwarding, guarded certificate path and its existing bounded optional coverage/debug observations |
| `vendor/rapier3d-0.36.1/src/dynamics/ccd/band_certificate.rs` | **New to E**, exact unchanged pinned main module, including its controls |
| `vendor/bevy_rapier3d-0.37.0/src/dynamics/rigid_body.rs` | Existing `SoftCcd.compatibility`, Modern default, reflection/serde and enum conversion |
| `vendor/bevy_rapier3d-0.37.0/src/plugin/systems/rigid_body.rs` | Existing component-to-builder and changed-component propagation; old test literal explicitly uses Modern default |
| `vendor/bevy_rapier3d-0.37.0/src/loaders/common.rs` | Preserve actual policy when converting a backend body to ECS components |
| `src/biomechanics/mod.rs` | One anatomy constructor field opts the existing 16-body path into the existing main policy; prediction remains 0.35 |

The baseline constructor remains untouched. All default bodies and components remain Modern, including the unchanged eleven-body control. This does not change its CCD flags or soft prediction. No Cargo.toml, lockfile, version, license, content, asset, body spec, mass, limit, motor, joint chart, velocity, damping, force, controller, timestep/substep or solver value changes. Formatting-only wrapping/import changes are enumerated in the pins.

## Exact retained admission guards

The policy runs only after the original proxy query, for a solid Hit with positive slop and fraction in the original incoming interval; the caller enables it only for the continuous Record pass. The following existing conditions all remain:

- Per-body explicit `CertifiedBufferSeparation`; hard/bullet CCD is off. Modern and hard-CCD bodies retain upstream behavior.
- Existing std/dim3/f32/x86_64/SSE2, no-FMA and no-enhanced-determinism compile conditions; exact native glam Rotation identity/alignment.
- Actual complete moving Cuboid and target Cuboid; a real fixed target body and exactly one collider on the moving body.
- Exact identity collider-parent pose, zero actual body COM and sweep local center; exact body current/next-to-sweep position/quaternion bindings; normalized endpoints.
- Fixed target current/next poses equal, queried target pose equals actual collider pose, and target rotation is the exact unrotated identity.
- Exact unchanged pure certificate over the **whole incoming interval**: ideal Bernstein positivity followed by outward-rounded native-operation interval checks; raw final pose included when incoming fraction is 1. Nonfinite/subnormal/unsupported/uncertain cases retain the original Hit.

There is no KCC change, nonlinear change, composite-query change, activation/tier change or dispatcher/Parry query-math change. Nonlinear function and composite query expressions remain unchanged. No F recorder or main's broader pipeline diagnostics are imported. The target/moving Cuboid guards make this an existing proxy-only policy path. Unknown proof returns to the original Modern fraction predicate.

## Future qualification and direct guard observations

If approved, create one separate E CoW derivative and own jobs-1 target with the same compiler/flags/packages/lock. Preserve all originals and A..F. Run the same four original optimized assertions, all 18 typed rows against every prior profile/current reference, all nine baseline rows and adverse endpoints; do not promise equality or close the engine gate in advance. Observe all three backend registration orders and captured creation fields again.

Use the existing public `private_buffer_certificate_coverage()` before/after a separate actual High run. Its checked-capability/certificate/positive-discard deltas are direct observations of the guarded runtime branch, not retroactive facts about F. Where needed, the **existing** `ROADDASH_TRACE_BUFFER_CERTIFICATE=1` debug flag prints at most 16 positive-discard identities and exact sweep/target/shape input tuples after all guards and the certificate succeed. Join these actual identities to the read-only owned-body/backend snapshot and record effective Modern/Certified policy, hard CCD, parent pose, local COM, collider count and fixed target pose. Keep any non-observed field unknown; do not fabricate per-query values from a later snapshot. Disable optional formatted logging for ordinary comparisons/timing. Baseline must remain Modern; unsupported shapes/targets keep upstream handling.

These observations test mechanism coverage separately from functional acceptance. The G trajectory can diverge after an earlier admitted clear sweep, so later original F update-57/68 calls are not promised to recur unchanged. The source-function replay remains separately labeled, not a substitute for actual G guard execution. No native or performance execution, certificate redesign, numerical retuning, or ENGINE03 closure is proposed here.
