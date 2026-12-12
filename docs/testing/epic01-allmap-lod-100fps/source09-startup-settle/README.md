# Source09 completed-frame loading admission

The menu now waits for eight completed scene frames, including deferred scene expansion, and each new Loading cycle starts a fresh settling window. Asset, instance, material and tangent readiness gates remain unchanged. No simulation, rig, collision, input, audio, save, content or dependency change is included.

Actual SDK regression fixtures reproduce both old failures. The corrected fixture passes all four controls. The initial late-expansion fixture was misaligned; its original result and the separate corrected RED/GREEN runs are retained. Four unrelated private tree-test lint warnings remain in that private prototype; the integrated Root-only change passes strict workspace lint.

All nine local software commands pass on canonical source `b526649a627ae86facc5e95058e02de0ceef0e859eb182619cfcb846e5433d81`:

- Formatting and strict workspace/all-target Clippy.
- Workspace tests: 850 application, 270 core and 74 content tests, plus the CLI test. Five application and two core tests remain ignored.
- Debug and release builds.
- Offline all-target check and 817 offline application tests (five ignored).
- Project audit and 36 Python tests.

[EVIDENCE.tar.gz](EVIDENCE.tar.gz) contains exact selected raw logs, source manifests, scripts, patches and prior normal-start receipts. [MANIFEST.json](MANIFEST.json) records every original path/hash; [ARCHIVE.json](ARCHIVE.json) records the independently reopened archive check. No executables, SDK caches or media are distributed here.

Source09 native first-menu checks and committed Windows CI are not yet run at this checkpoint. Earlier Source08 normal-start passes and the private normal02 failure remain separate results. Current City recovery, full-route/all-map performance and human gates remain open. No new FPS measurement, tree dormancy promotion, requirement closure or 100 FPS claim follows. Epic 1 remains 38/81 original requirements verified, with 44 active requirements including PERF-LOD-100-01. ADR294 records the decision.
