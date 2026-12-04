# StageB: coordinate compatibility, original failure retained

StageB remains **red**. Three original optimized controls passed. The unchanged high-speed assertion failed at **0.1086325 m** against its **0.05 m** limit (StageA:0.1662408 m; old control:0.0039207176 m). All18 lab rows were finite, which does not clear the failed assertion.

All nine baseline rows remained bit-exact from StageA to StageB. The assessment compares every non-timing field against old, original new, and StageA, excluding only `headless_wall_ms`. Adverse anatomical results remain visible: peak angular speed310.02225 rad/s; no sleeping or resting bodies at15 seconds, compared with16 sleeping bodies and one resting ragdoll in StageA; residual speeds0.038044207 m/s and0.7902786 rad/s.

The final patch changes **five** Rapier0.36.1 compatibility files and two anatomy-selector lines. It restores sine-half coordinates, their Jacobian, and the old **uncapped Legacy limit bias** for explicitly selected anatomical joints. Baseline/default joints remain Modern. It changes no authored specs, masses, numeric limits, motor strengths, solver iterations, substeps, CCD settings, controllers or content.

The first four-file build failed because a generic-builder callsite lacked the chart argument. Attempt013, its complete failed source archive, and its pins remain preserved. The parent approved the fifth-file one-line forwarding before application. Attempt014 built successfully; attempt015 retained the original physical failure. The shorter ambiguous text-pattern guard also failed before writing anything; the corrected patch qualified the actual angular call.

Source:`47b8c75691c80078a4769c5c1691532a3576d310435dce9840c7822e9ce99007`. Frozen binary:`670445c69b07c6496166b542395e499c50024a13bcac380b5186b974c8e828a6`. Source/binary fences passed. Full trees, caches, executables and the failed9dd source archive remain under `output/testing/epic01-engine03-cpu-qualification`; they are not copied here. Original and StageA packets remain unchanged.

## Read-only backend diagnosis

The tiny probes linked existing libraries and executed headless CPU fixtures. They required no Cargo rebuild or game-window/GPU run. All six old/new/StageB900-step maxima match original `f32` bits, with unchanged source/library fences. Every first completed backend body and collider matched its ECS creation pose; parent and joint bindings were correct. All physical bodies were parentless, and the actual character-controller count was zero. StageB’s actual backend charts were10 Modern baseline joints and15 Legacy anatomical joints.

All baseline body/collider/joint orders are retained using actual entity/handle identities and unique creation-rest coordinates. The relative baseline order matches across profiles, while absolute handles and fixed-floor placement differ. Anatomical body and collider orders differ; joint order matches. The raw summary preserves those facts and corrects earlier shorthand. Post-step differences before writeback are expected phase differences, not creation errors.

Actual SDK defaults differ as well: contact damping5→10, allowed linear error0.001→0.005, prediction distance0.002→0.02, maximum corrective velocity10→3. No alignment or tuning was performed. Stock0.36 can activate fast dynamic CCD independently of the hard-CCD flag, but path eligibility is not evidence of a bad cast fraction or certificate applicability.

At transfer, StageC is a separate pending body-registration experiment. No transform, collider/joint sort, or CCD fix is hidden in StageB. No native/GPU performance, human feel/art, full physical parity, or ENGINE03 completion claim follows.

`MANIFEST.json` records original paths, raw/stored hashes and byte counts. Large JSON is losslessly compressed, duplicate manifests share storage, and every roundtrip was verified. Sources, logs, failures, typed comparisons, lock and license receipts are retained; no executable or full asset tree enters Git.
