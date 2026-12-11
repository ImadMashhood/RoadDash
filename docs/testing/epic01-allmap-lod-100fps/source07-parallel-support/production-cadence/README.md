# Source06/07 normal-cadence Hills comparison

Four prospective primary cases run Source06 → Source07 → Source07 → Source06 using the same launcher, real Automatic time, default single fixed scheduling, 60Hz physics, seed25, High1440×900 scale1/AutoNoVsync and the first600 active fixed ticks after CPU readiness/three racing seconds. All boundary-crossing renders and later streaming-readiness changes remain. Every case exits naturally with unchanged library/input pins; exact indexer identity and restoration are recorded.

| Repeat | Source06 median/P95 ms | Source07 median/P95 ms |
| --- | ---: | ---: |
| A | 69.479 / 134.567 | 37.760 / 76.889 |
| B | 56.832 / 123.990 | 38.185 / 83.541 |

Use exact values in [machine-readable analysis](HILLS_PRIMARY_AND_SEPARATE_GPU.json). Median of the two case-level medians improves63.155→37.972ms (about40% lower); these are not pooled per-frame percentiles. Median-frame equivalents are roughly14–18FPS before and26FPS after. AI static forecast cost does not improve: approximately1.55→1.62ms per fixed tick; this source delta parallelizes mounted ground-support math. Real-run field/work variations remain.

Clock/finite/tick-delta checks pass. Initial CPU readiness is established, but later material/tangent queues are unsettled in76/129,94/224,92/220 and77/139 selected frames respectively. All rows remain. GPU/per-draw readiness is not certified. A separately declared GPU case yields ten latest asynchronous endpoint observations, with opaque-pass median4.723ms (2.039–8.730ms); spans are not summed or pooled with primary timing. A whole-frame GPU ceiling remains unknown.

All bounded surveys are full-route INCOMPLETE; these opening measurements do not satisfy the100FPS/full-course gate. The first execution failed in preflight on multiword process-name parsing before any game started; it remains failed, with exact indexer restoration. The revised independent four-case execution passes its diagnostic protocol. No task closes from these results alone.
