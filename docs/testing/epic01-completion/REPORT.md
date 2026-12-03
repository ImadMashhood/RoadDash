# Epic 01 implementation and acceptance — 2026-12-02

This continues the five-agent correction pass on `codex/epic-01-corrections` and
[PR #215](https://github.com/ImadMashhood/RoadDash/pull/215). README is the single
live checklist; the phase epic remains open until every owned acceptance passes.
The prior [81-requirement inspection](../epic01-2026-12-02/VERIFICATION.md) remains
historical evidence, not the current implementation inventory.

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
Part00:269 complete,383 open, with74 requirements still in Part01. The other
native matrices remain pending. [Frozen binary](frozen-release.json).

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
