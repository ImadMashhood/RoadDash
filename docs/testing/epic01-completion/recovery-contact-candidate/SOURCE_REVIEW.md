# Source review only: contact-qualified original support caching

Private sparse worktree `/tmp/epic01-grounded-start-worktree`, detached base
`7b3b47b6a6770b79fae7dea640b598214bd46229`.
Patch `/tmp/epic01-grounded-start-review.patch`.
Manifest `/tmp/epic01-grounded-start-manifest.json`.
No main-source changes, Cargo, compilation, tests or native execution. Scoped
rustfmt only. This is a candidate for review, not a promoted fix or passed receipt.

## Exact production delta

Only when the original upward-normal ray's candidate is rejected by the EXISTING
1.6m height guard, allow its support-plane input to be cached if `grounded_start`
certifies BOTH actual physical feet. The original candidate still continues/rejects;
all neighboring1.6m guards,33offsets/search radius, original-origin arithmetic,
closed volumes/full standing capsule, existing prone/actual-shape route checks,
solid filters and current own-wreck/deep-invalid terminal policy are unchanged.

The normal original path never calls this extra witness and retains its arithmetic.
No transforms, velocities, forces, contacts, wrecks or timers are written by it.

Caller ownership tightening is separately visible: the production owned-ragdoll
predicate now intersects the full generation-checked `recovery.parts` identities
with the existing OwnedBody(owner,Ragdoll) query. A new entity with the same owner
and a recycled index cannot replace a stale part entry. This also makes leftover
noncurrent bodies conservative solid obstacles rather than exempting them. For a
valid current rig its route filter is identical; no actor factory/physics changes.

## Witness contract

- All backend owned parts must be present as11or16 bodies, enabled/nonsensor, with
  finite poses and parent-body velocities. Actual Dynamic bodies qualify; Fixed
  frozen snapshot bodies can supply strict GEOMETRIC evidence too. Kinematic or
  missing-parent owned parts fail. Whole-rig speeds use existing strict resting
  limits linear<0.05m/s and angular<0.1rad/s. No new tuning/epsilon.
- Coverage is BOTH distinct actual feet: for16bodies, actual cuboid dimensions must
  match accepted anatomy spec14/15; for11, the accepted baseline lower-leg boxes
 8/10 represent its two ground ends. No Entity ordering/index guess, Pilot/Brain
  boolean, torso-only quiet state or downward-ray-only support is used.
- External support must be enabled/nonsensor and backend Fixed or bodyless. Exclude
  exact owner and owned parts including collider-parent aliases, plus the exact
  current own-wreck entity/parent. Dynamic/kinematic props are not fixed anchors.
- Query actual backend collider WORLD poses/shapes. `intersect_shape` only finds
  candidates; `Parry::contact(..., prediction=existing0.03)` must return finite
  points/normal/distance with signed distance IN[-0.03,0] and normal2.y>=existing
 1/sqrt2. normal2 is the external shape's outward world normal toward the foot.
  Positive prediction gaps DO NOT count as grounding. Unknown/unsupported contact
  or missing geometry fails closed. This is geometry, not a solver-force claim.

## Counterfactuals and retained tests (all UNRUN for this candidate)

The archived five test functions/assertions are copied verbatim as the prefix of
`tests/support_order_tests.rs`; SHA is recorded. Only a trailing additive-module
hook is appended. The exact archived snapshot JSON is copied unchanged. The
existing17guards stay unchanged except the new module declaration.

- Supported captured feet: test-authored pads intentionally overlap each exact
  lowest foot corner1mm. This is within EXISTING3cm depth budget; expected witness
  true and old-policy None→candidate Some after all unchanged route checks.
- Lifted airborne case: parts/wreck/neighbor lift1m, fixed floor/pads do not. Actual
  foot contact disappears; cached ray alone cannot qualify. Expected None remains.
- Missing original ray, shared floor/wall and unchanged Valley interlock/actual3s
  terminal/no-rescue checks remain strict None. Roof/car exact-origin controls and
  all existing17tests remain independent gates.

Six additive test functions cover positive-gap rejection, sensors/dynamic/kinematic
anchors, current own-wreck identity, wrong-owner/stale-generation current parts,
deep contact, and actual Dynamic contact settling. They do not change old assertions.

The Dynamic study converts only the two captured foot probes to real Dynamic bodies
with accepted foot mass/damping/material; other captured geometry stays frozen.
Normal simulation/gravity/solver run up to600ticks. No CollisionOnly, kinematic
freeze, forced sleep, pose writes after setup or injected contact is used. It
requires actual positive solver impulse during settling and a later strict
geometric witness. It is explicitly an ISOLATED FOOT CONTACT study, not a complete
articulated rig natural-settling claim. Actual articulated/model/native controls
remain separate and untouched.

## Deliberately unresolved limits / review decisions

1. A genuine Dynamic rest can have POSITIVE geometric gap due to existing solver
   prediction. The strict branch will reject that; the additive Dynamic study may
   therefore be legitimately RED. Do not enlarge geometric distance or relabel
   the failure. A separate current active upward solver-contact/positive-normal-
   impulse witness could be designed only after actual evidence requires it,
   with its own existing3cm bound, whole-rig rest and ownership controls. No such
   OR is implemented here and no force-support claim follows from geometry.
2. Existing route checks retain their proxy-first behavior. This patch does not
   silently replace routing or claim that the grounding witness proves the route.
   Any newly exposed low-wall/feature counterexample must veto promotion and be
   resolved explicitly; no wall/collider may be excluded by this witness.
3. Limb contact plane may differ from the original lower ray plane. The cache is
   only input to unchanged geometric route validation, not a claim those planes
   coincide. Current captured feet are about0.11–0.13m above the old ray plane and
   rest on CONTROLLED pads in this fixture. It is not a native road reconstruction.
4. Native Metro1 fresh terminal/contact replay remains UNRUN. Feet might hover,
   touch unsupported own wreck/foreign dynamic geometry, move beyond rest limits,
   or encounter a real route veto. No automatic native rescue/success is claimed.
5. Compiler/API checks and matching test counts are UNRUN. Retain any new failure
   honestly before considering source promotion or native execution. Root owns
   CPU/GPU authorization, the final combined source and checklist acceptance.
