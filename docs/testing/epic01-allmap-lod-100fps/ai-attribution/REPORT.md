# Existing manual-stress AI attribution

Read-only analysis of sixteen accepted individual uncapped opening cases: two baseline and two source04 runs per map, including the independently completed CityB2 continuation. All original failed coordinator/indexer receipts stay unchanged. Source06/07 timing is NOT measured here.

| Source04 map | Whole drive adapter ms/fixedtick | Static forecast ms/fixedtick | Nested scan ms/fixedtick | Adapter/main CPU share | Exact casts/fixedtick | Held-plan reuse |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hills | 3.851 | 2.999 | 0.129 | 10.5% | 565.7 | 75.5% |
| metro | 1.922 | 1.121 | 0.053 | 8.5% | 150.1 | 71.8% |
| valley | 1.570 | 1.057 | 0.081 | 12.2% | 5.0 | 64.6% |
| city | 1.721 | 0.984 | 0.160 | 6.3% | 180.3 | 64.8% |

Values are medians of two RUN-LEVEL means: sum measured work divided by actual fixed ticks. They are NOT medians of logging windows, nor whole-race means or raw frame P95. Per-run rows, actual denominators and all original raw-file hashes are retained in MANUAL_STRESS_AI_ATTRIBUTION.json and RAW_SOURCE_INDEX.json. Window selection is Racing logging windows after the first three Racing windows; this matches the existing CPU-window summary selection but differs from its raw-frame180frame exclusion. Both numerator and denominator for each CPU share use the identical selected windows.

The drive_ms timer spans the WHOLE shared driving adapter, including player and non-AI glue. Do not call it pure AI cost. Static_ms times static forecastsolve, including coordinate sampling, shared discovery and exact SDK sweeps; shared_scan_ms is nested INSIDE static_ms and must not be added as independent cost. Main-world CPU shares do not identify GPU cost, end-to-end causality or a guaranteed FPS gain.

These workloads force ManualDuration1/60perrender and a multi-thread fixed executor. Production uses Automatic wall time and single fixed scheduling, with zero/multiple fixed ticks per render. The independent byte-identical production wrapper has compiled against frozen baseline and source06 graphs; actual normal-clock/GPU measurements remain unrun pending an exclusive lease.

Hills has about3ms static forecast work per forced fixed tick; its scan itself is small. Valley has about1ms static work despite only5exact casts/tick, so coordinate/spline/terrain work may dominate there. More precise per-request attribution is required before selecting an optimization. Perceptions, authoritative60Hz, hazards, filters, shape radii and planner safety remain unchanged.

Candidate investigation: compare existing6m trimesh BVH cut against2m andleaf-only rasterization on identical source geometry/poses, retain2m grid and0.66m sweep padding. Finer conservative occupancy may save exact casts but can increase cold/refresh work/memory; no improvement is assumed. Require exact SDK conservative-clear controls, matching query request tapes and current same-ELF shared-scan off/on functional evidence before literal task closure. Broader sustained equivalence/PERF-START and100FPS gates remain separate.
