# Epic 01 requirement coverage — 2026-12-02

Epic [#198](https://github.com/ImadMashhood/RoadDash/issues/198) owns **81 requirements**. The live Part 01 also includes two separately owned blocker bugs, #68 and #83. [assignments.json](assignments.json) partitions all 81 IDs exactly once among five subagents: 20 AI, 11 physical, 19 world/NPC, 15 runtime and 16 verification requirements. The physical stream additionally investigates the two blockers. No requirement is completed by assignment, inspection or historical test counts.

This audit read the live README, repository instructions, progress, decisions, known issues, relevant execution/frozen blueprints, installed manifest/lockfile, current source paths and cited reports. It checks current scope against existing evidence. The coordinating report owns final integrated Rust/native results; this audit does not claim to have rerun them. [coverage.json](coverage.json) preserves one classified record per requirement with its existing evidence links.

## Completion decision

**Keep Epic 01 open.** Beyond human/hardware/performance evidence, actual implementation is still incomplete: shared authoritative tick/ID event contracts (ARCH-003), full subsystem/authority extraction, a real netplay feature boundary, production collision-clear get-up placement, measured car-profile vault response, complete crash thresholds and original handling calibration. The unchanged physics regressions still fail. Passing recovery smokes cannot close those requirements.

RACE-TIMING-LINES-01 is a potential automated/native closure after a dedicated matrix. Existing source tests cover a real fixed-controller Valley start/finish and run-out, Hills both-route timing, missing/reverse start/finish rejection and solid finisher rear contact. Its existing [report](../hills-race-polish-and-planning/REPORT.md) explicitly leaves full race finishes on every point-to-point map open. Generic smoke teleports/injects results; it establishes recovery and results integration, not a complete forward start-to-finish native race on each route. Keep this requirement open until those receipts exist. HILLS-ESCAPE-RETRY-01 and HILLS-VERGE-ESCAPE-01 similarly need their specific reported-stop native replays; ordinary smoke does not reproduce those stops.

RFU-AI-10, RFU-AI-11 and AI-11 retain historical role-free/universal 50:50 wording. The later RFU-COMBAT-02 explicitly supersedes that policy with five persistent fighters and confirmed retaliation; RFU-RACE-04 explicitly supersedes its historical 155 km/h cap. Preserve all IDs and history, annotate the current policy and keep the remaining race/balance gates open. Do not implement contradictory old proposals or mark them complete because they were superseded. The old AI-METRO driver mismatch is a historical receipt: current working hardware enables a rerun, but does not retroactively make it a pass.

## Requirement-by-requirement inspection

Every row below remains open. “Observed” combines inspected source and attributed existing evidence; it is not a fresh all-feature verification. Categories distinguish missing implementation, native evidence, performance, platform, human acceptance, superseded policy and exit gates.

### Rival AI and moving combat (20)

| ID | Category | Observed implementation/evidence | Remaining acceptance |
| --- | --- | --- | --- |
| HILLS-ESCAPE-RETRY-01 | native-evidence | Unavailable route already yields normal planning; core escape regression exists. | Replay the reported queued racer in native gameplay and verify resumption when traffic clears. |
| HILLS-VERGE-ESCAPE-01 | native-evidence | Paved Hills escape goal and authored 831.19 m fixture exist. | Replay Diamond's reported off-carriageway stop with solid world geometry. |
| AI-SHARED-SCAN-01 | performance | Shared per-tick discovery and conservative exact sweeps exist. | Record final-source matched scan/cast cost and physical/native queue safety; full-course timing remains open. |
| AI-HARD-01 | human | Medium preference migration and 175 km/h Hard drive policy exist. | Matched human finishes must establish a competitive Hard field and bounded corner safety. |
| AI-METRO-01 | native-evidence | Shared modern-map policy and two-car physical fixtures exist. | Final-source split-aware race/recovery, full-course difficulty/combat/performance; old driver blockage is historical, not proof today. |
| AI-ENGAGE-01 | human | Nearby target retention corrected in this pass; real contact-time fixtures exist. | Final-tree physical catch-up and ordinary native confirmed-contact counts plus human fight balance. |
| RFU-RACE-03 | human | Safe shared drive/launch policy exists without position rubber band. | Human full-course lead-pack catchability and grid safety evidence. |
| RFU-RACE-04 | superseded | Full-throttle launch persists; the historical 155 km/h ceiling is explicitly superseded by bike-class pace. | Retain history and validate current safe launch/full-race policy; do not restore the rejected ceiling. |
| RFU-COMBAT-02 | human | Five persistent fighters, retaliation and physical hit validation exist; target retention corrected here. | Ordinary-map confirmed contact frequency, full-race queue balance and user difficulty approval. |
| RFU-AI-09 | human | Free drivable-line selection and local incident planning have physical/bounded native evidence. | All-map full-race progress, clearance, quiet cost and human lane behavior review. |
| RFU-AI-10 | superseded | Role-free historical proposal is superseded by the later RFU-COMBAT-02 five-fighter policy. | Annotate the supersession while preserving ID/history; assess current policy rather than implementing contradictory roles. |
| RFU-AI-11 | superseded | Historical universal 50/50 incident response is superseded by nonfighter retaliation in RFU-COMBAT-02. | Preserve incident/replay requirements and history; validate current deterministic response/full-race balance. |
| RFU-AI-01 | native-evidence | Passing/escape fixtures and limited station-3040 native improvement exist. | Remaining multi-rider stops, all-map native progress and quiet planner cost are unresolved. |
| RFU-AI-02 | native-evidence | Opposite-lane outbound/return clearance is implemented and physically tested. | Full-route oncoming/rear merge clearance and remaining native queues need replay evidence. |
| RFU-AI-06 | native-evidence | Queue/retaliation safeguards and physical scenarios exist. | Demonstrate progress in passable native multi-rider queues while preserving legitimate sealed-corridor yielding. |
| RFU-AI-08 | performance | Decision/survey receipts and deterministic rule/physical fixtures exist. | Final-source full-race receipts and measured quiet cost, not opening-only samples. |
| AI-QUEUE-02 | human | Committed passing and four-rider physical regressions exist. | Dedicated rendered multi-rider queue observation and human balance review. |
| CAST-AI-01 | human | Stable cast IDs, names, loadouts and reverse/escape fixtures exist. | Native full-race dossier/behavior correspondence and human balance. |
| AI-NORMAL-01 | human | Medium/Hard settings and bounded race fixtures exist. | Reproducible remount gain and practical full-course human comeback. |
| AI-11 | superseded | Historical role-free wording conflicts with the later five-fighter policy. | Keep full-race threat/recovery/difficulty acceptance; annotate current RFU-COMBAT-02 ownership without deleting history. |

### Crash, recovery and physical adapters (11)

| ID | Category | Observed implementation/evidence | Remaining acceptance |
| --- | --- | --- | --- |
| RFU-RACE-HEALTH-01 | human | Independent condition, river water contact, splash and wasted outcome are implemented. | Native outcome/readability review and retry/award integrity under real races. |
| FEEL-DOWNED-01 | human | Swept ride-over margins, cooldown/audio and bounded hop policy exist. | Native contact/playtest acceptance and preserved horizontal-speed/recovery controls. |
| RFU-SURF-01 | human | Both-adapter matched flat-grade sand slowdown evidence exists. | Human authored-terrain feel and wider hardware/performance acceptance. |
| RFU-SURF-02 | human | Authored sand/road precedence and branch-aware classification exist. | Human terrain/road-edge review; do not classify by rendered texture pixels. |
| RFU-SURF-03 | human | Entry/exit/reverse and AI traversal fixtures exist. | Steep-uphill parked reverse and human predictable recovery/feel. |
| FOOT-SPAWN-01 | implementation | Production get-up still lacks the requested complete collision-clear origin policy. | Reproduce genuine invalid placement; implement bounded validation/search retaining roof/car support and explicit deep-invalid handling. |
| CRASHREF-004 | implementation | Pinned comparison and bounded original/current fixtures exist. | Complete caller/condition/reciprocal-contact tables and original-vs-modern bounce/drag trajectories with user comparison. |
| V2-01-005 | implementation | Measured contact classification/height/velocity and solid-car trajectory fixture exist. | Contact-driven energy-bounded nose-down/vault across car profiles, whole-body clearance, angular/recovery traces and approval. |
| V2-01-006 | human | Swerve/countersteer/release and both-phase solid interruption exist. | Full obstacle/terrain/multi-rider trajectory matrix and recorded gameplay approval. |
| V2-01-007 | implementation | Reference observations and passive controls exist; bodyless support observation corrected here. | Finish original calibration and justified before/after bounded-change evaluation; preserve passive control. |
| P06-006 | implementation | Condition/contact/recovery rules are partially implemented. | Complete independent stamina/balance/police/bad-landing thresholds and authoritative single CrashStarted contract. |

### World, crossing actors and NPC lifecycle (19)

| ID | Category | Observed implementation/evidence | Remaining acceptance |
| --- | --- | --- | --- |
| CROSS-IMPACT-01 | human | Solid actor and species ragdolls exist; child contact ownership/whole-body disable corrected here. | Final domain/both-adapter/native regression plus full-course contact/cleanup/balance review. |
| RFU-NPC-02 | human | Physical/swept pedestrian hit path and near-miss fixtures exist. | Native drive-through coverage at speed and one-knockdown-per-hit/readability review. |
| RFU-SKY-05 | performance | Spatial cloud material and expanded Hills banks exist. | Three-map moving-camera route coverage and matched release GPU/frame budget. |
| RFU-HILLS-02 | human | Imported city street furnishing/walkers and support reservations exist. | Native full street traversal, crossing/access review and current density acceptance. |
| RFU-HILLS-03 | human | Authored grounded mounted crossings and collision fixtures exist. | Native town crossing visibility, frontage clearance and paired recovery review. |
| RFU-MOUNT-01 | human | Hoof support and cattle gait drivers exist; offline recovery phase corrected here. | Close native hoof/terrain and four-beat motion review across complete patrols. |
| RFU-MOUNT-02 | human | Separate quadruped/cowboy ragdolls and cleanup exist; child ownership/disable corrected here. | Native close-impact, pair restoration, cleanup and unchanged rider recovery review. |
| RFU-MOUNT-03 | human | Reserved later-desert mounted patrol sites exist. | Later-course native grounded motion, clearance and full-course art acceptance. |
| RFU-WILD-06 | performance | Visible solid authored herd crossings and baked paths exist. | Native encounters, contacts, paired recovery and matched full-route cost. |
| RFU-RIVER-02 | human | Raised bank-intersecting river uses resident canyon geometry. | Native bridge/under-bridge views confirming water height and no hidden fall support. |
| RFU-GROUND-01 | performance | Visual-only bounded grass batches and denser near presentation exist. | Native near/far path readability and matched release frame cost on both modern maps. |
| RFU-GROUND-02 | performance | Authored sand palette, dust pool and restrained alpha/fades exist. | Temporal native dust onset/pavement exclusion and matched frame cost. |
| RFU-GROUND-03 | performance | Procedural fine terrain detail and local-palette fixed-footprint dust exist. | Temporal western/desert acceptance and matched final-source frame cost. |
| RFU-HILLS-04 | human | Later-course dressing, landmarks and encounters have implementation/evidence. | Full-course station survey and human pacing review with matched release cost. |
| RFU-HILLS-05 | human | Deterministic alternating Hills-city walker density policy exists. | Native street traversal/full-course balance; clarify visible spawn distance through review. |
| RFU-TRAFFIC-03 | human | Same-direction ordinary/heavy vehicle encounters and pass policy exist. | Native full-fleet overtakes, collision clearance and road-risk balance. |
| RFU-HILLS-06 | human | Six ordinary moving opening-city cars have stable integrated identities. | Native opening activity, race risk and matched Hills cost. |
| RFU-RAIL-01 | human | Road-relative rails and grounded support tests/native functional evidence exist. | Full-course close-view human acceptance and broad hardware/performance. |
| RFU-RAIL-02 | human | Practical openings have bidirectional body sweep/controller-return evidence. | Full-course native traversal and human acceptance without exceptional rescue. |

### Runtime, input, architecture and platforms (15)

| ID | Category | Observed implementation/evidence | Remaining acceptance |
| --- | --- | --- | --- |
| RACE-TIMING-LINES-01 | native-evidence | Timing planes/decoration, Valley controller finish, Hills both-route gates and solid finisher rear-contact fixtures exist. | Final native forward-start-to-finish/run-out matrix for every built-in point-to-point map and both valid routes. |
| PERF-START-01 | performance | Per-tick query reuse, asset/scene readiness and settle window exist. | Sustained source-matched cache controls with authoritative-state agreement; later historical trajectories diverged. |
| RFU-ENGINE-01 | platform | Exact manifest/lock/toolchain and native audio backend pins exist. | Successful current Linux/Windows locked feature matrix and CI receipts. |
| RFU-ENGINE-02 | implementation | Migrated runtime exists; bodyless/fixed-child support observation corrected here. | Resolve #68/#83 unchanged bounds plus final all-map/LOD/native parity and recovery gates. |
| RFU-ENGINE-03 | performance | Engine candidate and frozen comparison reports exist. | Matched old/new final-source cold load, warm CPU/GPU frames, visual parity and no material regression. |
| RFU-RENDER-01 | performance | Camera overlap policy is presentation-only with distance regression. | Moving rear-grid/follower native visibility and measured render budget. |
| ARCH-001 | implementation | Real pure core/content crates, adapter modules and host authority exist. | Complete client/sim/physics/server/content/tools responsibility separation and authoritative hit/result contracts. |
| ARCH-002 | implementation | Validated ContentId, versioned catalogs/profiles and migration protection exist. | Complete all bike/rider/weapon/track/physics/cosmetic identity coverage and protocol/save migration contract. |
| ARCH-003 | implementation | Subsystem-specific intent/outcome paths exist. | Implement shared tick/ID AttackIntent/AttackResolved/CrashStarted/RecoveryCompleted/RaceFinished/PoliceBusted single-result contracts. |
| ARCH-007 | implementation | 60 Hz controls, pre-fixed capture, visual interpolation and staggered planning exist. | Complete 5–15 Hz perception/cadence coverage and explicit adapter-observed authoritative event contract. |
| P01-003 | implementation | Subsystem plugins and pure crates are real; game.rs still shares several responsibilities. | Finish client/server/vehicle/combat/race/AI/content/network/tools responsibility separation. |
| P01-004 | implementation | Pure domain rules and typed content already avoid Bevy/Rapier. | Complete adapter/presentation/subsystem isolation and authoritative server boundary. |
| P01-006 | implementation | Contexts, stable IDs/schema and edge buffering exist; modal interaction corrected here. | Complete authoritative intent/event/catalog integration across all outcomes. |
| P01-007 | implementation | offline/devtools/debug_physics/parallel feature choices exist. | Implement real netplay compile boundary and reproducible quality modes; empty feature labels are insufficient. |
| P01-009 | platform | Ubuntu/Windows checks/content/license audit jobs are configured. | Successful current remote Windows build and workspace/audit matrix; migration acceptance remains separate. |

### Verification, performance and acceptance tracking (16)

| ID | Category | Observed implementation/evidence | Remaining acceptance |
| --- | --- | --- | --- |
| RFU-PERF-01 | performance | Historical cold-asset/warm loading and exact Hills projection gains are recorded. | Final combined-source cold-boot/presentation readiness, repeated stage timings, recovery and broader hardware. |
| RFU-PERF-04 | performance | Measured exact spatial pruning and conservative culling exist. | Evaluate remaining bake/cache/stream/instance options against actual bottlenecks and long-route collision/streaming controls. |
| V2-01-008 | exit-gate | Scoped automated corrections and native fixture reports exist. | Resolve physical blockers and vault/swerve criteria; explicit retained-feel/user acceptance before next major part. |
| RIGHTS-006 | platform | Workspace/CI/debug metrics and historical Fedora native scene receipts exist. | Current native/platform/session acceptance; architecture/CI/hardware gates are not closed by configuration. |
| RIGHTS-008 | human | Drive/brake/two-wheel rays and camera/steering fixtures exist. | Full session handling evidence and real test-ride feedback. |
| RIGHTS-009 | human | Lean/grip and three handling presets have numeric fixtures. | Human distinct-preset and acceptable handling evidence. |
| P01-010 | platform | 100 pause/crash/reset automated fixture and Linux smoke exist. | Actual Windows launch/input/audio and native cycle acceptance; simulation is not Windows hardware evidence. |
| P01-011 | exit-gate | Fixed tick independence is numerically exercised and CI configured. | Both-platform native runtime and successful current required CI matrix. |
| P01-018 | platform | Fedora/RTX3080 native receipts exist historically; current parent checks are separate. | Actual Windows hardware/input/audio and clean-install receipt with measured adapter. |
| P03-010 | human | Ignored simulated ten-minute aggressive soak and stability fixtures exist. | Run actual aggressive native soak, ten real rides and physical controller feedback. |
| P03-011 | human | Three preset implementations and numerical stability evidence exist. | Beginner finish plus distinct/fun/stable human handling acceptance. |
| P03-020 | implementation | Verified retail calibration tables and pinned original arithmetic research exist. | Complete drive/brake/gear/nitro/surface/fixed-point numerical calibration; source reuse permission remains unresolved. |
| P04-004 | human | Independent interpolated visual/camera poses and high-refresh numeric tests exist. | Measured native 120–144 Hz turn/impact/jump jitter and readability review. |
| P04-008 | human | Collision-aware camera, control paths and persisted comfort settings exist. | External tester using both actual input devices with clipping/comfort/responsiveness evidence. |
| P04-009 | exit-gate | Keyboard/gamepad code paths and scripted native recovery/finish fixtures exist. | Human finishable comfortable responsive races on both devices without unintended auto steering. |
| P04-014 | platform | Gilrs discovery/default mapping and synthetic device tests exist. | Exercise real unmapped controller buttons/axes/reconnect; intake a licensed mapping only if needed. |

### Separate physical blockers (2)

| ID | Current reproduction | Required resolution |
| --- | --- | --- |
| REG-RAGDOLL-01 | Source-built physics stream reproduces 0.166241 m anchor/0.190463 rad excess in high ejection. | Pass existing wall/high-speed bounds without weakening assertions or unauthorized rig tuning; paired lab/native controls. |
| REG-STATIC-01 | Source-built physics stream reproduces 1.611353 m/2.058868 rad trajectory divergence. | Pass unchanged standalone contact/CCD/support parity without removing resident hazards or relaxing thresholds. |

## Audit checks and next steps

- Executed a Python exact-set/count check: 81 assignments, 81 unique IDs, identical to the Epic 01 mapping; Part 01 has those 81 plus the two blocker IDs, all open.
- Validated every requirement appears once in this audit and all local evidence links extracted from its live README row resolve.
- Read current peer AI, physics and runtime reports. World stream verification and final parent integration checks are tracked separately; no pending command is counted as passed.
- No new requirement IDs, task movement, issue ownership changes, dependency changes, source imports or media were introduced by this audit.

Finish the current regression corrections and final strict/model/lab/native checks first. Then resolve #68/#83 with bounded adapter/backend work; finish the missing architecture/get-up/vault/threshold implementation; record dedicated escape/timing/ordinary combat/queue native scenarios; perform uncontaminated matched final-source performance comparisons; obtain Windows/controller and human race/feel/visual receipts. Do not begin the next major development part or close the epic until every owned requirement and applicable exit gate passes.
