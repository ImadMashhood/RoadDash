# Exact external activation and control scope

No application-source hook is proposed. The recorder is publicly exposed by the private SDK overlay as `bevy_rapier3d::rapier::dynamics::ccd_raw_probe`. The adapter already reexports its exact Rapier dependency. Tiny programs link the actual candidate rlibs with their Cargo metadata, outside the source tree and private Cargo target.

1. Run the four original Cargo tests unchanged, with the recorder disabled. These tests do **not** call `start`, `frame` or `finish`; there is no claimed enabled execution of those assertions. Retain every failure.
2. Run the unchanged public 18-row `lab::run` once disabled and once enabled through an external program. The enabled call is:

```rust
use bevy_rapier3d::rapier::dynamics::ccd_raw_probe as trace;
trace::start(trace::MAX_ROWS)?;
let outcome = road_dash::biomechanics::lab::run(output);
let ledger = trace::finish()?;
// Only now serialize ledger metadata / outcome, outside physics.
```

Compare all 18 typed rows to disabled candidate and immutable E, excluding only headless_wall_ms. This includes all nine baseline rows, energy values, peak part indices and adverse awake/angular fields. Exact mismatch is retained; no tolerance or passivity claim if a field changes. Public `run` offers no per-case/frame observer. Its events therefore remain at frame 0; overflow is retained and its raw ledger is **not** called a complete branch witness. This run establishes measured result passivity of the enabled observer only.

3. Separately capture each rig's `Scenario::EjectionHigh` with the public `lab::fixture`. Reuse the existing external first-backend probe that has already reproduced E's original 900-update maximum-anchor f32 bits. The observer adds no actor, clock, physics, pose, input or settings writes:

```rust
let mut app = lab::fixture(anatomical, Scenario::EjectionHigh);
trace::start(trace::MAX_ROWS)?;
let mut captured = None;
for update in 1..=900 {
    if update <= 90 { trace::frame(update); }
    app.update();
    // Existing read-only observer: actual fixed elapsed, owned poses,
    // velocities, backend identities and anchor measurements.
    if update == 90 { captured = Some(trace::finish()?); }
}
// Serialize the finished bounded ledger after all ordinary updates.
```

Run a fresh disabled fixture and an enabled fixture per rig. Require ordinary 900-update maximum-anchor bits to match original E and enabled/disabled physical pose/velocity digests at every indexed update to match. Keep exact initial identity, all registration orders and actual fixed-time metadata. The update index is explicitly a measurement iteration, not an invented simulation-clock value. These are public-factory trajectory and branch observations, **not** a run of the four original test assertions or a duplicate full `Measurement` implementation.

The predeclared capture window is updates 1..90 for both rigs, because E's existing actual probe first exceeds 50 mm at update 68 (anatomy) and 88 (baseline). Both full trajectories continue to update 900 unchanged. Baseline and anatomy ledgers are separate. Require no dropped rows, poison, incomplete proxy or invalid/nonfinite input for a complete window witness. Otherwise preserve an incomplete diagnostic; do not infer no-cast or silently widen/retry. Later updates are outside capture scope.

No native/GPU execution, performance measurement, certificate repair or ENGINE03 closure is authorized by this proposal. All original sources/binaries and failed controls remain immutable.
