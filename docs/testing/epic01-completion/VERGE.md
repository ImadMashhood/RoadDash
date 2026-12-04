# Hills 831m verification candidate — 2026-12-03

Requirement: HILLS-VERGE-ESCAPE-01, existing Epic01 scope only. Verification
source and minimal dispatch are integrated in the working tree for coordinated
parent checks. No compilation, native, GPU or physics run has been performed
for this verifier. Rust formatting, workspace formatting check, Python runner
byte-compilation and diff whitespace checks pass; these are static checks,
not compilation or native validation. The frozen prior checkout and binaries
are unchanged. ADR262 records the scope.

The minimal hook is an exact `ROADDASH_NATIVE_ACCEPTANCE=verge-escape` dispatch under
the existing `--smoke-test` branch. Unknown ordinary cases retain their prior
dispatch. No Cargo/dependency, production planner or physics file changes.

## Initial conditions and attribution

The original user report records Diamond near station831.19m/lane8.62m with a
stored zero-speed sidewalk plan at lane8.05m. It does not record the exact
contact/recovery/velocity/AI surrounding state. This candidate explicitly labels
the native fixture as a reconstruction, never an exact historical replay.

Select actual native Diamond slot4, require its matching stable content identity
and original healthy mounted solid Dynamic body, retain all15racers and all
original traffic. Use the existing Track sample and original body collider.
Both original vehicle wheel rays must find accepted support; the full actual
chassis volume must be clear of ALL resident static/dynamic geometry, including
Ground-tagged bodies, and clear of the proposed obstruction. No upward offset,
pose search, collider or force replacement, target retirement or layout edits.

The authored old-goal negative uses a physical ball of radius0.9m at the old
goal's production sweep height. With the original escape ball radius1.1m this
reproduces the authored2m exclusion. Before committing setup, native narrow-
phase queries over the actual world union the exact proposed sphere must show
old goal unreachable AND paved goal reachable. Failed controls are written with
setup_written=false; no initial target state is committed. The first actual
post-sync backend observation repeats both controls independently; failure
remains a failed native fixture, never a moved goal or forced target.

The one initial target state writes pose, zero velocity, road-space station/lane,
initial old zero plan and initial steering/pass/escape/control memory; it
preserves health, equipment, identity and the original body shape/mass/flags.
Interpolation history is reset once for that initial placement. The race's
initial lifecycle begins at the historical46.5s stamp. Every other actor stays
at its original authored state. After setup, the harness NEVER writes any
authoritative target/body pose, speed, health, controls, AI target, force,
recovery or actor lifecycle. Normal production AI/physics owns all movement.

## Passive checks

Observe a predeclared2400fixed-tick window (40s), contiguous ticks, actual ECS
and backend body pose/velocity, finite state, unchanged original actor entities,
healthy mounted stage/no rescue, actual wheel support, foreign shape overlaps
and solver contact pairs. No blanket Ground exclusion hides walls: actual
upward support manifolds use the unchanged accepted support-normal policy;
other active contacts/overlaps fail. Bounded semantic foreign details include
actual collider/body identities, names, roles, shapes and transforms.

Progress requires at least40m actual backend travel, at least60m route progress,
and at least120consecutive final fixed ticks in the paved corridor beyond the
22m target, moving>5m/s and physically supported. The original user criteria
and human-balance gate remain unchanged; these additional fixture thresholds
are candidate verification assertions, predeclared before running. The40s
full window is deliberately strict: later hazards can fail it. Such a failure
is not retroactively shortened into a pass.

The real escape state/goal is recorded when visited. Ordinary planning may
recover directly; this is disclosed separately and never called a visited
escape state. Old blocked-goal/paved-positive controls must still pass.

## Camera, captures and exit

Only presentation camera transforms are written continuously. Follow Diamond's
displayed interpolated pose after the original camera and before visibility,
atmosphere/wildlife camera-dependent work and transform propagation. Request
actual primary game-window captures after final propagation; require matching
active camera render target, loaded scene instances and visible descendant mesh
at request and through screenshot acknowledgement, plus matching dimensions.
Capture request and acknowledgement ticks/poses are recorded. The initial
approach label is a native moving observation, not an exact frozen initial
pose. No body is paused to obtain a prettier capture.

The fixture writes `screenshots/verge-escape.json` with all controls, errors,
observations and capture receipts and exits nonzero on failure. It has180s
loading,15s capture-ack and300s total wall bounds. Missing/unsupported queries,
invalid setup or lost readiness fail; no retries or alternate placement.

After a reviewed candidate build produces its own binary/source receipt, the
supported native invocation is the normal immutable explicit binary with
`--smoke-test`, `ROADDASH_TRACK=hills`, `ROADDASH_VEHICLE=dynamic` and
`ROADDASH_NATIVE_ACCEPTANCE=verge-escape`. Run default and explicit
`--ragdoll-baseline` separately with clean unique save/settings/log/output paths,
seed25/High and all inherited ROADDASH variables removed. Root must grant the
exclusive native window first. Neither invocation has been executed here.

## Exact runner and receipt interface

`scripts/run_verge_acceptance.py` accepts `--receipt FROZEN_BUILD_RECEIPT.json`,
`--tag UNIQUE_LABEL` and optionally `--baseline`. The build receipt must contain
`binary`, `binary_sha256` and `source_manifest_sha256`, using the same source
census as the existing native/cache runners. Run the script inside the exact
matching source checkout. It defaults to preparation only; add `--execute`
only after root hands over the exclusive native window.

```
python3 docs/testing/epic01-completion/scripts/run_verge_acceptance.py --receipt BUILD_RECEIPT.json --tag verge-SOURCE-default
python3 docs/testing/epic01-completion/scripts/run_verge_acceptance.py --receipt BUILD_RECEIPT.json --tag verge-SOURCE-default --execute
python3 docs/testing/epic01-completion/scripts/run_verge_acceptance.py --receipt BUILD_RECEIPT.json --tag verge-SOURCE-baseline --baseline --execute
```

These are future commands, not executed receipts. The runner rejects existing
output labels, source/binary mismatches, unknown/invalid native evidence,
runtime errors, incomplete original fixed/body windows and missing actual
captures. Its400s outer bound contains the native300s watchdog and owns the
entire new process group for cleanup. It preserves the original raw report,
log, capture-file hashes and every semantic failure, plus before/after source,
binary and runner hashes. A late unrelated hazard may fail the added40s strict
fixture; preserve that outcome and diagnose its actual geometry before alleging
a planner defect. No native attempt or requirement closure is recorded yet.
