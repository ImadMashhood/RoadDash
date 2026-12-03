# Offline and netplay feature boundaries — Epic 01

`P01-007` now has a real `netplay` compile-time boundary. The default feature
set includes `offline`, `devtools`, `parallel_physics` and `netplay`, preserving
the shipped Host/Join/Quick Play behavior. Existing version pins and the network
wire remain unchanged.

`cargo build --locked --no-default-features --features offline` compiles the
offline simulation, renderer, audio, settings and recovery adapters while
omitting `online::transport` and all its socket, public discovery, NAT, snapshot
transport and live speech workers. `mainline` and `igd-next` are optional
netplay dependencies. Direct voice/compression/random/futures dependencies are
also netplay-only; shared Bevy transitive dependencies can still appear in an
offline dependency tree.

The offline plugin retains narrow `Online`, `NetState`, `AuthorityInputs` and
content-ID adapters needed by existing simulation and UI interfaces. It never
constructs transport state, creates sockets or launches discovery/voice workers.
Injected Host/Join/Quick Play/Start actions are consumed with an explicit
unavailable message, and Leave clears that message. The main menu hides
multiplayer; a stale online menu presents only Back. The two online command-line
fixtures exit with code 2 before app/window/network setup in an offline build.

Saved voice preferences and pure presentation interpolation are shared across
feature sets. They remain independent of networking and retain their existing
schema and interpolation behavior. Existing default transport tests and the
actual Client-transport authority rejection test remain compiled with netplay;
offline builds exercise their own action-rejection and unavailable-menu tests.

The CI workflow retains strict default checks on Linux and Windows and adds
strict offline workspace checks/tests. Its explicit all-target feature matrix
covers offline serial, offline debug/parallel, netplay serial and default debug.
Adding these jobs is not evidence that remote Windows CI or hardware passed.

The full application build precedes the enabled workspace suite. Independent
domain/authoring tests, paired headless rig lab, offline checks and declaration/
roadmap audits still execute when that suite reports an unrelated regression,
provided the build succeeded and the run was not cancelled. Metadata audits also
run independently of build success. The original failing test still fails the
job; no `continue-on-error` or assertion waiver is used. Lab/audit artifacts are
retained on both operating systems. A Windows headless lab is numerical evidence,
not an interactive controller/audio/GPU launch receipt.

## Verification

- `cargo fmt --all --check` and feature-file `git diff --check`: passed.
- Default `cargo check --workspace --locked --all-targets`: passed.
- Offline `cargo check --workspace --locked --all-targets
  --no-default-features --features offline`: passed. Its one unused frontend
  reexport warning was corrected before strict verification.
- `cargo tree --locked --no-default-features --features offline -e normal`
  contains neither mainline nor igd-next. Bevy still uses futures-lite internally.
- The default netplay test executable (`road_dash-89d3f9659bd90ae0`) passed all
  28 `online::transport::` tests, five online-menu tests and the actual
  Client-transport authority rejection test. Direct execution reused the newly
  compiled default artifact while other workstreams held Cargo's build lock.
  Receipts: [transport](features-netplay-tests.log),
  [menu](features-netplay-menu-tests.log),
  [authority](features-netplay-authority-tests.log).
- `cargo test --locked --lib --no-default-features --features offline
  online::offline::tests -- --nocapture`: passed. Its fresh offline executable
  also passed all four offline online-menu tests and six authority tests.
  Receipts: [adapter](features-offline-tests.log),
  [menu](features-offline-menu-tests.log),
  [authority](features-offline-authority-tests.log).
- The CI YAML parses successfully and defines four explicit feature
  configurations for each of Linux and Windows. No remote CI result is claimed.
- Strict workspace/all-target Clippy with `-D warnings` passed for both default
  netplay and `--no-default-features --features offline`.
- Offline `offline,devtools,debug_physics,parallel_physics` all-target check:
  passed.
- Netplay serial (`--no-default-features --features offline,netplay`) and
  default plus `debug_physics` workspace/all-target checks: passed. These are
  compile checks, not physics/hardware performance comparisons.
- `cargo build --locked --no-default-features --features offline --bin road-dash`:
  passed. Running this actual binary with either online fixture flag, both with
  and without its usual arguments, returned exit code **2**, the explicit
  unavailable message, empty stdout and no report file. No app initialization
  logs appeared. [CLI receipts](features-offline-cli.json).
- The full offline application executable run (`--test-threads=4`) completed
  with **556 passed, one failed, one ignored**. The sole failure is the retained
  `REG-RAGDOLL-01` high-speed ejection bound (0.1662408 m anchor error and
  0.19046322 rad limit excess). The static contact parity test passes. No
  assertion or physical setting was weakened for the offline feature build.
  [Full offline application output](features-offline-application-tests.log).
- The parent integration report owns the full default workspace suite, native
  recovery, project tracking and remaining Epic 01 acceptance gates.

No new requirement ID, asset, network protocol, save schema or dependency
version was introduced by this workstream. No Windows runtime/hardware claim or
measured performance improvement follows from compile-time feature selection.

## Executed Windows compilation — 2026-12-03

Runtime source83fbc4cbb32319d606d47959e923c7172a151963 passes actual Linux and Windows `cargo build --locked`, formatting and strict workspace/all-target Clippy in [run47013816318](https://github.com/ImadMashhood/RoadDash/actions/runs/47013816318). All8 feature configurations pass. [Captured step statuses](ci-source83-checkpoint.json) retain the incomplete workflow state: Linux workspace tests still fail the enabled#68 bound, and Windows tests were running at capture. RFU-ENGINE-01 pin/compilation scope is verified; migration parity, overall CI, old/new performance and actual Windows hardware launch/input/audio remain separate open requirements.


## Checkout portability correction — 2026-12-03

Completed Windows source83 CI passes linking but fails byte-hash source/license checks after Git CRLF conversion. New checkout attributes preserve hashed content/code/assets/licenses/evidence verbatim. [Actual autocrlf checkout proof](autocrlf-checkout-check.json) verifies138 declared hashes unchanged; the old attributes reproduce world-spec9943bytes versus canonical9532 and MPL license17096 versus16723. Hash assertions and the scoped license decision remain unchanged. The existing Rust-cache action retains compiled dependencies after failure; failed tests still fail the job. [Completed corrected source9c CI](ci-source9c-final.json) now passes world source/license audits on actual Windows, along with bracing, full linking, strict checks and all8 cross-platform feature jobs. The enabled high-speed ragdoll anchor guard remains the sole default/offline application failure on both platforms; no hardware launch is claimed.
