# Executed private gates

Working directory: `/home/imad/Documents/ChatGPT/RoadRash`.
Private base: `/tmp/epic01-animal-road-nlm`.
Main source base: `b35f1f0153622458f0b072701f8c209758253ff4`.
All Cargo commands below used `CARGO_BUILD_JOBS=2`, `nice -n 10` and
`CARGO_TARGET_DIR=$PWD/output/testing/epic01-common-min-target`.
No main target, native runner or GPU was used.

```sh
cargo test --offline --manifest-path /tmp/epic01-animal-road-nlm/micro/Cargo.toml --test query_controls --message-format=json -- --test-threads=1
cargo test --locked --manifest-path /tmp/epic01-animal-road-nlm/app/Cargo.toml --lib --no-run --message-format=json
python3 /tmp/epic01-animal-road-nlm/run_app_gates.py
cargo build --offline --manifest-path /tmp/epic01-animal-road-nlm/guards-main-control/Cargo.toml --message-format=json
python3 /tmp/epic01-animal-road-nlm/run_guard_sets.py control
cargo build --offline --manifest-path /tmp/epic01-animal-road-nlm/guards/Cargo.toml --message-format=json
python3 /tmp/epic01-animal-road-nlm/run_guard_sets.py repaired
```

The micro command ran for old/corrected5, stale-expanded7 and fresh-corrected7;
the app compile ran once with missing docs fixtures and once after linking the
exact original docs read-only. Full command arrays/exact test filters and counts
are in execution JSON and the two preserved driver scripts. The fresh micro
source was explicitly touched after restoring candidate content, correcting the
preserved-mtime stale-cache mistake. No mathematical or acceptance criteria
changed between attempts.

The exporter `export.rs` linked against existing
`target/debug/deps/libroad_dash-14bf34b0229259cd.rlib` with
`rustc --edition=2024 -L dependency=target/debug/deps --extern road_dash=...`.
The first tmpfs output link failed SIGBUS. Retry used workspace-disk TMPDIR/output
and `-C debuginfo=0 -C link-arg=-Wl,--strip-debug`, then wrote `road.json`.
Existing-artifact query probes matched the native hit before the fresh candidate
app was built; exact artifact context and limits are kept separate.

Permanent main fixture/test-name equality, one-line main/private runtime byte
equality and scoped `rustfmt --edition2024 --check` were checked without a main
build. Coordinated main checks and native acceptance remain pending.
