# RACE-TIMING-LINES-01 — verified literal technical acceptance

2026-12-03. The coordinator reviewed and accepted the original literal technical
criteria using the six positive native snapshots, exact timing/content
equivalence and current independent regression guards. This is acceptance of
existing evidence, not a waiver of other requirements or six fresh3354 races.
`audit.json` contains exact raw hashes, current-validator results, Git blob
equivalence and current named test receipts. No new native run, Cargo command
or runtime change was made for this documentation closure.

## Literal requirement and actual cases

Decorated start/finish timing lines; every built-in point-to-point course
finishes on either valid route after a start crossing, with retained official
time/place and solid braking run-out. Verification is timing, rear contact and
native smoke. There is no explicit human approval, FPS, same-binary-all-six or
every-commit rerun condition in this row.

The actual six map/route combinations are Hills0/1, Metropolis0/1, Valley0 and
City0. Valley/City have no alternate route. Do not invent unsupported route1
cases or substitute a teleported segment for a start-to-finish native race.

| Actual case | Strict positive native evidence | Source |
|---|---|---|
| Hills0 |367.237793s/place7, finish frame22219, real start, retained result, solid stopped run-out,0 rescues|3ff/d283 release|
| Hills1 |332.829529s/place7, frame20154, same strict gates|3ff/d283|
| Metro0 |322.432068s/place11, frame19530, same strict timing gates|3ff/d283|
| Metro1 |318.485474s/place6, frame18693, same strict gates; recorded18879frames, exit0/no ERROR, stable fences|b785/c0ff release|
| Valley0 |227.388596s/place12, frame13826, same strict gates|3ff/d283|
| City0 |140.293198s/place15, frame8599, same strict gates|3ff/d283|

All five original passing reports have hashes matching the original matrix.
The newer Metro1 original raw report and runner receipt both pass the **current
unchanged exact `timing_verified` function**, with complete run-out, retained
official journal result/time/place, collider enabled and no exceptional rescue.
The five older positive reports also independently pass that function now.
No old report or summary was edited by this audit.

Preserved failures: original3ff Metro1 failed with RecoveryBlocked at6559m;
its original native matrix remains5/6 and false. Metro0's original combined
wrapper missed ordinary engagement while its strict timing passed. That combat
failure stays false and is not recast as a timing failure or combat pass.
Older route1 attempts/interruption evidence elsewhere remains untouched.

## Equivalence and material changes

Exact blobs are identical across3ff,b785 and current3354 for:
Track and timing gates/intervals; `game/racing.rs` and `game/driving.rs`;
`vehicle.rs` including finish braking; authority/result contracts; pure
race/event rules; `course_lines.rs` decoration producer; **the entire content
tree**, including track/world definitions. The `TimingProof` observer impl and
the Python strict timing validator are byte-identical too.

Thus course/route/start/finish definitions, official finish retention, result
adjudication, decoration and braking policy did not change between these
positive native proofs and current3354. There is no demonstrated new timing or
run-out implementation gap merely because the last two commits add another
verifier or mounted hoof support.

**This is not complete physics/world equivalence.** Between3ff andb785, CCD/
query backend, static contact/recovery support and related fixes changed actual
crash/trajectory behavior. The newer Metro1 pass specifically clears the old
route1 failure on that corrected backend; it does not retroactively make the
five earlier routes corrected-backend native runs. Betweenb785 and3354 the
backend/dependency pins and timing/braking remain identical, while mounted
anatomical lifecycle, animal grounding/hoof support and passive recovery
observation changed. Hills geometry now indexes/certifies the same generated
Ground buffers for foot support; NPC poses/contact life can still affect a
whole race. Do not claim identical seeded trajectories or a six-case3354 native
matrix from component equality.

## Current independent guards

Current integrated715-app/686-offline checks pass; the inspected final workspace
log explicitly passes all eight relevant guards: Hills either-route timing
without intermediate gates; grid before start; actual fixed-control Valley
start→finish/run-out and one award; missing-start/reverse/retry negatives;
rear contact with active AND finished solid bikes; both-adapter physical braking
to a solid stop; result idempotence/restart; AI slot-zero finish without an
offline results phase. `TimingProof` observes actual body velocity for stopped
run-out, preserves collider presence/no ColliderDisabled through it and waits
over120render frames after finish. The last periodic rider sample need not be
the terminal stopped frame; do not infer a false failure from that earlier row.

## Scoped acceptance and separate current-workload coverage

The literal technical criterion has positive evidence for all six real cases
with unchanged content/timing/braking and current independent guards. The
coordinator accepts that composed evidence **with its mixed-snapshot scope
stated**; no same-commit/all-six rerun condition is invented. Broader current
complete-race/recovery/combat/engine, human and performance acceptance remains
open separately. The original five-of-six matrix remains false; no raw failure
was erased, altered or retroactively declared a pass.

If the coordinator specifically needs post-query full-course scene execution,
the unrefreshed observations are the five older routes, not a missing timing
function or an absent sixth route. That is additional current-run coverage,
not an unrecorded original same-commit gate. The historical five actual case
walls sum1829.45s (~30.5min); adding the newer528.53s Metro1 gives2357.98s
(~39.3min). Those are workload estimates from functional receipts, not FPS.
Each original race runner has1800s native timeout and a wrapper1850s bound;
all-six theoretical worst case is11100s. No such run has started here.

`workload.json` provides the exact original six command/interface plans should
root authorize fresh coverage. Existing `run_recovery_acceptance.py` supports
`--mode smoke` and `--mode metro1` only; **there is no --mode timing**. General
route timing uses `tools/run_racer_ai_checks.py --case race --timing-lines
--require-complete --frames36000`, unsegmented, fresh labels/isolated state,
clean inherited ROADDASH environment and frozen source/binary fences.
