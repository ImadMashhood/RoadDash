# Epic 01 ordinary rival combat — 2026-12-02

The ordinary Hills full-course control recorded **zero attacks and zero confirmed
recipient incidents** across all fifteen riders in 22,311 render frames /
368.787 simulation seconds. This was an actual race survey, not a synthetic
encounter. [Compact baseline summary](ai/baseline-hills-summary.json) references
the original native receipt. Pure/physical authored encounters had passed, so
those fixtures alone did not establish ordinary-map fight behavior.

## Diagnosis and implementation

The traffic planner required an ordinary vehicle comfort envelope around the
selected opponent: 0.36 m other-bike half-width plus 1.3 m padding, or 1.66 m.
The unarmed encounter intent requested 1.05 m spacing. Thus production lane
planning rejected the space needed to execute its own authored strikes. A
completed pass could also immediately create a new fixed passing endpoint;
that endpoint took priority over a selected opponent's changing line.

Add a dedicated **selected moving-bike encounter** planner. It keeps the
opponent in every predictive collision check and uses its 0.36 m half-width
plus a conservative 0.38 m own-bike half-width and 0.27 m margin: **1.01 m**.
Only the selected upright bike, travelling at least 12 m/s in the same direction
with at most 6 m/s relative speed and within 40 m, receives this footprint
spacing. Stopped, oncoming, fast-closing and car-sized bodies retain ordinary
padding. All other traffic, resident static sweeps, current/accelerating/final
lane checks and crossing/oncoming forecast horizons remain intact. No body,
hit volume, contact window, damage rule or physical force is changed.

The explicit encounter plan follows the current requested line without storing
a traffic-pass endpoint, and does not reuse a stale held plan. Normal queue
passes keep their persistent memory. The selected opponent's measured lateral
motion is bounded by its current planned endpoint using the existing proxy
contract. Police behavior remains on the ordinary planner.

A pre-strike approach could also persist forever when both bikes reached the
same real terminal speed. Bound approach/alignment to 12 seconds, then use the
existing two-second race cooldown. This permits a 20 m physical catch-up and
lane alignment without inventing extra engine power. Actual strikes retain
their independent four-second exchange limit. Five fighter identities,
retaliation, downed-target rejection and safety braking are unchanged.

ADR228 records the policy scope and clearance rationale in the coordinating
pass. No new task IDs, dependencies, assets, imported source or media were
introduced by this stream. Changes serve AI-ENGAGE-01, RFU-COMBAT-02 and the
related race/queue requirements; user balance acceptance remains separate.

## Executed focused verification

- Isolated `cargo test -p rr_core --locked traffic_avoidance::`: **41 passed**,
  including three new encounter tests. They preserve ordinary comfort behavior,
  reject body overlap, crossing motion, static walls and other traffic, and
  deny narrow spacing to stopped/oncoming/fast-closing/non-bike bodies.
- Isolated `cargo test -p rr_core --locked rival_ai::`: **18 passed**, including
  the new pre-strike timeout/cooldown test and existing actual-exchange limits.
- Isolated strict core Clippy with all targets: passed.
- `cargo test --locked --lib physical_unarmed_fighter_aligns_across_lanes --
  --nocapture`: passed. Two normal solid dynamic bikes begin 20 m apart and
  3.5 m across lanes, with no injected attack/contact messages. The fighter
  issues an authored attack and the target records a confirmed incident.
  At contact: 0.975 m longitudinal separation, 1.174 m lateral separation,
  44.97 / 42.71 m/s speeds; closest sampled lateral gap is 1.127 m.
- The source-built default library executable then ran all
  `game::racer_ai_tests::`: **18 passed** in 11.21 seconds, covering both real
  oncoming-car maps, stationary queues, return merges, launch, real strike
  variants, Medium recovery and the new moving across-lane encounter.

[Core tests](ai/core.log), [core Clippy](ai/core-clippy.log),
[mind tests](ai/mind.log), [final physical suite](ai/physical-suite-final.log),
[new physical encounter](ai/ordinary-after.log).

The initial pre-fix exploratory test used a different roster pair (fighter 1 /
rider 2). It recorded zero attacks after 30 seconds, with a growing 28.8 m gap
and both engines near 44.8 m/s. That pair lacked real engine headroom, so it is
not presented as an identical-pair before/after success. The final 20 m fixture
uses the already established achievable fighter 10 / rider 14 matchup, adds a
3.5 m lateral approach and unarmed contact. The pre-fix ordinary full-course
zero-contact receipt and the pure planner comfort-versus-footprint regression
supply the independent reproduction evidence.

The first concurrent offline feature compile saw a stale pre-API core artifact
while compiling the new driver call. It failed to resolve `plan_encounter`.
The source exports that function; the dependency-ordered rebuild is separate
from this focused test result. Parent owns the final all-feature locked checks.

## Additional native-roster two-AI regression

`cargo test --locked --lib native_roster_pair_seven_and_five -- --nocapture`
passes both initial conditions for the native fighter 7 / nonfighter 5 pair:
0.1 m longitudinal separation and either 3.5 m or 6.1 m lateral separation.
Both actors keep their native profiles, roster equipment (rolling pin/unarmed)
and actual autonomous controllers. There is no player actor, held input,
injected target/attack/contact, ongoing velocity override or extra force.
Both cases produce one authored attack and a confirmed recipient incident.
Contact longitudinal gaps are 0.180 / 0.361 m, lateral gaps 2.080 / 2.077 m,
and speeds 37.8 / 40.9 m/s respectively. [Source-built log](ai/native-pair.log).
This avoids masking the ordinary moving victim with a scripted player. No
bilateral or global bike-padding change was necessary. It is a straight physical
adapter fixture, so real map geometry and ordinary native contact frequency
remain independently checked below.

## Follow-up: incoming pairs and completed clocks

The first frozen native candidate demonstrated that physical hit fixtures still
were insufficient. The Hills window had zero attempts; the Metropolis window
had three attempts and one confirmed incident but encountered a real audio
stream error. Both results are preserved below rather than called acceptance.

One additional selected pair can now be observed from the immutable fixed-tick
snapshot: a proactive fighter actually targeting this moving nonfighter,
within 8 m longitudinally / 4.5 m laterally, at least 12 m/s each and at most
6 m/s relative speed. Flee, human-controlled and police paths are excluded.
The pure rule is `rr_core::rival_ai::incoming_encounter`. The recipient receives
no fight target, requested line or chase pace. Its existing requested race
intent is checked with the same measured pair footprint; every other vehicle,
static sweep and current/projected-lane safety check remains. A comfort-only
held endpoint can be released when the recipient's own requested intent is
fully clear. Stopped, oncoming and fast-closing traffic keep ordinary spacing.

A selected nearby moving opponent also uses the **existing** urgent lane-intent
tracking rate already used for avoidance. Actual `lane_steering` remains
unchanged: the same gradual ramp, steering cap and shared vehicle force apply.
This corrects the extra patience-induced intent delay without tuning the player,
engine, physical rig or hit volumes.

The decisive lifecycle defect was in combat schedule advancement. A retained
completed animation clock called `finish_exchange` on every later tick, so it
could repeatedly cancel new encounters requiring alignment. A new already-in-
range attack could replace it before advancement, so this was not an absolute
one-attack-ever prohibition. Guard the **edge** crossing `contact_end + 0.08 s`.
The original completion still releases its encounter once per ADR175; retained
visual clocks, strike timing, contact adjudication and event dedup remain.

The new actual schedule regression fails before this guard: after completion
and a 2.1 s race cooldown, a newly selected moving target is canceled by the
old clock. It passes afterward while verifying the original once-only release
and retained consumed clock. [Before](ai/old-clock-before.log),
[after](ai/old-clock-after.log).

The trace-derived Hills 13/9 fixture initially demanded a guaranteed hit.
Actual limb/world contact-window evidence showed a legitimate marginal kick
miss (about 1.56–1.61 m lateral root separation, nearly parallel headings,
no recipient immunity). That provisional expectation was therefore corrected
into an **outcome measurement**, not enforced by widening geometry or forcing
contact. It now requires an actual authored attempt, an authoritative Hit or
Miss result and forward progress. The measured result is one real Miss. The
original expectation and failed runs remain in
[the trace evidence](ai/hills-trace-original-expectation.log) and
[actual limb samples](ai/hills-trace-contact-geometry.log). Existing successful
20 m and 7/5 actual-hit assertions are unchanged. Ordinary native Hills still
requires independently confirmed real contacts.

Latest focused code checks after these changes:

- `cargo test --locked --lib game::racer_ai_tests:: -- --nocapture`: **20 passed**.
- `cargo test --locked --lib combat::tests:: -- --nocapture`: **8 passed**,
  including old-clock lifecycle and real 30/60/120/144 Hz strike timing/dedup.
- `cargo test -p rr_core --locked`: **195 passed, one existing ignored**;
  strict core all-target Clippy passed in the isolated target directory.
- Incoming-pair and encounter safety subset: **4 passed**. The ordinary
  comfort policy still brakes/separates; the scoped incoming path preserves
  the recipient's requested cruise without inventing a chase pace or line.
- `git diff --check`: checked after formatting owned files. Parent owns final
  integrated workspace/feature/native verification.

[Final physical suite](ai/physical-final.log), [combat](ai/combat-final.log),
[core](ai/core-final.log), [core Clippy](ai/core-clippy-final.log),
[incoming safety](ai/incoming-core.log). An initial concurrent build failed in
new `vehicle_profiles.rs` AABB test code; the corrected tree was then rebuilt
and the suites above passed. [Failed compile retained](ai/concurrent-vehicle-profile-compile.log).

## Native ordinary-map verification

First frozen candidate SHA256:
`4ce9e8726b4d095dd175f25a46fa8df707fddacfc41510adc7eb794a30341ea1`.
Both runs used seed 25, high production quality and default dispatch, with all
inherited `ROADDASH_` overrides removed and isolated saves/settings/logs.
[Provenance](ai/native/provenance.json) records exact commands, source hashes,
Fedora 44 / RTX 3080 driver 620.70.06 and binary identity.

| Map | Actual race window | AI attempt maxima | Confirmed incident maxima | Result |
| --- | --- | ---: | ---: | --- |
| Hills | 7,200 frames / 116.994 sim s | 0 | 0 | Clean functional exit, contact acceptance fails |
| Metropolis | 7,200 frames / 116.994 sim s | 3 | 1 | Process exits normally; runner rejects real Rodio buffer underrun/overrun ERROR |

These are unteleported ordinary races; neither completes the full course.
Metropolis attempts were IDs 3, 4 and 13; recipient ID 2 recorded one confirmed
incident. Audio failure is not waived or labeled a clean pass. Compilation
contention was present, so no frame-time/performance improvement is claimed,
and its contribution to the underrun is not established.
[Hills summary](ai/native/hills-summary.json),
[Metropolis summary](ai/native/metro-summary.json),
[Hills log](ai/native/hills-native.log), [Metro log](ai/native/metro-native.log).

A fresh frozen release and quiet ordinary-map reruns are required after the
incoming, urgency and clock corrections. No full-course balance, performance
gain or human approval is inferred from these windows or physical fixtures.

## Queue handoff regression investigation

The unchanged `crawling_rider_queue_passes_without_a_car_trigger` physical
fixture exposed an unsafe post-encounter handoff. Both AI riders selected one
another; the initial trace also showed inward steering continuing while its
lateral velocity could already traverse the remaining alignment distance.
A bounded steering goal now subtracts the existing 0.4-second unwind forecast
using both bodies' measured velocity in the same road frame. The result stays
inside the current-to-approved-goal interval; it adds no force or clearance.
The three pure alignment tests pass. This alone improved the minimum physical
separation from 0.729 m to 0.871 m, so it did **not** resolve the regression.

The follow-up trace identified the actual unsafe handoff: after both targets
became `None`, the car-only clear-road preview requested lane -1.36 from lane
1.26 while another upright rider remained alongside at lane 0.10. Ahead-only
queue admission excluded that rider. The clear-road return now also validates
all upright rider proxies with the existing full retained-plan trajectory
forecast. This preserves the ordinary 1.3 m padding and existing planner
fallback, rather than adding a special combat exclusion. A pure reproduction
of the measured rear/alongside geometry passes. Physical verification remains
pending until the integrated library rebuild completes; the existing health,
progress and >1.2 m physical clearance assertions are unchanged.

The integrated causal handoff rerun passes unchanged: minimum rider separation
2.262 m with the crawling bike, 11.775 m between racers with the crawling car,
and 2.428 m car clearance. All health, Riding, passing and sustained-progress
assertions pass. This result used the pre-extraction controller pipeline;
subsequent cadence/system extraction still requires the integrated rerun.
[Handoff run](ai/queue-handoff.log). Temporary diagnostic captures are retained
in `queue-original-diagnostic.log`, `queue-entry-diagnostic.log` and
`queue-unwind-diagnostic.log`; they do not change fixture predicates.

## All-map perception and live safety cadence

`game/racer_perception.rs` now installs an actual `RacerPerceptionPlugin`
FixedUpdate system in the ordered `DriveSet::Perception` phase, after the race
clock and before racer control. It performs staggered target acquisition at the
production 10 Hz cadence across Hills, Metropolis, Valley and City. Only the
selected identity crosses that boundary. Confirmed incidents invalidate the
perception wait; each 60 Hz control tick uses the current observed position,
velocity, downed state and corridor eligibility. It never steers from held
perception coordinates. The immutable `ai_work::Cadence` resource carries only
phase configuration; the mutable collision forecast/cache remains local to the
controller. Existing 20/60 Hz diagnostic controls remain available.

All maps now stagger retained traffic/encounter plans. Before every reuse,
current dynamic forecasts, current selected-moving-bike eligibility, route,
requested goal and bounds are revalidated. The actual resident static sweep
also runs on every authoritative tick, including ordinary clear-road returns.
A new obstacle, moving-body crossing, changed encounter identity or unsafe
held line triggers an immediate full search. Current steering/physical forces
remain 60 Hz; incoming targets retain their own normal race intention.

Pure core suite after these changes: 200 passed, one existing ignored control.
New tests cover sampled acquisition versus live target movement, immediate
invalidation of downed targets, confirmed-incident wakeup and restoring ordinary
margins when a held moving encounter loses eligibility.
[Core cadence suite](ai/core-cadence.log). A new four-map physical fixture checks
actual safe reuse, then installs a resident wall between scheduled search ticks
and requires immediate rejection; integrated physical results are pending.

### Integrated cadence differentials and corrections

The first integrated cadence suite passed the all-map wall test and queue
clearance, but failed three existing contact fixtures. These failures remain
published in `physical-cadence.log`; assertions were not relaxed. A 60 Hz
control also reproduced contact/alignment failures, so cadence alone was not a
sufficient explanation. The unwind correction is now limited to actual mutual
pursuit (each selected identity points to the other), matching the causal queue
trace; one-sided incoming recipients keep the original proven controller.

The instrumented 20 m fixture identifies the reciprocal horizon mismatch:
while fighter 10 actually selected 14, at tick 210 / 15.85 m gap recipient 14
requested lane -2.348 instead of its normal 1.36. At tick 390 / 9.19 m gap it
requested lane 8.85, still outside the former 8 m incoming gate. ADR228 now
mirrors exactly the attacker's existing retained station window using a shared
pure predicate: target minus attacker in [-8,40), expressed reciprocally for
the recipient. Upright motion, selected identity, corridor, relative speed,
flee exclusions, actual bike geometry and every other hazard remain required.
[Original incoming trace](ai/unarmed-incoming-before.log).

The far 7/5 fixture separately exposed infinite lateral extrapolation of an
ordinary unselected AI rider. Its real plan ended at lane -2.72, but proxies
without an encounter partner discarded that endpoint, projecting the measured
convergence across the entire road and forcing the other rider to lane 8.85.
Every actual AI plan endpoint now bounds that measured prediction; changing a
goal behind current velocity still retains outward motion. Humans with no AI
plan retain unbounded measured motion. The pure reproduction and unchanged
physical 7/5 near/far fixtures now pass: both produce one real attempt and one
confirmed incident, including the 6.1 m starting lateral case at 0.497 m gap /
2.083 m lateral, speeds 42.22 / 42.34 m/s. Queue clearance still passes.
[Before](ai/sevenfive-incoming-before.log), [endpoint correction](ai/sevenfive-endpoint.log).

Held non-avoiding encounter decisions now translate their approved offset with
the live selected target/own requested line before fresh 60 Hz dynamic and
static validation. Acquisition wakes once on the real low-speed to >=12 m/s
transition, so a newly moving rider need not steer a stale parked intent until
the next staggered phase. The perception output identity is included in the
pre-controller safety snapshot immediately; Flee never publishes a combat
victim. These latest corrections require the final integrated physical rerun.
The pure suite through the reciprocal window/motion-wakeup change passes
205 tests with one existing ignored test; the later identity getter is covered
by the upcoming integrated build.

## Final integrated physical gates before native release

The final focused artifact passes **22 physical AI tests, 10 combat tests and
the queue control**. No new requirement IDs were introduced. Production bike
collision shapes, forces, rig parameters, human attacks and the actual melee
resolver remain unchanged. Parent owns fresh strict workspace/feature checks
and the release binary; native verification below is still required.

[22 physical tests](ai/physical-release-gates.log),
[10 combat tests](ai/combat-release-gates.log),
[queue](ai/queue-release-gates.log).

The authored-contact admission now uses the same existing limb/body Sweep and
fixed clip clock as actual resolution, evaluated at the scheduler's fixed ages.
It predicts authoritative root poses with measured world velocities and uses
the target's actual fixed `Animator.current` pose (the same source as the
resolver), including tuck/weapon stance. `AuthorityMotionPlugin` and the required
Animator exist in renderer-free simulation; no render interpolation is read.
The shared existing generous direct envelope is a broad phase, not an expanded
hit volume. Every admitted attack still needs actual contact and line of sight.

The measured early kick falsely borrowed continued inward lateral motion.
Its actual angular velocities were zero; adding an angle threshold would not
address the trace. Kick admission now requires possible contact both under
measured motion and with the present relative lateral alignment held, preserving
forward/vertical motion in the prediction. Punch admission uses the exact
measured-motion Sweep with the actual fixed target pose. The captured pure
regression proves the former measured-only kick prediction is true while the
current-alignment predicate is false, and later real alignment is admitted.
The unchanged close kick fixture now generates one confirmed attack.
[Measured phase](ai/close-contact-phase.log), [captured regression and contact suite](ai/combat-release-gates.log).

The former positive punch subcase used fighter 1 and faster rider 2 starting
0.4 m ahead / 1.8 m lateral apart at 38 m/s. With proper safety, rider 2 holds
its own safe line instead of crossing into the pursuer. Fighter 1 remains at
full throttle, but the gap grows to 2.342 m before hands align; this pair has no
earned physical catch-up headroom. Removing the kick-only held predicate still
admits no valid hand contact. That **exact original scene is retained** as a
strict negative test requiring zero attempts, zero incidents, healthy Riding
bodies and forward progress. The red positive expectation is preserved in
[punch-fullmotion-scope.log](ai/punch-fullmotion-scope.log).
The positive punch clip subcase now starts real roster riders 10/14 inside the
authored hand range (same station, 1.2 m lateral); both normal AI controllers
remain live. It records one actual confirmed punch at -0.007 m gap / 1.196 m
lateral. Existing punch hit-chain and non-kick reaction assertions remain strict.
This is an explicit fixture-authoring correction, not an identical-before/after
claim or increased engine/headroom/hit geometry.

The pure crawling-queue control explicitly defers combat acquisition and attack
for the fixture using a decision-only window. Intentional working melee had
otherwise produced the observed 66.667 health after one real punch, which cannot
satisfy its collision-health invariant. A resident inner barrier also makes its
existing mandatory outer-pass predicate physically necessary; without it the
third rider can safely drain the queue via an inner lane. Every original
health=100, Riding, >1.2 m rider clearance, >2 m car clearance, corridor, sustained
outer-pass and forward-progress assertion remains unchanged. Final bike-case
minimum is 2.483 m with sustained outer ticks [527,424,224]; car clearance is
2.330 m with outer ticks [394,858,669]. The intentional-melee and free-inner-route
red receipts remain in `queue-aligned-forecast.log`, `queue-final-verified.log`
and `queue-locomotion-control.log`. No production combat acquisition is disabled.

Active handoff coverage is separate and unsuppressed: the real 20 m fighter10 /
rider14 fixture now runs four seconds beyond confirmed contact. It observes a
completed strike followed by no offensive target and normal Race or legitimate
Flee-at-pace behavior, requires each body to advance >80 m after contact, and
checks every tick for **zero actual Rapier bike-pair solver contacts and zero
exact Parry bike-shape overlap**. Existing real-attempt/confirmed-hit assertions
remain. The captured Hills13/9 fixture records a legitimate authored bike hit
under the corrected forecast and continues until its original >2500 m progress
assertions are fulfilled; it accepts either real Hit or Miss and never forces
one outcome. These fixtures plus unchanged 7/5 near/far confirmed-hit cases
cover active combat rather than using the locomotion control as a substitute.

## Frozen native protocol (pending final binary)

Run ordinary unteleported seed-25 Hills and Metropolis 7,200-frame windows
first at production High/default dispatch, with inherited `ROADDASH_` overrides
removed and isolated saves/settings/logs. Require real attempts and confirmed
incidents and preserve any runtime/audio errors. Then run actual complete timing
routes Hills0/1, Metropolis0/1, Valley0 and City0, bounded at 36,000 frames with
`--timing-lines --require-complete`. Official result retention comes from the
authority journal plus actual start/finish crossings, solid stopped run-out and
no exceptional rescue, rather than an injected finish or synthetic segment.

Paired default/baseline High recovery controls on Hills and Metropolis, Low
Valley and Medium City controls follow. Actual Metropolis actor smoke controls
run with both default and baseline rigs, then the Metropolis/legacy LOD surveys. A matched current-binary Hills static-cache on/off pair is a sampled
partial authority/cast control, not full physical-state hash or performance
acceptance. Root finishes CPU checks/controls and two landing fixtures before
exclusive GPU handoff. No concurrent compilation is permitted during the quiet
native window. The frozen binary SHA, source-file fingerprint, commands,
platform, raw native logs, **full raw numeric racer-ai JSON**, receipts and
compact summaries are retained under `ai/<release-tag>-native`; PNGs and profiler
JSONL remain local. Human fight balance, broad performance, hardware/platform
coverage and legal/distribution gates are independent of functional receipts.

### Optional fixed-tick comparison receipt (source ready, native pending)

`tools/run_racer_ai_checks.py --authority-ticks N` opts an unteleported race into a bounded 180–36,000 fixed-tick window. The observer begins on the first actual Racing tick, reads `FixedPostUpdate` after fixed physics and authority publication, and waits for exactly N ticks even after a rider finishes. Absolute clock/epoch/authority-sequence values remain metadata; comparison uses capture-relative indices. Missing bodies/semantic traffic IDs, duplicate semantic keys, nonfinite fields, gaps and record truncation invalidate the receipt. An actual phase stop reports an incomplete window rather than manufacturing ticks.

`authority_digest` embeds the explicit field manifest and exclusions in the raw numeric JSON. Version 1 sorts racer IDs, traffic IDs and recovery body roles/part indices and hashes canonical little-endian words, raw f32 bits and record lengths with FNV-1a64. This is a same-binary diagnostic, with no security or cross-platform determinism guarantee. It observes authoritative root poses/velocities, listed racer/drive/recovery fields and owned recovery bodies, listed bike fields, race fields and civilian traffic roots. It excludes solver/manifold/warm-start state, RNG, hidden AI memories, other NPC/police/animal bodies, trailers, inventory/strike internals and several recovery internals. Equal hashes cannot establish equality of those excluded fields or full-world determinism.

A read-only FixedPre baseline and FixedPost difference also accumulate exact `ai_work` counters and timings for each captured tick. These intentionally remain outside the gameplay digest because cache-enabled and cache-disabled work should differ. The native extra-run script now requests a 24,000-tick Hills pair to extend beyond the historically observed late divergence, copies both raw reports, compares every covered digest and reports the first mismatch, differing initial global clocks, work counters and process wall/user/system times. Those process times include startup/rendering/I/O and do not establish an FPS or broad hardware claim. No final candidate native pair has run yet.

Seven lightweight fake-process Python tests pass, including incomplete/missing/gapped/truncated/duplicate-key receipts. Three Rust tests passed directly against the combined `road_dash-16177445c288376c` artifact: canonical ordering with pose/input sensitivity; duplicate/nonfinite detection; and an actual FixedPost read-only observer reading completed FixedUpdate motion without modifying the body. Logs: `ai/authority-digest-tests.log` and `ai/authority-runner-tests.log`. The final native pair remains pending the parent's final build and GPU handoff.

### Accepted-source ordinary native engagement (2026-12-03 UTC)

The exact frozen `final-road-dash` SHA-256 `e5cd910e10b22c2bf33a19a49184b2518582c3961218390a3f177a4ccc5bdce9`, source commit `83fbc4cbb32319d606d47959e923c7172a151963`, passed both ordinary unteleported seed-25 native windows with production High and default dispatch. Each recorded 7,200 frames and 116.993843 simulated race seconds. Hills recorded attack-serial maxima sum 6 and confirmed-incident maxima sum 4; Metropolis recorded sums 5 and 4. These are the named raw rider metrics, not deduplicated counts of unique contact events. Both exited 0 with no runtime ERROR and no rescues. Neither short window finished the race; neither proves full-race balance or human feel.

Full numeric samples, native logs, runner receipts, source-file hashes and exact commands are preserved in `ai/accepted-native/provenance.json` and the map-specific files in that directory. The live renderer reported High/MSAA4/2048 shadows on the local RTX3080 Vulkan adapter. No frame-time or wider hardware claim is made. These positive final-source results replace the old zero-hit Hills window as current engagement evidence; the earlier native failures and audio error remain historical receipts. GPU ownership was released after Metropolis at the parent's requested boundary before recovery, timing, surveys or cache comparison; those gates remain pending.

### Accepted-source native recovery and actor controls (partial)

On the same e5/83 frozen binary, five of six recovery controls passed with actual completion markers, exit 0 and no runtime ERROR: Metropolis and Hills default+baseline at High, and City default at Medium. Valley default at Low failed honestly: first remount succeeded with zero pickup error, but the second hill-crash recovery ended in `Falling`, `wasted=RecoveryBlocked`, speed zero at station 6324.228m, then the original 6,000-frame smoke timeout panicked. No successful smoke-metrics JSON was produced for that failure. Its complete log, receipt and preserved performance log remain available; it does not count as a passing recovery control or a rendering/audio-only failure.

Both Metropolis actor controls (default and baseline, High) then passed the real `Actor smoke passed:` check with exit 0 and no runtime ERROR. Full raw actor JSON reports and logs are copied in `ai/accepted-native`. The parent requested read-only diagnosis of the Valley failure and a hold before long timing/cache runs; independent metro/legacy LOD surveys are being completed on this unchanged binary. No production workaround, forced rescue or timeout relaxation has been applied.

The independent survey stage then completed on the same frozen binary: Metropolis emitted its numeric geometry/placement/pedestrian/facade reports and exited 0; City and Valley LOD surveys explicitly passed, with 387 and 54 direct crossfades respectively. All three had no runtime ERROR. These are the recorded geometry/lifecycle observations, not human art approval or frame-time/hardware certification. Full raw reports are copied beside `survey-provenance.json`. GPU ownership was released again before timing/cache while the Valley recovery blockage is diagnosed.

### Moving-camera visibility and opt-in native scenarios (source complete)

A real zero-fixed-tick defect was reproduced through the production `camera_occlusion` system: an overlapping camera set a mounted rival Hidden, then moving the camera outside 1.4m without a physics tick left that rival Hidden. `ai/camera-zero-tick-before.log` records the strict failure. The correction assigns mounted rival visibility on every rendered frame, preserves Hidden for non-Riding recovery roots, reads the same interpolated/network displayed pose as presentation, and runs after the final chase-camera update before visibility propagation. It writes only Visibility; authoritative transforms, collision and combat stay unchanged. The unchanged strict test now passes, including the recovering-root exclusion (`ai/camera-zero-tick-after.log`).

The dedicated `src/native_acceptance.rs` exposes two explicit `--smoke-test` scenarios via `ROADDASH_NATIVE_ACCEPTANCE`, rejecting unknown values. `escape-retry` places the real Hills racers7/14 near the reported4360m location, seals the corridor with resident fixture fences and real semitrailers, observes an eight-second sealed negative, and changes only the trucks' cruise requests for release. Real traffic and racer controllers own subsequent movement. It requires a no-route witness with the existing escape sweep radius, inactive unavailable escape, later progress, healthy/Riding state, actual shape-overlap/contact absence and genuine truck movement. This is a synthetic reproduction of the documented scenario, not an exact replay of historical collider/recovery state that was never recorded.

`following-visibility` drives real racers while moving only the presentation camera through1.2m/2.0m distances at a144Hz rendered simulation clock over the existing60Hz physics. It observes the actual registered production visibility system, descendant `ViewVisibility`, moving-racer progress, overlap/contact absence, zero-fixed-tick renders, near hidden/far visible counts and a visible-mesh census; it requests three rendered captures. Entity counts are a recorded render census, not GPU timing or broad frame-budget certification. Both scenarios defer combat only in their explicit locomotion/visibility control setup; independently verified active-combat fixtures remain unchanged.

Final-source formatting, strict workspace/all-target Clippy, debug/release builds, offline all-target check and declaration audit pass. The final workspace run records622 passing, one failing and four ignored application tests; the sole enabled failure is the retained #68 high-speed anchor error. Camera, failure-capture, models/recovery, authority and AI controls pass within that run. See `visibility-final-checks.json` and `logs/visibility-*-final.txt`; initial fixture lint failures remain preserved rather than being reported as passes. Targeted native scenario receipts and the new Valley failure capture remain pending the new frozen binary/source commit.

### Native camera proof and retained queue failure — source b1aa4f6d

The separate frozen `renderfix-road-dash` SHA-256 `392224e63534b8e9e31e72e35f67231989c73b3b5e2291200f97bf1f6d7c34d6`, source `b1aa4f6dbec77ac402d0ab904a351a24ea9abda4`, passed `following-visibility`:900 render frames/374 fixed ticks,450 far-visible and450 near-hidden frames,265 far frames without a fixed tick, zero visibility failures, genuinely moving followers and zero observed physical overlaps/active contacts. Native exit0 and no runtime ERROR. I inspected the requested local captures: the rider is visibly rendered at2.0m and hidden at1.2m overlap. Maximum visible-mesh census was11,159; this is an observed geometry/entity cost, not a GPU/frame-rate certification. The actual scenario starts near Hills1200m; the shared raw report's generic `limits` string incorrectly mentions4360m (the escape scenario's station), while the raw sampled progress and explicit fixture name identify the visibility case correctly. The original hashed raw report is preserved unchanged.

The escape-retry scenario on that same binary failed its strict current predicates, and remains failed: unavailable escape/sealed safety and real truck movement passed;84 overlap and1,268 active-contact observations remain unexplained. Contrary to a shorthand interpretation of `progress_ok=false`, both racers DID resume and reached4478/4475m at13.2/13.4m/s by tick1200. The final tick2280 observed4575/4571m, with rider7 slowed below the strict final5m/s condition near a later obstacle. No existing predicate or geometry was weakened. The following source adds only bounded contact identity/parent-role diagnostics to distinguish actual walls/vehicles from ground-role inheritance before drawing a causal conclusion. Full raw reports/logs/receipts remain in `ai/renderfix-targeted-native`.

Three quiet Valley Low capture-only repeats on sourceb1 produced FAIL/PASS/FAIL. Both failures reproduce the same station6324.228m Falling/RecoveryBlocked state and emit the bounded terminal trace; the passing case genuinely completes both remounts. All three outcomes are preserved in `ai/renderfix-valley-capture`; no immediate per-candidate trace flag, rescue injection or timeout relaxation was used. A subsequent captured-road/16-body/wreck slope regression remains RED on the first minimal candidate (`native/valley-investigation/captured-slope-first-test.txt`); no runtime fix or subsequent native matrix is claimed from that candidate.

### Confirmed downhill stop-intent defect and physical correction

The source9c semantic replay identified real early contact with the fixture semitrailer, not a ground-child classification error: racer7 reached an active pair with `TrafficId90000`, `Ground=false`, at tick222/station4360.676, before release at tick480. Its compound rear bound was-13.477m. That run recorded274 active-contact observations and zero shape overlaps. The published source9c raw report remains a strict failure, including its independent late final-speed veto.

The actual old cause is the unbraked coasting band on the steep grade. The old zero-plan branch already disabled throttle for nonnegative speed; a zero-amount throttle flag was an initial hypothesis, not the measured cause. Coasting drag is bounded by the accepted vehicle law, while the AI waited until its existing0.25m/s overspeed band to request service braking. No vehicle law, player input, mass, force, motor, collider or clearance margin changed.

`rr_core::pursuit::hold_for_traffic` now classifies only explicit stopped avoidance plans. The adapter ORs that hold into traffic braking and disables throttle for the hold. Every positive-speed plan retains the old0.25m/s overspeed and0.05m/s throttle comparisons. Existing backing and escape overrides still own reverse; holding never creates a reverse state. Full launch throttle remains conditional on permitted drive.

The new real authored Hills-grade/two-semitrailer physical regression reproduced279 active contacts over the eight-second sealed phase before the correction, then zero contacts/overlaps after it, with the same960 blocked-plan observations. Both actual controllers then resumed healthy/Riding after only the real trucks' cruise requests were released. Red/green logs: `ai/grade-stop-before.txt`, `ai/grade-stop-after.txt`. This proves the bounded hold/release scene, not all later native traffic. All existing native fixture geometry/predicates, including its currently unmet late final-speed condition, remain unchanged.

Focused gates pass:23 physical AI tests,8 combat plus2 contact-geometry tests, original crawling/predictive queue controls and205 rr_core tests (one existing ignored). Exact commands/results: `ai/grade-stop-focused-checks.json`. Required full-source checks and a new frozen native identity replay are pending; no full Hills queue closure or broad performance claim follows from the focused pass alone.

### Released queue replay, static forecast and moving-headway correction (candidate)

Sourcea86/frozen`hold-road-dash` removed the early stopped-truck contact, but did not pass the full native queue:37 contact/36 overlap observations remained after release. First contact was rider7 with moving semitrailer90000 at tick1099/station4463; rider14 subsequently contacted the real fixture fence. All final progress/speed predicates now passed, but physical contact predicates remained failed. The complete raw report and semantic contact records in`ai/finala86-targeted-native` are retained unchanged.

The captured fence state at station4450.679, lane-1.055, goal-7.35 and control speed19.715 exposed a forecast mismatch: static admission used a hardcoded0.6m/s lateral path while the actual controller used the existing exponential`lane_at` curve. Production now queries that same pure curve using current control speed, plus measured sideways momentum through its existing0.4s unwind interval. Both paths keep the original0.65m query ball, same static filtering and real shared/full Rapier queries. The exact authored Hills fences reject the outside path and a drifting braking path; the clear interior remains allowed, with shared/full parity. Strict red/green receipts:`ai/static-fence-before.txt`,`ai/static-fence-after.txt`. No controller force, goal, wall geometry or clearance margin changed.

The moving-semitrailer fallback separately clamped a negative current headway deficit to zero before braking arithmetic, merely matching an already too-close moving leader. Retaining that signed deficit restores separation with the unchanged stopping coefficients. The first unrestricted candidate passed206 core tests but failed two unchanged physical combat fixtures (22/24): it applied current longitudinal following headway to laterally distant future crossings and rear conflicts. Those failures and old-clamp isolation controls are preserved in`ai/unscoped-headway-*` and`ai/static-isolation*`; they were not promoted or hidden.

The bounded candidate applies signed following deficit only to an ahead leader already occupying the current policy corridor. Other future crossing/rear conflicts retain the prior matching cap and every existing full predictive collision/path check. It uses the existing selected-moving-bike0.65m padding or ordinary1.3m padding; there is no new identity exemption, numeric tuning or omitted body. All24 unchanged physical AI fixtures now pass on the diagnostic artifact;47 traffic-module tests pass including new future-crossing/rear controls and the actual deficient semitrailer regression. The final coherent focused/full-source checks and native queue replay remain pending before this candidate can count as verified integrated behavior.

A verification-only terminal exit now preserves the full partial raw receipt and final unsampled numeric rows when authoritative slot0 is WASTED and a required timing proof is impossible. Requested incomplete authority windows fail only once that terminal state actually stops simulation. Recoverable Falling and ordinary bounded-survey exit behavior remain unchanged; no race completion/state is injected. The receipt identifies the terminal cause/incomplete proof and exits unsuccessfully. All final native runners enable bounded failure-only capture, including foreign collider pose/type/AABB/body-type diagnostics without vertex payloads; this adds no early tracing or recovery-policy change.

The next unchanged predictive sealed-queue guard exposed a distinct reverse-control case: no physical impacts and minimum pair separation8.064m, but the last snapshot caught rider3 deliberately backing at2.164m/s, exceeding its retained2.0m/s limit. Bounded last60tick diagnostics showed full brake input driving the existing parking reverse, rather than unbraked forward creep. An independently reviewed stopping-envelope candidate stopped rider3 sooner, but rider4 continued a reverse wave while its leader was also moving backward; that failed receipt is retained in`ai/reverse-goal-predictive-queue.txt`.

The concrete classifier defect was`queue_launch_deficit`: its documented stopped-leader predicate used signed`speed<0.65`, thereby classifying a leader actively backing at-2.5m/s as stationary. Adding-2.5 to the existing stopped-leader negative controls first fails (`ai/backing-classifier-before.txt`); changing only to`abs(speed)<0.65` makes all47 traffic-module tests pass (`ai/backing-classifier-after.txt`). The same unchanged sealed physical guard then passes with zero impacts, minimum pair separation6.664m and stopped final riders (`ai/backing-classifier-predictive-queue.txt`). No headway floor, geometry, timeout, speed threshold or original assertion was changed.

The scoped reverse-goal candidate reserves physical stopping distance from latest authoritative body velocity and the existing fixed timestep. Its pure policy consumes the observed remaining traction-circle budget per actual vehicle+rider mass, capped by the existing service-brake law and adjusted by configured road-forward gravity; airborne/missing/invalid budgets do not authorize new driven queue backing. Existing ordinary unsticking pulses and the Assisted adapter remain unchanged. This is a live observed budget, not a universal guarantee about future surface changes. Low-grip/lateral-load/gravity and30/60/120Hz controls accompany the unchanged physical reverse/pass fixtures. Final coherent checks and native replay remain required before claiming integrated closure.

The stopping-envelope candidate was subsequently **rejected**, not promoted: the complete focused run failed two unchanged active reverse/pass controls (`hills_two_close_rivals_pass_a_stationary_player_without_contact` and the compressed three-rider stationary-human chain). The failure logs and exact helper/adapter candidate are archived as`ai/rejected-reverse-budget-*`. All new braking-budget helpers and readonly physics-budget queries were removed, restoring`rr_core::reverse` and the existing reverse controller integration unchanged. Only the independently reproduced`abs(speed)<0.65` stopped-leader classifier correction remains. The latest classifier-only source is being checked again against the original sealed queue and all active reverse/pass fixtures; the preceding candidate's passing sealed snapshot is not substituted for those controls.

The rebuilt **classifier-only** source, with every reverse-budget change removed, also passes the original sealed physical queue:zero impacts/minimum pair separation6.664m and all original progress/speed assertions (`ai/classifier-only-predictive-queue.txt`). Thus the small signed-speed classification correction resolves this guard independently; the rejected envelope is unnecessary. The complete active reverse/pass and full-source gate sequence still follows this receipt.

The classifier-only full AI run then exposed one remaining unchanged active-pass bound:23/24 tests passed, and the compressed three-rider chain passed health, clearance, progress and at-most-two reverse pulses per rider, but one stopped interval lasted305ticks against the retained`<300` assertion. That failed receipt is preserved in`ai/classifier-only-first-physical-ai.txt`; no test limit changed.

Bounded transition diagnostics reproduced the cause (`ai/classifier-only-queue-transition-trace.txt`): at14.033s an already active tail reverse was cancelled solely because its leader began backing at-1.094m/s, although the rear was clear and the6.623m gap still fell inside the existing11.6m spacing goal. The prematurely stopped tail then blocked the middle rider, which blocked the front rider; the existing six-second cooldown delayed the next wave. The same cancellation repeated at19.817s. The current source therefore separates admission (only a stopped leader may start a pulse) from continuation (the original signed spacing deficit remains a physical goal while that leader also backs). All existing geometry, rear sweeps, waits, cooldowns, reverse speed/force and original assertions remain unchanged. The split is source-prepared and awaits focused/full/native verification; it is not yet a passing closure claim.

The absolute-speed start predicate still admitted the captured-0.598m/s beginning of a reverse. Its strict negative control first failed, then passed with the existing nonnegative stopped interval`[0,0.65)`; the existing signed-rider-speed deadband already maps resting`abs(speed)<0.1` jitter to zero. This matches the existing truck admission interval and introduces no numeric threshold. The active spacing goal remains the original signed deficit. Both original physical queue guards now pass: sealed queue and compressed chain (longest stopped windows281/223/165ticks, all below the unchanged300 limit). Red/green and unchanged guards:`ai/nonnegative-admission-*`.

The final focused candidate passes all11 recorded entries in`ai/static-headway-focused-checks.json`:24 physical AI cases, combat/contact, both original queues,13 model differentials,17 standup guards, static-work controls, survey/authority-trace controls and the complete core crate tests. Temporary test-only last60tick/transition logging has been removed while preserving its raw causal evidence;`src/game.rs` and`rr_core::reverse` are unchanged from the committed source. Remaining production changes are the shared static forecast, scoped signed moving-headway correction and separate stopped-start/active-spacing rules; the other changes only improve verification receipts/terminal foreign geometry capture. Required final strict/full-source checks and exact-source native replay remain pending. No native queue/timing/cache closure is claimed by these focused passes.

### Clear-endpoint escape after the full-suite trap regression

The sourcea2 full workspace run caught an additional unchanged regression:628 application tests passed, the original three-sided physical trap and retained#68 failed, and four tests were ignored. The long pipeline stopped before build/release/native. The trap genuinely backed and routed but never escaped. Its raw receipt remains in`logs/final-static-workspace.txt`.

The attempted coupled longitudinal/lateral launch-speed hypothesis did not repair the trap and was removed. Its initial standalone query omitted the active Racing phase/wall witness and was invalid clearance evidence; the corrected query showed both curves blocked. Exact candidate source, failed/synced queries, unchanged trap and positive high-speed fence controls are archived in`ai/rejected-launch-consistency`, explicitly marked rejected. No coupled-speed policy remains.

The actual full-query production trace reproduced the same blockage with shared caching/stagger disabled, ruling out cache reuse as its cause. After backing to progress-21.982/lane6.155, the normal planner correctly rejected direct turn-out paths. However, its stopped fallback lane supplied the escape planner's preferred ahead22m endpoint, which lay inside the wall's existing1.1m body envelope. A* could not reach that occupied goal. The exact captured-world regression now has a real front-wall witness and explicit shape intersection (not a zero-length sweep): the preferred endpoint is occupied, while an existing same-ahead corridor-bound endpoint is free and has a two-point route through the unchanged swept planner. The actual pre-a2 linear curve admits that corner while the new current-motion curve rejects it, in both shared/full query modes; neither wall nor query radius changed (`ai/clear-endpoint-query.txt`).

`rr_core::escape::Memory::tick_with_goals` now preflights at most the preferred endpoint and two existing corridor bounds only when its original replan condition/budget permits. It keeps the preferred endpoint when clear, otherwise selects the nearest clear alternative and performs one existing-budget A* search. Candidate track sampling is lazy too. The adapter supplies actual1.1m occupancy and existing segment sweeps. All65m/grid49/step3m/1024-expansion/attempt-budget/retry limits, steering, forces and reverse timers remain unchanged. Pure controls verify no endpoint work before a replan or on a held path, and no full search when all endpoints are occupied.

The original2400tick physical trap, captured high-speed fence and new actual-goal query all pass, followed by all11 focused entries including25 physical AI cases, both original queues, combat/contact, models13 and standup17 (`ai/clear-endpoint-first-checks.json`,`ai/endpoint-focused-checks.json`). Temporary trap diagnostics were removed from source while retaining their raw evidence. Required clean-source checks are running again under`final-endpoint-checks.json`; native replay and broader timing/cache gates remain pending.

### Retained reverse detour after the forward lane reopens

The original strict native scene failed again on the frozen source89 binary, then on source855 with passive receipts; neither was relabeled as passed. Source855 recorded191 contacts/21 overlaps (earlier89/16), so no full-state equivalence is claimed. First rider7 contact reproducibly occurs at tick748. The passive run preserves exact source/binary hashes and all predicates in`ai/motion855-targeted-native`.

Before that contact, ticks630–720 show a retained reverse escape with actual road-signed motion about-0.9m/s, while fresh normal verified plans request10.9→13→15→17m/s; both wheels are supported and body/road headings agree. The preferred normal route is actually reachable at720, but the old reverse path continues. At impact itself the rider is nearly stopped and its escape reverse flag is false; that postphysics snapshot is not misrepresented as the earlier approach. Traffic27's reported scalar is12m/s, but its instantaneous postphysics backend velocity does not reconstruct previous motion. Ordinary traffic intentionally does not yield to upright racers; its law was not changed.

The other rider's fence approach includes an unsupported flight interval with zero wheel grip; the captured grounded/contact samples show no grip saturation or outward filtered-goal mismatch. Its possible connection to rider7's intervening crash/downed-body hop remains a hypothesis. No rider14 steering, tire, hop or physics change was made.

The pure gated handoff releases only a retained backward escape when the bike is grounded, body/road alignment exceeds the existing0.65 gate, a fresh verified normal plan exceeds the existing4m/s escape pace, and ordinary nonbraking throttle is actually available. Special truck-queue wants do not authorize release. It clears the obsolete path/heading/reverse and reanchors progress/stall observation after backing, while preserving retry timing, search budgets, forces and all reverse/vehicle limits. Ordinary inputs already computed by the shared controller then own motion.

The new physical regression keeps the existing authored Hills4360m grade/fences/two front semis and adds ordinary route1 rear Semi27 at4200m/lane3.1/cruise12 under real traffic drive. Only front cruise requests change at480. Before the fix, real reverse is witnessed, the sealed phase has zero contacts, then rider7 crashes near4355.984 with a normal12m/s plan,298 stale reverse ticks and real contact/overlap. After the fix, both riders resume healthy, contact/overlap remain zero, stale reverse ticks are zero and the rear traffic genuinely advances. Exact red/green:`ai/reverse-handoff-physical-before.txt`,`ai/reverse-handoff-physical-after.txt`.

All focused original trap/AI26/combat/queue/model/standup/static/survey/authority gates pass (`ai/handoff-focused-checks.json`). Core211 passes/one existing ignore include legacy held-digital-zero throttle compatibility; the initial new-test assumption that zero amount meant no throttle was corrected to the existing API semantics and its failed receipt preserved. Clean required checks are running under`handoff-final-checks.json`. Original native replay remains required. The old preferred-only unavailable witness is also not an all-goals negative proof: source855 actually finds a valid alternative route at240/480. No route is refused and no negative property/predicate is silently removed to manufacture a pass.

### Complementary sealed/open native escape matrix (source 3ffb7111)

The additive `sealed-escape-retry` verification case preserves the original Hills 4360 setup and adds only a fixed rear closure at station 4330 (route-oriented cuboid half-extents 4.0/1.8/0.2). It uses the original 480-tick front-truck cruise release and 2280-tick duration. No driver, vehicle, recovery or rider 14 policy changed. The original `escape-retry` mode retains its geometry and full original conjunction.

[Required checks](sealed-final-checks.json) passed fmt, strict workspace/all-target Clippy, debug build, offline all-target check, audit and release. Workspace results remain 631 passed/1 failed/4 ignored, with only the enabled original #68 anchor bound failing. Models 13 and KCC 1 passed. The separate frozen `sealed-road-dash` binary SHA is `d283c7bc0ad0e5187e657b557e58e9fd529ce94e98e0c7b500a1daa7e527deab`; [source attestation](ai/sealed3ff-targeted-native/source-attestation.json) binds both cases to source 3ffb711141a6604fb578c6b209ae23ecdcdc5b52 and unchanged 740-file manifest 06e7e86aeb747be3b5fde913f2fadab03082a0b2002f1eb7bd4f4d51412a5227.

The [explicit matrix](ai/sealed3ff-targeted-native/matrix.json) satisfies its complementary contract. The [new sealed raw report](ai/sealed3ff-targeted-native/sealed-escape-retry-native-acceptance.json) passes with exit 0: both racers' actual three candidate routes are unavailable at ticks 240/360/480 (six snapshots), while escape is inactive, both reverse modes are false, throttle is zero and ordinary brake is positive. Both riders subsequently resume under the real controller; all original release/truck-motion/progress/health predicates pass, with zero contact/overlap ticks and no runtime ERROR.

The [same-binary original raw report](ai/sealed3ff-targeted-native/escape-retry-native-acceptance.json) deliberately remains `passed=false`, exit 1: its preferred-only unavailable witness is false because an alternative route exists. Every physical, health, truck-motion, release and final-progress guard passes, with zero contact/overlap ticks and no runtime ERROR. This raw failure is preserved, not renamed. The separate sealed scene supplies the missing unavailable-route negative coverage. Earlier raw failures remain historical evidence. This matrix is synthetic scenario coverage, not an exact replay of missing historical state, a full-course race/recovery guarantee, human acceptance or performance proof.

The same frozen binary then completed an unteleported Hills route 0 native race with `--timing-lines --require-complete --frames 36000` (seed 25, default High, terminal-only failure capture). [Full raw timing receipt and semantic checks](ai/sealed3ff-hills0-quiet-sequence/hills-route 0-timing-summary.json) pass: start frame 602, official journal finish at 367.23779s/place 7 on frame 22219, retained official result, solid stopped run-out, zero rescues, clean exit 0 and no runtime ERROR. The run ended naturally at 22438 frames. Combat sample maxima sum to 24 attack serials and 16 confirmed incidents; these are not deduplicated unique-contact counts. The full numeric report, native log, runner receipt and unchanged 740-file source manifest are preserved in the same folder. This verifies Hills route 0 timing; the other five route/branch cases remain unrun on this binary. It does not erase the earlier ordinary Hills RecoveryBlocked failure or establish broad recovery reliability, human balance or performance.

Hills route 1 also passed its full timing requirement on the same binary: official finish 332.82953s/place 7, 20373 frames, retained solid stopped run-out, zero rescues and no ERROR. Metro route0 passed the independent raw timing requirement (official finish 322.43207s/place 11, 19754 frames, retained solid stopped run-out, zero rescues/no ERROR), but its original combined wrapper remains false with `ordinary_engagement_missing`: one attack-serial maximum and zero confirmed incidents. The wrapper stopped before further routes. Only after that preserved stop did an explicitly authorized continuation begin Metro 1/Valley 0/City 0, recording strict timing and unchanged combat predicates separately. Earlier route receipts were not rerun or rewritten.

[Metro0 per-rider sample review](ai/sealed3ff-remaining-quiet-sequence/metro-route0-per-rider-samples.json) records two late sampled stops: fighter 7 near 7898.95m over 32 zero-plan Riding observations whose endpoints span 92.98 recorded seconds, and fighter 4 near 9381m over 24 such observations spanning 68.98s. Their sampled decisions are Race, with escape inactive. These timestamp spans do not establish continuous stop durations, and the report has no health field or exact blocker/contact geometry. The review explicitly records missing health as null and does not infer collision cause or a new control defect. A later passive observational replay is planned; no tracing mode that changes cache/stagger behavior or gameplay tuning is authorized from these samples alone.

### Six-route timing outcome and handoff

[Six-case aggregate](all-timing-routes.json) records five strict timing passes: Hills 0/1, Metro 0, Valley 0 and City 0. Valley 0 finished 227.38860s/place 12; City 0 finished 140.29320s/place 15. Both retained the official result and solid stopped run-out, with zero rescues and no runtime ERROR. Their separate combat predicates passed. All original raw reports and combined wrapper outcomes remain unchanged.

Metro 1 genuinely failed at frame 34391, 6559.08m and 570.07159 race seconds with authoritative `slot_zero_wasted:RecoveryBlocked`, timing incomplete and native/runner exit 1. [Full report and failure summary](ai/sealed3ff-continuation-quiet-sequence/metro-route1-timing-summary.json), [bounded captured rig/foreign geometry diagnosis](ai/sealed3ff-continuation-quiet-sequence/metro-route1-terminal-diagnosis.json), and the separately retained outer tool status are preserved. The earlier facade stop near 6065m and later terminal pose near 6559m are distinct observations. The original support ray implies a torso-to-support gap of approximately 1.66945m, exceeding the existing 1.6m support guard before the original support is stored. This is a read-only interpretation of printed values; it does not establish equivalence with the separately reconstructed deep-interlock blocked contract or authorize recovery/physics tuning.

The first continuation stopped on this actual timing failure. Only after explicit independent-course authorization were Valley 0 and City 0 run; earlier routes were not rerun. Metro 0's raw timing pass and combined combat miss remain separate. The six-route requirement is not complete, and the cache-enabled/disabled 24000-fixed-tick pair remains unrun. [Final source/binary attestation](sealed-final-source-attestation.json) verifies the unchanged 740-file manifest and frozen d283 binary after all six attempts; runtime provenance remains source 3ff, distinct from later documentation-only commits. A `/tmp`-only bounded passive stop-observer preparation has not been applied or built. CPU/source ownership was handed back for separately reviewed fixes; no runtime or physics change was made from these observations.
