# All-map performance follow-up — 2026-11-17

Task: PERF-ALLMAP-01. Target: reduce recurring work on Hills, Metropolis,
Valley and City Run while preserving geometry, collision, controls, accepted
rigs, music, saves and recovery. The broader 60/120 FPS and hardware gates remain
separate. No external code or media is introduced.

## Measurement plan

Host: Linux, Ryzen 5 3600 (12 logical threads), RTX 3080, NVIDIA 620.70.06.

Freeze the current release binary before changes. Run two clean processes per
map using the same unteleported opening-race fixture, seed 25, 1,200 manual
60 Hz frames, 1440×900 default window, eight loading jobs and single fixed
executor. Keep live traffic, combat and recovery. Exclude the first 180 racing
frames; record raw p50/p95/p99/max, CPU phase and asynchronous GPU pass samples.
These are opening segments, not whole-course or ordinary wall-clock free-driving
certification. Warm OS/driver caches are retained; loading is not certified cold.

The existing native harness now covers all four maps and can run the common
`--racer-ai-survey` fixture. It records binary and source hashes, environment,
contaminants and isolated save/settings paths. During timed batches, only the
same-user validated Baloo indexer processes are temporarily stopped via pidfds
and restored in `finally`; no indexing configuration is changed. Background
desktop services remain running. Stack-sampling runs are separate from timing
acceptance.

Retain an optimization only after matched release measurements and correctness
checks. Treat a repeatable >5% p95 regression on any map as a veto; small changes
inside repeat variation are not established gains. Preserve all raw evidence
and distinguish rendering CPU/wait spans from actual GPU timestamps.

## Bottleneck evidence

The initial frozen release SHA256 is recorded in `before/receipts.json`.
All eight opening races completed with empty contaminant lists. Hills p95
25.49/25.37 ms, Metropolis 22.55/23.03 ms, Valley 12.93/13.16 ms and City Run
38.58/38.49 ms (consult raw receipts for exact values). The first City sample
contains 89,738 mesh entities, 15,881 visible mesh entities and ~29.47 ms median
main-world CPU/wait time; its sampled opaque GPU pass is ~3.06 ms.

Independent GDB sampling is kept outside timed runs. Twelve snapshots per course
found `Track::project` at the top of the Hills main thread in five snapshots,
reached through crossing support/patrol. City worker stacks repeatedly show
per-mesh camera and directional-shadow visibility tests and OBB intersection.
Renderer stacks also include wgpu pass encoding and driver work. Sparse stack
samples identify candidates; they do not establish precise time percentages.

## Candidate

- Reuse conservative route block bounds on all maps, rebuilding after Metropolis
  installs its actual baked path. Seed the upper bound from real nearby vertices
  when a station hint is poor; scan remaining segments in original order. Bound
  the open-course start apron too. Exact result comparisons include City Run,
  both Hills paths, distant/wrong station hints and arbitrary points.
- At City Run scene readiness, union actual transformed mesh extents and mesh
  origins into owner-local bounds across ready groups/LODs. After the final
  camera/transform propagation, hide a settled owner only when the entire world
  box is beyond the existing 750 m mesh range (20 km in overview). Pending and
  transitioning groups fail open. Collision stays resident; no frustum-plane
  shortcut, mesh/material/atlas edit, fade policy or population reduction.

Verification and matched candidate measurements follow below. Keep full-route,
combat-pileup, multiplayer and broader hardware budgets open.

## Verification receipts so far

- Format check and strict workspace/all-target Clippy passed.
- Workspace application suite: 559 passed, three failed, one ignored. The same
  three previously tracked failures remain: biomechanical wall/high-speed bounds,
  menu-tour lifecycle and Metropolis standalone-static-chunk contact parity.
  No assertions or physical controls were relaxed.
- All three new distance tests pass: geometry/rotation/scale coverage, real mesh
  union across groups, and pending/overview visibility with collision retained.
  The expanded exact-projection comparison and model differential physics tests
  pass in that full suite.
- Core/content: 178 + 60 passed; one existing core ignore.
- Ten Python performance-harness/roadmap checks passed. Asset audit passed:
  576 dependency declarations, 295 runtime records and 30 observations.
- Debug build passed. Final release rebuild passed. All eight matched candidate cases completed with empty contaminant lists; native fixtures are recorded below.

Research uses the installed Bevy 0.20.1 camera/light visibility source and local
GDB/engine diagnostics. Inherited visibility is checked before per-mesh range
and OBB tests in camera/shadow traversal. No external media, dependency changes
or copied reference implementation were used. ADR221 records the choice.

## Matched release results

| Map | Before p95 ms | After p95 ms | Change |
| --- | ---: | ---: | ---: |
| hills | 25.43 | 24.77 | -2.6% |
| metro | 22.79 | 22.79 | +0.0% |
| valley | 13.05 | 13.17 | +1.0% |
| city | 38.54 | 35.42 | -8.1% |

Values are medians of two run-level raw p95 measurements, not pooled full-race
percentiles. `comparison.json` retains p50/p99/max, readiness, CPU work and the
individual p95s; `before/` and `after/` retain raw compressed frame logs.

Hills required-assets-ready decreased from 26.80 to 17.38 seconds (35.1%);
fixed gameplay CPU work decreased from 5.80 to 3.91 ms/step (32.6%). Whole-frame
Hills p95 improved only 2.6%. City Run p95 improved 8.1%, with both candidate
runs below both baseline runs. Metropolis is effectively unchanged. Valley's
+1.0% median p95 change includes one slower and one faster repeat and does not
establish a repeatable regression or gain. No map crosses the predeclared
repeatable >5% p95 regression veto.

The City max-frame median is 49.91 ms before and 51.51 ms after; this is not a
claim that every frame or hitch improves. Two short opening repeats cannot
establish a full-race frame budget, max-frame cause or broad hardware behavior.
The normal frame target remains unmet on the heavier maps. Meshes/materials,
source-band hashes/mips and physical populations were not edited or removed.

Candidate binary SHA256:
`783fff037d6cf3bbd95926c6c4bd0d2fe5acdf8fc460b36e8d24c9c5c9e3d23a`.
The frozen candidate provenance lists every Rust source hash and both Cargo
files. No change to simulation rate, physical body/joint specifications,
collision policy, input, audio, damage, AI pace or recovery is part of this pass.

## Files and remaining gates

Implementation: `src/track.rs`, `src/track/metropolis.rs`,
`src/world_gen/city/visuals.rs`, `src/world_gen/city/visuals/stream.rs`,
`src/world_gen/city/visuals/distance.rs`. Measurement support:
`tools/run_performance_profiles.py`, `tools/test_performance_profiles.py`.
README, the generated progress index, task placement, ADR221, development
history and registered source hashes accompany the evidence.

PERF-ALLMAP-01 remains open for full-course/hardware acceptance. Broader
RFU-PERF-02/05 and P16-003 budgets remain open, especially the remaining
Metropolis/City frame time, physics/driver cost, busy combat and multiplayer.
Changes remain local on `codex/all-map-performance`; no commit, push or merge
is claimed. Earlier unrelated local content/art/gameplay edits are preserved.

## Native final-source verification

The same frozen release passed Hills and Metropolis `--smoke-test`, including
both crash/remount sequences with 0.0000 m pickup error; Hills recorded zero
exceptional rescues. Valley and City Run `--lod-survey` passed their forward,
reverse and orbit/near-far reviews with ready-to-ready handoffs and cache/display
budgets enforced. City completed 390 direct crossfades. Receipts, metrics and
logs are in `native/`. The City street capture was visually inspected; near
facades and roadside details remain intact. These are bounded functional and
visual checks, not full-route art approval or performance acceptance.

![Native City Run street review](native/city/street-review.png)

Final provenance verification found zero current Rust/Cargo source mismatches
and confirmed `target/release/road-dash` equals the measured frozen binary.
README/progress/placement counts match (258 verified complete, 391 open).
