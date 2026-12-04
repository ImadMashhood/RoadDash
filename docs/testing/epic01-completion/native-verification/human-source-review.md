# Walking-human native contact patch — isolated, unapplied, uncompiled

Patch: `/tmp/epic01-native-human-contact.patch`
Source: `/tmp/epic01-actor-contact-proposal/src/verification/actor_contacts.rs`
No shared repository edit, compilation, tests, native or GPU session was performed.
Rustfmt parsed the isolated module only. This is a review candidate, not passing
acceptance evidence. The new dispatch leaves existing native acceptance unchanged.

## Matrix and provenance

One episode/process: `human-hit60`, `human-hit120`, `human-near60`, `human-near120`.
Repeat each with `--ragdoll-baseline`. Example after approval/application/build:

    ROADDASH_TRACK=hills ROADDASH_VEHICLE=dynamic ROADDASH_RACE_SEED=25 \
      ROADDASH_NATIVE_ACCEPTANCE=human-hit60 FINAL_BINARY --smoke-test

Use the existing quiet runner: clear inherited ROADDASH variables, isolate saves,
settings/logs, retain source manifest and immutable binary SHA plus native stdout,
JSON, screenshots and exit status. Initial60/120km/h are LAUNCH speeds; actual
world/impact velocity is retained each fixed tick. No claim of exact120km/h impact.

Only one coherent initial-state write is made. Other racers, civilian traffic and
resident NPC/cross-traffic are removed to isolate the synthetic experiment; the
scene/road/props remain real Hills geometry. The real player Dynamic collider and
`environment::spawn_pedestrian_patrol` are retained, including the factory compound
capsule/kinematic body, Patrol1.2m/s and presentation. After setup, production owns
all transforms/forces/controls/patrol/contact/knockdown. No fixture writes NpcHit,
CollisionEvent, SweptContact, CrashStarted or recovery stages after setup. Cattle,
mounted cowboy and full-course observations are deliberately not included.

## Tightened setup preflight

- Exactly one authored1200m approach candidate. Unsupported/blocked/unsupported-query
  returns a setup error/failed native exit and JSON; there is no retry/relocation.
- The player coasts along its existing heading, so preflight follows that straight
  approach with real road support height, rather than assuming AI road-following.
  Its extent is derived from10m approach +full production probe/target longitudinal
  extents +12fixed ticks of launch-speed travel after a complete pass.
- Actual Dynamic chassis geometry is cloned, never reconstructed/replaced. Nonlinear
  shape casts cover every planned segment against all non-sensor scene solids,
  INCLUDING Ground-tagged walls. Only actors scheduled for removal and the owner
  are excluded; no broad Ground filter is used for obstruction queries.
- Actual footprint corners derive from that collider's local AABB. Real support rays
  sample every0.5m or less using the production wheel ray's0.9m origin/1.35m length,
  production0.2 up-dot gate and existing accepted support-normal threshold. Walking
  footprint points also sample real support along the exact production patrol path.
- Support sampling is finite: it does not mathematically prove absence of arbitrary
  sub-sample holes. The full obstruction sweep and live wheel/contact observations
  are separate. Actual supported pre-impact ticks are required; wheel flags and raw
  world positions/velocities remain in every bounded fixed sample.

## Hit attribution and foreign-obstruction rejection

A positive requires exactly one NPC active→inactive transition, expected16/11
unique owned Dynamic ragdoll bodies, stable batch after anatomical conversion,
disabled standing collider, finite physical state, and exactly one real authority
CrashStarted. Actual horizontal walking displacement must precede the knockdown.

NpcHit count is diagnostic ONLY and CANNOT make the hit pass. There must be actual
owner-target CollisionEvent/SweptContact provenance OR an independent two-body
nonlinear sweep reconstructed from consecutive authoritative fixed poses, within
one fixed tick of the knockdown. The target uses its cloned real factory shape;
the probe is the unchanged production soft-target margin. That query provenance
is explicitly not a solver manifold claim: production soft-target policy may
exclude solver contacts. No contact signal is injected to satisfy the test.

Read-only event/manifold observers reject foreign contacts involving owner/target.
Ground labels alone do not exempt a wall: a nonempty manifold with verified upward
support normals is required to treat it as support. Owned crash debris is separate
from unrelated scene collisions. Foreign failures retain a counter and at most32
records with actual collider Entity, world pose, shape type, world AABB and parent
RigidBodyType; no mesh vertex dumps. Thus an unrelated crash cannot satisfy the
positive merely because a production NpcHit message also existed.

## Genuine near-miss clearance and pass

Near cases require no pair/witness/hit/knockdown/CrashStarted, continuing walking,
actual support observations and Riding state, plus a completed longitudinal pass:
the full probe's conservative world-AABB rear has passed the CURRENT full target
AABB front along initial approach heading. This is stronger than root-center pass.

The old unrelated-time minimum lateral coordinate was removed. Each actual pair of
consecutive fixed poses is reconstructed for BOTH moving shapes.32subdivisions
measure full shape distances; translation +rotation-radius Hausdorff bounds bracket
the minimum separation over the entire segment. The global lower/upper clearance
bracket is retained. Near success requires strictly positive lower bound and no
query error; unsupported/nonfinite geometry fails closed. This is explicitly a
fixed-pose trajectory reconstruction, not hidden solver-substep telemetry. Two new
geometry controls (unrun) cover an interior crossing with clear endpoints and a
true separated moving near pass.

## Short-episode visual capture schedule

The patch requests exactly three primary game-window screenshots via Bevy's
existing Screenshot/save_to_disk path (no desktop capture/focus/input):

1. First render observing age>=15fixed ticks: walker/approach view.
2. First render observing knockdown (hit) or complete pass (near): actual outcome.
3. Hit:>=30fixed ticks after knockdown. Near:>=6fixed ticks after complete pass.

Each request records the absolute simulation tick in JSON. Requests use actual
state transitions, not guessed wall time. Hit episode ends at180fixed ticks;
near ends12fixed ticks after completed pass, with180fixed ticks as failure ceiling.
2400render watchdog remains explicit. Screenshot saving is asynchronous: the outer
runner must verify all three PNGs exist/decode and retain their hashes; request
counts alone are not visual evidence. Human review must inspect the actual walker,
contact/fall or clean pass, and geometry. The fixture does not claim screenshot
content has already been reviewed.

## Remaining review/execution limits

- Compiler/API/strict Clippy and the two geometry controls remain UNRUN. Rebase the
  tiny lib/verification dispatch hunk if parent changes those files before applying.
- The fixed authored corridor may legitimately be rejected by real scene geometry;
  treat that as a setup failure, not permission to relax queries or hunt a green
  location. Validate actual setup, grounding, pre-impact velocity and capture output.
- Preflight is an authored candidate path, not a guarantee of the controller's
  actual future trajectory. Live actual-segment clearance and foreign contacts are
  mandatory, so divergence cannot silently receive clean attribution.
- Query CPU cost, render capture latency and native output paths are unmeasured.
  No timing/performance claim is made. Screenshots must finish before native exit.
- Restoration after real18s+clear-spawn, cattle/mounted cowboy, full-course safety,
  actual120vs60signed-carry response comparisons, human feel and broad hardware
  remain separate requirements. RFU-NPC-02/CROSS-IMPACT-01 cannot be closed from
  this unrun patch, nor from the existing injected-message actor smoke.
