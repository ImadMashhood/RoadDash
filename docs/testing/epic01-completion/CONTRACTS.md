# Authoritative lifecycle contracts — Epic 01

## Integrated behavior

`rr_core::events` defines typed `AttackIntent`, `AttackResolved`, `CrashStarted`,
`RecoveryCompleted`, racer-level `RaceFinished` and `PoliceBusted`. Every record
has a race epoch, fixed simulation tick and unique event sequence. Attack IDs
include racer, epoch and a per-racer sequence; crash/recovery share an episode
sequence. Racer IDs validate the bounded roster independently of ECS handles.
NPC contact IDs identify a simulation instance within its race epoch; they are
not persistent content IDs or a network protocol.

The renderer-independent journal retains at most 512 records and 64 racer
states. Per-racer pending/terminal latches survive record pruning. Each accepted
attack gets exactly one hit/miss/interruption result; duplicates and results
from a previous epoch are rejected. Each racer gets one finish or police result
per epoch. A crash interrupts a pending strike, duplicate crash reports remain
one episode, and completion requires an actual preceding crash.

`src/authority.rs` is the native physics/gameplay adapter, installed as a real
plugin in `RoadSimulationPlugin`. It seeds initial state without manufacturing
outcomes from restored components. Its fixed observer publishes authoritative
recovery/finish/arrest transitions, ordered by retained fractional finish time.
It never queries render transforms or advances physics. Actual accepted windup,
contact, whiff and interruption sites in combat publish outcomes through it.
Safety/equipment/police removal of an admitted clock is observed as a single
interruption, so a removed clock cannot leave an intent unresolved.
The actual crash/remount paths publish episode events too, with the observer's
fallback deduplicated by the same journal.

`game::input` explicitly resets the epoch on accepted start/retry in PreUpdate.
This works even when the render frame runs zero fixed ticks. Pending attacks,
terminal latches, old observations and buffered contract messages are cleared;
global simulation ticks stay monotonic. All command publishers check actual
transport authority, additionally rejecting a guest lobby. Guest reported
transforms cannot adjudicate local outcomes. No network message, save/content
schema, accepted rig, motor, collider or result/award policy is changed.

Native consumers can read the bounded `Authority::journal` and subscribe to
`AuthoritativeEvent` messages. Existing immediate audio/visual feedback remains
on its existing path, avoiding duplicate effects. These records make the actual
adjudicated outcomes available; they do not claim production network replication
or lag compensation.

## Verification

- `cargo test --locked -p rr_core events:: -- --nocapture`: 3 passed, covering
  attack deduplication/epoch rejection, crash interruption and episode pairing,
  per-racer finish/bust exclusivity and retained deduplication after pruning.
- `cargo check --locked --lib`: passed on the initial integrated contract tree.
- `cargo test --locked --lib authority::tests -- --nocapture`: **7 passed**.
  Actual accepted windup/whiff and confirmed melee produce matching typed
  results and readable Bevy messages. Other cases cover observed fixed
  crash/recovery/finish deduplication without renderer/physics dependencies,
  initialization suppression, actual loopback Client transport and guest-lobby
  rejection, bust/finish exclusivity, safety-removed strike interruption, and
  a real retry through `game::input` with zero fixed ticks.
  [Adapter output](contracts-tests.log), [pure output](contracts-core.log).
- Initial compile attempts overlapped other agents' in-progress sources
  (missing recovery test module and probe formatting). The first retry fixture
  also sent input before leaving Boot/Loading; it was corrected to warm the
  lifecycle like the existing retry regression before the successful run.
- The successful source-built adapter artifact was
  `target/debug/deps/road_dash-3e11f0f2311b1634`, including the concurrently
  integrated same-version vendored physics adapter. Root owns final combined
  workspace, audit, feature-matrix and native verification.

## Scope and remaining work

This implements ARCH-003's actual event contracts and strengthens P01-006,
ARCH-007 and ARCH-001/P01-004's separation between pure rules, native authority
and rendering. Full subsystem extraction, netplay feature isolation, broad
hardware/performance and human acceptance have separate requirements. All new
implementation is repository-native; no source/media/dependency was imported.
No new task ID is introduced. Root owns canonical checklist/evidence updates.
