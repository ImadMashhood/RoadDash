# Captured-brake production-planner physical study

Targeted physical regression PASS on immutable1353c8ad production runtime plus the separated private initial-state/observer overlay. This does not supersede the failed original native runs or close HILLS-VERGE-ESCAPE-01. Fresh integrated2400-tick whole-world native verification remains pending.

The test uses actual Hills/city factory geometry, original vehicle collider/controller/forces, ordinary Countdown query warmup and explicit Rider4. It restores one captured since_setup660 body pose/rotation/linear/angular velocity and recorded Memory, matched exactly to prior trace row60. All later planning, admission, forces and movement are production behavior. No manual driver, surrogate floor, ongoing pose/velocity/input/health writes, collision exclusion or relaxed assertion. Full solver caches/BikeState and original surrounding actors were not captured, so this is an authored captured-state reconstruction rather than an exact native replay.

| Initial ownership control | Observed fixed rows | Physical forward travel | Final station | Original goal reached |
| --- | ---: | ---: | ---: | --- |
| Unowned |900|0.347806m|834.038574|No; first and final intents brake, zero owned rows |
| Captured owned departure |333|21.518539m|853.193176|Yes |

Both controls stayed finite, healthy100/Riding/norescues, with both wheels supported throughout, zero actual nonsupport contacts and zero full-shape overlaps (including Ground), and original station bounds/driver contract intact. The unowned case demonstrates that false original permission cannot start a new unchecked maneuver. Its small travel is normal initial-velocity coasting under braking.

The owned case returns to checked ordinary point-goal steering at row43/station836.123901 after2.433413m forward travel; its departure flag clears while the retained original goal remains. At row319/station852.259705 the goal is within the existing1.2m completion radius, heading/ownership clear, and ordinary racing resumes with throttle plus normal steering. No braking rows occur after the first point-goal handoff. The original goal station is crossed at row332. See handoff-witnesses.json and complete physical-results.json; these are observed physical positions/state/intent, not plan-only success.

History is retained:

- Initial `/tmp` preparation failed on disk quota before Cargo; the partial checkout remains. Execution moved to a new HOME/btrfs checkout with HOME TMPDIR. See preparation-diskquota-failure.json.
- attempt01 compilation failed because four repository include_str test fixtures were absent from the isolated checkout. Exact files were copied with main/private SHA equality in copied-test-fixtures.json; no code/assertion changes. Failure and both source fences are preserved.
- attempt02 compiled and passed the unchanged physical assertions:1test PASS,764filtered,52.28seconds test wall time (not performance evidence). All setup/warmup observations are retained before assertions, along with complete rows and changed-source archives.

The tested private source remained unchanged. Main deliberately changed during compilation: a test-only authored-heading/decomposition assertion for Windows portability and its registered ASSETS hash. Original execution.json honestly retains main_unchanged=false. authorized-main-delta.json and the exact diff retain this authorization/scope; the city_slice production prefix before cfg(test) is byte-identical. The four tested production feedback files matched applied1353 bytes before adding the separate verification-only snapshot helper/module. Current source checks/release will use their own explicit new hash; this study does not claim it tested a later complete main checkout.

No Cargo/native/GPU/performance/hardware claims beyond this recorded headless test. No new IDs, roadmap closure, body tuning, asset changes or GitHub updates. Earlier prepUNRUN documents remain historical and were not overwritten.
