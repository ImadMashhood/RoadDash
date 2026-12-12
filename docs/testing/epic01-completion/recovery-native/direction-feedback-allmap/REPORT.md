# Direction-feedback candidate: original eight recovery smokes

**Seven pass; City Run default fails.** Exact source `0e41463ad8e1e96d7484fda32e9e716f725829004f4e90f7e0325e779f4dd893` (1199 files), binary `30c537f68109fdb7b870c7921e82a607bdff80d62d935d4369e439498f893234`. Original runner executes both rigs on Hills, Metropolis, City Run and Valley. All eight recorded source/binary before/after fences match. This curation ran no new game or build.

| Map | Default | Eleven-body baseline |
|---|---|---|
| Hills | PASS | PASS |
| Metropolis | PASS | PASS |
| City Run | FAIL, native exit101 | PASS |
| Valley | PASS | PASS |

All seven successes retain all three original fixed recovery stage flags and zero exceptional recovery counts/penalties; both recorded recoveries are unassisted. Hills retains its extended fixture. City default fails the original recovery timeout: its execution receipt records nonzero exit, runtime panic, missing smoke completion marker and invalid/missing final smoke metrics. No success is inferred from the other seven, and this is not an eight-map/rig pass. Actual cause remains the recovery investigation's responsibility.

`summary.json` preserves per-case outcomes and exact recorded fence values. Each case has its original execution receipt, native log and original raw-file manifest. Larger files are losslessly gzip-compressed, with exact decompressed hashes and paths in RAW_MANIFEST.json; every compression was round-trip checked. Raw source files remain in the original frozen checkout. Original aggregate execution is retained without replacing its false all_passed flag.

No PNGs copied or reviewed; image-review count is zero. These are functional recovery fixtures, not human feel, real controller, Windows, FPS, GPU or whole-course evidence. No task closure, source change or criterion relaxation accompanies this curation.
