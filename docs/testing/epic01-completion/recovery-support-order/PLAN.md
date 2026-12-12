# Isolated support-order investigation

Only `/tmp/epic01-support-order-worktree` Rust sources are modified. The production working tree is untouched by this experiment. Baseline source copied from the live working tree, including other agents' then-current edits; HEAD alone is not its full source identity. Preserve source file hashes and command receipts.

Candidate: cache an otherwise valid original up-facing support ray before the existing 1.6m height guard. The guard remains unchanged for EVERY standing candidate, including original. All33 offsets, origin arithmetic, closed volume, standing capsule, prone sweep, actual group casts, and current owned-wreck rules remain unchanged.

Tests use the exact captured16 owned shapes/poses and current own-wreck single-box compound from Metro1 source3ff terminal log. They add CONTROLLED flat floor, small fixed sole support pads, and an explicitly authored raised sidewalk. These are NOT exact Metro terrain or native contact reconstruction. The foreign kinematic collider10922 has only a captured AABB/type, not its complete shape, and is not reconstructed. No native timing/run success claim follows from a controlled positive.

Five cases:
1. Captured upright geometry on controlled sole supports, eligible collision-clear nearby sidewalk. Old policy is expected red because original floor drop1.669m prevents saving ray; candidate must satisfy all remaining production rules and independently show its returned standing capsule is collision clear.
2. Airborne adversary: translate ALL owned shapes, own wreck and sidewalk +1m; keep original floor and sole supports unchanged. The same ray remains within4m and a nearby candidate still passes1.6m, but actual sole support is absent. Both policies MUST reject. If simple reordering admits it, candidate is VETOED; do not weaken this control or add policy unreviewed.
3. No original support ray, raised sidewalk remains: both policies reject.
4. Shared floor+wall collider blocks every supported neighboring route: both reject; wall cannot disappear through support certification.
5. Invoke the EXISTING unchanged captured Valley interlock regression, including existing timer/no-rescue/no-pose-write assertions. Both reject.

All captured body shapes are frozen Fixed as in the existing Valley replay. This deliberately tests admission geometry without settling or changing any accepted body/force parameters in production. Sole contact is checked geometrically against the actual captured shapes; no claim about missing native contact manifolds.

Old-policy build: `CARGO_TARGET_DIR=/home/imad/Documents/ChatGPT/RoadRash/target CARGO_BUILD_JOBS=2 nice -n 10 cargo test --manifest-path /tmp/epic01-support-order-worktree/Cargo.toml --locked --lib --no-run --message-format=json`.
Extract actual executable from compiler-artifact JSON (test=true, target.name=road_dash), SHA256 it, then run `EXE recovery::standup::tests::support_order_tests:: --nocapture --test-threads=1` and preserve actual matching count. Old positive failure is required evidence; negatives cannot be relabeled.

Replace only private `src/recovery/standup.rs` with `/tmp/epic01-support-order-candidate.rs`, rebuild with same command, derive fresh executable and SHA, run the same five tests. Stop candidate on any safety failure. No production application or native replay authorized by this document. Only if all meaningful gates pass could unchanged full recovery guards and a source-matched native replay become relevant.
