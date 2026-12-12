# Hills production-cadence diagnostic

The four prospective Automatic/single cases completed on Source06→Source07→Source07→Source06. The same common launcher, high quality, verified 1440×900 scale1 AutoNoVsync, unchanged60Hz simulation, and first600post-admission active ticks were used. The entire crossing render was retained (Source06 overshot by4ticks; Source07 by0). All raw clock/tick-delta/finite consistency checks passed. All cases reached the render cap with full-route proof INCOMPLETE; none establish100FPS or all-map/full-route acceptance.

| Two-run case-level median | Source06 | Source07 |
|---|---:|---:|
| Frame P50 (ms) |63.155|37.972|
| Frame P95 (ms) |129.279|80.215|
| Frame P99 (ms) |145.994|86.145|
| Entire driving adapter (ms/fixed tick) |2.006|2.108|
| Nested static forecast (ms/fixed tick) |1.547|1.619|
| Nested shared scan (ms/fixed tick) |0.0816|0.0878|
| Exact casts/fixed tick |579.4|597.0|
| Driving adapter/main CPU share |12.15%|13.04%|

These are medians of two case-level values, never pooled frame percentiles. The Source07 parallel mounted-height path improves the observed opening frame intervals; the AI adapter does not show improvement. The adapter includes player/non-AI glue. Static timing contains scan timing. CPU attribution uses1second logger endpoint windows; the first may straddle admission and is approximate. Automatic cadence produces multiple fixed ticks per render. Do not sum CPU spans or subtract percentiles to infer a frame ceiling.

Initial CPU scene/dependency/material/tangent readiness was required. Later unsettled material/tangent counts were76/129,94/224,92/220,77/139 selected render frames in execution order. Every such row remains included because streaming is real gameplay cost. Initial readiness is not per-draw GPU readiness. No partial-authority trace was enabled; full-state trajectory equivalence is not established by this pilot. Driver/OS caches were retained, with cold-cache status unknown.

One separately authorized Source07 GPU-attribution case completed with profiling enabled and is not pooled with primary timings. Ten latest asynchronous GPU pass observations at logger endpoints gave opaque3D median4.723ms (2.039–8.730), uniform allocation0.515ms, bin unpacking0.462ms, and per-view shadows0.109ms. These are installed Bevy0.20.1 GPU timestamps in milliseconds, not whole-frame GPU durations or frame-aligned percentiles. No sum or GPU FPS ceiling is claimed.

The immutable quiet01 attempt failed during the process-list parser before any native launch. It remains FAIL with zero cases. A narrowly corrected parser was separately reviewed; multiword/singleword/blank-line controls passed before quiet02. Both actual timing batches verified the exact UID/exe/start_ticks identity of Baloo, stopped it via pidfd, and restored that same process via pidfd in finally. All original failures/preparations are retained. Root coordinated an exclusive CPU/GPU lease.

The JSON includes per-case observations, independent checks, clocks, exact raw-source paths/hashes, and limits. The additive analyzer never changes the frozen runner or discards raw rows.
