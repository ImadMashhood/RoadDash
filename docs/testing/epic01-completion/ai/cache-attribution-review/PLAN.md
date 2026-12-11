# Fresh cache/reference authority pair — PREPARED, UNRUN

Use one immutable final binary/source manifest AFTER shutdown integration and its checks. No source, compilation, native or cadence change was performed for this review. Historical first observed divergence and same-mode comparison are in `/tmp/epic01-ai-cache-readonly-review.json`.

The historical3600-render-frame pair is `docs/testing/issue26-racer-ai/weave-final-0` vs `weave-final-1`, binary03bb0bec36416343cac1719e3230b17304010812e7b0011b5ddbb61325f791b5. First observed sampled difference is frame1080/rider1/race14.9832763671875s. The prior common sample frame900 matched; no exact first fixed tick or initial global tick/mod6 was captured. The optimized repeat matches all300common sampled rows (225rows within5–50s).22311is a separate ordinary no-attacks baseline receipt, NOT a cache first-difference or24k authority result. Current24k pair remains unrun.

## Exact commands, only after explicit GPU/CPU ownership

Set BINARY to the newly frozen immutable artifact, TAG to a fresh evidence label. Produce two clean environments by filtering inherited variables whose names begin ROADDASH_, while retaining DISPLAY/HOME/XDG/Vulkan/system variables. Add identical ROADDASH_RACE_SEED=25, ROADDASH_AI_REPLAN_HZ=10, ROADDASH_AI_SHARED_SCAN=1, ROADDASH_AI_BLOCKED_CACHE=1, ROADDASH_VEHICLE=dynamic, ROADDASH_DHT=0, ROADDASH_UPNP=0 and the existing renderer log configuration. Do not enable tracing/timing-lines/segments or reuse saves/settings.

In the on environment add ROADDASH_AI_STATIC_CACHE=1, then run:

    python3 tools/run_racer_ai_checks.py --binary "$BINARY" --case race --track hills --route 0 --authority-ticks 24000 --frames 36000 --label "$TAG-cache-on"

In the otherwise identical off environment add ROADDASH_AI_STATIC_CACHE=0:

    python3 tools/run_racer_ai_checks.py --binary "$BINARY" --case race --track hills --route 0 --authority-ticks 24000 --frames 36000 --label "$TAG-cache-off"

These commands are a proposed sequence, NOT executed. The runner creates separate saves/settings/logs under its unique labels. Freeze/verify binarySHA and source manifest before/after each process; archive both raw JSON reports and receipts, process exit/errors, full24000relative-index hashes and work counters. A clean same-mode on-repeat is a separate control if root authorizes it; it is not a substitute for the cross-mode pair.

## Required attribution checks

Before interpreting hashes, both receipts must have exact24000complete/nontruncated/gap-free fixed observations, zero duplicate/missing/nonfinite fields and the same binary/config/seed/route/initial authoritative state. Compare `authority_digest.first_tick %6` and first `tick/epoch/authority_sequence`; these are metadata, not hashed fields. Compare the actual first Racing phase if extra phase metadata exists. Global SimulationClock.ticks increments during menus/loading and is used directly by10Hz perception/replan cadence, so differing initial phase modulo6 makes cache causality unestablished. Do not silently reset or change cadence to force agreement.

Compare every capture-relative index digest/recordcount, retain the first mismatch and neighboring samples without advancing past a real failure. Digest equality covers only the manifest: hidden AI/pass/escape memories, solver state/RNG and other listed exclusions are NOT certified. Missing initial-clock data cannot be inferred from render-frame sample numbers. Same first phase is necessary for attribution, not sufficient proof of cache correctness.

`ROADDASH_AI_STATIC_CACHE` also selects ordered-first-safe versus exhaustive planner search via Work::optimized; it is NOT a memoization-only ablation. Shared occupancy stays explicitlyon in BOTH modes. Work::static_clear memoization keys exact goal+effectiveforecast-speed bits and begin_rider clears both caches; segment reuse keys exact endpoint bits. Source review found no demonstrated current cache-key/invalidation bug. Historical tiny state/plan differences cannot identify one without fresh field-level evidence. No source change is proposed from these receipts alone.
