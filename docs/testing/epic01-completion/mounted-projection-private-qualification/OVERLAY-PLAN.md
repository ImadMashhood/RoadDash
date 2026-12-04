# PRIVATE isolated exact5d red/green overlay — NOT EXECUTED

Overlay: /tmp/epic01-mount9-diagnosis/overlay
Pins: overlay-preparation.json
Base: frozen5d18dc59 source/archive, not main full09.

Only Cargo manifests/lock/LICENSE/src/crates/vendor/content copied; immutable
5d art/assets linked read-only. No huge output copied. All844 copied vendor
files byte-match current main forks. PRIVATE Cargo patch paths point to these
verified unchanged main fork directories read-only to avoid unrelated dependency
fingerprint rebuilds. Cargo.lock bytes are unchanged; no registry edits/version
changes. The copied vendor evidence remains in overlay. Do not write asset links.

WAIT FOR ROOT SHARED TARGET HANDOFF BEFORE ANY COMMAND BELOW.

## Baseline RED (one new test, original production predictor)

```
CARGO_TARGET_DIR=/home/imad/Documents/ChatGPT/RoadRash/target \
 cargo test --locked --manifest-path /tmp/epic01-mount9-diagnosis/overlay/Cargo.toml \
 --lib world_gen::hills::mounted::tests::captured_desert_hoof_stays_clear_after_actual_adapter_rotation_projection \
 -- --exact --nocapture
```

Capture command/exit/exact matched test count, compiler output and baseline
source SHA before/after. Expected failure must be the projected four-foot
clearance assertion; a compile error/zero matches/different failure is NOT RED.
Do not amend assertions or substitute an easier captured scene. Test uses actual
Hills production path/support geometry at index9/time0x3ea22224 and exact adapter
GlobalTransform decomposition; it does not change the actual target quaternion.

## Candidate GREEN, only after valid RED

Copy PRIVATE proposed src/world_gen/hills/mounted_support.rs over overlay copy
(or apply predictor-only.patch in overlay). Leave baseline test unchanged and
re-run EXACT same command/filter. Preserve both artifacts/logs/pins. Candidate
predicts requested+existing adapter-projected yaw; retains8 correction passes,
nonpositive deficit gate, explicit errors and actual requested yaw. This is an
authoritative KINEMATIC ROOT-Y PLACEMENT correction within approved support
scope, not strictly renderer-only, not player/ragdoll/shape/gait tuning.

After exact GREEN, run focused existing tests:

```
CARGO_TARGET_DIR=/home/imad/Documents/ChatGPT/RoadRash/target \
 cargo test --locked --manifest-path /tmp/epic01-mount9-diagnosis/overlay/Cargo.toml \
 --lib world_gen::hills::mounted -- --nocapture
```

The prefix intentionally matches mounted::tests and mounted_support::tests.
Capture every matching result; do not normalize/relax any old assertions.
If either gate fails unexpectedly, stop and report before main promotion.

Shared target's rootlib artifact may be PRIVATE afterward; root must rebuild
main metadata before using that pathname for main acceptance. No native or
main source edit is authorized by these test commands. Full09/main native
checkpoints and old scoped8PASS/9FAIL/10UNRUN remain unchanged.
