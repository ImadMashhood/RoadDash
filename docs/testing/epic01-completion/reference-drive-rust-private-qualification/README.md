# Private comparison-only drive/brake arithmetic

Qualified in a separate copy of frozen c801, with its own Cargo target and HOME temporary directory. No patch has been applied to the live game. `PROMOTION.patch` is a portable six-file candidate; its applicability to current main was checked without applying it. No Cargo dependency, accepted handling, vehicle, input, body, rig, clock or reference table changes are included.

The independently authored integer rule explicitly preserves wrapping i32 products/additions, arithmetic right shifts, throttle-before-brake caller order, persistent memory and the observed asymmetric negative-rate branches. Unsupported flag bits (including 0x20), special mode, caller input bits and native multipliers outside 0..2 return errors. Native memory/output/speed/step channels are not labeled SI quantities. Coefficients are explicit caller-supplied native values, not a gear-selection implementation.

Actual first qualification:

- Full locked core tests: 252 passed, one existing ignored. Full locked content tests: 74 passed.
- Fifteen synthetic native-observation controls, plus unsupported-input and persistence tests, passed in ordinary core CI without local reference files.
- Both crates' locked all-target strict Clippy and workspace formatting check passed.
- Existing run01 observations: all 60 cases × 64 ticks × two channels = 7,680 exact comparisons passed, plus 30 synthetic final scalar comparisons. The first comparison passed; no expectations, observations or arithmetic were adapted after a mismatch.
- Nine fabricated comparator protocol controls passed, including omitted/duplicate cases, tick order, input/scalar mismatch, missing synthetic cases, boolean-versus-integer and trace-hash rejection. These test comparator bookkeeping, not native arithmetic.
- Zero additional retail executions. The candidate example performs only Rust calculations; the Python comparator verifies the existing trace, plan and local SPEC against the reviewed oracle receipt's hashes.

`FINAL.json` pins the final six files, patch, base, commands' outcomes and private input/output hashes. `SOURCE01.json` preserves the earlier source fence before the comparator gained an explicit synthetic-i32 check and its separate protocol tests; this was infrastructure tightening, with unchanged Rust source and native observations. `comparison01.json` and `comparison02-final.json` preserve both successful comparisons. Logs retain the actual compiler/profile paths. There were no Rust compile, test, Clippy or arithmetic failures in this qualification.

The lossless table-dependent candidate output and existing oracle trace remain under ignored `output/testing/`; neither is published here. This packet contains only independently authored code, generic synthetic test data, aggregate results and hashes. The explicit example accepts a local SPEC and plan, so its output must also remain private. Hashes establish file identity, not source reuse permission or legal clearance.

P03-020 stays open: this does not verify complete gear selection, nitro, steering/surface/trigonometric/motion rules, every ABI branch or overflow input, full handling, game integration or rights. No native game, GPU, hardware, performance or default-handling claim is made. Root must review and authorize any promotion separately.

Reproduction uses the private workspace and target named in `FINAL.json`: `cargo test --locked -p rr_core -p rr_content`, `cargo clippy --locked -p rr_core -p rr_content --all-targets -- -D warnings`, and `cargo fmt --all --check`. Generate optional private candidate JSON with `cargo run --locked -p rr_content --example reference_drive -- /known/local/BIKESPEC.RSC /known/local/DECLARED_RUN_PLAN.json`; compare using `tools/compare_reference_drive.py --candidate ... --trace ... --plan ... --receipt ... --spec ...`. Never execute a reference binary to run these Rust/normal-CI controls.
