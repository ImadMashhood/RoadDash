# Production stand-up placement — FOOT-SPAWN-01

Current status: reopened after a new supported-neighbor differential case. The
simple support-order candidate fails an airborne safety control and is rejected.
See [the preserved experiment](recovery-support-order/README.md). Earlier passes
below remain valid but do not complete the requirement.

The real Falling-to-GettingUp path now validates the complete standing capsule
and supporting normal before discarding the physical ragdoll. Its original
position remains the first choice, with the same support-ray origin, range and
floating-point position arithmetic. Clear rooftop and kinematic-car origins
therefore retain their existing world positions rather than being pulled down
to terrain or rejected by a purely horizontal navigation footprint.

The native-invalid-start evidence identifies the actual source building
`LC-S0007-F069-0`: a capsule wholly inside its closed hollow triangle envelope
intersects no triangles, yet cannot leave through the solid walls. Production
admission now rejects the authored enclosed three-dimensional volume below its
exact resident roof. Courtyard holes remain open. Imported Hills buildings use
the same source geometry/translation and only the actually imported building
IDs. Primitive solid structures continue to use actual collider overlap. Model
LOD and visibility do not grant placement authority.

If the original standing volume is blocked, try 32 bounded alternatives in
increasing rings out to three metres. Each requires actual support, full capsule
clearance and a swept prone-body envelope from the physical torso. An invalid
position cannot cross a solid wall simply because an exterior candidate is
clear. No wreck or physical ragdoll transform is changed to manufacture a route.

Failed settled placements retry at most four times per second. After three
seconds of failed supported/invalid placement, end that racer explicitly using
`WasteCause::RecoveryBlocked` and show `RECOVERY BLOCKED / RETRY`. This is an
internal outcome enum, not a serialized save/content/network schema change.
The existing race outcome/results and retry paths own the terminal lifecycle.
Moving airborne bodies reset the blocked watch; bodies more than eight metres
below authored world terrain are explicit invalid states instead of an endless
falling loop. Existing articulated motion/energy, physical settings, valid get-up
animation and recovery controls remain unchanged.

Pure bounded-search, timeout and courtyard admission rules live in
`rr_core::recovery`; the Rapier adapter lives in `src/recovery/standup.rs`.
Actual crash creation and final remount also publish the runtime agent's optional
authoritative crash/recovery contracts through deferred commands.

## Regression fixtures

- Exact source building `LC-S0007-F069-0` with its authored closed resident
  triangle envelope reproduces the old whole-capsule surface-overlap false
  negative; placement is rejected and cannot move through the surrounding wall.
- The same building's real roof keeps the exact centre returned by the previous
  production support-ray/arithmetic path.
- A supported kinematic car roof keeps the exact previous standing centre.
- Hills imported-city admission uses its current local terrain roof, preserves
  above-roof positions and rejects source IDs that were not actually imported.
- A fallen body under a low opening can select a supported local standing volume
  only via a collision-clear prone sweep.
- The real production Falling state inside the source envelope terminates in the
  bounded blocked-recovery outcome, leaves the wreck and corpse unchanged, and
  ordinary retry resets the outcome and removes the old actors.
- Pure tests cover the 33-position search bound, frame-rate-independent grace
  period, airborne release and courtyard holes.

The enclosed fixture injects an invalid physical starting state into the real
production adapter; it does not establish how often ordinary crashes create
that state in native races. Parent owns native final-tree recovery and integrated
checks. No requirement is claimed complete merely by these fixtures.

## P06-006 initial assessment (superseded by later threshold implementation)

This initial assessment preceded the separate [threshold implementation](THRESHOLDS.md).
At that checkpoint, code already separated persistent bike/rider condition (`RaceHealth`)
from combat health, and rivals have `fight_stamina` restored at 120 units/second
with authored per-character capacity and per-weapon attack cost. Accepted
three-direct-hit chains, stagger/swerve, contact-normal severity, two-rider landing
and current police contact policies remain in production. Runtime authoritative
CrashStarted contracts are being implemented separately.

P06-006 still asks for independent player stamina/balance/wobble and bad-landing/
police thresholds beyond those established policies. This stand-up correction
introduces none of those gameplay thresholds: inventing new default values would
change accepted handling/contact behavior. Full threshold/content authoring and
human feel approval remain separate work, not inferred from the new terminal
invalid-placement guard.

## Verification

Focused source-built results are appended after execution. No new dependency,
external source code/media, task ID, physical rig tuning or implicit physics
migration is introduced by this stream. The coordinating agent owns canonical
README/progress/decision/provenance updates and final strict/native verification.

### Executed focused verification

- `cargo test --locked -p rr_core recovery::`: four passed (neutral/manual
  control, bounded local search, grace/airborne reset, courtyard holes).
- Source-built app artifact `recovery::tests --nocapture`: all twelve existing
  recovery regressions passed, including manual foot finish, concave trap return,
  real crash/recovery and manual/auto-seek behavior.
- The initial source-built four new stand-up fixtures passed after correcting
  their setup to enable the real physics pipeline (`Race::Racing`) and attach
  the production `Debris` tags required by ordinary retry cleanup. Initial
  fixture failures are retained; no production assertions were weakened.
- The final five-fixture source rerun, including the imported Hills local-terrain
  roof correction, was blocked by concurrent feature-boundary compile errors in
  `src/runtime.rs` (missing default-feature `replication::NetworkPose` and resulting
  type inference failures). This is **not** counted as a pass. The first four,
  pure rules and existing recovery results above are the executed evidence;
  parent final-tree checks must run the five-fixture suite after feature wiring
  is coherent. [Blocked compile output](logs/standup-final-shared-tree-compile.txt).

[Core rules](logs/recovery-core.txt), [existing recovery](logs/recovery-regressions.txt),
[first four source-built fixtures](logs/standup-first-four.txt),
[initial rejected fixture setup](logs/recovery-initial-fixture-failures.txt).

### Subsequent coherent-tree verification

The source-built default artifact `road_dash-89d3f9659bd90ae0` subsequently
passed **all 22 `recovery::` tests**, including all five stand-up fixtures,
all twelve existing recovery tests, the four new crash-threshold adapter
fixtures and articulation checks. The final Hills roof/nonresident-ID fixture
therefore passes; the earlier blocked feature compile is historical evidence.
[Final recovery output](logs/recovery-final-all.txt).

P06-006's threshold/condition implementation was then completed under the
parent-approved production policy; see [THRESHOLDS.md](THRESHOLDS.md). The initial
assessment above records what was missing before that follow-up, rather than
claiming the new policy was present in the first stand-up pass.

### Later combined source-built checkpoint

After feature wiring and threshold integration, all **22 recovery tests passed**,
including all **five stand-up fixtures** and actual default/baseline physical
landing-admission checks. This supersedes the earlier blocked compile, which is
retained above as history. [Combined recovery output](logs/recovery-final-all.txt).
The final full workspace/native checkpoint remains separately recorded in
[the integration report](REPORT.md).

### Requirement acceptance review — 2026-12-03

FOOT-SPAWN-01 is now verified for its exact objective clauses: the real closed
source-envelope fixture reconstructs the old support-ray/triangle-overlap false
negative and exercises production Falling, bounded blocked handling and retry.
Valid roof/car origins remain bit-exact, and full capsule/prone-sweep geometry
prevents wall crossing. Current17 stand-up guards include the captured16-part
Valley interlock as a strict rejection plus actual three-second terminal outcome
without rescue or wreck movement. Native moving remount controls are retained
in [the current report](REPORT.md). No ordinary-crash incidence estimate, universal
remount guarantee or explanation of the earlier intermittent City failure follows.
The historical observations above remain unchanged.
