# Epic 01 runtime/input audit — 2026-12-02

This stream owns the 15 IDs listed under `runtime_platforms` in
[assignments.json](assignments.json). It does not close a requirement merely
because its prototype or a unit test passes.

## Input correction

`controls::capture` retained an on-foot Enter/remount request across zero-fixed-
tick render frames, as intended. Its modal settings branch cleared attacks,
pickup/drop and menu edges but omitted `interact`. A remount requested before
opening/rebinding/closing settings could therefore leak through the modal into
subsequent recovery. Clear that pending interaction together with the other
gameplay edges on suppressed frames. Ordinary on-foot buffering remains intact.
No save schema, physical rig, collision, animation authority, dependency or
network protocol changes are required.

The new capture-only tests run actual production capture without installing a
fixed schedule. They cover several render frames without a tick, once-only
consumption, both an open panel and the one-frame suppression after close/rebind,
and fresh interaction after the modal. They use default in-memory preferences
and never write the user's settings.

## Assigned requirements and remaining gates

| ID | Existing implementation / inspected evidence | Remaining acceptance |
| --- | --- | --- |
| RACE-TIMING-LINES-01 | Directional start/finish planes, decoration, retained finish result and solid braking run-out; `hills-race-polish-and-planning/REPORT.md` | Full native all-course/both-route finish and run-out receipts |
| PERF-START-01 | Cached AI queries, scene/asset readiness and mesh-settle window in `runtime.rs` | Sustained matched cache control with authoritative-state agreement; loading and hardware coverage |
| RFU-ENGINE-01 | Manifest/lock exact Bevy 0.20.1 and Rapier 0.37.0, Rust/CI 1.97.1; native CPAL patch | Current complete Linux/Windows CI feature matrix; not just configured jobs |
| RFU-ENGINE-02 | Migrated renderer/scenes/assets/input/physics adapter | Two tracked parity regressions, all-map/LOD and paired native regressions |
| RFU-ENGINE-03 | Historical comparison reports distinguish migration from acceptance | Frozen old-engine versus final-source cold/warm CPU/GPU runs and human visual review |
| RFU-RENDER-01 | Camera overlap presentation policy and existing regression | Moving follower/rear-grid native review and measured render budget |
| ARCH-001 | Pure `rr_core`, typed `rr_content`, explicit runtime/adapters | Complete client/sim/physics/server/content/tools separation and authority semantics |
| ARCH-002 | Validated `ContentId`, catalog schemas, migration-aware profiles | Full physics/cosmetic/weapon/track identity coverage and future protocol migration |
| ARCH-003 | Subsystem intent and outcome paths exist | Shared tick/ID contracts for attack, crash, recovery, finish and police; single authoritative result semantics |
| ARCH-007 | Fixed 60 Hz, buffered pre-fixed capture, presentation-only interpolation, staggered AI planning | Complete perception/control/event authority contract and cadence coverage |
| P01-003 | Actual subsystem plugins and separate pure crates | Remaining `game.rs` responsibilities and full client/server boundaries |
| P01-004 | Render-independent core/content and adapter modules | Complete isolation and server authority extraction |
| P01-006 | Action contexts/edge buffers and validated stable ID/schema foundation; modal interaction corrected here | Complete typed authoritative event/catalog integration |
| P01-007 | Existing offline/devtools/debug_physics and parallel feature options | Real netplay compile boundary and reproducible quality modes |
| P01-009 | Ubuntu/Windows strict CI, content and declaration audits configured | Successful current remote jobs and migration validation; configuration alone is insufficient |

The Bevy router, input-actions and testing skills were applied after inspecting
this checkout's installed manifest/lockfile. Relevant RoadDash instructions,
Part 01 acceptance, progress, decisions, known issues, execution blueprint and
architecture/migration evidence were read. No external code/media/repository
was imported; no new task IDs or dependencies were introduced. Root coordinates
final workspace/native verification and the canonical README/progress updates.

## Focused verification

`cargo test --locked --lib controls::interaction_buffer_tests -- --nocapture`
before the fix: ordinary zero-tick preservation passed; modal cancellation
failed with `a remount requested before the modal must not survive it`.
[Reproduction output](logs/runtime-before.txt).

After the fix, `cargo test --locked --lib controls:: -- --nocapture`: **8 passed**,
including both new regressions, remapping, analog trigger/steer/freelook,
disconnect fallback, on-foot contexts and settings suppression/rebinding.
[Controls output](logs/runtime-controls.txt).

`rustfmt --edition 2024 --check src/controls.rs` and scoped `git diff --check`
passed. Root's combined workspace/native verification remains separate; these
focused tests do not prove native hardware or full epic closure.
