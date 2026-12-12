# BevyRender0.20.1 bounded pipeline creation shutdown

Canonical source: https://crates.io/api/v1/crates/bevy_render/0.20.1/download
Archive SHA256: `0c74591faf8ff1b84beb59e93f05b233a03c62d1cbc446874bd2231b72dde184`.
All upstream package files, Cargo features/dependencies and LICENSE-MIT/LICENSE-APACHE
are retained unchanged except src/render_resource/pipeline_cache.rs. The new
pipeline_cache/creation_lifetime.rs is original RoadDash helper code. No media is
imported. Original authors/notices remain. See ADR256 and
`docs/third_party/BEVY_RENDER_0_20_1_INTAKE.json` for exact before/after hashes.

Track cache producers until their final field drop, async job reservation before
spawn, future captures and unconsumed results with overlapping shared leases.
The public bounded wait covers that creation class only; it is not universal GPU
idle and cannot promise safe teardown when a driver call exceeds the deadline.
New cache creation concurrent with the wait is unsupported. No global task-pool
shutdown, sleep heuristic, pipeline/shader/physics setting or actor mutation.

`CachedPipelineState::Creating` now exposes a tracked result carrier instead of a
raw Result task. Extraction remains private to the live cache. This is an
explicit exact-version local API change; versions/features/transitives stay fixed.
Private7ownership tests and whole-library typecheck passed before intake; main
checks and native clean-exit validation remain gates. Original SIGSEGV stays failed.
