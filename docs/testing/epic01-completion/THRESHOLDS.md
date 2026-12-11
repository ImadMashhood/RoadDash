# Explicit crash thresholds and independent conditions — P06-006

## Preserved and completed rules

`Rider.conditions()` now exposes four separately stored values: temporary
**balance** (the compatibility `health` field), existing fight stamina,
permanent bike durability and permanent rider condition. Vehicle telemetry adds
this named contract beside its legacy `health` field. Old save/wire fields and
IDs are not renamed. New riders/retry retain their existing initial values.

Existing weapon stamina costs and per-character capacity/regen remain intact.
This pass adds no unarmed-human stamina cost. Existing hit-reaction/wobble,
three-hit loss of balance, mounted swerve/countersteer and recovery remain the
accepted consequence paths; it adds no wobble force or joint/motor adjustment.

`rr_core::crash_thresholds::Policy` explicitly admits confirmed direct strikes
through the accepted shared HitChain. Ordinary direct hits always require
exactly three; the three-second chain and 250 ms duplicate gate remain.
Hits delivered by police use an independent authored limit, defaulting to the
same three and validated in 1..=3 so it cannot raise the mandatory three-hit
ceiling. Kicks retain their existing displacement/condition behavior and do
not advance the punch chain. The existing actual strike clock still consumes
one confirmed contact; no new client adjudication or duplicate effects are added.

`rr_content::crash_thresholds::Config` validates
`content/crash_thresholds.json` version 1. Ordinary limit changes, out-of-range
police admission, low unsafe landing thresholds, invalid support normals and
unknown versions are rejected. `ROADDASH_CRASH_THRESHOLDS=/path/to/config.json`
permits a validated startup comparison; invalid files log the reason and use
the validated production defaults.

## Explicit extreme-landing response

The parent approved enabling the new P06-006 extreme-ground-contact outcome
at the existing **50 km/h (13.888889 m/s)** solid-severity threshold. This is a
new rare crash-entry rule; it is not a claim of identical old extreme-landing
outcomes or new acceptance of changed physical rigs.

Admission requires all of:

- An actual active Rapier pair and solver contact on authored `Ground`.
- An upward surface normal at least cos(45 degrees); walls and grazing normals
  cannot masquerade as floor support.
- **Both** pre-solver impact-normal closing and downward relative vertical
  velocity at least the same 50 km/h threshold. The second guard prevents high
  horizontal ramp speed plus tiny gravity descent from becoming a false landing.

The incoming world vector is the same `BikeState.impact_velocity` sample that
precedes the solver's stop/bounce. Moving-support velocity is subtracted,
including its angular velocity at the real contact point and backend point
velocity when no ECS velocity is supplied. A resting pair, ordinary <=11 m/s
jump/hop, a tangent downhill velocity or a support moving with the rider cannot
trigger solely from total riding speed.

A qualifying landing calls the existing physical crash path with that preserved
incoming vector. No launch, force, teleport, body specification, joint, mass,
motor, damping, muscle or solver tuning is introduced. Both rigs use the same
authored admission; the baseline's eleven body specifications remain unchanged.

Ground events are deduplicated before evaluation and the recovery stage plus
authority journal prevent duplicate crash episodes. `CrashThresholds` retains
at most 128 actual contact observations with tick, racer/support IDs, both world
velocity vectors, support normal, normal closing, downward relative closing and
crash decision. `ROADDASH_TRACE_CONTACTS=1` prints them. These are diagnostics,
not a new persistent replay or network protocol.

## Verification

- `cargo test --locked -p rr_core -p rr_content crash_thresholds`: **4 passed**
  (3 pure rules, 1 authoring validator). Cases cover default ordinary/police
  three-hit chains, duplicates/expiry, independent police limit without changing
  ordinary admission, nonfinite/wall/inactive normals, moving support, opt-out,
  ordinary jump speeds and the fast-ramp false-positive guard.
- `cargo test --locked --lib recovery::thresholds -- --nocapture`: **4 passed**.
  Real active solver-pair fixtures exercise both rigs at cached incoming descent
  0/11/20 m/s, after the body has already settled, proving that a near-zero
  post-solver body velocity does not replace the preserved impact sample.
  Duplicate ground messages emit exactly one actual `CrashStarted`; the selected
  rig upgrades to sixteen bodies in the actual initialization phase, baseline
  remains eleven. Moving-support and authored opt-out cases remain Riding.
- Confirmed production melee uses the default ordinary/police three-hit rule,
  custom police limit two and duplicate chain admission. Independent condition
  contract/reset values are also checked.
- The same source-built default artifact passed **all 22 recovery tests**
  and **all 9 combat tests**, including the existing render-rate contact timing,
  kick semantics and the separately corrected AI completion edge.
- The initial physical suite passed three fixtures and failed a body-count
  assertion made before the real scheduled biomechanics upgrade. The fixture
  was corrected to run that production initialization phase, then all four
  passed; no rig assertions or physical settings were weakened.

[Pure/authoring output](logs/threshold-domain.txt),
[physical output](logs/threshold-physical.txt),
[initial rejected phase setup](logs/threshold-initial-physical.txt),
[all recovery](logs/recovery-final-all.txt), [all combat](logs/combat-final-all.txt).

The physics agent owns the separate native 0/11/20 m/s landing fixture and raw
observations, with both rig flags. Those native results, full locked checks and
paired recovery are recorded by the parent after execution. They are not
claimed from the headless fixtures above. Human extreme-fall feel and broader
hardware/route acceptance remain at their applicable Part 01 exit gates.

## Decision and provenance

Proposed ADR230 rationale: make existing condition/balance independence explicit,
preserve normal combat/handling defaults, and admit only authenticated extreme
vertical ground impacts at the established solid severity. Use the exact same
policy for both rigs; preserve all physical settings, once-only crash authority,
saves/protocols and independent cosmetic/physics identities. Retain an authored
opt-out for controlled comparison and keep human exit acceptance distinct from
technical threshold integration.

New implementation is original repository code/data. No dependency, source/media
import, task ID, save or network schema migration is introduced. Parent owns the
canonical checklist, decision and provenance updates. Source files are the
core/content `crash_thresholds` modules, authored JSON, runtime recovery policy
adapter and tests, confirmed-hit block in `combat.rs`, Rider condition accessor,
and additive telemetry/resource wiring coordinated with the parent.

### Full-suite regression and assisted-motion qualification

The first full integrated application run exposed a real new regression in the
existing complete Valley timing-line/controller test. Native-style contact
tracing reproduced it independently: at tick 4454 the Assisted controller's
road-follow **position correction** generated a world Y sample of -21.132751 m/s
against the test's flat ground plane. The new rule incorrectly called that
physical freefall, causing a DNF instead of the expected solid braking run-out.
The test and its finish/run-out assertions are preserved.

Production admission now additionally requires either the Dynamic adapter's
actual `BikeState` pre-impact cache, or the Assisted adapter's authoritative
ballistic `hop_velocity` to meet the same downward-relative threshold. The
Assisted road-follow transform is not evidence of a gravity-driven fall. This
preserves the new true physical extreme-landing response while excluding a
controller projection artefact; no severity threshold is lowered or disabled.
Contact observations expose the `physical_or_ballistic` admission flag.

A focused actual-contact fixture covers uncached generated Y=-21 m/s with hop
velocity 0/-11 (no crash), and genuine ballistic -20 (qualifies). The shared
app test library is rebuilt with the AI diagnostics and independent cosmetic
identity correction before rerunning these and the unchanged Valley test.

[Original timing failure](logs/regression-timing-before.txt),
[measured false landing](logs/regression-timing-contact-before.txt).
The independent model-skin failure was an identity adapter rejecting the
established officer palette on a non-police physics owner; root corrects the
cosmetic namespace without changing that fixture or the physical rig.
[Original skin failure](logs/regression-skin-before.txt).

The shared source-built default test artifact then passed the **unchanged full
Valley timing/run-out regression**, all **five threshold adapter fixtures**,
all **23 recovery tests**, all **13 model/skin differential tests** (including
full crash/run/remount and officer skin) and all **five live identity tests**.
No timing, clearance, body-count or differential assertion was weakened.

[Timing after qualification](logs/regression-timing-after.txt),
[qualified threshold fixtures](logs/threshold-qualified-physical.txt),
[all recovery after qualification](logs/recovery-qualified-all.txt),
[model differential after identity correction](logs/models-after-identity.txt),
[live identity tests](logs/identity-after-cosmetic.txt).
The queue-contact regression is independently owned by the AI agent; no AI
forecast or queue clearance assertion was changed by this correction.
