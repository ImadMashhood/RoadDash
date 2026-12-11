# Epic 01 physical compatibility completion — 2026-12-02

Read-only upstream follow-up on2026-12-03: the fetched official
[master changelog](https://github.com/dimforge/rapier/blob/master/CHANGELOG.md)
starts with0.36.1 dated4October2026. The reviewed notes describe automatic
fixed-scene CCD and cache/substep corrections, but identify no joint-clamping
remedy for this regression. This is a bounded release-note search, not proof
that no fix exists on another branch. No dependency, solver setting or new
candidate was changed or tested from this review.

Completed source9c CI verifies the resting-support correction on actual Windows:
the unchanged bracing guard passes in default and offline builds, along with
byte-hash/license audits. Both Linux and Windows retain one enabled failure,
the original high-speed anchor bound; each default app reports626/1/4 and each
offline app597/1/4. All8 feature jobs, strict compilation, full linking and paired
labs pass. [CI receipt](ci-source9c-final.json),
[Windows measurements](ci-source9c-windows-results.txt),
[Linux measurements](ci-source9c-linux-results.txt). Hardware launch is untested.

## REG-STATIC-01: source of divergence and correction

The static-world fixture initially reported 1.611353 m translation and 2.058868
rad rotation divergence between explicit Fixed bodies and identical parentless
static colliders. All contact, CCD, ground-ray, exclusion and 3-versus-1 body
count assertions remained active.

A minimal original raw-Rapier0.36.1 probe isolated the cause. With identical
collider insertion order both representations have exact zero translation
divergence. With Bevy's actual orders (explicit: rider/barrier/ground;
parentless: barrier/ground/rider), the raw probe exactly reproduces the first
wall-contact state at tick24 and later diverges by1.62m. Thus the root cause is
archetype-dependent backend collider identity/contact-side order, not a need
to reintroduce thousands of static rigid bodies.

ADR226 authorizes a narrow same-version Apache-2.0 `bevy_rapier3d0.37.0` source
patch: sort pending collider initialization by public live Entity index before
allocating backend handles. Root Cargo.lock changes only this package from
registry to the exact local source; no dependency version changes. All original
source/runtime author notices are retained; no example/media assets are copied.
See `vendor/bevy_rapier3d-0.37.0/PATCHES.md` and archived upstream license.

An initial opaque `Entity::to_bits()` ordering reversed allocation direction
and changed rig contact convergence, exposing an extra Linux hinge failure.
That candidate was rejected. Public `Entity::index_u32()` preserves authored
allocation direction; wall/ejection/hinge observations match the former Linux
control again. No solver, joint, mass, motor, muscle, CCD flag or rig setting
is retuned.

Index ordering makes all240 compared orientations bit-identical, and all
translation/linear/angular differences zero. The former `2*acos(abs(dot))`
angular metric nevertheless reports0.001196rad for identical non-perfect-unit
quaternions. The corrected relative-quaternion atan2 metric measures actual
orientation independently of tiny f32 norm drift. Explicit finite and near-unit
norm assertions reject invalid states. The same0.001rad tolerance and all
physical/contact/CCD assertions remain unchanged. Added regressions require
identical hemisphere-equivalent rotations to give zero, a real0.01rad turn to
remain above the existing threshold, and a0.5-norm quaternion to fail.

The source-built minimal Bevy fixture and the two math regressions pass3/3,
with240/240 bit-identical orientations. The coordinator's final whole-tree
Rust/native checks remain separate.

[Raw source](physics/raw_static_probe.rs), [probe manifest](physics/raw_static_probe.Cargo.toml),
[raw ordering results](physics/raw-static-order.txt),
[actual adapter handles/first divergence](physics/static-initialization-order.txt),
[before angular correction](physics/static-index-before-angle-fix.txt),
[three passing corrected checks](physics/static-index-and-relative-angle.txt).

## REG-RAGDOLL-01: still requires a physical correction

Stable index initialization alone does not resolve high-speed anatomical
ejection: peak anchor error0.1662408m and limit excess0.19046322rad still exceed
the unchanged0.05m/0.10rad assertions. The Linux wall and hinge controls remain
within their original gates. Windows additionally exposes hinge/wall variation
in its prior registry build; no threshold was relaxed.

A lab-only diagnostic compared existing eight-extra-substep semantics to the
new eight-extra-PGS API, with/without context CCD. No combination passes every
wall/high-ejection/hinge gate, so none is integrated. Production solver and CCD
settings remain unchanged.

[ejection control](physics/ejection-index-sorted.txt),
[hinge control](physics/hinge-index-sorted.txt),
[diagnostic matrix](physics/compatibility-matrix.txt).

## Rejected coherent-CCD prototype

An isolated same-binary experiment copied the already-pinned Apache-2.0 Rapier
0.36.1 source under `/tmp` and changed only CCD pose clamping. It snapshots the
original desired poses and applies the earliest impact fraction to each
persistent dynamic island, retaining velocities/settings and consistent sensor
cutoff fractions. It excludes fixed/kinematic bodies and uses persistent
connectivity, never the global awake bucket. No repository Rapier dependency or
production backend source was changed.

The experiment isolates the anchor-stretch mechanism, but **fails acceptance**:

| Selected rig scenario | Stock anchor / limit | Coherent CCD anchor / limit |
| --- | --- | --- |
| High-speed ejection |0.166241m /0.190463rad |0.003717m /0.259701rad |
| Wall |0.008089m /0.045158rad |0.001220m /0.377673rad |
| Hinge stress |0.007670m /0.009550rad |0.001989m /0.087519rad |

All states remain finite and peak mechanical energy stays bounded. However,
angular-limit convergence worsens and the baseline wall/high-ejection limit
behavior also deteriorates. The baseline high-speed case is awake at900ticks
in both stock and candidate; this is not claimed as a new sleep regression.
The candidate is rejected and no solver, CCD, joint or muscle tuning is applied
to disguise its failures.

[Same-binary stock measurements](physics/control-ccd.json),
[candidate measurements](physics/coherent-ccd.json),
[exact rejected local patch](physics/coherent-ccd-rejected.patch),
[package/probe provenance and veto](physics/coherent-probe-provenance.json).
The patch is research evidence, **not** a production patch or approved option.

REG-RAGDOLL-01 remains a real blocker: the existing backend/angular constraints
do not meet the accepted bounds, and neither the compatibility matrix nor a
coherent-CCD correction preserves all control gates. Any next backend/solver
change requires separate physical evidence and the same unchanged assertions.
No known-regression assertion was weakened or disabled.

## Final bounded comparisons: rigid SE(3) correction and prior PGS8 mapping

A stronger experiment selects the earliest TOI witness in each persistent
dynamic component and applies one left rigid transform
`hit_pose * inverse(solved_next_pose)` to every solved next pose. This preserves
all solved relative joint poses rather than interpolating each limb separately.
Single-body components retain the exact stock path; fixed/kinematic bodies are
not rewound. All settings, masses, joints, velocities and CCD flags remain.

A final causally targeted combination interprets the existing eight-extra-
iteration request through the newer eight-extra-PGS API rather than eight
extra solver substeps. This is an explicit numerical semantic change, not an
assertion that newer PGS work equals the old solver's computational budget.
The probe changes the builder/setter interpretation without changing ECS
components/archetype order, avoiding that confound. No arbitrary16/32-value
search or production tuning is performed.

The exact same final binary ran all18paired900-tick cases in each mode:

| Selected rig scenario | Stock anchor / limit | SE(3) anchor / limit | SE(3) + PGS8 anchor / limit |
| --- | --- | --- | --- |
| High ejection |0.166241m /0.190463rad |0.000467m /0.169922rad |0.001003m /0.261760rad |
| Wall |0.008089m /0.045158rad |0.001704m /0.050965rad |0.001255m /0.492631rad |
| Hinge |0.007670m /0.009550rad |0.002112m /0.023785rad |0.000473m /0.011429rad |

Both candidates fail the unchanged high-ejection0.10rad limit; the PGS8
combination also breaks the wall gate. All54measurements are finite. Baseline
physical measurements are bit-identical between SE(3) and SE(3)+PGS8 after
excluding the observational wall-time field, because the baseline requests
zero extras. The SE(3) correction itself still changes baseline trajectories.
For those two candidates no positive mechanical control exists, so neither is integrated or
claimed to pass whole-component hazard/penetration/vehicle acceptance.

Observed process CPU for one serialized debug-profile18-case process was
32.82s stock,30.68s SE(3),39.02s SE(3)+PGS8. Shared-machine load materially
changes elapsed wall time; these are fixture-process observations, not a
matched release performance improvement or a RoadDash FPS claim.

[Stock18case measurements](physics/final-stock.json),
[SE(3)18case measurements](physics/final-se3.json),
[SE(3)+PGS8 measurements](physics/final-se3-pgs8.json),
[CPU/flags receipt](physics/final-cpu-comparison.json),
[SE(3) local patch](physics/witness-se3-local.patch),
[final rejected combined patch](physics/witness-se3-pgs8-rejected.patch).
All patches are isolated Apache-2.0 dependency research evidence, not production
backend options. Repository Rapier remains the original registry0.36.1 package.

## Legacy angular-coordinate compatibility: positive default control, global veto

A final source comparison found an actual semantic mismatch, rather than a new
numerical value to tune. `biomechanics::coordinates`, the passive resistance and
lab limits use the accepted `2*asin(q.xyz)` chart. Rapier0.31.0's angular limit
rows compare quaternion components to `sin(min/2), sin(max/2)`, use `ang_basis`
Jacobians and the old uncapped positional bias. Installed0.36.1 instead uses a
centered/wrapped `2*atan2(q_axis,q_w)` limit chart, plain-axis Jacobians and capped
bias, while angular motor positions still use the sine chart. The charts differ
under combined-axis rotations. No production measurement or rig was changed to
hide that difference.

The old source was verified byte-for-byte against the cached0.31.0 crate archive
SHA256 `68073fdc88f6b709002767ce8deffffb05ac06824bf9f98a23e270bcea64ba9f`.
Its Apache2.0 LICENSE is retained verbatim with individual source hashes in the
[provenance](physics/legacy-chart-source-provenance.json). The archive contains
no VCS metadata; no commit is invented. The0.36.1 base is the same previously
recorded registry package/source snapshot. The [three-file local patch](physics/legacy-chart-only.patch)
restores those three exact old limit semantics under a probe-only switch, across
scalar/SIMD packing and generic rows. Original source notices remain. This is
isolated licensed source research, not a production backend option.

One binary ran four18-case paired900-tick modes: stock, old limits only, old
limits plus the previously measured SE(3) correction, and that combination with
the existing8-extra request interpreted through the prior PGS mapping. No new
values, masses, constraints, motors, CCD flags or timestep settings were chosen.
The stock physical results exactly reproduce the prior control (excluding time).

| Default scenario | Stock anchor / limit | Old limits only | Old limits + SE(3) | Plus existing PGS8 mapping |
| --- | --- | --- | --- | --- |
| High ejection |0.166241 /0.190463 |0.108633 /0.026191 |0.002032 /0.016552 |0.002458 /0.091697 |
| Wall |0.008089 /0.045158 |0.004238 /0.035365 |0.003768 /0.045503 |0.002340 /0.096773 |
| Hinge |0.007670 /0.009550 |0.004040 /0.006314 |0.004040 /0.006314 |0.000854 /0.005666 |

Old limits alone fail high-ejection anchor and sleep (0/16 at900ticks). The
combined mode passes the unchanged default bounds and sleeps16/16, including the
high-ejection case. All72 measurements remain finite and energy-bounded. The
extra PGS mapping has worse default angular margin, and leaves baseline physics
bit-identical to the non-PGS combined mode because baseline requests zero extras.

This is **not global acceptance**. The accepted historical velocity-selection
[0.31 baseline receipt](../../velocity-popin/ragdoll-lab.json) records high-ejection
anchor0.046063m, limit excess0.219737rad,0/11asleep. Current stock is0.065091m/
0.312384rad; the combined global experiment worsens it further to0.080050m/
0.464584rad. It cannot be presented as restoring the accepted baseline.

The actual root's unmodified tests were built through the isolated dependency
graph and executed against the combined backend: biomechanics19passed (including
unchanged#68), models13passed, collision16passed, vehicle36passed/one existing
ignored, solid targets1passed,100high-speed drops1passed, static parity1passed
with240/240bit-identical rotations. The initial broad static filter selected
zero tests; the named actual test was then explicitly executed and its receipt
is archived. These passing suites do not override the baseline/world hazards.

An independently authored [general CCD guard](physics/legacy-chart-ccd-guards.rs)
checks a lone chassis, three fixed-jointed cuboids translating, a spinning chain
in a floor/front-wall/ceiling/side-wall corner, and that chain contacting an
unrelated dynamic target. Initial rigid motion is consistent, with no forces or
gravity;300steps at1/240s sample all dynamic shapes against all static geometry,
including32interpolated poses per step. The predeclared penetration cap is0.02m,
energy cap1.02times initial. Single-body and pure translation match stock exactly;
all energies remain at most initial and all states are finite. However:

| General guard | Stock worst penetration | Combined worst penetration |
| --- | ---: | ---: |
| Spinning jointed corner |0.017810m (pass) |0.025184m (fail) |
| With unrelated dynamic target |0.018567m (pass) |0.035463m (fail) |

The sampled sweep maxima equal those discrete maxima in these cases;32samples
cannot prove continuous clearance between samples. The extra penetration itself
is enough to veto the unchanged witness correction. A hypothetical explicit
per-joint legacy-coordinate mode and per-body articulated-CCD opt-in could retain
baseline's modern solver path, and joint-only connected groups would avoid
contact-island contamination, but activation gates alone do not fix this corner
hazard. No such production mode is implemented or approved.

The global candidate remains **rejected** despite the positive default causal
control. No baseline criterion, contact guard or existing assertion is weakened.
A future coherent articulation CCD algorithm must account for every member's
hazards, rather than only the selected witness, before a separate decision.

[Four-mode stock](physics/legacy-chart-stock.json),
[old limits](physics/legacy-chart-old-limits.json),
[combined](physics/legacy-chart-old-limits-se3.json),
[combined PGS8](physics/legacy-chart-old-limits-se3-pgs8.json),
[stock guards](physics/legacy-chart-ccd-guards-stock.json),
[combined guards](physics/legacy-chart-ccd-guards-old-limits-se3.json),
[CPU receipt](physics/legacy-chart-cpu.json).
Process CPU was33.36/37.76/40.64/38.19s respectively; these shared-machine debug
observations are not release FPS/performance certification. Independent Btrfs
copy-on-write artifacts avoided the root Cargo lock; no production dependency,
Cargo.lock, physics source or settings changed for the experiment.

## Handoff

REG-STATIC-01 has a targeted adapter/measurement correction with passing
physical and math evidence; the coordinator must run final integrated native
and strict checks. REG-RAGDOLL-01 remains explicitly failing. No rig/body/joint/
CCD/solver/muscle production settings changed, and no test threshold was
relaxed or disabled. No task IDs, content/media assets or physics engine
versions were added. ADR226's same-version adapter source intake is the only
dependency-source change. The temporary lab probe visibility and ignored test were removed. Rejected
backend experiments leave production physics numerics untouched. A separately
authorized renderer-boundary cleanup removes the proven always-None preview
helmet lookup: the same `shape(s[i])` fallback remains. Its preserved pre-change
source/hash proof is in `preview-helmet-dead-branch.json`; fresh shared-artifact checks subsequently pass all13 model tests (including
strict recovery timing and both180-tick zero-error physics traces), renderer-free
startup/recovery for both rigs, and23 recovery tests. See ACTOR_BOUNDARIES.md and
KCC_PROPAGATION.md for the separate adapter schedule correction.


## Actor boundary initialization controls (ADR234/ADR235)

The noArt physical/presentation split exposed a real backend initialization
coupling. Pending colliders retained identical part order, but body and joint
query iteration depended on the archetype sequence. The pre-boundary hinge
fixture measured angular excess0.009550095; the split measured0.105731726
against the unchanged0.08 bound. An independent pre-boundary fixture adding
ADR233's `mark_dirty_trees` produced exactly the same anchor0.007670259 and
excess0.009550095 with the marker absent/present. This does not implicate the
accepted KCC schedule correction.

ADR234's empty existing-child-container preservation experiment improved hinge
excess to0.049916565 and restored bracing, but failed to restore actual backend
handle mapping and worsened the unchanged wall limit to0.29169583 (>0.10).
It was rejected and the container insertion was reverted. The exploratory new
raw-handle-array hypothesis test was archived and replaced by a cross-layout
physical contract test; no preexisting assertion was altered.

ADR235's canonical body/impulse-joint pending Entity-index order makes backend
identity and all240 fixed-step articulated positions, rotations and velocities
independent of client-only metadata/child attachment. The same new test fails
before canonical ordering and passes afterwards. However, **this control is not
accepted for production promotion**: unchanged hinge excess remains0.105731726
and wall worsens to0.33568227. A stable adapter identity alone does not establish
accepted rig behavior. Multibody initialization and every physical numeric
setting are unchanged.

A further isolated, same-binary causal control uses the previously documented
Apache-licensed Rapier0.31 angular-limit semantics only. CCD coherence and PGS
compatibility flags are explicitly absent. All19 unchanged biomechanics tests
are executed against the current canonical adapter and temporary backend:

| Mode | Pass/fail | Hinge excess | Wall excess | High-ejection anchor |
| --- | --- | ---: | ---: | ---: |
| Modern stock |17/2 |0.105731726 |0.33568227 |Not reached by wall-first assertion |
| Old limit chart only |18/1 |0.00387536 |0.052673936 |0.16175804 (>0.05) |

The old-chart high ejection sleeps all16 bodies, angular excess0.031487882, and
still fails the original anchor bound. This is a causal correction candidate for
the newly exposed angular failures, **not** a completed #68 fix. No old-limit
backend is integrated in the production graph. Any future mode would require an
explicit per-joint coordinate-chart field, Modern by default, including proper
scalar/SIMD lane forwarding; enabling a global flag would alter the baseline and
is not an acceptable production design.

Receipts: [stock19](initialization-order/canonical-stock-biomechanics.txt),
[old-chart19](initialization-order/canonical-old-limits-biomechanics.txt), and
[pre-boundary marker control](initialization-order/pre-boundary-mark-dirty-control.txt).
The paired same-binary all18-scenario matrix is complete:
[canonical Modern18](initialization-order/canonical-stock-18.json),
[global old-chart18](initialization-order/canonical-old-limits-18.json), and
[CPU receipt](initialization-order/canonical-chart-cpu.json). All36 observations
are finite. Default high-ejection anchor changes0.10438775→0.16175804, angular
excess0.124758184→0.031487882; neither mode passes the0.05 anchor bound.
Default road-tumble angular excess changes0.6278215→0.02570373 and pileup
0.26237196→0.03854984, all16/240 bodies sleeping in both modes. The global
old-chart baseline high ejection worsens0.065090716/0.3123844 to
0.08004999/0.46458444 (anchor/angle); baseline pileup sleepers110→55. Thus the
global mode is vetoed, irrespective of its correction of the new default angular
failures. Baseline Modern trajectories have the same measured bounds/sleep counts
as the earlier stock18; floating summation order changes a few energy totals by
~1e-11 J and a tied peak-speed part differs, so no bit-identity claim is made.

The test artifact SHA256 is
`4a745b733a816cadda34af68f79186a2e882a19659368cec77cf385dc2c60e6e`,
the18-case probe SHA256 is
`6ac1d8333792e48c00b528b1adfc7ed52a7936c67dbd295a88fa9391dd83afd5`.
Measured shared-machine process CPU30.80s/38.98s and wall14.19s/15.08s are
diagnostic receipts, not a release performance guarantee. The private COW target
and temporary manifest preserve production Cargo.toml/Cargo.lock and backend.
An explicit per-joint compatibility mode remains a design proposal requiring a
separate decision and independent Modern-control differential checks.


### Combined construction cause control and selected correction

A further independent snapshot reverted ADR235 body/joint sorting, preserved
`Children` immediately after Candidate and before each original eleven-body
joint, and removed the transient presentation marker insertion on the physical
torso. The immediate compatibility wrapper had inserted then removed
`PendingHuman`; even a transient component transition moves rows in the body
archetype table. A final-component inventory therefore did not detect the cause.
No backend limit/CCD/PGS patch was present in this experiment.

The unchanged19 tests pass18, with only the existing high-ejection test failing.
Hinge anchor/excess return **exactly** to0.007670259/0.009550095. Wall
anchor/excess0.0019037749/0.08628535 pass both original bounds. Bracing passes.
High ejection improves anchor0.1662408→0.061644778 but worsens angular
excess0.19046322→0.44384086; this remains an explicit #68 failure, not an
accepted crash-response result. All16 bodies sleep. In the complete paired18
control, baseline all9 anchor/angular/sleep measurements exactly match the
pre-boundary stock18; default limb-force/torso/hinge measurements also match.
Default road-tumble excess0.27984524 (prior0.27074516), wall0.08628535
(prior0.04515809), pileup0.325598 (prior0.89775366), all16/240 bodies sleep.
No claim of universal trajectory identity is made.

Receipts: [combined unchanged19](initialization-order/combined-constructor-biomechanics.txt),
[paired18](initialization-order/combined-constructor-18.json),
[actual handles and raw probe](initialization-order/combined-constructor-probe.txt).
This snapshot had no presentation requests solely to isolate physical cause;
production instead uses a genuine typed `PendingHumans` resource queue. The
immediate wrapper cancels its queued description, while the normal client Update
consumer attaches the same visuals. Generation-aware pruning in the authoritative
plugin removes descriptions whose physical bodies have died, including noArt
operation. No presentation marker is inserted on a physical humanoid body.

ADR235 canonical body/joint initialization changes are fully reverted. Vendored
adapter runtime changes return to exactly collider ordering and the accepted KCC
mark-dirty propagation call. The rejected generic layout test was replaced by
an actual immediate-vs-queued humanoid factory test checking both rigs' backend
handles and240 fixed-step transforms/velocities without Art. Fresh integrated
factory/model/noArt checks are pending at this source-freeze checkpoint; no
Rapier backend import or per-joint semantic migration is needed to address the
new hinge/wall/bracing regressions.


The first production queue attempt was also rejected: the immediate compatibility
wrapper briefly enqueued/cancelled a data request, lazily creating the queue
resource between body construction and anatomical initialization. In Bevy0.20 a
resource has an entity, so this still changed allocation order. Its original19
suite had18 passes but failed at **wall**, excess0.73422575, not the later
high-ejection case. A preliminary name-only summary incorrectly called this the
known high failure; the actual per-case measurement corrected that report before
acceptance. The new factory test additionally needed the existing three-update
backend initialization warmup before testing handles; its first failure had zero
backend bodies and established no trajectory result.

The corrected source separates the pure eleven-body constructor from both
wrappers. The immediate legacy wrapper never requests/cancels/initializes the
queue; only the physical production wrapper emits a description. The real
authoritative plugin initializes the queue before actors. The noArt test fixture
allocates the queue in place of Art at the pre-actor resource slot and never
creates/removes Art, avoiding entity recycling before distal allocation.
Verification of this corrected artifact remains pending; no failed intermediate
artifact is treated as accepted.


### Identical component sets establish the adapter boundary (ADR236)

The corrected pure-constructor/queue experiment still fails **actual** noArt/
client physical parity: every one of16 parts has identical physical component
names before backend initialization, but table chronology differs (root client
Archetype59/Table33 vs noArt52/26; originalparts1–10 client60/34 vs noArt50/24;
distal client61/35 vs noArt51/25). Collider handles agree. Body/joint order differs
across entire groups; checking only the root before a pose assertion had hidden
that distinction. The new test now asserts **all** role-mapped body/joint/collider
handles together before any pose comparison. This is a causal veto of further
renderer-archetype mimicry, not a missing physical field.
[Full pre-backend component/table inventory](initialization-order/identical-components-layout-veto.txt).

ADR236 records the decision before importing the exact installed Apache
Rapier0.36.1 source. Generic pending body/joint index ordering is restored in the
adapter. A typed per-joint AngularCoordinateChart defaults to Modern, including
serde missing-field defaults; **only** the anatomical velocity joint constructor
opts into LegacySineHalf. The legacy sine-half coordinate, matching Jacobian and
bias are forwarded through scalar, SIMD per-lane masks and generic angular rows.
No environment flag, game/user-data/body-count heuristic, CCD/PGS algorithm or
numeric body/joint/motor/limit/solver value is changed. The baseline constructor
continues to create ordinary Modern joints. Exact registry/VCS/Apache/old0.31
provenance and five modified source-file notices are recorded in
vendor/rapier3d-0.36.1/PATCHES.md; the adapter again has four modified files.

First integrated ADR236 artifact road_dash-16177445c288376c passes the new actual
factory parity (both rigs' all-role handles and240-step pose/velocity<1e-6), and
18/19 original biomechanics tests. Hinge excess0.0063141584 and wall
0.052673936 pass; bracing passes. The high-ejection anchor remains0.16175804
(>0.05), angular excess0.031487882, all16 sleep. The original high-ejection
assertion remains enabled and failing. This is19/20 including the new test,
**not** full Epic completion.

Independent backend tests pass alternating Modern/Legacy SIMD rows against
independent scalar RHS/bounds/Jacobians, with a fixture that distinguishes the
charts. The existing upstream Modern near-antipode slope test also passes.
[Mixed SIMD receipt](initialization-order/adr236-mixed-simd.txt),
[Modern receipt](initialization-order/adr236-modern-antipode.txt).
These use a private manifest pointing to the exact vendored source with the
upstream lock/dev test dependencies; no additional production package versions
or workspace members are introduced. The private unit graph was necessary
because Cargo refuses dependency-package tests needing dev dependencies when the
package is not a workspace member. The primary production lock changes only the
same-version Rapier package source/checksum, alongside the existing adapter patch.

**A real noArt recovery veto remains open at this checkpoint.**87 other owned
model/recovery/authority/NPC/contact guards pass, but actual startup/inventory/
crash→run→remount does not complete for anatomy within1800 ticks. All17 owned
bodies are finite; torso(317.45743,0.16970718,6.25721) is nearly motionless,
Brain/Pilot Rest and supported. Stand-up placement exhausts its3s watch and
explicitly records RecoveryBlocked, freezing Falling at4.8167s. Wreck pose is
(317.50012,0.6471669,5.873829), so the actual overlap/clear-route admission must
be diagnosed rather than tuning rest/timeout thresholds. This fixture uses the
default Assisted adapter (no BikeState cache); assisted crash origin intentionally
comes from Track::sample_route, explaining the world X coordinate despite a test
Transform::ZERO assignment. [Actual failure](initialization-order/adr236-headless-veto.txt).
No claim of accepted native feel, full recovery success or final paired18 is made.


The next combined final-source artifact (same -16177445c288376c filename, freshly
linked after Modern-only precompute cleanup and whole-shape stand-up source)
repeats19/20 biomechanics: original18/19 plus the new both-rig factory parity
pass. Wall is0.009747991m anchor/0.052673936rad excess (pass), high ejection is
0.16175804m/0.031487882rad (anchor fails); all16 sleep and energy stays bounded.
Static full trajectory1, static measurement math2 and idle/animated KCC1 pass.
All **82** upstream/internal backend library unit tests pass in2.15s on the
private default-feature debug unit artifact, including the added mixed-lane
case and retained Modern near-antipode guard. This does not claim external
upstream integration datasets, other feature matrices or hardware validation.
[Final20](initialization-order/adr236-biomechanics-final.txt),
[static](initialization-order/adr236-static-final.txt),
[static math](initialization-order/adr236-static-math-final.txt),
[KCC](initialization-order/adr236-kcc-final.txt),
[all82 library tests](initialization-order/adr236-backend-all.txt).
Modern precompute does not evaluate unused legacy sine for free/infinite bounds.
The exact five-file upstream/patched SHA manifest is
[adr236-source-manifest.json](initialization-order/adr236-source-manifest.json).


### Current resolution — actual noArt recovery admission is green

The earlier handoff/checkpoints above are chronological evidence; this section
supersedes their current-source/admission status without removing failed controls.
The unchanged real noArt startup/inventory/crash→GettingUp→Running→Mounting→Riding
fixture now passes **both rigs within its unchanged1800-tick budget**. All15
stand-up tests pass, including captured actual rotated foot/wrist poses, low
under-wreck egress, shared floor/wall/ceiling rejection, deep initial wall
penetration, far-coordinate uncertainty, wrong-owner/wrong-kind/stale wreck
identity and later-feature re-entry. [Actual noArt result](initialization-order/adr236-headless-resolved.txt),
[all15 stand-up guards](initialization-order/adr236-standup-resolved.txt).

The resolution uses the actual owned collider shapes/world poses as a rigid group
for bounded lateral egress then rise. Every part's route and endpoint are checked;
no body/wreck pose, velocity, force, geometry, ReleaseGrace or solver setting is
edited. A shared support-half-space certificate resolves noisy zero-TOI floor
casts and capsule-floor contact-query disagreement. It covers the whole obstacle
AABB and whole fixed-rotation swept shape, applies only to actual initial
intersections, refuses nonfinite inputs or uncertainty beyond the existing3cm
contact budget, and subtracts uncertainty from that budget. Above-plane shared
walls/ceilings retain ordinary casts.

The final measured blocker was a foot4.0685cm inside its **current own wreck**.
Only the exact current recovery.wreck Entity, validated by owner and BodyKind,
can exit this existing overlap on the first lateral leg with strictly separating
motion. All other objects retain the3cm limit. The own wreck cannot be certified
away as floor and remains in every raw cast; all lateral endpoints must be fully
clear of it before the rise. Foreign/stale/wrong-kind identities and a later
feature of the same own-wreck collider are rejected. This is a bounded recovery
admission correction, not passive-ragdoll/engine tuning or a waiver of physical
bounds.

ADR236's targeted backend library82/82, actual both-rig factory parity,
hinge/wall/bracing, static trajectory/math and KCC results remain as recorded.
**REG-RAGDOLL-01/#68 remains enabled and failing:** latest high-speed ejection
anchor0.16175804m exceeds0.05m, despite angular excess0.031487882rad, all16
sleeping and bounded energy. The full strict default/offline/domain/workspace/
soak/build driver is running under the coordinator; its results, final paired18
CLI and paired native/feel/hardware gates are **pending**, not claimed here.
Vendor/license/source hashes are unchanged by the recovery admission resolution.


## Final private CommonMinFraction + LegacySineHalf experiment — rejected

A final explicitly authorized causal combination was tested after the frozen
production native checkpoint; **no production Rust, dependency, flags or tests
were edited**. The private source snapshot is published source revision
`83fbc4cbb32319d606d47959e923c7172a151963`, with an independent copy-on-write Cargo
target. A typed per-joint CcdSynchronizationPolicy defaults to Independent;
private caller authoring opts anatomical joints into CommonMinFraction. It does
not infer policy from the angular chart, gameplay identity, user data or body
count. Enabled impulse-joint connectivity excludes contacts/fixed terrain;
partial-policy, mixed-tier, inactive or world-attached components retain
Independent. Uniform automatic groups clamp before the deferred bullet pass;
uniform bullet groups clamp after it. All member original solved poses are
snapshotted, including inactive-CCD members. Each uses its original
Sweep::from_poses(...).transform_at(common_min); no witness SE3, PGS mapping or
numeric CCD/body/solver changes are present. Sensor cutoffs use that same original
fraction. Neither this field nor this algorithm is shipped.

The unguarded combination gives an important **causal positive**, not acceptance:
all20 original/current biomechanics tests pass, including unchanged #68. High
anchor/excess0.007722052m/0.014306205rad, all16 asleep and energy bounded;
wall0.0044244574m/0.03662455rad. Both18-case matrices run in the same binary;
all9 baseline measurements are exactly equal excluding wall-clock timing.
However, adversarial geometry vetoes the candidate:

| Guard (unchanged2cm clearance cap) | Independent | Unguarded CommonMin |
| --- | ---: | ---: |
| Spinning articulated static corner (both tiers) |0.0178103m |0.0206752m **fail** |
| Bullet group stops into unrelated bullet's path |0.005m |0.195m **fail** |
| Automatic group stops into moving kinematic traffic |0.005m |0.195m **fail** |

The latter two have initially separate bodies whose nominal motions would clear
one another. Earlier stopping is an original **individual** motion prefix, but
changes relative timing and can introduce an inter-body collision. The automatic
component/external-bullet case stays within0.005m because the target poses are
updated before the deferred bullet pass; this does not validate other tiers.
Static prefix reasoning also does not establish full-episode clearance under
subsequent solver feedback. No bound was relaxed to make these cases pass.

One final safeguarded variant was authorized and then stopped. It preserves the
Independent/reference endpoints, constructs all CommonMin candidate endpoints
locally, and commits no pose or sensor fraction until all checks pass. A
rotation-conservative COM-swept sphere bound rejects nearby **unrelated nonfixed**
hazards, including moving kinematics/bullets. Actual member geometry is checked
against fixed obstacles using the existing IntegrationParameters
allowed_linear_error; unsupported, nonfinite, uncertain or deeper contacts reject
the entire proposal atomically. No2cm test constant or new physical setting is
used in the algorithm.

This variant prevents both moving-body adversaries:0.005m and exactly the
Independent endpoints. It nevertheless **fails #68** again (anchor0.118782036m
>0.05m, angle0.014306205rad, all16 asleep), and the full spinning-corner episode
still reaches0.0206752m >0.02m. The endpoint certificate is therefore insufficient
as a whole-episode correction. Its20-test result is19 pass/1 fail; all9 baseline
measurements remain exactly equal excluding timing. Both variants are rejected;
there is no additional algorithm iteration or production promotion.

The38-row guard record also retains genuine pre-existing Independent limitations,
classified under existing RFU-ENGINE-02 / V2-01-005 research gates, with no new IDs:
the jointed dynamic-target scene starts with minimum shape clearance0.100000m
and zero penetration. With automatic group bodies (fixed-only CCD tier) and an
opposite full-CCD target it reaches0.323057m pair penetration; with full-CCD group
bodies and an opposite automatic target it reaches0.044589m fixed penetration.
These are valid clear-start observations of the existing tier/CCD/solver scope,
not discarded as invalid fixtures. The safeguarded candidate exactly preserves
those reported penetration/energy metrics; both absolute bounds still fail.
Do not claim all38 rows pass. Every stock-clear hard gate retained its original
absolute limit.

Other controls: sensor events2→0 at the earlier synchronized cutoff; all such
sensor guards pass in both tiers. Mixed-policy/tier fallback pose/velocity digests
match Independent. An inactive-CCD member is included in the unguarded clamp
(progress0.125→0.075m without altering its false CCD-active flag); the guarded
variant rejects that proposal atomically and preserves Independent. The
collision-free unrelated sentinel's full-step pose/velocity digest is identical
across all modes. All measured states remain finite and energy ratios stay at
most1.0 in these guards. Sampled sweep clearance uses32 samples in long corner
cases and64 in adversaries; it is not a proof between samples, and the discrete
penetration veto is sufficient regardless.

Evidence: [unguarded source/hash manifest](physics/common-min-legacy-rejected/source-manifest.json),
[source patch](physics/common-min-legacy-rejected/source.patch),
[all20 causal positive](physics/common-min-legacy-rejected/common-physics20.txt),
[common18](physics/common-min-legacy-rejected/common-18.json),
[Independent18](physics/common-min-legacy-rejected/independent-18.json),
[baseline differential](physics/common-min-legacy-rejected/baseline-differential.json),
[original38 guard rows](physics/common-min-legacy-rejected/guards.json),
[safeguarded source/hash manifest](physics/common-min-legacy-rejected/safeguarded/source-manifest.json),
[safeguarded20](physics/common-min-legacy-rejected/safeguarded/common-physics20.txt),
[safeguarded38](physics/common-min-legacy-rejected/safeguarded/guards.json), and
[safeguarded baseline differential](physics/common-min-legacy-rejected/safeguarded/SAFE-BASELINE_DIFFERENTIAL.json).
Build logs, per-stage CPU/wall receipts, both artifact SHA256 values and complete
guard sources accompany each record. A first guarded harness measurement compile
failed because Parry's distance result is ShapeDistance, not f32; a shell then ran
the old executable. That stale output was identified before reporting guarded
success and replaced by a successful checked build/run. Only the latter's
38-row file (with explicit initial-clearance measurements) is attributed to the
safeguarded source. The original unguarded rows remain separately archived.

**Current published production remains unchanged; REG-RAGDOLL-01/#68 remains
open and enabled at its recorded0.16175804m anchor failure.** The frozen native
matrix resumes with its already recorded binary; all private Cargo/physics/
guard/hash jobs ended before GPU/native control returned to the coordinator.

### Private rotational query-bounds correctness probe — rejected

A subsequent read-only review found a separate geometric limitation in
`dynamics/ccd/sweeps.rs`: the union of only the start/end shape AABBs does not
bound an arbitrary rotating shape throughout its sweep. This is independent of
the rejected articulated group-clamp algorithms. The private candidate restored
all original CCD/joint/pipeline code from published source
`83fbc4cbb32319d606d47959e923c7172a151963`, then replaced only that query bound
with the COM-segment AABB expanded by a rotation-conservative bounding-sphere
radius (including the local sphere-center/COM offset). An environment switch
exists solely in this private comparator; no production code was changed.

The independently written narrow test uses a box with half extents
(1, 0.05, 0.05), center Y=0.98, rotating about Z from 70 to 110 degrees above a
flat floor. Its 40-degree sweep starts and ends clear, but its actual original
Sweep midpoint intersects the floor. The test verified that the old endpoint
union misses the floor even with the existing prediction expansion, while the
candidate query bound includes it. The body also passes the actual fast-CCD
eligibility check. **Nevertheless, the actual `sweep_fast_body` result remains
fraction 1**, so the unchanged positive collision assertion fails. Fresh result:
0 pass / 1 fail / 82 filtered out, after an 8.51-second compile. No fixture,
threshold, CCD setting, rig parameter or narrowphase algorithm was adjusted to
make this pass.

The read-only narrowphase review found a consistent explanation, not a new
implemented repair: Parry 0.31.1 `query/sweep_toi/sweep_toi.rs` initializes the
separation search at `t_max` and can immediately return `Separated` when the
final configuration is separated along the current axis. Endpoint separation
does not prove separation throughout this rotating motion. No branch trace was
captured, so that explanation remains a source-based inference; the measured
full-CCD miss is established by the failing test. Expanded broadphase bounds
alone therefore do not establish a usable collision correction or a #68 fix.

The bounded candidate was stopped at its own failing positive. The original20,
paired18 and adversarial38 suites were **not run** for this candidate. All CPU,
Cargo and GPU work was released directly to the verification coordinator before
lightweight archiving. Production remains unchanged; REG-RAGDOLL-01/#68 and the
existing RFU-ENGINE-02 / V2-01-005 CCD research gates stay open. No new task ID,
physics tuning, group clamp, SE(3) correction or backend migration was added.

Evidence: [exact private source patch](physics/rotation-aabb-rejected/source.patch),
[source and artifact manifest](physics/rotation-aabb-rejected/source-manifest.json),
and [fresh failing build/test receipt](physics/rotation-aabb-rejected/regression-build-and-test.txt).
The private unit artifact SHA256 is
`bf1233444b02a5cf813709715918a264bab37133a5f1dc9674fc0dbdb9f5517e`.
An initial copied-target freshness attempt ran an old binary with zero matching
tests; it is not counted. Only the subsequent package-clean/rebuild receipt
containing the actual one-test failure is attributed to this source.

### Windows source83 bracing publication defect — correction awaiting verification

The actual source83 Windows CI failed the unchanged bracing test in both default
and offline builds. [Archived diagnostics](ci-source83-windows-results.txt) show
all16 segment linear/angular speeds exactly zero and actual upward fixed-floor
solver contacts on parts3/4/14/15. The three core centers remain above their
existing oriented-extent-plus8cm floor probes. This is a software observation
failure; a hardware-coverage waiver does not cover it.

`muscles::update` already accepted this state using verified upward fixed-limb
contact and maximum segment speeds below0.05m/s and0.1rad/s. The immediately
chained `velocity::update` overwrote Brain.supported with its narrower core
contact/probe result, discarding that valid resting-support observation. The
source correction shares the existing physical-rest observation predicate in
`biomechanics/support.rs`, with one owner for those two unchanged limits, and
makes velocity publication retain the same verified resting support. Actual
fixed-body/nonsensor/active solver-contact classification, configured normal
threshold0.65, core8cm probes and every rig/solver/controller setting remain
unchanged. This helper deduplicates existing adapter observation; it adds no new
domain policy or tuning.

A new regression reconstructs all16 measured Windows transforms with real
colliders, uses the existing CollisionOnly mode solely to freeze the test
snapshot while generating actual backend contacts, verifies that direct core
support and all core probes fail, and runs both actual production systems in
publication order. The entire rig and floor are also rotated90 degrees to
require wall contacts without ground support. Separate captured-core and
threshold-boundary/no-contact/moving/wall negatives accompany it. The original
900-tick physical bracing test and all its limits remain unchanged. Source is
frozen for the coordinator's fresh build; these new tests have not yet been run
at this report checkpoint. No native or Windows rerun is claimed.

A source-write/compile handoff race occurred before the hold message arrived:
the coordinator's preceding final release may have parsed some of this untested
source. That binary is quarantined and will not be attributed to sourceCCA or
used for native acceptance. The next fresh build must establish exact provenance.

Before running the fresh artifact, coordinator review caught a defect in the
initial correction: resting support can be true while the core normal sum is
zero. Normalizing that core sum would produce NaNs. The source now uses the
actual upward limb-contact normal sum for the resting-only branch, retains core
normals when present and Y when unsupported. The captured production-system
regression also asserts finite Brain activation/targets, Pilot.supine, all body
translations/rotations and linear/angular velocities in both ground/wall cases.
The first focused artifact was not run as acceptance; its completed compile was
followed by this correction and another source freeze for a fresh build.

Fresh finite-normal artifact focused execution is now green:
[actual captured Windows pose/contact publication pipeline](physics/windows-support-pipeline.txt)
(ground and rotated-wall, including finite-state checks),
[shared observation rules](physics/shared-support-rules.txt) (2 tests),
[unchanged physical bracing/release test](physics/bracing-support-unchanged.txt),
and [existing wall-only support negative](physics/wall-support-negative.txt).
These are Linux executions reproducing the captured Windows state; an actual
Windows rerun remains required. The coordinator owns the remaining full checks,
paired lab and exact-source release build. REG-RAGDOLL-01/#68 remains enabled.

Windows source83 high-ejection anchor is0.087137625m (fails.05m), not the Linux0.16175804m trajectory. Windows wall anchor0.008781085m and high angular excess0.01977323rad pass; all16 sleep/finite/energy bounds pass. Default/offline measurements agree within each platform, not across platforms. The retained test is failed on both and no cross-platform trajectory identity is asserted.

### Legacy nonlinear CCD API feasibility gate — stage1 pass only

A read-only comparison confirmed that installed Parry0.31.1 retains public
NonlinearRigidMotion and nonlinear shape-cast APIs used by historical Rapier
CCD. These route through a separate nonlinear query implementation rather than
the optimized SweepTOI path. A full old TOI-heap/resweep compatibility path has
not been empirically tested and was not ruled out merely by the rejected group
clamps or query-bounds-only probe.

The coordinator authorized one private mandatory gate first: the exact same
rotating-box/floor fixture, actual installed nonlinear pair cast with historical
pair-travel admission, then the historical0.15*thickness minimum-progress and
exponential-motion clamp. Candidates are conservatively enumerated, so the
endpoint-union query-box limitation does not hide this pair. This changes no
fixture geometry, motion or tolerance. **The gate passes**, including a genuine
interior TOI and endpoint contact within the existing IntegrationParameters
allowed_linear_error. Fresh compile8.39s;1 pass/0 fail/82 filtered out. A private
package clean ensured this was the actual new matching test, not a copied stale
artifact. CPU/Cargo was immediately released directly to the verification
coordinator; no GPU work occurred.

This proves the installed API can handle this specific positive. It does not
prove #68, joint closure, the whole heap/resweep algorithm, all CCD corner cases,
performance or baseline parity. The full typed-mode compatibility path,20/18/38
suites and native tests were not implemented/run at this stage. Production is
unchanged, with isolated eleven-body Modern behavior untouched.

Historical algorithm differences must remain explicit before a future port:
old activation uses thickness/10 rather than Modern thickness*0.5; the old point
velocity bound is relative to the body origin rather than the modern COM; old
clamping includes the0.15*thickness minimum-progress rule; old dynamic impact
handling uses a global ordered TOI heap and frozen-time resweeps. These are
historical derived algorithm semantics, not new rig/solver tuning. Old Rapier
0.31 declared Parry0.25.1; a port using installed Parry0.31.1 cannot claim exact
old narrowphase arithmetic. Full installed Apache license and old source archive
hashes were verified; no reference/proprietary source was imported.

Evidence: [private stage1 patch](physics/legacy-heap-stage1/source.patch),
[provenance/source/artifact manifest](physics/legacy-heap-stage1/source-manifest.json),
and [fresh matching test receipt](physics/legacy-heap-stage1/test.txt).
Source SHA256`f693b97e0a138ebac6aed4f4e143efaaf54000e40437d0e3d7d8c67dcf80f3af`;
artifact SHA256`fb744a18d2a71c5a04ca4dbbcd9ac1e8c8d30010e9e30afafed492f24c94c099`.
REG-RAGDOLL-01/#68 remains open; any continuation requires separate coordinated
source/build authorization and all unchanged safety/control gates.

The subsequently authorized full private reference source uses an explicitly
named `LegacyScene` body selection: any opted enabled body selects the historical
CCD algorithm for the entire scene step, including Modern-body interactions.
This global scope is intentional; an origin-only partial heap would miss earlier
impacts that change a target's trajectory. No-opt-in scenes retain the current
Modern path. The anatomy16 private factory authors the selection; baseline11
remains Modern. All historical constants are retained; there is no group-min,
SE(3), PGS or constraint-projection algorithm. Candidate queries conservatively
enumerate enabled colliders with full historical-motion COM/sphere bounds,
without modifying the live broadphase. Current pair hooks/groups are preserved.
Prospective poses are checked finite before any sensor event or pose commit.

A bounded subsequent CPU window compiled this full backend source and reran only
the unchanged single nonlinear pair/clamp positive: **1 pass/0 fail/82 filtered**,
9.94-second final compile. The first compile exposed missing Vec/vec and
BoundingVolume imports and a mutable-local declaration; these API glue issues
were corrected within the window. Nine nonfatal warnings remain. This proves
backend compilation and the same narrow API/clamp gate; **it does not execute
or validate the global heap/resweep's behavior**. The application adapter/factory
and main library are not compiled at this checkpoint. Original20, paired18/9
baseline,38 safety guards, extra hooks/groups checks and native tests remain
unrun. Existing automatic-tier flags were not upgraded to historical full CCD;
those capability differences must remain visible in the guard results.

CPU/Cargo was immediately released directly to verification; production is
unchanged. No further work runs without an explicit coordinated window.
[Exact compiled source and provenance](physics/legacy-heap-full-first/source-manifest.json),
[full private patch](physics/legacy-heap-full-first/source.patch),
[first compile errors](physics/legacy-heap-full-first/first-compile-errors.txt), and
[fresh successful compile/test](physics/legacy-heap-full-first/fixed-compile-and-test.txt).
Artifact SHA256`8409b4f61f00728766cf889947dbe55f3a0b830603b44fd411bd6bf50fc70f7b`;
modified-source manifest SHA256`877016b6bc4f08f38a58a25fd7890844bf2bb5057f3951e03d92013ad524cc29`.

The first authorized private application build finished with exit101 before any
application test: three existing `include_str!` art inputs were absent from the
copied harness path graph. Fresh compiler JSON confirms the private Rapier and
BevyRapier adapter libraries compiled, but no new application test executable
was produced; factory selection and actual heap runtime remain unproven. The
CPU slot was released directly to verification/root, with no retry or GPU work.
Only afterward, source-only harness repair linked the private `art` directory to
the unchanged existing repository inputs. Their exact JSON hashes are recorded;
no art bytes, physical settings, assertions or application source were changed.
The next compile/run still requires an explicit CPU handoff.
[Failed application build](physics/legacy-heap-app-first/build.stderr),
[fresh compiler artifact/error receipt](physics/legacy-heap-app-first/compiler-result.json),
and [post-fix source/input manifest](physics/legacy-heap-app-first/source-manifest.json).

### LegacyScene application retry — stopped; accepted CCD assumption corrected

The exact-resource retry compiled the private application successfully in3m48s.
Fresh compiler JSON supplied the actual new test executable; its SHA256 is
`7d1348117eaebab123a9a5bee5389eea247b0d65dcf56f94410891afb8dd9218`.
The new selector matched1 test and failed (635filtered): it expected16Ccd
components but found0. The unchanged original Wall/High test also matched1 and
failed on High: Wall anchor0.009747991m/excess0.052673936rad passes; High
anchor0.16175804m/excess0.031487882rad fails the original0.05m bound. Both
scenarios remain finite with16asleep and bounded energy. These metrics are
exactly the Modern control and **do not prove execution of the historical heap**.
CPU/Cargo was immediately released directly to the main verification coordinator;
no full21/18/38 suites, native work or GPU work followed.

Source audit established the cause, independently confirmed by the coordinator:
the accepted source83/current anatomy constructor inserts Ccd::enabled(), then
**deliberately removes Ccd after adding SoftCcd{prediction:0.35}** in that same
constructor. Thus the accepted sixteen-body anatomy is hard-CCD-off, with
SoftCCD and Modern automatic fixed-geometry sweeps. The eleven-body baseline
retains hard CCD. I overlooked that existing removal and incorrectly assumed
all sixteen hard flags were enabled; the new selector's expectation was wrong.
No original assertion or accepted physics fixture failed because of the selector.
The private compatibility field was attached to the component subsequently
removed, so the backend never observed the requested mode. This is an
integration nonexecution, not a success or veto of historical heap behavior.

A separate typed body/scene marker could survive component removal without
changing the accepted flags. However, **exact historical0.31activation still
requires ccd_enabled=true**, so all sixteen authored hard-CCD-off limbs would
remain inactive. Such a global historical scene would suppress their Modern
automatic sweeps rather than exercise their motion through nonlinear heap CCD.
Enabling hard CCD or adding automatic legacy activation would change accepted
flags or create a hybrid algorithm, both outside this experiment's constraints.
The compatibility experiment therefore stops here. No separate marker, flag
change, new hybrid, tuning, group clamp or further compile/probe was added.
This does not establish that the engine is generally unfixable; it establishes
the concrete mismatch between exact historical eligibility and this accepted rig.
The prior direct nonlinear API/clamp positive remains valid only for its narrow
explicit pair query. REG-RAGDOLL-01/#68 stays open and enabled.

Evidence: [fresh compile/artifact receipt](physics/legacy-heap-app-retry-stopped/compiler-result.json),
[new selector's invalid expectation](physics/legacy-heap-app-retry-stopped/selector-invalid-expectation.txt),
[original Wall/High on Modern path](physics/legacy-heap-app-retry-stopped/original-wall-high-modern-path.txt),
[exact source/provenance and stopped status](physics/legacy-heap-app-retry-stopped/source-manifest.json),
and [private source patch](physics/legacy-heap-app-retry-stopped/source.patch).
All prior stage1/full-first/failed-resource records remain separate; none is
retroactively attributed to this application artifact or to proven heap runtime.

### Final read-only eligibility audit — compatibility provenance, no optout authorized

Installed upstream semantics are explicit and intentional. Unmodified registry
BevyRapier0.37.0 `src/dynamics/rigid_body.rs:535–560` documents that fast dynamic
bodies sweep fixed colliders even without Ccd; Ccd enables the wider bullet
tier. Unmodified Rapier0.36.1 `src/dynamics/ccd/ccd_solver.rs:64–99` states that
ccd_enabled no longer gates activation and implements that rule for ordinary
fast dynamics. `src/dynamics/ccd/sweeps.rs:23–49` separates automatic fixed/soft
mesh targets from the full-CCD tier. SoftCcd's prediction setting is independent
of this activation: it provides speculative constraints and does not opt a body
out of automatic motion clamping. The actual anatomy's SoftCcd0.35 therefore
coexists with Modern automatic fixed-scene CCD despite hardCcd=false.

Historical provenance is equally concrete. Repository commit `c3749559c5fb3b3dbddc29f62efb8cd231242a1f`
(`feat(physics): add optional biomechanical ragdoll comparison`) introduced the
same SoftCcd0.35 plus explicit removeCcd authoring. That commit's Cargo.lock pins
BevyRapier0.32.0 and Rapier0.31.0, with Rapier archive checksum
`68073fdc88f6b709002767ce8deffffb05ac06824bf9f98a23e270bcea64ba9f`.
Upstream0.31 `src/dynamics/ccd/ccd_solver.rs:80–107` gates activation on
ccd_enabled; its narrow phase separately consumes soft_ccd_prediction. Thus the
original authoring really did select speculative soft CCD without hard motion
clamping under that installed engine. This is evidence of a migration semantic
difference, not an invented numerical rationale.

A hypothetical explicitly typed per-body restoration of that old eligibility
would have historical compatibility provenance without changing numeric speed,
spin, prediction, joint or solver values. It would nevertheless remove an
intentional Modern collision-protection behavior from opted bodies. It is a
physics eligibility policy change, not proof of repaired joint CCD or complete
old-engine compatibility, and historical provenance is not permission to make
that change. No such optout implementation or probe is authorized or added.

Keeping other bodies on Modern could preserve their own activation/tier rules,
without globally disabling ordinary fast unflagged neighbors. It cannot promise
unchanged interacting trajectories. With max_ccd_substeps>1, suppressing an
origin's earliest impact can also change the global timestep partition and
therefore affect otherwise unrelated integration. No-opt-in/isolated11-body
scenes can retain the existing path, but any identity claim would require actual
paired measurements. The fused worker activation, pre-split activation and final
CCD pass would all need a consistent policy; changing only one is insufficient.

All38 prior safety guards remain binding. Opted automatic-tier bodies would lose
fixed-sweep protection; full hard-CCD and baseline controls must retain their
existing behavior. Corner, moving-target, mixed-tier/policy, energy and sentinel
contracts cannot be inferred safe from historical intent. The automatic-tier
sensor-crossing contract is a concrete incompatibility: if a body is removed
from continuous queries, the existing sensor fixture is clear at both endpoints
and its paired CCD crossing events disappear by construction. Keeping sensor
queries separately would introduce another hybrid policy rather than exact old
soft-only semantics. No existing guard or acceptance limit is waived or changed.

The coordinator accepted this source-only conclusion and explicitly stopped
physics candidate work. No optout, new algorithm, source/probe/build/GPU work or
new task ID follows this audit. REG-RAGDOLL-01/#68 remains enabled and open;
this records a bounded compatibility limitation, not an engine-impossibility
claim. Main native verification retains priority.

### Read-only position-kinematic fixed-substep timing audit

A separate native observation reported a prescribed traffic speed near12m/s but
near-zero backend velocity after physics. This audit concerns position-kinematic
timing, not the stopped ragdoll CCD experiments or a proven native incident
cause. No adapter edit, test, build, GPU work or new task ID is authorized here.

Current BevyRapier0.37 fixed mode (`plugin/context/mod.rs:2319–2344`) divides
1/60s into three full Rapier steps of1/180s and reuses the same next-position
target for all three. Normal ECS transform synchronization writes that target
once (`plugin/systems/rigid_body.rs:286–295`). Rapier0.36 derives position-based
kinematic velocity from `(next-current)/substep_dt`
(`pipeline/physics_pipeline/substep.rs:284–307`,
`dynamics/rigid_body_components.rs:155–166`), preserves the user-supplied next
pose in solver writeback, then commits current=next after each pipeline pass
(`substep.rs:129–135`; the parallel branch performs the same assignment).
No per-substep target interpolation was found elsewhere. TransformInterpolation
provides rendering snapshots, and apply_kinematic_targets is a separate
collision-only-mode teleport; neither distributes Full-mode targets.

For a constant-heading, zero-offset-COM fixture prescribed0.2m in1/60s, the
source-derived sequence is as follows; these are predictions, not measurements:

| Substep | Current pose at contact callback | Next target | Derived velocity | Pose after advance |
| --- | --- | --- | --- | --- |
| 1 | 0m | 0.2m | 36m/s | 0.2m |
| 2 | 0.2m | 0.2m | 0m/s | 0.2m |
| 3 | 0.2m | 0.2m | 0m/s | 0.2m |

The final backend sample is therefore the solver velocity **after the last
substep**, while whole-tick displacement divided by1/60s is12m/s. These are
different observables and must retain those labels. A final0.2m displacement
alone cannot demonstrate a12m/s contact trajectory throughout the tick.
Rapier's position-target docs describe computing velocity to reach the target
smoothly; the adapter Fixed docs describe substeps spanning the total Bevy tick.
The observed control flow is a timing behavior/possible integration limitation,
not evidence of intentional interpolation or, by itself, proof of a defect's
native consequences.

Historical installed BevyRapier0.32 `plugin/context/mod.rs:809+` performs the
same fixed substep loop with one target. Rapier0.31
`pipeline/physics_pipeline.rs:399–428` derives velocity each pass and
`:383–397` commits next pose each pass; its transform sync also writes one
position-based target. Thus the structure predates the0.36 migration. It must
not be described as a newly introduced migration bug.

A meaningful isolated test, if later authorized, should use the actual adapter
Fixed1/60/3 path. After warmup, set one position-based plate target0→0.2m once
through ordinary Transform sync. A wide frictionless plate under a dynamic
resting probe with normal gravity, sleeping disabled and contact-force events
provides persistent real solver contacts. A raw EventHandler records the
plate's current/next pose, linear/angular velocity and force for that exact pair
at each callback; current force emission occurs in solve.rs before final pose
advancement. Require actual positive-force callbacks and the expected pass
count so missing callbacks cannot count as evidence. Verify the default backend
CCD subdivision setting, rather than silently overriding it or assuming extra
CCD passes cannot occur. Record final position/velocity separately from those
contact-time samples and from whole-tick displacement-average speed.

Controls should retain the same1/60 prescribed displacement with one adapter
substep, a velocity-based body driven at12m/s across three substeps, and a
stationary target. Those distinguish position-target consumption from general
integration, sampler labeling or missing contacts. No production actor, rig,
force, solver number, prescribed target, tolerance or input timer changes are
part of this read-only design. Native Traffic27/collision/fence/airborne
causality remains unproven and under the main investigation; the coordinator's
native work retains priority. Physics investigation is idle after this note.
