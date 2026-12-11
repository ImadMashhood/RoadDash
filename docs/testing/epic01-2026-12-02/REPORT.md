# Epic 01 correction pass — 2026-12-02

Epic [#198](https://github.com/ImadMashhood/RoadDash/issues/198) remains open.
Five subagents inspected its 81 requirements and implemented four groups of
concrete corrections. The two separately owned physical regressions remain
unresolved. Missing implementation and human/native/platform/performance gates
are listed individually in [VERIFICATION.md](VERIFICATION.md).

## Implementation and division

| Subagent | Requirements | Implementation and evidence |
| --- | ---: | --- |
| Rival AI | 20 | Retain a selected nearby moving opponent through alignment and short overtakes; preserve strike admission, timeout, traffic safety and fighter policy. [AI report](AI.md) |
| Crash/recovery | 11, plus two blockers | Observe actual fixed support on bodyless world chunks and fixed-body child colliders through synchronized Rapier state. Preserve rig/solver/muscle settings and all bounds. [Physics report](PHYSICS.md) |
| World/NPC | 19 | Route child contacts to NPC owners, disable attached shapes during knockdown, restore only after occupancy approval, and pause offline mount path/gait during recovery. Preserve the online absolute clock. [World report](WORLD.md) |
| Runtime/platforms | 15 | Cancel stale on-foot remount input at the modal settings boundary while preserving ordinary zero-tick buffering and once-only consumption. [Runtime report](RUNTIME.md) |
| Verification/tracking | 16 | Audit every requirement, distinguish missing code from evidence/signoff gates, and retain historical policy supersessions. [Coverage report](VERIFICATION.md) |

[assignments.json](assignments.json) validates the exact 20/11/19/15/16
partition. The concurrent-agent limit required two waves; all five subagents
ran separately. They shared one focused branch and explicit file ownership;
the coordinator reviewed and verified the combined tree.

The AI and modal-input regressions fail on the previous code and pass after the
corrections. Additional actual-Rapier tests cover bodyless and parented support,
prone recovery, disabled attached NPC shapes, respawn and offline/network mount
phase behavior. Existing physical and recovery controls remain intact.

Changed implementation files: `crates/rr_core/src/rival_ai.rs`,
`src/biomechanics/{mod.rs,muscles.rs,velocity.rs,tests.rs}`, `src/controls.rs`,
`src/npc.rs`, and `src/world_gen/hills/mounted.rs`.

## Checklist, decisions and scope

README remains canonical. Counts remain **260 verified complete / 392 open**;
Part 01 retains all **83** open rows (81 epic requirements plus #68/#83).
No requirement is checked off, dropped, renumbered or moved, and no new task
IDs are introduced. TASK_PLACEMENT remains unchanged. README and generated
PROGRESS/TODO stay synchronized. The GitHub project card is In Progress.

ADR223 records the bounded adapter/contact/input policies and offline-only
mount delay. README now explicitly annotates the superseded RFU-AI-10,
RFU-AI-11 and AI-11 proposals without erasing their IDs or historical criteria.
Current RFU-COMBAT-02 fighter policy remains selected. No next major part starts.

Inspected the live repository/blueprints, installed Cargo manifest/lockfile,
GitHub epic/project and existing pinned research/evidence. No external source
code, media, dependencies, license conclusions, save/content schemas or network
protocol changes were introduced. The selected rider, velocity muscles,
eleven-body baseline, physical tuning, world quotas and resident hazards remain.

## Verification

Final integrated checks on the completed implementation tree:

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | Passed |
| `cargo test --workspace --locked` | App library: 566 passed, two known failures, one ignored; this failure stops the later workspace targets |
| `cargo test --locked -p rr_core -p rr_content` | 180 core + 60 content passed; one existing core CPU benchmark ignored; both doc-test targets passed |
| `cargo test --locked ten_minute_aggressive -- --ignored --nocapture` | Simulated ten-minute vehicle soak passed; not a native human ride |
| `cargo build --locked` / `cargo build --release --locked` | Both passed |
| `python3 tools/audit.py` | Passed after refreshing the two changed registered NPC/mounted source hashes; 576 dependency declarations, 295 runtime records, 30 observations |
| `PYTHONPATH=tools python3 -m unittest tools.test_roadmap tools.test_audit tools.test_racer_ai_checks` | 15 passed |
| `python3 tools/sync_progress.py --check`, report links, exact assignment partition and `git diff --check` | Passed |

The final app library includes all new regressions, all 13 model/recovery
differential tests, and 17 racer-AI regression tests. Only the unchanged high-speed
ejection and standalone static-contact parity assertions fail. The final
measurements match the reproduced controls: 0.166241 m / 0.190463 rad ejection
error and 1.611353 m / 2.058868 rad static trajectory divergence. These are
failures, not waived tests.

[Command/exit receipt](logs/checks.json), [workspace tests](logs/workspace-tests.txt),
[domain/content tests](logs/domain-content-tests.txt), [Clippy](logs/clippy.txt),
[simulated soak](logs/simulated-soak.txt), [build](logs/build.txt),
[release build](logs/release-build.txt), [audit](logs/audit.json),
[Python tests](logs/python-tests.txt), [source hashes](source.json).
The first audit correctly failed because registered source hashes were stale;
[that output](logs/audit-before-source-hash-refresh.txt) is retained. Only the
`original-npc` and `hills-polish-mounted` ledger digests were refreshed; no
external media or license assertion was added.

Final release recovery verification used isolated saves/settings, production
dispatch/loading defaults, seed 25 and the dynamic adapter. Actor fixtures used
isolated saves/settings and the default runtime options.

- Hills default route 0 and eleven-body baseline route 1: both recovery/results
  fixtures passed, two remounts each at 0.0000 m pickup error, exceptional
  rescues `[0, 0]` in each run.
- Metropolis route 0 with default and baseline rigs: both fixtures passed, two
  remounts each at 0.0000 m pickup error.
- Metropolis actor smoke with both rigs: independent human/quadruped ragdolls,
  finite bodies and initialized audio passed. This injects a confirmed NPC hit;
  it is not full-course crossing-contact or mounted-fall visual approval.
- Headless paired ragdoll lab: all 18 measurements finite (nine scenarios per
  rig). Its exit check verifies finite state, not the stricter #68 joint bounds;
  the high-ejection measurement still reproduces that known failure.

Commands: `python3 tools/run_performance_recovery.py --binary
target/release/road-dash --output output/testing/epic01-2026-12-02-native/recovery
--production-defaults`; `target/release/road-dash --actor-smoke-test` with/without
`--ragdoll-baseline`; `target/release/road-dash --ragdoll-lab --output
docs/testing/epic01-2026-12-02/logs/ragdoll-lab.json`. Actor runs used the
`ROADDASH_TRACK=metro` isolated case directories recorded in the retained logs.

[Recovery receipts](logs/native-recovery.json), [actor receipts](logs/native-actors.json),
[Hills default](logs/native-hills-biomechanical.txt),
[Hills baseline](logs/native-hills-baseline.txt),
[Metropolis default](logs/native-metro-biomechanical.txt),
[Metropolis baseline](logs/native-metro-baseline.txt),
[actor default](logs/actor-biomechanical.txt), [actor baseline](logs/actor-baseline.txt),
[paired lab JSON](logs/ragdoll-lab.json), [paired lab output](logs/ragdoll-lab.txt).

[Hardware receipt](logs/native-hardware.txt): Fedora Linux, RTX 3080, matching
620.70.06 driver, with the native game observed in the NVIDIA process list.
Release SHA-256: `6e193098bef85892374978aa3379fff0a9d2b300a7823570318412d2a78f911b`.
These are functional checks, not matched performance measurements, full-route
playthroughs, audible headphone review, Windows/controller certification or
user art/feel acceptance. The existing unmapped-controller warning persists.

## Open gates and next work

- #68: high-speed ejection still exceeds the established joint/anchor bounds.
- #83: standalone static chunks still diverge from explicit-fixed trajectory
  parity. Both tests and thresholds remain enabled; no tuning masks them.
- Complete missing authoritative tick/ID event contracts, subsystem/netplay
  boundaries, collision-clear production get-up policy, measured vehicle-profile
  vault response, full crash thresholds and reference handling calibration.
- Replay the reported Hills/city queues and run native forward start-to-finish
  timing/run-out on every course/route; scripted recovery/results fixtures do
  not certify these requirements.
- Validate ordinary-map combat frequency, online mount phase/respawn behavior,
  full-course human handling/animal/art acceptance, actual controller and Windows
  hardware, clean installs and matched CPU/GPU/performance targets.

[coverage.json](coverage.json) retains all 83 requirement/blocker records and
[VERIFICATION.md](VERIFICATION.md) specifies the evidence needed for each.
The epic must remain open until its owned requirements and exit gates pass.
