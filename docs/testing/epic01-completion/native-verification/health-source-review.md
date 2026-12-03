# RFU-RACE-HEALTH-01 native verification draft — UNAPPLIED / UNRUN

Source: `/tmp/epic01-race-health-proposal/src/verification/race_health.rs`.
Standalone patch: `/tmp/epic01-native-race-health.patch`.
Coordinated human+health patch: `/tmp/epic01-native-human-and-health.patch`.

No shared repository file, build, test, native session or GPU job was changed/run.
Rustfmt parsed only the isolated draft. No acceptance closure is claimed.

## Dispatch coordination

The standalone patch adds only `verification::race_health` and health-* dispatch;
it assumes the current shared source without the separate human patch applied.
Do NOT sequentially apply both standalone dispatch hunks. The combined patch
contains BOTH new verification modules and one match dispatch for human-*, health-*
and existing native acceptance, preserving landing/other smoke precedence. It
uses the latest frozen isolated human module without editing that module again.
Parent should select/review one integrated application after the GPU/source handoff.

## Six proposed per-process native runs

Cases `health-bike`, `health-rider`, `health-river`, each with default anatomy and
`--ragdoll-baseline`. After approval/application/frozen build, clean inherited
ROADDASH variables, use isolated save/settings/log directories and source/binary
hash receipts, then for example:

    ROADDASH_TRACK=hills ROADDASH_VEHICLE=dynamic ROADDASH_RACE_SEED=25 \
      ROADDASH_NATIVE_ACCEPTANCE=health-river FINAL_BINARY --smoke-test

No extra scene/session is run by this proposal. A quiet outer native wall timeout
and raw JSON/logs/PNG retention are required; no timing/performance claim is made.

## Exactly one labelled initial state, then production outcome

All cases use the actual player Dynamic bike, existing Hills scene/fleet and
selected physical rig. One setup after readiness coherently initializes current
Transform/Velocity, Rider motion, BikeState and PoseHistory; no subsequent fixture
pose, force, condition, crash, wasted or splash writes occur. It starts the normal
Race screen only for initial setup. Results and retry transitions are never forced.

- Bike case: real `RaceHealth::damage(100,0)` from100/100, require initial0/100.
- Rider case: real `RaceHealth::damage(0,100)` from100/100, require initial100/0.
- River: initial100/100, zero initial velocity, real RiverSurface-derived point.

Condition exhaustion is a boundary setup, NOT a claim that a native weapon strike
or ordinary crash caused100damage. Existing crash creation legitimately charges
both condition channels afterward; the independent-channel assertion concerns
that initial damage operation, not a false expectation that the other channel
stays100after production crash costs.

Production `recovery::race_outcomes` must set the correct WasteCause and WASTED,
spawn the actual selected16/11-part fall, hide/disable the original chassis and
reach the normal frontend Results state. The observer cannot set those outputs.
It records bounded condition/motion/stage/splash samples and requires actual
selected rig part count, finite bodies and observed terminal actor identities.

## River is real geometry plus natural gravity

The single candidate is the existing bridge-center XZ. Its terrain-height probe
is passed through the ACTUAL `RiverSurface.contact` to obtain the rendered water
level; no private river fields, duplicate water polygon or hidden plane are used.

Initial root height is derived from the actual Dynamic collider's local bounds
(maxY+height above that real waterline). It is explicitly above contact, with ZERO
initial motion/force. A read-only actual collider downward cast rejects an obstructed
entry corridor. There is no alternate candidate/repeated relocation. Real gravity,
vehicle/solver and water detection own entry afterward. At least three distinct
pre-contact airborne/downward fixed observations are required; an initial underwater
pose or synthetic splash cannot pass.

Production must emit exactly one RiverSplash, whose actual world position passes
RiverSurface.contact as that exact surface point. Bike/rider exhaustion must emit
none. AudioCue readers observe production messages without injecting or consuming
another reader's stream. This proves positioned cue publication, not speaker audibility
or a newly approved splash asset license.

## Real rendered results and keyboard retry

The draft requests four primary game-window screenshots via existing Bevy capture:
`initial`, first observed `wasted`, normal `results`, and clean `retry`. JSON records
absolute ticks/render numbers. Initial capture may precede one camera/UI refresh;
it is diagnostic only. WASTED text and actual Frontend Page::Results + AppScreen::Results
are separately observed before retry. Actual screenshot content still needs review.

Results remain visible for30render frames. The fixture then calls the EXISTING
`verification::retry_key` helper: native KeyboardInput press followed by release
on the next render, through normal input buffering/frontend/game reset. It does not
write Controls.restart, call reset directly, or construct the retry result.

Success requires actual100/100, no wasted/player_wasted, Riding stage, no torso/
parts/runner/wreck, original chassis enabled, no remaining OwnedBody for that player,
and every previously observed terminal Entity generation gone. The retry view stays
for30render frames before exit to allow asynchronous capture completion. The outer
runner must validate all PNGs decode and hash them; requested screenshots alone are
not visual proof.2400render watchdog and failed JSON/native exit are explicit.

## Separate causal and regression evidence to retain

These source references must remain separate from the new initial-boundary native
cases; this draft does not replace or newly claim to have executed them:

- `src/game.rs::tests::exhausted_bike_and_rider_each_end_the_race_and_reset_on_restart`:
  both terminal causes and100/100retry through actual game systems.
- `src/world_gen/hills/river.rs::tests::river_contact_ejects_rider_and_emits_one_positioned_splash`:
  existing exact water/cue position and duplicate-outcome guard (underwater boundary,
  not a natural native gravity-entry test).
- River rendered-footprint/deck exclusion/no-hidden-plane tests in that same module.
- `src/weapons.rs::tests::every_family_keeps_identity_through_pickup_strike_and_drop`
  and `src/combat.rs::tests::confirmed_reactions_replace_not_stack_and_misses_pause_recovery_reset_are_safe`:
  confirmed contact condition damage and correct independent channel.
- `src/recovery/thresholds/tests.rs::condition_contract_and_retry_defaults_keep_all_four_values_independent`
  and existing actual physical crash/landing controls: condition/balance/stamina
  separation and production crash path. The damage charge itself remains
  `crash_with_response -> RaceHealth::crash`, not this fixture's authored exhaustion.
- Existing evidence reports `docs/testing/hills-race-outcomes/REPORT.md` and
  `docs/testing/epic01-completion/THRESHOLDS.md`; prior run status stays historical.

## Remaining review / execution gates

Compiler/API/strict Clippy and every native case are UNRUN. The one bridge-center
candidate may legitimately be obstructed or fail the natural-entry/readiness checks;
report that result, do not add a hidden plane, tune forces, weaken splash counts or
relocate until green. Confirm actual native river view/cue, both16/11rig branches,
normal Results frontend and real retry input with retained immutable receipts.

Text-node presence is state evidence, not proof of visible pixels; PNG review is
mandatory. Audio cue publication does not prove speaker output. No full-course,
performance, human-feel, rights or hardware gate is closed by these synthetic cases.
