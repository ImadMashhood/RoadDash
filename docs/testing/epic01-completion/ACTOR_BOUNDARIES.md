# Authoritative actor / presentation boundary

## Current focused verification —96 passes; parent checks and native pending

The final own-wreck-egress artifact passes all96 owned focused tests. The actual
no-client-resource production startup/inventory/crash→GettingUp→Running→Mounting→Riding
fixture completes within its unchanged1800-tick budget for **both rigs**. All15
stand-up fixtures pass, including exact roof/car origins, closed envelopes, shared
wall/ceiling geometry, finite far-coordinate certification, actual foot/wrist floor
contacts, own-wreck exit and foreign/stale/re-entry rejection. The prior headless
veto below is resolved by validated actual-shape navigation and the narrowly
verified current-wreck initial separating exit; no physical body or wreck is moved.

Final focused counts: models13, headless1, recovery33, authority9, NPC6, police10,
weapons12, KCC1, replication6, world_state3, bank1, bracing1. Strict original model
assertions,180-tick zero-error trajectories and recovery budgets remain unchanged.
Parent-owned workspace, feature, native and release checks remain separate gates;
the existing known high-ejection issue is not closed by this focused result.

Original ADR234/235 vetoes and intermediate passing subsets below are historical
checkpoints, not approval of their rejected physics candidates. ADR236 compatibility
and the final recovery path require the parent's combined validation before final
milestone acceptance.

Production crash entry, ragdoll creation, stand-up/run/remount, police startup and
dismount, NPC pedestrian/cow knockdowns, and weapon pickup inventory now create
physical actors without an `Art` parameter. Typed pending actor, human, cow and
pickup descriptions carry presentation work. The client `ActorPresentationPlugin`
consumes these in `Update` before transform propagation, with real resident assets.
It never creates meshes in `PostUpdate`. Without the client plugin, requests remain
data and physical simulation continues without GPU assets or dummy handles.

The same existing mesh construction functions, dimensions, colors, authored skins
and animation bindings are reused. Legacy Art-taking helpers remain for existing
lab/fixture callers, separately attaching presentation after the physical factory.
No mass, shape, anatomical joint, motor, damping, restitution, recovery threshold,
velocity or force value was tuned. Collider creation retains its relative order;
visual entities no longer interleave production physical body allocation.

`runtime::AuthoritativeActorsPlugin` installs the actual physical roster, traffic
and officer startup. Both native RoadWorldPlugin and the headless fixture use it.
`setup_race` no longer has Art or camera dependencies; `setup_camera` is client-only.
Normal traffic chooses its identical authored collider ID through pure content
metadata, independent of model readiness. Heavy traffic creates its existing
compound collider/trailer station state physically; client attachment fills only
the visual trailer pointer, leaving live collision/physics state untouched.

Authoritative fixed animation sampling is now installed by
`AuthorityMotionPlugin` in `RoadSimulationPlugin`, because combat and initial
ragdoll capture observe those fixed poses. The existing client `MotionPlugin`
installs that plugin only if absent, then installs visual interpolation separately.
This avoids a headless server silently using a different fallback pose. Animation
sampling remains fixed-step; rendered interpolation never overwrites physical bodies.

The new `actors::tests::authoritative_startup_crash_run_remount_needs_no_client_resources`
starts a fresh MinimalPlugins/TransformPlugin/content/production-simulation app,
installs the actual authoritative actor plugin and an explicit physical ground adapter, and verifies real six-pickup inventory startup during Countdown. It never
constructs Art, AssetServer, meshes/materials, camera, UI or audio-player resources.
It observes all actual recovery stages and cleanup for both rigs. At this initial historical checkpoint validation was pending the shared library
build; later measured results and candidate vetoes are recorded below.

Validation so far: the first shared artifact passed all 13 model tests, including
both-rig 180-tick zero-error trajectory comparisons and full crash/run/remount,
and all 23 recovery tests. That artifact predates final traffic startup extraction.
The first new no-Art test correctly exposed mandatory Art in mounted cowboy
knockdowns and ButtonInput in live vehicle tuning. These were fixed by using the
physical cowboy factory and moving rendering/interpolation/live tuning/weather
systems from RoadSimulationPlugin to RoadPresentationPlugin. Final-source rebuild
and fresh headless fixture execution remain required before closure.

The investigated optional preview-helmet collider was unconditionally None because
its preview source vector is always empty. The physics agent removed that dead Art
lookup with the identical existing physical shape fallback; evidence is recorded
in preview-helmet-dead-branch.json. No rig specification changed.

The last optional Art dependency in fixed pose sampling was also removed:
GettingUp landing frames now use the same validated rider-bindings.json matrices
and unchanged connected-pose/distal-extension math through a renderer-free helper.
Native loaded-model behavior retains the same source frames; headless animation
no longer silently skips the landing capture based on presentation readiness.

## Regression diagnosis: fixed transform dirtiness

The final-source no-client-resource test passed, as did all23 recovery tests,
6NPC tests and10police tests. The strict full recovery model comparison exposed
a real adapter coupling: at tick165 both worlds produced identical KCC desired and
effective movement, capsule AABBs, unit root scales and wreck transforms, yet the
primitive presentation world's physical runner applied that movement one tick
later than the authored-skin world. The existing stage assertion then caught
Running versus Mounting at tick168. Assertions and physical tolerances were not
relaxed.

Both independent source reviews identified the same mechanism: Rapier's manual
FixedUpdate transform propagation runs `update_character_controls`,
`sync_simple_transforms`, and `propagate_parent_transforms`, but omits Bevy0.20's
required `mark_dirty_trees`. A runner with visual children is excluded from simple
transform sync. Once primitive get-up cosmetics stop changing, its root tree can
remain clean and skip propagation despite a new authoritative KCC translation.
Animated skin descendants happen to dirty the other world's tree. Render activity
therefore changes when the physics adapter consumes the authoritative transform.

The narrow fix belongs to the Rapier compatibility adapter: mark dirty trees after
character movement and before parent propagation. This changes no solver, rig,
shape, force or recovery policy; it makes the fixed-step transform adapter consume
its own new movement independently of presentation. The physics agent owns the
adapter patch/regression. Final model/headless/regression reruns are required.

Detailed observed diagnostics are retained in
logs/actor-model-parity-detail.txt; initial failed assertions remain in the logs.

Guest snapshot recovery allocation now uses the same physical factories and
pending descriptions, with its existing snapshot pose/physics-disabled policy
unchanged. Guest replay no longer reaches Art to allocate wrecks, runners or NPC
ragdolls. Actual client asset attachment remains the Update consumer's job.

The source-only architecture findings have therefore been implemented rather than
waived: real shared authoritative actor startup; real renderer-free physical
lifecycle factories; real client presentation consumers; fixed animation sampling
installed by simulation; no conditional GPU/model readiness in authoritative pose
capture; and a tested transform compatibility correction for render-independent
fixed KCC movement. Final tests and native checks determine closure, not the
presence of plugin/type names.

## Historical checkpoint — ADR233 integrated headless validation

The ADR233 shared artifact passes all75 focused tests across these disjoint filters:

| Filter | Passed |
|---|---:|
| actors::tests |1|
| models::tests |13|
| recovery:: |23|
| runtime::physics_tests |1|
| npc:: |6|
| police:: |10|
| weapons:: |12|
| online::transport::replication:: |6|
| online::transport::world_state:: |3|

The full model comparison retains its original exact stage/health/speed assertions
and existing 2cm root-position tolerance. Both rigs' isolated180-tick comparisons
report maximum position error0. The actual no-client-resource startup/inventory
and full recovery test passes for both rigs. No assertion or fixture geometry was
weakened to pass. The adapter correction is independently verified by the
bare/idle-child/animated-child immediate KCC movement regression.

Artifact: `target/debug/deps/road_dash-89d3f9659bd90ae0`.
SHA256: `d5153d16b756c5c0b1190ecff98e2e38e95205714604366c292a39f723d59bca`.
Logs: `logs/actor-*-adapter-fixed.txt`.

These are headless software results. Root owns the final workspace quality checks,
paired native runs and tracking updates; this report does not claim those pending
checks, Windows/hardware performance or human feel approval.

## Historical checkpoint — ADR234 focused pass, subsequently vetoed

The complete workspace run caught a client bank regression missed by the focused
model suite: the client test harness installs ActorPresentationPlugin rather than
the full UI presentation plugin. Actual actor interpolation and vehicle banking
now belong to ActorPresentationPlugin, alongside actor attachment. RoadPresentation
keeps live input tuning and UI/weather presentation; it no longer registers a
duplicate interpolation/banking chain. The original three-bank-angle test passes.

The bracing regression was held without changing any support threshold or
publication rule. The physics agent measured a changed backend rigid-body insertion
order caused by physical bodies receiving their Children container after joints,
instead of before joints as in the accepted constructor. ADR234 restores that real
empty physical-container component before joint insertion; it creates no fake
entities, meshes, handles or Art. The original bracing support, activation and joint
limit assertions now pass. Physics agent owns the independent body/joint handle
contract and hinge diagnostics.

All75 focused tests listed above pass again on the ADR234 artifact, plus the
unchanged bank and bracing tests (77 tests total across these filters). Both rigs'
180-tick model trajectory comparisons still report maximum position error0, and
strict full recovery stage/health/speed comparisons remain intact.

Artifact SHA256: `13d834755a56f2be256ff2aec2636df54c0f4974a7faaaf9b67659c4d763b5fc`.
Logs: `logs/actor-*-container-fixed.txt`, `logs/bank-presenter-fixed.txt`,
`logs/bracing-container-fixed.txt`.

No body, joint, motor, damping, force, support threshold or recovery rule was tuned.
The full workspace rerun and paired native checks remain parent-owned verification.

## Historical read-only review findings and scoped corrections

Pause preserved the actual gameplay StrikeClock, but the authority observer
previously published Interrupted for every pending attack during Paused. A resumed
real contact could therefore lose its matching typed Hit outcome. The observer
now preserves the journal ID while paused, retaining missing-clock and terminal
cancellation. New regression uses actual punch input, pause/resume input, production
scheduler/contact, one unchanged AttackId and exactly one Hit outcome; terminal
cancellation has a separate regression. The first execution verified the paused
journal remained pending but exposed a test input error (Escape was pressed twice
without release); the test now sends a real release/press sequence and awaits the
shared rebuild. Existing eight authority tests passed on that checkpoint.

A low settled torso can be16cm above its floor while the conservative prone-query
capsule has28cm radius. The original nearby-route sweep consequently started in
floor penetration. The correction derives a raised envelope from the **original**
actual support plane/normal, verifies initial overlap contact geometry, checks a
safe vertical rise and the full raised envelope, and then sweeps against all solid
geometry. It never excludes a whole support collider or uses a higher candidate
floor to skip a curb. New positive low-torso and negative shared floor/wall compound
fixtures await execution. Existing original roof/car positions, closed envelopes,
standing capsule and collision checks remain unchanged.

Root also corrected delayed heavy-trailer visual attachment: initialize its
Transform from current HeavyTraffic.last_trailer while updating only the visual
pointer. Collider, station and physical trailer state are unchanged. This avoids
showing the original straight local offset for a frame after a curved physical
trailer pose was already computed.

## Historical scoped verification checkpoint —88 passes, physics review pending

The latest diagnostic artifact passes88 owned focused tests: models13,
headless1, recovery25 (including both low-torso cases), KCC1, NPC6, police10,
weapons12, replication6, world_state3, banking1, bracing1, authority9. The pause
regression now observes the actual resumed contact and exactly one typed Hit
with the original AttackId; terminal cancellation also passes. All original model
assertions remain intact, including strict recovery stages and both rigs'180-tick
maximum trajectory error0.

The first low-torso fixture correctly failed conservatively: GDB measured the
expected upward normal and15cm clearance rise, but the zero-length separating
probe returned no initial hit geometry. The classification probe now points into
the verified support normal with a machine-epsilon positive TOI bound; actual
rise/path admission and shared-wall rejection are unchanged. All7 stand-up tests
pass, including unchanged roof/car exact positions and closed-envelope cases.

Artifact SHA256: `f7558cbde601f0362711c002653206041ecb8eed30cfadc8bd5c372bad18243d`.
Evidence: `logs/actor-*-construction-checkpoint.txt`,
`logs/authority-pause-checked.txt`, `logs/standup-low-torso-checked.txt`,
`logs/bank-construction-checked.txt`, `logs/bracing-construction-checked.txt`.

This scoped pass does **not** accept the unresolved physical-factory parity
comparison, old known high-ejection gate, full workspace status or native runs.
The parent and physics agent retain those gates; preceding vetoes remain valid.

## ADR236 checkpoint — headless recovery veto

Artifact `target/debug/deps/road_dash-16177445c288376c` passes87/88 owned focused
tests. The existing renderer-free full-startup/inventory/recovery test fails only
for rig=true: Falling is observed, but GettingUp/Running/Mounting are never reached
by1800ticks. Its time budget, inputs and assertions remain unchanged. All other
owned filters pass, including strict full model recovery parity and180-tick zero
trajectory errors, low-torso stand-up controls and pause/resume authority outcomes.
This is an actual new production-path veto, not waived by the isolated model or
lab passes. Failure-only torso/velocity/support/contact/watch diagnostics have
been added to the new fixture; no gameplay rule has been changed to hide it.

## Actual-shape escape and current-wreck semantics — now verified

The conservative capsule falsely intersects the underside of a wreck above the
actual resting rig. The fallback now sweeps every real owned backend collider with
its actual world pose: one whole-group lateral translation, full-group clearance,
then vertical rise, retaining the original full standing capsule/envelope checks.
It never moves a ragdoll part or wreck and never narrows their physical shapes.

A measured Ground57 tangent cast returned TOI0 with noisy upward normals; another
wrist overlap returned no GJK contact geometry even with3cm prediction. A shared
analytic certificate now checks both contacts and casts: the complete obstacle
AABB must lie behind the verified support plane, and the complete fixed-rotation
swept-shape AABB must remain within the existing3cm contact allowance. Floating
uncertainty is absorbed in that allowance; nonfinite or>3cm uncertainty refuses
certification. Only reported overlapping geometry can qualify, and uncertified
geometry retains all raw contact/cast checks. Shared walls/ceilings and far-coordinate
above-plane geometry have negative regressions; captured foot/wrist geometry has a
positive regression. These proofs replace numerical floor artifacts, not solids.

The subsequent real trace identified a different condition: a foot already overlaps
its own current wreck by4.0685cm under the accepted physical resting state. ADR224's
scoped semantic refinement permits only a strictly separating **initial lateral**
exit from that exact current wreck, after verifying OwnedBody owner and Wreck kind.
The exception does not apply to foreign vehicles, wrong/stale wreck identity,
static walls, vertical motion or endpoints. All raw casts keep the own wreck;
every actual part must fully clear it before any rise, preventing later-feature
or re-entry bypass. Other solid contacts retain the3cm bound. Search remains≤3m;
no force, rig value, timeout, body pose or wreck pose changes.

New fixtures cover4.1cm own-wreck exit, foreign/wrong-kind/stale identity rejection,
and obstruction by a later feature of the same owned compound collider. The final
real1800-tick headless loop passes both rigs and all96 focused tests pass on the
same fresh artifact. Parent combined/native verification remains pending.

## Final focused evidence receipt

Artifact SHA256: `03f5133062d8f70ec3e53fa70a3383f8a9f9ba5037010ba12a2d8cbbe648a123`.
Evidence: `logs/accepted-own-wreck-*.txt` (headless, standup, models, recovery,
authority, NPC, police, weapons, KCC, replication, world-state, bank and bracing).
The separate standup15 run overlaps recovery33 and is not double-counted in96.
No Cargo/source changes were made during these direct executable checks.

## Native Valley investigation — unresolved intermittent veto

The original accepted e5 binary failed Valley Low after its first exact remount:
slot0 remained Falling and became RecoveryBlocked at race16.40s, station6324.228.
This is a real terminal placement failure, not merely a slow renderer. The6000-frame
assertion and all policy/physics values remain unchanged.

An env-gated diagnostic exposes candidate support, standing-hit entity, exact owned
backend shapes/poses, actual contact/cast rejection and accepted crash entry. Three
initial diagnostic runs and one filtered run (minY50 suppresses first-crash I/O)
completed both remounts. The immutable original e5 binary also completed both exact
remounts on a clean repeat. These passes do **not** resolve the original failure.
The first failed episode has no torso/contact snapshot, and no production admission
change is justified from passing trajectories alone.

The filtered entry records scalar speed30m/s but actual motion velocity approximately
(-.15565,-.00874,.01593)m/s; crash correctly preserves the measured momentum. The
script sets health after a render-frame delay, so native fixed-step timing can alter
the physical state at that entry. This observation is not permission to replace or
weaken the existing native gate. A captured failing admission state is still needed
for a meaningful corrective regression.

Committable compact evidence is archived in
[native/valley-investigation](native/valley-investigation/README.md), with per-run
native logs, receipts, smoke metrics and exact binary/command/source-difference
[metadata](native/valley-investigation/metadata.json). The original failed summary
remains separately in
[accepted-native](ai/accepted-native/valley-recovery-low-summary.json).
The private filtered diagnostic source omits only the then-unfinished
native_acceptance fixture module/dispatch; ordinary Valley smoke uses its original
code. The production e5 binary was never overwritten.

Failure-only capture is now available with `ROADDASH_CAPTURE_STANDUP_FAILURE=1`.
It buffers the most recent rejected placement per owner (at most32owners,192lines
per owner and4096UTF-8bytes per line), clears that snapshot on admission, and emits
once only when the existing3s watch actually terminates. It does not emit during
normal candidate checks or change their results. Immediate tracing remains a
separate opt-in. The bounded-buffer regression awaits the next combined build.

## Captured Valley state and corrected expectation

Failure-only native capture subsequently reproduced the exact rejected state twice.
A full16-part snapshot and unchanged production road chunk reproduce the veto in a
headless query. The initial expectation that this snapshot must admit a rigid group
translation was **incorrect**: the public Parry contact probe proves parts deeply
penetrate opposite faces of the same wreck (approximately25cm versus20cm). A strict
translation cannot initially separate both faces. The bounded over-wreck apex
candidate also struck the actual underside and was rejected. Its failed trace is
retained in `native/valley-investigation/captured-apex-first-test.txt`; that candidate
was removed, and no tangency/depth/cast predicate was waived.

The corrected full-snapshot regression therefore requires placement None and the
real existing3s RecoveryBlocked terminal outcome, with no early termination, rescue
or wreck/part teleport. This changes the expectation of a new, disproven test; it
does not weaken an existing accepted gameplay regression. Its combined execution
is pending. The separately feasible captured-foot/real-road test determines whether
the support-height-following correction is retained.

The native script had set scalar speed30 while measured authoritative velocity was
near zero. Root owns the explicit fixture-state correction and refreshed native
gates. Previous passing repeats and the original failure remain historical evidence,
not proof that all native requirements now pass.

The independent off-origin foot-helper candidate also failed its raw road cast.
Its exact source and failed log are archived as
`native/valley-investigation/rejected-foot-support-height-experiment.rs` and
`captured-foot-slope-positive.txt`. Both support-height and apex production
candidates were reverted; the original b1 placement checks remain unchanged.
This was an unpromoted experiment, not a formerly accepted regression being
ignored or counted as passing. No live ignored comparison was introduced.

The foot-only helper experiment omits the wreck and directly forces an alternate
route; real production placement first retains a clear original standing volume.
Its failure therefore does not establish a production placement failure. Sloped
off-origin helper generality remains unverified under the existing broader
recovery/engine gates; no new requirement ID or closure is claimed. The full
interlocked16-part snapshot remains a live strict negative with actual terminal
policy assertions. Refreshed native controls use the separately corrected measured
30m/s initial state, while preserving the failed near-zero-velocity history.

## Moving queue headway — pure policy correction, native refresh pending

Read-only late-queue analysis found a separate moving-leader defect: the fallback
clamped negative headway error to zero before its existing stopping-speed equation.
A follower already too close therefore merely matched the leader, preserving the
unsafe gap. A captured red probe against the existing compiled core reproduces
exactly17.733395m/s at the deficient native headway. The correction retains signed
error and clamps only the square-root radicand; coefficients12,.5,3.55 and existing
maneuver room are unchanged. Positive headway and stopped-leader behavior remain
unchanged; no body, force, steering or tolerance changes.

The new regression uses named native1080 state plus articulated semi bounds
measured at1099, with explicit mixed-time provenance rather than an exact replay
claim. It requires below-leader speed to restore separation, preserves a stopped
leader's zero target and clear-road cruise. All46 existing/new module tests pass
via standalone `rustc --test`; combined workspace/native gates remain pending.
Evidence: `native/valley-investigation/moving-headway-{red.txt,core-tests.txt,metadata.json}`.
The scenario is Hills despite this investigation folder's historical Valley name.
Static lane-forecast/fence validation is separately owned by verification.
