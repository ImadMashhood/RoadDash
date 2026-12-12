# PRIVATE Modern buffer-certificate candidate: caller binding audit

UNBUILT/UNRUN. No main source edits. Exact private base/hash in BASE.json; candidate files/patch SHA in MANIFEST.json. Original heap candidate remains vetoed; no heap/NLM implementation copied. Application21, paired18, all9 baseline comparison and38+4 safety rows NOT RUN for this candidate. Standalone helper8green is not a backend result.

## Checked bindings in sweeps.rs

- Only post-solve `PseudoHitMode::Record`: the pre-solve timestep splitter Ignore path cannot use the certificate. The existing optimized query runs first, unchanged.
- Pseudo/sensor paths return before certificate logic. Only strict interior SOLID `SweepToiStatus::Hit` with existing positive slop can call it; Failed/Overlapped/other fractions remain existing behavior.
- Typed `CcdCompatibility::CertifiedBufferSeparation` carried by already-existing SoftCcd; defaultModern. All16 anatomical .35 literals opt in, baseline11 absentSoft/defaultModern. No separate ECS component; no hard flag or prediction edit. Hard-enabled bodies always skip certificate.
- Direct moving Cuboid, exactly ONE collider, exact identity parent collider pose, exact zero body localCOM and actual queried Sweep local_center. No compound, offset, scale wrapper or proxy substitution.
- Actual queried `sub.sweep` c1/c2/q1/q2 bit-equal the current body pose/solved-next pose. Existing quaternion `is_normalized` contract checked. This binds the queried collider path to `apply_clamps`' independently reconstructed BODY Sweep. In zeroCOM/identity case, composing identity adds/multiplies only exact0/1; signed zeros cannot change geometry. Inputs are read from actual query fields, not inferred velocities.
- Target direct Cuboid with a real Fixed parent; Fixed body current/next pose bit-equal. Actual co2 backend world pose bit-equal the query target pose and exact identity rotation. No moving kinematic/dynamic/soft target or rotated/compound target can certify. Shape half-extents are actual installed Collider shapes; target plane uses outward interval center+/-half extent.
- Uses WHOLE incoming `max_fraction` before this pair's hit tightens it. Every corner must satisfy the SAME outside target plane across the full prefix. Other target arbitration/pair filtering/event production is unchanged. A later earlier clamp is a prefix of this same bound; this statement depends on the checked same body Sweep endpoints.
- At full interval endpoint, the helper also checks raw-q2 `final_transform`; it does not assume normalized interpolation equals raw endpoint.
- Any unsupported binding or unknown interval returns false and retains exactly the previously computed Modern fraction. No extra casts or geometry queries. Certification returns None for this pair only; it neither changes another pair's fraction nor bodies/events/flags/velocities/solver parameters.

## Backend/rounding capability

Compiled only for pinned std/dim3/f32/x86_64/SSE2, without target_feature=fma or enhanced-determinism. Pinned glam0.33.12 scalar-math Quat alignment4 versus SSE2 Quat alignment16 is checked internally, guarding dependency feature unification that would otherwise be invisible to Rapier cfg. Other architectures/features are unsupported. Cargo.lock pins audited glam/Parry source; future migration needs re-audit.

Helper native intervals match the audited SSE2 sqrt/div normalization and quaternion-vector operation graph, enclosing each exact intermediate and binary32 rounding. Thus ordinary fused multiply/add of those modeled operations is also enclosed; arbitrary non-IEEE reassociation/approximate normalization is not asserted supported. Rust strict floating operations and explicit SSE intrinsics are assumed; no fast-math compiler flags introduced. Input nonfinite/subnormal fails closed; intermediate subnormal ranges include zero to enclose FTZ/DAZ. Bounding geometry uses actual f32 Sweep inputs; all comparisons remain strictly positive, no physical epsilon.

The caller does NOT accept a free capability boolean: it constructs a private helper Input only after the checks above. The isolated helper's manual capability assertion was removed. Geometry/resource limits are unchanged:16,384nodes/corner and depth24; exhaustion means retain-hit. No performance claim, allocation/speed acceptance or native feel approval follows from the standalone helper.

## Coverage / pending gates

Counters (Relaxed observational atomics, no gameplay state) expose selected-solid-Hit, capability-checked, certified-discard, unknown and unsupported. Per-row snapshots must report actual selection and preserve Modern/no-opt-in control; a fallback-only row cannot be called certificate-tested. Default/11 controls must compare exact non-timing fields. Any genuine safety failure vetoes promotion; no threshold changes or geometry exceptions authorized.

Source preparation did not execute rustfmt, rustc, Cargo, app tests or native jobs. Root must authorize compile/review first. API/syntax validity is not yet claimed.
