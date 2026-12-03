# Epic 01 implementation and acceptance — 2026-12-02

This continues the five-agent correction pass on `codex/epic-01-corrections` and
[PR #215](https://github.com/ImadMashhood/RoadDash/pull/215). README is the single
live checklist; the phase epic remains open until every owned acceptance passes.
The prior [81-requirement inspection](../epic01-2026-12-02/VERIFICATION.md) remains
historical evidence, not the current implementation inventory.

## Explicit scope exception

On2026-12-02 the user replied “thats fine ignore that” to the question about a
real Windows launch/input/audio check and human gamepad playtests. These hardware
and gamepad portions are excluded from the current completion scope, while their
original IDs/clauses remain recorded as unverified. This is not a hardware test
pass or a blanket waiver of other human, software, physics or performance gates.

## Integrated changes

- [Authoritative contracts](CONTRACTS.md): engine-independent bounded tick/epoch/
  ID events and actual host-only combat, crash, recovery, finish and bust adapters;
  exactly one accepted result, including zero-fixed-tick retry reset.
- [Active identity](IDENTITY.md): validate and bind real rider/bike/track/handling/
  weapon/rig/adapter metadata, independent cosmetics, preserved aliases/save
  schema/wire protocol, same-tick telemetry refresh.
- [Feature boundaries](FEATURES.md) and [quality budgets](QUALITY.md): actual
  offline compilation excludes network/discovery/NAT/live-voice workers; default
  multiplayer remains enabled. Explicit low/medium/high presentation controls
  preserve collision, populations and simulation.
- [Stand-up placement](RECOVERY.md): complete capsule/support and authored enclosed
  volume admission, unchanged valid roof/car origins, swept bounded local search,
  explicit terminal blocked recovery instead of teleporting through walls.
- [Crash thresholds](THRESHOLDS.md): independent condition contract, preserved
  three-hit balance rule, validated police admission and authenticated extreme
  support impacts using real pre-impact/ballistic motion; one crash episode.
- [Moving AI combat](AI.md): reachable encounters retain actual obstacle forecasts,
  bounded pursuit/live alignment and correct once-only strike completion.
- [Physical compatibility](PHYSICS.md): deterministic collider creation removes
  archetype-dependent contact-side divergence. Scale-independent quaternion
  comparison retains the existing tolerance and adds finite/unit sanity checks.
  Identical physical components with different presentation history also exposed
  backend body/joint ordering dependence. Canonical initialization and an explicit
  per-joint coordinate compatibility option restore the anatomical constraints'
  original sine-half interpretation. The eleven-body baseline retains Modern;
  masses, shapes, limits, motors, damping, CCD and solver settings are unchanged.
  All82 upstream backend unit tests pass, including mixed SIMD lanes and the
  existing Modern near-antipode guard. High-speed ejection remains an enabled
  failing bound, not a successful migration exit.
- [Vehicle profile comparison](VEHICLE_PROFILES.md): original fitted closed-part
  collider prototype with measured full-body contact/vault trajectories. Stock
  boxes remain default; source-intake, tall-car/angular/recovery/user gates stay
  open. Restricted derived hull points remain local and are not embedded.
- `runtime::gameplay` composes nine actual subsystem plugins. Race clock/results,
  racer perception/controls and civilian traffic have separate systems; a shared
  pre-controller observation and explicit deferred-command boundary preserve the
  former drive ordering. The real production actor factory starts a full field,
  traffic and pickups without render assets. Client attachment and interpolation
  live in the presentation plugin. See [actor boundaries](ACTOR_BOUNDARIES.md).
- Opt-in [AI verification](AI.md) records every fixed tick over an exact bounded
  comparison window, with a field manifest, continuity/finite/identity checks and
  separate query-work counters. It covers named state fields, excludes solver,
  hidden planner and NPC state, and makes no full-state determinism claim. Native
  cache comparisons and performance conclusions remain pending execution.

## Verification record

Completed source83 CI: Linux620/1/4 and591/1/4 offline retain#68.
Windows619/2/4 and590/2/4 offline additionally fail resting bracing support;
its byte-hash world/metadata audits also fail after CRLF checkout conversion.
Both full builds/strict compilation and all8 feature jobs pass. These software
failures are not covered by the hardware waiver. Exact results are in
[ci-source83-final.json](ci-source83-final.json) and the timestamped Windows
extract. Checkout byte-preservation now verifies138 hashes under actual
`core.autocrlf=true`; old attributes reproduce9943 versus9532 world bytes.
The support-publication correction and fresh full verification remain pending.

ADR238 checkpoint: all17 stand-up guards pass, including the actual captured
interlocked rig's strict blocked placement and existing3s RecoveryBlocked outcome
without rescue or moved objects. Slope/apex proposals failed their new probes and
are fully reverted; production placement remains identical to b1. The captured
positive expectation was corrected using the exact opposed-face contact proof.
The second moving-crash smoke now initializes actual velocity consistently with
its requested30m/s; original two-remount/contact/time assertions remain intact.
All six corrected native recovery controls and final CPU checks are pending.

ADR237 checkpoint: the render-frame visibility fix and bounded recovery diagnostics
pass the actual-system camera regression and updated workspace checks:622 passed,
one enabled#68 failure, four ignored. Locked debug build, offline all-target check
and declaration audit pass. Final formatting, strict Clippy, locked debug/release builds, offline all-target
compilation and declaration audit pass;22 Python checks and roadmap sync pass.
The new binary’s native moving-camera control passes900frames/374ticks:450
far-visible,450 overlap-hidden,265 far zero-tick frames,0 visibility failures,
0 body overlaps/active contacts, both racers moving. This verifies RFU-RENDER-01.
The clean Fedora/NVIDIA launch plus the current100-cycle regression verifies
P01-010 under the explicit Windows-launch waiver; no Windows hardware pass is
claimed. Counts:274 complete,378 open;69 remain inPart01. Other native checks
remain pending; the detailed source83 record below remains the previous frozen checkpoint.

The current integrated source passes formatting, strict workspace/all-target
Clippy in default and offline modes, and all four feature configurations. The
locked default workspace command returns101: its application library has
**620 passed, one failed, four ignored**. The sole failure is the enabled #68
high-speed anchor separation, **0.16175804 m versus the unchanged0.05 m bound**.
Its angular excess0.031487882 rad, finite state, energy bound and all16 sleepers
pass. The preceding wall case passes0.009747991 m/0.052673936 rad. No failing
result is converted to a successful workspace result.

The separate locked domain/authoring run passes **205 core and66 content** tests,
with one existing core benchmark ignored; both doc-test targets pass. All96
focused actor/model/recovery/authority guards pass, including the unchanged
both-rig1800-tick noArt lifecycle. These are subsets of the application tests,
not extra tests to add to620. The patched backend's separate upstream library
run passes82/82. The full offline application run has591 passed, the same single
high-speed anchor failure, and four ignored. The simulated600-second aggressive
turning soak and locked debug/release builds pass. The declaration/hash audit
passes576 dependency declarations,295 runtime asset records and30 reference
observations;22 Python audit/runner/roadmap checks pass. These are not legal,
Windows-hardware or performance clearances. Exact commands/statuses are in
[final-checks.json](final-checks.json).

The frozen release completes [all18 paired lab cases](final-paired-ragdoll.json)
with finite state. All nine baseline scenarios have exactly the previous measured
anchor/angular bounds and sleep/body counts, as recorded in the
[field comparison](final-baseline-comparison.json); this is not a full-state
bit-identity claim. The three local-only profile tests pass, including36 actual
trajectory cases. Profiles remain explicit opt-in drafts with source/rights,
whole-body/angular/recovery and human acceptance gates open. Native default/baseline landing fixtures and ordinary Hills/Metropolis engagement
pass on that binary. AI-ENGAGE-01 joins the eight verified definition rows in
Part00. P06-006 also passes the independent condition/police/event fixtures
and both native16/11-body landing controls: real0/11m/s contacts stay Riding
without CrashStarted;20m/s starts exactly one crash with finite bodies. The
separate REG-STATIC-01 blocker also passes its unchanged240-case
contact/support guard, default/baseline native Metropolis recovery and geometry
survey. RFU-ENGINE-01 also passes its dependency/toolchain, actual Linux/Windows
locked full-build and strict compilation gates:272 complete,380 open, with71
requirements still in Part01. The exact CI checkpoint is recorded in
[ci-source83-checkpoint.json](ci-source83-checkpoint.json); this is not a green
overall workflow or Windows native hardware receipt. Five of six
recovery controls pass; Valley Low enters RecoveryBlocked after its first
successful remount, during the second crash. That failure remains open and under
diagnosis. Both actor checks and all three geometry/LOD surveys pass; timing and
cache comparisons are pending. [Frozen binary](frozen-release.json).

Remote Linux CI on runtime83 also completes with the same enabled#68 failure:
620 default/591 offline passed, one failed each. Domain/content, paired lab,
strict compilation, simulated soak and subsequent roadmap/content/declaration
audits pass. [Timestamped result extract](ci-source83-linux-results.txt) retains
the failed commands rather than presenting the overall workflow as green.

Historical checkpoint: the first combined default workspace run completed
**593 passed, four failed,
four ignored**. It preserved #68 and exposed three additional regressions:
cosmetic officer identity incorrectly depended on police behavior; assisted road-
height projection was mistaken for physical descent; a moving encounter passed
another rider too closely in the queue regression. These are actual failures,
not waived tests. The final record must include their corrected-source reruns.
The separate domain run passed **195 core and 64 content** tests, with one
existing core benchmark ignored; both doc-test targets passed. The three new
local-only vehicle-profile tests are explicitly ignored without restricted
local hull data; their opt-in matrix is separately documented.

Strict workspace Clippy and formatting passed at the initial integrated
checkpoint. Declaration/hash audit passed: **576 dependencies, 295 runtime asset
records, 30 reference observations**. This does not establish legal clearance,
security auditing, Windows runtime or a measured performance gain.

## Decisions, provenance and remaining gates

ADR224–236 record placement, presentation budgets, adapter ordering, subsystem
phases, encounter envelopes, isolated car profiles, threshold admission, the
actor boundary and KCC transform invalidation. ADR234/235 are explicitly measured
construction-order candidates; their rejected bounds are not successful fixes.
ADR236 records the separate typed coordinate compatibility decision and the
retained high-speed bound. Actual renderer-free recovery and final native checks
remain acceptance conditions, including safe escape from existing own-wreck
overlap without moving the wreck or crossing unrelated solids.
[Repository research](../../third_party/REPOSITORIES.md),
[asset/source ledger](../../third_party/ASSETS.csv) and archived Apache adapter
license retain provenance. Existing unverified car visual-design registrations
remain shipped=false; no proprietary reference source/media is imported.
No new requirement IDs are introduced and future major parts remain deferred.

Final checklist counts, exact executed tests/native receipts, remaining blockers
and git/PR state are updated after the combined verification checkpoint.

## Files and responsibility boundaries

| Area | Principal implementation |
| --- | --- |
| Pure events and authoring | `crates/rr_core/src/events.rs`, `crates/rr_content/src/identity.rs`, crash-threshold/reference/profile validators |
| Native authority and identity | `src/authority.rs`, `src/content.rs`, `src/runtime.rs` |
| Actors and fixed subsystems | `src/actors.rs`, `src/runtime/gameplay.rs`, `src/game/{driving,racing,racer_perception,traffic_driving}.rs` |
| Recovery admission | `src/recovery/standup.rs`, `src/recovery/thresholds.rs`, `content/crash_thresholds.json` |
| Feature/presentation controls | `Cargo.toml`, `src/online/{offline,transport,presentation,voice_preferences}.rs`, `src/quality.rs`, `.github/workflows/ci.yml` |
| Physics compatibility | `vendor/bevy_rapier3d-0.37.0/PATCHES.md`, `vendor/rapier3d-0.36.1/PATCHES.md`, `src/biomechanics/mod.rs` |
| Verification | `src/verification/landing.rs`, `src/racer_ai_survey/authority_digest.rs`, `tools/run_racer_ai_checks.py`, `tools/test_roadmap.py` |
| Local comparisons | `src/vehicle_profiles.rs`, `tools/bake_vehicle_profiles.py`, `tools/verify_reference_calibration.py` |

No new requirement IDs are introduced. README, generated progress/TODO,
TASK_PLACEMENT and GITHUB_TRACKING preserve all652 IDs and completed ownership.
Published runtime source83fbc4cb and subsequent native/build evidence commits
remain historical checkpoints. ADR237 source is committed after its completed
CPU checks and receives a new frozen binary/provenance before native execution.
The integration PR remains draft and unmerged.

ADR237 adds `src/native_acceptance.rs` (opt-in queue/visibility controls),
render-frame occlusion in `src/game.rs`/`src/runtime.rs`, and bounded failure-only
capture in `src/recovery.rs`/`src/recovery/standup.rs`. The actual-system camera
and capture-bound regressions are retained beside their source; no rig definition,
collision shape, force or solver parameter changes.

## Remaining work and next steps

REG-RAGDOLL-01/#68 remains open. Private common-minimum CCD experiments passed
the original bounds but failed independent collision-safety guards; the guarded
variant also missed the original anchor bound. Neither is promoted. Rejected
controls and clear-start Independent dynamic limitations remain research
evidence rather than successful verification; see PHYSICS.md.

Complete the pending frozen-binary recovery, actor, map/LOD, full timing-route and
scoped cache comparisons, then update only the requirements whose entire stated
acceptance passes. Windows compilation CI is independent from actual Windows/
controller input/audio evidence; the latter is now explicitly waived from this
completion scope, as recorded above. Human race/feel/art acceptance, full reference
calibration/source rights and measured performance gates remain open. Do not
start the next major development part or close the epic around these gates.
