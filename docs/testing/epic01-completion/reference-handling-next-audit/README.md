# P03-020 bounded read-only remaining-work audit

This is a proposal, not implementation, calibration execution, default handling change or checklist acceptance. Only existing repository evidence and metadata in the previously known `~/.local/share/roaddash-reference/1997-disc/verification.json` were read. No personal-directory search, network, reference source/binary import, new machine-code execution or redistribution was performed. PINS.json records exact read provenance. Accepted RoadDash steering/handling/default16/baseline11 rigs remain unchanged.

## Available evidence supersedes old availability statements

The canonical README already says verified disc calibration tables are available and keeps complete numerical calibration/source reuse unresolved. The existing local verification metadata records expected341/matched341 on2026-10-31 with reference-table Git blob7ab9f9524c1281fe6b4e040e04e4744e671ae732. This audit did not freshly rehash341files. REFERENCE_CALIBRATION.md records independently rehashed EXE and BIKESPEC SHA256s and the15 SPEC records/89 signed words each; no need to obtain another disc or invent missing gear values.

ROAD_RASH_HANDLING.md preserves a2026-10-30 comparison table saying original ratios unavailable and an explicitly historical paragraph about absent files. The later supplied-disc/341 verification and current840-comparison calibration supersede *availability*, not prove complete behavior. Preserve that chronology; do not repeat the old shortage as the current blocker or erase the old evidence. Some older KNOWN_ISSUES text also says numerical calibration undone; bounded calibration is now done, full calibration is not.

## Actually implemented and verified, with limits

- `rr_content::reference_calibration::decode_specs` bounds the numbered89-word SPEC schema, unique IDs/resource type/nonoverlap. Its independent synthetic fixtures require no proprietary files.
- `rr_core::reference_calibration::calibrate` computes14 native integer channels: mass/effective weight; drive/brake force/targets/rise/return; steering rise/return and nominal limit/rate quotients. Arithmetic explicitly wraps signed32bits and truncates division; invalid division returns None. Native units are not calibrated SI forces/masses.
- Existing optional oracle executes the supported retail calibration range0x405ea0–0x406069 using exact hashed local inputs and pinned Unicorn2.1.4. Retained receipt is60cases ×14channels =840/840, all15specs at explicit synthetic rider50/75/145/200. These values are not claimed native personality-table values.
- Three independent core tests and one decoder test, strict Clippy and traffic identity evidence are retained. Core also has selected original crash entry/drag/separation helpers, not a complete original driving tick.
- Default `SteeringMemory` and `content/handling.json` use independently authored RoadDash response gains/timing. They are not retail calibration tables or fixed-point handling parity. Existing main driving adapters do not switch to `reference_calibration::calibrate` output.

## Literal missing numeric behavior

| Area | Missing comparison beyond current initializer channels |
|---|---|
|Drive/brake ramps|Stateful per-tick native signed force history, simultaneous input processing order, rise/return transitions and wrap/rounding boundaries. Initial targets/rates alone do not prove stepping.|
|Gear/speed|Actual numbered-bike thresholds/ratios used through shift decisions, ordered drag/lateral/contact speed losses and stopped/reverse edge handling. Current authored six-gear3D model is not parity.|
|Nitro|Native charge initialization/minimum activation/drain/recharge/stop behavior and interaction with drive force over ticks. Current regenerating boost remains different.|
|Surface/traction|Native per-surface coefficients, combined-demand/skid duration/brake-steering branches, trig lookup/rounding and motion integration. Existing surface helpers do not verify complete retail stepping.|
|Complete calibration|Native rider/personality/condition initialization and regeneration scheduling/caller counts; fixed-point steering/trig/road-relative replay, axis order and full contact/recovery integration. Existing partial crash oracle is not whole-game parity.|

No new evidence proves source reuse permission. Access to user-local files, arithmetic facts and an independently written test harness are separate from rights to copy/reuse/distribute the reconstruction, retail tables or media. R01 remains reference-only; this audit grants no legal clearance. Exact whole-reference behavior is still unverified even if rights were resolved.

## Smallest useful independently authored increment

Propose a **reference-only signed drive/brake memory stepping oracle**, with no live adapter wiring. Reuse the existing optional hash-pinned input/Unicorn safety framework and SPEC decoder; keep all derived per-bike outputs under ignored output/testing. First pin the exact supported retail tick-function entry/exit and only needed object fields from the known local executable; current calibration addresses cover initialization only, so do not assume they also implement drive/brake stepping or choose guessed addresses. No C++ body or machine-code bytes are copied into Rust/Python/docs.

Independently specify a tiny pure state transition after that bounded oracle establishes the numeric facts: explicit prior native force state, input bits, calibrated targets/rates and ordered outputs. Compare one tick then finite traces across held throttle, release, brake, both bits, counteracting transitions, zero crossing and signed wrap/division boundaries. Run all15 decoded specs/four declared rider values only in the optional local oracle; synthetic coefficients/history and hand-calculated boundary cases belong in normal CI. Use explicit instruction/memory bounds and reject unsupported hashes/unknown calls/overflowing harness coverage rather than silently skipping. Commit only independently authored arithmetic, synthetic tests and aggregate method/hash/pass-count receipts—not proprietary tables or traces.

This advances one missing literal ramp clause while preserving default handling/forces/control/rigs. It does not close gear/nitro/surface/trig/complete motion/reference-rights clauses and cannot complete P03-020. Exact byte-ABI/function-boundary research and oracle qualification must precede any implementation claim; no harness increment is implemented or run by this packet. Any later live integration would need separately reviewed acceptance preserving the user's accepted default feel and both-rig controls.
