# Private per-drive shared contact parameters

Patch: `private.patch`. Base: actual applied1198-file source `1e8ccd3b0d41ca13d2346b879aedb448838fa5ea212ef02c5ecf19e322a1702c`, including the existing manual_range_contains correction. Exactly two owned files: `src/game/oriented_escape.rs` and `src/game/driving.rs`. Main before/after source fence unchanged; no main, Cargo, native or asset edits/execution.

The drive system creates a fresh typed `ContactParameters` local beside its existing escape budget. It passes that same local to every eligible owner in this system call. First valid owner lazily reads actual integration prediction distance and scans actual enabled nonsensor colliders for max contact skin. Typed Unread/Invalid/Ready state stores that result, including invalid global data, only until this drive call returns. It is not a Resource/Local component, cross-tick cache or entity-keyed cache. A fresh next call always recomputes. Invalid owner skin fails only that owner and does not poison global state. Missing owners/reverse paths still avoid reading parameters altogether.

Each owner still supplies its actual collider skin, and the original `prediction + own_skin + other_max_skin` arithmetic order plus finite overflow rejection remain unchanged. No pre-summed global value changes rounding. Collider order and sensor/disabled filtering match the original scan. The admission function only gains the typed parameter argument and replaces its old per-owner parameter lookup. Existing test/non-test admission callsites and the positive-gap band test now use this API.

`scope.json` mechanically checks byte-identical guard_shape, motion_clear, positive_obstruction, angle, supports and unresolved_query. It also checks the entire admission function differs only by the new parameter and lookup. No shape, broad-phase, query filter, query order, turn/handoff rule or safety admission is changed.

Four new tests use the real installed RapierContext/ColliderSet/Collider/IntegrationParameters types, without requiring a physics step or pretending to qualify physical motion:

1. Lazy zero reads before use, then exactly one shared global read across two distinct actual owners with distinct own skins; ignored sensor NaN and disabled negative skin do not poison valid globals. Exact broad-budget bit equality preserves arithmetic.
2. Empty actual collider context has zero other-skin contribution; invalid owner rejects without a global read; per-owner broad-sum overflow does not poison a valid global snapshot for another owner.
3. Invalid actual prediction or enabled nonsensor skin is read once and rejected consistently for multiple owners in the same call.
4. New call observes changed actual skin/prediction; invalid result in one call does not survive recovery of the data on the next call.

Test scan counters are cfg(test) only and count global parameter-read attempts. No runtime instrumentation, performance gain or broader AI-SHARED-SCAN/PERF closure is claimed.

Private rustfmt check and `git apply --check` PASS. All new tests and the exact candidate remain UNCOMPILED/UNRUN until root coordinates integration with the separate grace candidate. Existing collision/physical/queue/native checks still need to run on that exact combined source. This addresses the bounded-work concern in ADR272 only; no new requirement IDs or checklist changes.
