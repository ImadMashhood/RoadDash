# Next native stage: original old control versus G

**Prepared only. No native launch, cache purge, extra build or Rust collector change. Root owns the GPU handoff.** The seven current-main recovery cases are separate functional evidence and must finish first.

## Exact pair and scope

| Profile | Immutable source | Frozen release binary |
|---|---|---|
| old3732 (base 3732f179…) | `83713bbf72c64e6c46710d0430d5aa01145ef28a47b393b02a018f54d26e1554` | `34d7490420a1e9d8d902de0608e30915af926aeab78223f49e3136ed12a46970` |
| G (base 9a6618eb…) | `2560e9138e41a44bd4beda7133e75524f4accd3429c14cb66073ecc3484e9218` | `785d81fab2a3404d735c3dcc1f24e6a568c042dbc9705ebbdd30a2fd61ab4748` |

Actual roots/binaries and all existing attestation paths are in `PINS_AND_PLAN.json`. Preserve both full original private trees, locks, actual art/content/media and licenses; do not substitute current assets or an older e2a binary. Old and G use actual Rust 1.97.1, optimized release, `-C target-cpu=x86-64`, jobs 1 and incremental 0. Old adds only the already-recorded `engine_pair_17` feature marker. G's same-version compatibility overlays are separate disclosed qualifications, not changes to old control. CPU qualification is 4 original assertions plus all 18 assessed lab rows; it is not native/performance approval.

Both binaries ALREADY contain the byte-identical read-only collector, SHA `e01f0c05…`. No Rust rebuild is indicated for the proposed preflight or scoped CPU/device-pass observations. The primary comparison is the historical full-game producer with identical content/art/domain inputs and five audited shader API translations. It does not measure current final c801 gameplay or establish whole-game FPS improvement. G and old physics trajectories are not bit-identical; source equality or seed 25 alone cannot prove dynamic workload equality.

## Required small orchestration corrections before execution

The prepared `instrumentation/run_pair.py` is a **pilot**, not ready to use unchanged as the final protocol:

1. Its Git tracked-set check runs from the ignored profile directory. Read-only inspection confirms `git -C <profile> ls-tree … -- src` returns an empty set. Anchor the metadata query at the actual repository root with `--full-tree`, require a NONEMPTY expected tree, and still enforce the complete actual source/art/assets/vendor manifest before/after. Do not bypass the full-file fences. Existing attested source manifests remain valid; this is a runner metadata check issue.
2. Add an explicit preflight-versus-measurement mode. Preflight Hills must set `HILLS_PERF=0` for its original 17 captures/fall/recovery assertions. Timing Hills must set `HILLS_PERF=1` and timing Metro `SURVEY_CAPTURE=0`, so screenshot I/O is not mixed into measured windows. The current pilot hardcodes Hills perf=1 and leaves Metro captures enabled.
3. Copy the same declared preferences into EACH fresh run directory before launch. A missing file defaults to `vsync=true`; that can cap wall frames. The prepared schema-1 `preferences.no-vsync.json` preserves source defaults/bindings/comfort, changing only vsync to false. This historical game has no later quality-preset API: do not invent a High/medium environment switch. Actual render settings must be compared from receipts.
4. Bind old and G source/binary/build/qualification receipts to the existing seal schema. The label `new9a` can remain the runner's alias for G's 9a-derived profile, but receipts must explicitly name G and its full overlay/source SHA. A generic `profile_qualified` flag means CPU-ready for this preflight only, not ENGINE03 completion. Fresh sealing must agree with actual original build receipts and include all actual assets. Pin the runner/validator/settings hashes used for each run.

These are minimal Python/receipt orchestration amendments; **no such runner edit or execution is performed by this document**. Root can reuse the existing owned-group cleanup and collector/validator. Do not use historical `run_hills_revision_checks.py` as a replacement: it points at target/release and its other cases change body/cloud controls.

## Shared explicit environment

Start from inherited desktop/library variables but remove ALL inherited `ROADDASH_*`. Also clear inherited `RAYON_NUM_THREADS` rather than silently retaining another study's thread override; actual parallel feature/executor/available CPU thread fields must match. Do not change process affinity or global power settings mid-pair.

For each case set these explicitly:

```text
BEVY_ASSET_ROOT=<that immutable profile root>
ROADDASH_ENGINE_PAIR=1
ROADDASH_ENGINE_PAIR_START_TICK=1800
ROADDASH_ENGINE_PAIR_OUT=<fresh absolute run/probe directory, absent before launch>
ROADDASH_GPU_PROFILE=1
ROADDASH_LOAD_PROFILE=1
ROADDASH_RAW_FRAMES=1
ROADDASH_RACE_SEED=25
ROADDASH_FIXED_EXECUTOR=single
ROADDASH_VEHICLE=dynamic
ROADDASH_DHT=0
ROADDASH_UPNP=0
ROADDASH_SETTINGS=<fresh run/settings.json, copied from declared preferences>
ROADDASH_SAVE_DIR=<fresh run/save>
ROADDASH_LOG_DIR=<fresh run/performance>
ROADDASH_HILLS_FIXED_BODIES=0
ROADDASH_HILLS_CLOUDS=1
ROADDASH_HILLS_DELIVERY=0
```

Omit presence-based alternate-view flags entirely (`CROSSING_SURVEY`, `CIVIC_VIEWS`, `LANDSCAPE_VIEWS`, `ROAD_EDGE_VIEWS`, `CITY_PEDESTRIAN_VIEWS`); setting them to `0` still enables their `var_os().is_some()` branches. Leave certificate debug printing disabled for comparisons; it was a separate G CPU mechanism observation.

Native commands are the **existing original** ones, from a fresh case cwd, with the chosen frozen binary (never cargo run):

```text
ROADDASH_TRACK=hills ROADDASH_HILLS_PERF=0 <old-or-G-frozen-binary> --hills-revision-survey
ROADDASH_TRACK=metro ROADDASH_SURVEY_CAPTURE=1 <old-or-G-frozen-binary> --metro-survey
```

The actual runner supplies the whole clean environment above; these lines show the case-specific differences, not a permission to inherit unlisted study flags.

## Stage 1 — four FUNCTIONAL preflight cases

Predeclare order: **old Hills, G Hills, G Metro, old Metro**, each bounded to 600 wall seconds, fresh independent output/save/preferences/probe paths and verified-owned session/group. Maintain active wrapper polling. Preserve every failure; no phase/seed shopping or watchdog extension.

Requirements per case:

- Exact source/actual media/binary/runner/settings before/after fences; natural exit 0; no runtime ERROR/panic/fatal lines; complete verified-owned cleanup. No signaling unowned processes. An original assertion failure remains a failure even if some PNGs exist.
- Original Hills assertions and its fresh `hills-revision.json`: 17 screenshot acknowledgements (15 named views plus actual fall and landing), original road-support probes/error, traffic counts/movement and dynamic fall/recovery. Preserve rescues/statuses literally. Do not substitute Hills perf mode, which disables fall/captures.
- Original Metro assertions/reports: 14 views; resident chunks, actual farm scene readiness, source quotas, street life/moving walkers and model facade draw audits. Retain every original report and capture; do not turn a p95 field into a newly passed target.
- Decode every expected PNG, require fresh files and dimensions matching the actual primary-window receipt. Expected total is 62 across all four cases (17+17+14+14). Decoding/allocation counts alone are not visual review.
- Actually review at least the corresponding old/G city-driving and bridge-open-sides Hills images plus Metro farm view 00 and city view 13 (8 images total), recording exact paths/SHA and observed loaded geometry/material/skin/shadow differences. Expand review for any suspected missing/custom-shader content; do not claim all 62 reviewed or human art/feel approval.
- Preserve the original collector's exact start gate: actual clock 1800 with eight prior fully-ready observations, no resets or later fallback. Reject overshoot/unready/missing render receipt/dropped rows. Record actual setup and first Fixed Racing ticks; Metro's original Paused→Racing schedule means its first Racing tick need not be 1801.
- Require actual focused physical window size, projection, final camera matrices, MSAA/tonemapping/exposure/light/shadow state and physics/executor settings to match. Requested window is 1440×900 windowed; actual physical/DPI dimensions are authoritative. Window.present_mode is the application request, not a captured driver surface/presentation decision; vsync=false does not prove globally uncapped hardware presentation. No semantic equality is inferred from differently formatted Debug values.
- Confirm the actual adapter/vendor/device/driver/backend, timestamp feature support, timestamp period and fresh finite nonnegative device diagnostic samples. Support flags alone are insufficient. Do not fabricate availability from the current-main NVIDIA run. Missing timestamps leaves GPU evidence unavailable, not CPU-as-GPU substitution.

Use the existing `validate_receipts.py` for each same-map pair, preserving all admitted rows and its first mismatch. Its conditions are necessary, not sufficient: also inspect original view/census/draw and perf entity/collider/dynamic/visible-mesh counters and the actual pixels. The collector does not export a complete per-source/per-frame actor/mesh state digest. If natural knockdown or streaming causes a different draw/physics workload, declare that comparison unmatched; do not silently select a faster subset or infer equivalence from population counts. An unready native stream is retained, not hidden by a visibility exception.

## Stage 2 — QUIET repeated measurements (only after preflight and a second handoff)

No Cargo/rustc/linking, art baking, other native game, CPU sampler, browser GPU workload or heavy source hashing may overlap each measured process. Before/after file fences occur outside the process measurement; their reads warm OS pages. Record process/device telemetry and any unavoidable background activity. If quietness fails, retain the invalid case; do not merge it into the accepted distribution.

Use the same original surveys, now Hills `HILLS_PERF=1` (15×300 render frames, original off-map player setup, no fall/captures) and Metro `SURVEY_CAPTURE=0` (same 14-view schedule, normally 100 frames/view when Kit is present). Do not force fixed-body controls, hide actors, disable clouds or replace materials. The original survey is a specified workload, not an ordinary user race. Verify actual Kit/period, camera/phase and scene counters rather than assuming them.

Three predeclared full repetitions per map/version, retaining ALL runs:

1. old Hills → G Hills → G Metro → old Metro;
2. G Hills → old Hills → old Metro → G Metro;
3. old Hills → G Hills → G Metro → old Metro.

This balances first-engine order across the two maps. Same 600-second per-case bounds, no retries/best-run selection. Each process has fresh local preferences/save/output, but **not** a purged system/driver cache. Do not call a repeat a same-process warm restart: the existing survey exits after one traversal.

Separate quantities:

- **Fresh-process, verified/warm-OS-file-cache loading:** source/hash reads and preflight already touched assets. Retain process-start wall, real `LOAD_PROFILE` milestones/spans and earliest fully-ready observations. Do not call the artificial clock-1800 wait a load time, sum nested spans, or treat main-world readiness as proven presented pixels. A true cold OS/boot/driver-cache load is not controlled here and remains unmeasured.
- **Within-process settled station windows:** predeclare Hills stage offsets 120..289 and Metro offsets 70..94 at the actual documented period, excluding screenshot capture (disabled) and transitions. Keep Paused/Racing phases separate; Metro view 4 straddles its original phase change, so compare only equal actual phase rows. The full admitted stream must still satisfy strict readiness; these windows do not erase unready failures elsewhere. Do not infer a completely resident repeat traversal that the current code does not implement.
- **CPU:** retain original one-second perf windows (actual frame/fixed-step counts, fixed gameplay/physics and sync/step/writeback, source counts) plus bounded raw wall frames/render CPU fields. Fixed timers are scoped simulation work, not full CPU critical path. Last/main-world timing may include observer/scheduling/serialization overhead; the shared observer is not free and equal source does not guarantee equal overhead. Do not sum overlapping main/render/physics fields or call present/wait CPU time GPU time.
- **GPU:** retain each fresh timestamp measurement once by path/time and its observed age. Compare only source-audited corresponding common paths with finite actual values; report actual counts and support/period. Do not sum nested GPU spans. Public DiagnosticMeasurement lacks GPU submission-frame identity: interior-window observations are not proof of per-view/source-frame or full-frame GPU coverage. Require enough actual samples for a distribution (report counts; fewer than 30/path/window is insufficient for a claimed p95). No device timestamp path means the GPU gate stays open.

Predeclare summaries per repetition and paired differences: median/p95 of the stated quantities, raw sample counts, range across three repetitions and every admission/workload failure. No percentage/gain claim from counts, build times, headless lab wall time or unmatched runs. Preserve the original Metropolis 16.7 ms target result literally; do not change it to make the comparison pass.

## What cache is actually controlled

Controlled: fresh process; fresh save/settings/output; explicit same render/game settings; same actual source/media; predeclared order; no concurrent builds/native work; and measured within-case readiness/windows. Existing process-local asset/pipeline state is fresh at process start.

Known warm/uncontrolled: OS file/page cache is read by seals/builds; preflight exercises both profiles; GPU driver shader/pipeline/disk caches and physical GPU residency are not reset or proven equal. No privileged `drop_caches`, driver-cache deletion or unverified environment flag is proposed. Adapter/clock/power/temperature/driver and available timestamp features must be observed from the actual runs where available, not asserted as a cold boot or hardware certification.

These data can support a **historical matched-source, instrumented workload** engine comparison, subject to actual readiness/pixels/camera/workload admission. They do not establish current final-source FPS, universal/full-game gain, Windows/hardware coverage or automatic ENGINE03 completion. Current final-source functional gates and broad performance/human requirements remain separate.
