# Uncapped matched all-map opening comparison

**The10ms p95 target is not met in any of the eight source04 cases.** This comparison uses the predeclared multi-thread fixed executor and manual60Hz simulation step per render; production defaults to a single-thread fixed executor with normal wall-clock stepping. These measurements establish a missed budget under the stated stress controls, not literal normal-cadence100FPS certification.

Sixteen individual cases have actual uncapped-window and clean monitored-process receipts: fifteen from the original sequence plus one explicitly separated missing-case continuation. **The original16-case coordinator remains FAILED**, because the indexer became runnable during the final City baseline case. It is not retrospectively relabeled a passing matrix.

## Raw frame p95 (ms), two observations per binary/map

| Map | Baseline repeats1,2 | Source04 repeats1,2 | Paired change1,2 | Source0410ms budget |
| --- | ---: | ---: | ---: | --- |
| Hills | 45.787, 42.960 | 42.955, 43.591 | -6.2%, +1.5% | FAIL / FAIL |
| Metropolis | 26.184, 27.071 | 29.552, 26.414 | +12.9%, -2.4% | FAIL / FAIL |
| Valley | 15.823, 14.973 | 16.311, 15.221 | +3.1%, +1.7% | FAIL / FAIL |
| City Run | 39.235, 40.474 | 41.458, 35.794 | +5.7%, -11.6% | FAIL / FAIL |

Negative change means lower p95. No map improves in both paired repetitions. No map regresses by more than5% in both paired repetitions, but individual Metro and City regressions exceed5%, and run variation is substantial. Two repeats do not justify a formal confidence interval, a winning optimization claim or a guarantee of no regression. The combined source includes non-LOD corrections, so changes cannot be attributed solely to LODs.

## Exact controls and provenance

- Actual game public `build_app(true)`/`run_app`, real `--racer-ai-survey`, original live actors/traffic/combat and unteleported opening.1800 survey frames, race seed25, load jobs2, fixed executor multi, terrain cache enabled, unchanged default quality/shadows/audio/input and default physical rig. No settings/save persistence changes except the launchers’ in-memory Vsync/save guards.
- Primary GPU diagnostics OFF (`ROADDASH_GPU_PROFILE=0`) throughout. Every case has exactly one actual Racing-window receipt:1440×900 physical, scale1, Windowed, AutoNoVsync, preference vsync=false with every other serialized preference unchanged, read_only=true/path=None and profile persistence=false. This proves the requested Window setting, not a driver/compositor presentation guarantee.
- Existing `tools/run_performance_profiles.py` and `summarize_performance.py` used unchanged; a private bridge only records contaminant observations without changing the decisions. Existing selection retains raw Racing frames after the predeclared first180 raw-frame exclusion. Samples are from complete retained logging windows; final partial-window coverage varies. No additional warmup, dropped outlier or relaxed frame-budget threshold.
- Original order: baseline1(all4)→source04_1(all4)→source04_2(all4)→baseline2(Hills/Metro/Valley complete, City interrupted). Only the missing baseline2 City ran in the separate continuation. Fresh processes retain OS/driver file caches, not certified cold disk/GPU caches.
- Both launchers use byte-identical sourcecb50a1b1 and their independently CoW-pinned original baseline/source04 local library graphs. Their selected Bevy/serde_json SDK rlib bytes match exactly. Actual compiled library source is bound by the launcher provenance; mutable checkout metadata inside runner summaries is a separate observation. Original source/ELF provenance correction and prior Vsync-inheriting data remain unchanged.
- Compilers, tests, other RoadDash/private native executables and active indexer were monitored. No accepted individual case reports a contaminant. Ordinary desktop activity is not equivalent to a certified bare-metal benchmark environment. GPU timestamps are absent and remain UNKNOWN.

## Original failures and cleanup

1. `uncapped-matched-primary`: startup contaminant rejected before any native. Its original finalizer retained statusRUNNING despite actual blockexit1; the derivative failure assessment records that error without editing original evidence.
2. `uncapped-matched-primary-attempt02`: service suspension acknowledged but immediate status was not yet Suspended; no native ran, finally resumed service. Attempt03 added bounded status polling.
3. `uncapped-matched-primary-attempt03`: service suspension verified; first three blocks aggregate12 passing cases, and three final-block individual case summaries also pass. Strict outer watch then observes actual baloo_file2579stateR while final City starts. Whole coordinator aborts and remains FAILED; unfinished City data stays excluded. The observation does not prove content indexing or quantify its impact, but the predeclared contaminant rule was not waived. All source/binary pins still match.
4. This continuation runs ONLY missing CityB2. Root authorizes service API plus pidfd SIGSTOP fallback. Exact target UID1000/exe`/usr/libexec/kf6/baloo_file`/PID2579/startticks2285 verified before stopping; actual stateT recorded. Native exits0 after73.55s with zero contaminants and valid actual-window receipt. Finally sends pidfd SIGCONT and serviceAPIresume; actual stateS/serviceactive are recorded. No other case reruns and no process remains suspended by this task.

## Timing scope and next work

Coarse per-phase values must not be interpreted as before/after algorithm gains: source04 moves the physics_begin boundary after mounted/heavy work, and that marker also ends fixed_gameplay. Mounted work consequently moves from old physics-sync into new fixed_gameplay. Main/raw frame timings remain the comparison, while phase redistribution is not proof of an AI/solver regression or gain. Overlapping spans and independent medians must not be summed.

100FPS remains open. Measure the production single-executor/normal-cadence setting separately, finish the exact mounted-clipping and City stable-work candidates with regression and native qualification, then perform matched measurements on the final integrated source. This short opening does not cover every route, forest/distant-tree view, late-course hazard, recovery, cold-load or broader hardware gate. No Epic/task checkbox closes from this report.

## Files

`ANALYSIS.json` and `COMBINED_CASE_RECEIPTS.json` contain all individual observations and explicit original-failure/continuation status. Original raw data and fifteen validated case receipts remain under `../uncapped-matched-primary-attempt03/`; its `AFTER.json` stays FAILED and aggregate count12 is retained. This directory’s `CASE_RECEIPT.json`, `native/city-1/`, `{BEFORE,AFTER}.json` and `INDEXER_SESSION.json` retain the only missing-case continuation and verified indexer restoration. Common source/compiled graph handoff is `../uncapped-launcher-private/LAUNCHER_PAIR.json`.
