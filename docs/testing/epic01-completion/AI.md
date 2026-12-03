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
