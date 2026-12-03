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
user-data, body-count heuristic, CCD coherence or solver-iteration patch exists.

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

Exactly five upstream runtime files are modified, each carries a prominent
ADR236 modification notice:

- src/dynamics/joint/generic_joint.rs
- src/dynamics/solver/joint_constraint/generic_joint_constraint.rs
- src/dynamics/solver/joint_constraint/generic_joint_constraint_builder.rs
- src/dynamics/solver/joint_constraint/joint_constraint_builder.rs
- src/dynamics/solver/joint_constraint/joint_constraint_helper.rs
