# RoadDash explicit angular-coordinate compatibility (ADR236)

Base crates.io rapier3d **0.36.1**, archive SHA256
`033e2edc815d61ab97bd74ed5d1cbea5ebe575218774a7cfedbd3551f0033317`.
VCS `475caa3ff4646fd9a796b67d14116256f4962bc7`, dirty=true,
path `crates/rapier3d`. The packaged snapshot is the base, not an assumed clean
checkout. License Apache-2.0; upstream source and author headers retained.
Full LICENSE fetched from that exact revision's repository root:
https://raw.githubusercontent.com/dimforge/rapier/475caa3ff4646fd9a796b67d14116256f4962bc7/LICENSE
SHA256 `ceacfa4d7fa67df64ab09a56fe248c50a3bfc9bc00374d69bd74ad763b14b89c`.
No upstream NOTICE is present in the installed crate archive. Only source,
manifests, README, license and this notice are retained; manifest example/test
and bench targets are stripped because external fixtures/media are not shipped.

AngularCoordinateChart is a real per-joint field, Modern by default (including
serde missing-field default). LegacySineHalf restores the Rapier0.31 3D limit
coordinate, matching angular Jacobian and bias semantics for authors using
2*asin(relative-quaternion imaginary component). Numeric limits/motors/settings
are unchanged. The mode is forwarded to scalar, SIMD per-lane mask and generic
rows; mixed SIMD lanes are checked against independent scalar rows. Baseline
and every unopted joint retain Modern. No environment/global game identifier,
user-data or body-count heuristic controls physical compatibility behavior; no
CCD coherence or solver-iteration patch exists.

The old reference is exact Apache rapier3d0.31.0 crate archive SHA256
`68073fdc88f6b709002767ce8deffffb05ac06824bf9f98a23e270bcea64ba9f`;
old joint_constraint_builder.rs SHA256
`d86efb224ea556eb17e2edbea194970691cdd815e1444017a8349ffa4219179c`,
old generic_joint_constraint_builder.rs SHA256
`11b5a62316acf69fcd0b84fe19a3affe1cad69ce991f1e973e0c23bc06224440`.
Its retained LICENSE has the same hash above; archive has no VCS metadata.
Existing new Modern-angle behavior and its near-antipode tests are retained.
Legacy coordinates are an explicit compatibility convention with their existing
sine-chart singularity, not a replacement for Modern limits on arbitrary joints.

ADR236 angular compatibility modifies five upstream runtime files, each with a
prominent ADR236 modification notice:

- src/dynamics/joint/generic_joint.rs
- src/dynamics/solver/joint_constraint/generic_joint_constraint.rs
- src/dynamics/solver/joint_constraint/generic_joint_constraint_builder.rs
- src/dynamics/solver/joint_constraint/joint_constraint_builder.rs
- src/dynamics/solver/joint_constraint/joint_constraint_helper.rs


## Passive serial peak diagnostics — 2026-12-03

Original RoadDash observer code, under this crate's Apache-2.0 license. The base
archive, provenance and license above are unchanged. No external implementation
was imported. Four additional upstream runtime files carry diagnostic-only
edits: `src/pipeline/mod.rs`, `src/pipeline/physics_pipeline/substep.rs`,
`src/dynamics/ccd/ccd_solver.rs` and `src/dynamics/ccd/sweeps.rs`; one original file is added at
`src/pipeline/diagnostic_trace.rs`. Thus nine upstream runtime files differ
from the registry base, plus the one original observer file.

The new hidden std-only diagnostic module observes serial pre-solver,
post-solver/pre-CCD, post-CCD and post-advance states for one explicitly selected
joint at one adapter Fixed tick. It also logs actual executed CCD fractions and
pre/post poses for that joint's two endpoint bodies. No solver arguments,
iterations, row ordering, flags, limits, body values or physical state are written.
No public RoadDash Measurement fields or ECS resources/entities are added.

`ROADDASH_TRACE_JOINT_PHASES=1` enables the observer. Selection is explicit via
`ROADDASH_TRACE_JOINT_TICK` (default67), `ROADDASH_TRACE_JOINT_INDEX` (default14)
and `ROADDASH_TRACE_JOINT_GENERATION` (default0). These select diagnostics only.
Opt-in/configuration is cached once at process startup use; set before launch.
Disabled mode performs no formatting, snapshots or TLS initialization. Enabled
output uses `RAGDOLL_JOINT_PHASE`, at most512 data lines plus one truncation
notice per selected Fixed tick/fixture, eight adapter substeps, four inner CCD
passes, and four contact pairs/manifolds/points per endpoint. Truncation or missing
joint/body data limits conclusions. Contact impulses are read only at the serial
post-solver boundary; warmstart values are labeled separately. Tangent impulse
components are not a captured world-space tangent basis.

Only BevyRapier's existing Fixed branch labels the diagnostic window using its
current Time elapsed/delta; direct raw Rapier calls are not implicitly armed.
The actual final peak remains measured by the existing lab observer. Latest
contacts, motion-active flags, and this phase trace alone do not imply a solver
repair, identify an absent solid target/witness, or establish performance.
Compilation/execution and gated/ungated18-row comparison are pending root checks
at source preparation time; no test or repair success is claimed here.


The passive cast extension labels only an already selected endpoint candidate.
It reads the existing optimized `SweepToiOutput` status/fraction/point/normal or
already returned nonlinear `ShapeCastHit`, with no additional collision query.
Separate queried-output, accepted-solid-bound-update and final-body-winner rows
correlate collider/body IDs and exact bounds with the later actual clamp. Pseudo
pairs never become diagnostic solid winners. Target current collider pose and
actual cast-selected target pose are separately labeled. Hit/Failed witness
validity is explicit; Failed is a last-safe estimate, not a proven converged hit.
No collision return, status test, bound, target, flag or algorithm is changed.

This first cast observer uses the existing current-thread diagnostic label.
`map_bodies_parallel` runs fewer than64 bodies serially, covering the exact
sixteen-body Wall/High fixture. Parallel sweep worker threads do not inherit
this label and are explicitly outside the cast-capture scope; no worker schedule
or hook pass is altered to collect diagnostics. The existing512-line budget also
bounds these rows; missing/truncated records cannot establish a final target or
absence of candidates. No cast result or compatibility correction is claimed
before root compiles/runs the unchanged strict test.
