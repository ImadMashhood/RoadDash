# ROAD / DASH

Epic01 checkpoint:37/81 original requirements verified,44 remain. Published d051 and runtime bad3 each pass all ten Linux/Windows automated CI jobs; human, performance and unfinished functional gates remain open. [Evidence and remaining work](docs/testing/epic01-completion/REPORT.md). The current animal matrix is12/16 passing, with all four failed cattle cases retained; successful City/Valley LOD checks do not close art/performance gates. Structural reports retain both missed p95 targets and Valley’s failed whole-case result.

A native Rust + Bevy motorcycle combat racer. Race a 10 km interval of the preserved 12 km farm-to-city Metropolis map, with one split and rejoin against fourteen rivals, dodge two-way traffic, throw punches and kicks, and fight for a clean pass. Player nitrous and default police deployment are temporarily disabled. Crashes separate the rider into a jointed Rapier ragdoll and a tumbling motorcycle, using measured approach velocity and gravity.

This is the first playable foundation of a modern remake, with original procedural 3D scenery and models. It is inspired by Road Rash's racing/combat loop and the [arkits native port](https://github.com/arkits/road-rash). It does not contain that repository's code, sprites, music, or original game data. Metropolis is now the default. The legacy maps remain available with `ROADDASH_TRACK=valley cargo run --release` and `ROADDASH_TRACK=city cargo run --release`. [Implementation, native views and remaining gates](docs/testing/metropolis/README.md).

![Metropolis — varied lanes, street activity and roof heights](docs/testing/metropolis-street-life/metro-03.png)

[Main-street traffic, varied lanes and roof heights](docs/testing/metropolis-street-life/README.md) previously added96 moving cars,65 parked vehicles and995 curb objects; see the current living-city census below.

[Persistent prop destruction](docs/testing/prop-destruction/README.md) now covers all995 Metropolis sidewalk objects; cars remain intact. Damage clears on restart.

[Original3D facade models now render on nearby Metropolis faces](docs/testing/metropolis-authored/README.md); broader district/catalog coverage remains PALETTE-01.

[Wider Metropolis sidewalks and populated curb bands](docs/testing/metropolis-sidewalks/README.md) now reuse the original street furniture catalog.

Selected 3D prop drafts now appear in gameplay: traffic, city furniture/lamps/trees and human/cow NPC skins. [Integration screenshots and limits](docs/testing/props-in-game/README.md). Use `ROADDASH_LEGACY_PROPS=1` to compare the earlier presentation.

[Cast AI and living-city pass](docs/testing/living-city-ai/README.md): dossier-based opponents and weapons, safer reversing,154 moving city/main cars,192 urban pedestrians, City Hall in park3 and a detailed fountain park in park5,12 covered cafes, approach infill and wider walks. The current [civic access and AI escape follow-up](docs/testing/civic-access-ai/README.md) addresses the rejected empty civic plaza, disconnected park paths and trapped riders; art/balance and the16.7ms performance gate remain open.

[Denser civic greenery, city-width proposal and character gallery](docs/testing/civic-greenery/README.md). The reduction is a map preview; the live city retains all blocks.

Latest local integration: the gameplay/graphics, AI and civic work is merged into `main`; `codex/city-next-pass` starts from it. [Run instructions, full change summary and biker views](docs/testing/main-merge-2026-11-09/README.md).

[Fresh-agent follow-up](docs/testing/next-pass/README.md) is integrated on `codex/city-next-pass`: detailed Town Hall and civic PBR, restored original biker outfit, researched sky illumination,11km race/no visible gates, consistent entry lanes, queued-rider passing, persistent crop trails,25%stronger elevation and officer uniform/custom patrol bike.481tests, required code/build/audit checks,12release native checks and18paired lab cases pass. Route wall p9522.38ms still misses16.7ms; user art/feel and broad hardware/performance gates remain open.

[Multiplayer, walking and city activity](docs/testing/online-city-final/README.md) is integrated on `codex/multiplayer-ui-walking`: Host/Join/Quick Play, public/private lobbies, original local backgrounds, corrected rider walking, slow-queue passing,48extra city-only cars,384urban pedestrians and occasional crossings.529workspace tests pass; native city/reload checks pass. Separate-network reachability and production bandwidth remain open.

[Hills](docs/testing/hills/README.md) adds a separate12.5km city-to-mountains-to-western-town-to-dunes course. Strong winding relief, solid guardrails, two town streets rejoining inside town, farms, trees, grass, cattle, static saddled horses, cowboy residents and trucks. Launch with `ROADDASH_TRACK=hills cargo run --release --locked`; Metropolis remains the default. Art/feel and broad performance gates remain open.

[Hills polish](docs/testing/hills-polish/README.md) adds grounded dust, circling birds, coherent cloud/lighting changes, original cacti/rocks/deadwood, varied trees, western signs and five walking horse-and-cowboy pairs. Original road relief and the in-town merge are preserved; human art/performance acceptance remains open.

[Hills revision](docs/testing/hills-revision/REPORT.md) reuses the final city kilometre, tightens hill bends, limits guardrails to curves, develops hill farms/greenery and brings western frontage closer. A canyon suspension bridge has unrailed edges and thick square supports; eight semitrailers and six tractors join traffic. Launch with `cargo run --release --locked -- --hills`. Verification and measured performance are recorded in the report; human full-course acceptance remains open.

[Course menu and landscape follow-up](docs/testing/hills-delivery/REPORT.md): choose **Thrash → Hills or Metropolis → Ride**; legacy courses remain available. Bridge hangers now connect to deck supports, a river runs beneath the span, six farms use gentler parcels, spatial cumulus clouds and a visible sun replace the flat cloud presentation, and city shadows extend to 500 m. Verification, timing and remaining acceptance gates are recorded in the report. [Grid, passing and road-edge corrections](docs/testing/hills-grid/REPORT.md) address the rear Hills spawn, false AI stops/passing failures at Metropolis bends, and the thin green asphalt seam. Existing HILLS-01/AI-QUEUE-02/CITY-CIVIC-01 acceptance remains open for broader review.

[Graphics and motorcycle feedback comparisons](docs/testing/graphics-polish/REPORT.md) cover Hills asphalt, native post-processing, countdown revs, exhaust and camera shake.

## Run

Install [Rust](https://rustup.rs/) (the migration branch pins Rust 1.97.1), then run from the repository directory:

```sh
git clone https://github.com/ImadMashhood/RoadDash.git
cd RoadDash
cargo run --release
```

The isolated Bevy 0.20.1 playtest checkout includes `./play-bevy20.sh` to run its
release binary with a separate save directory. Its console and one-second
performance/rider logs go to `~/.local/state/roaddash-bevy20-playtest/`; set
`ROADDASH_LOG_DIR` to choose another directory. The runtime includes current content and rider AI; two tracked physics-parity
regressions remain open. See [migration evidence](docs/testing/issue37-bevy20/REPORT.md).

Build the release binary with `cargo build --release --locked`, then use
`./play-bevy20.sh` for the standard Hills playtest. Countdown revs, exhaust,
camera shake, daylight grading, wind, heat shimmer and Poly Haven Hills asphalt
are enabled by default. Use `ROADDASH_TRACK=metro ./play-bevy20.sh` for Metropolis.

First compilation builds the engine and can take several minutes. A desktop GPU with Vulkan, Metal, or DirectX 12 support is recommended. There are no assets to download or extract.

Linux needs X11 development libraries. Ubuntu/Debian:

```sh
sudo apt-get install build-essential pkg-config libx11-dev libxi-dev libxcursor-dev libxrandr-dev libxinerama-dev libxkbcommon-dev libasound2-dev libudev-dev
```

Fedora:

```sh
sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel libXi-devel libXcursor-devel libXrandr-devel libXinerama-devel libxkbcommon-devel alsa-lib-devel systemd-devel
```

Keyboard bindings can be supplied through `ROADDASH_BINDINGS=/path/to/input.json` using the validated [input schema](content/input.json). Features: `offline` + `devtools` + `parallel_physics` + `netplay` by default. A serial offline build uses `--no-default-features --features offline`; add `parallel_physics` for multicore solving or `netplay` for the real network transport. `debug_physics` enables collider visualization. Offline builds omit multiplayer transport, discovery, NAT and live voice workers. This branch includes player-hosted online races; Internet/NAT and production acceptance remain open. See the [multiplayer integration report](docs/testing/online-pass/README.md). [Architecture and developer guide](docs/ARCHITECTURE.md).

Set `ROADDASH_QUALITY=low`, `medium` or `high` for reproducible presentation budgets. High preserves the existing defaults; lower presets reduce MSAA, shadow resolution/distance and volumetric cloud work. Collision, simulation and population remain authoritative at every preset. Explicit existing cloud/shadow overrides take precedence. These budgets do not establish a measured FPS target.

The Linux build uses X11 (and XWayland on Wayland desktops). Windows and macOS are supported by the engine, but have not yet been runtime-tested for this project.

Review the new course with `cargo run -- --metro-survey`; inspect its manifest with `cargo run -- --inspect-metropolis`. Review legacy facade transitions with `ROADDASH_TRACK=valley cargo run -- --lod-survey` or `ROADDASH_TRACK=city cargo run -- --lod-survey`. [Implementation and native evidence](docs/testing/facade-lod/README.md).

Physics uses Rapier's parallel island solver by default. To compare the serial backend,
run `cargo run --release --locked --no-default-features --features offline,devtools,netplay`.
This changes scheduling, not body/joint/substep tuning. [Benchmarks and limits](docs/testing/parallel-physics/README.md).

Course loading now reuses exact terrain queries, uses eight material jobs during
loading (two during gameplay), and dispatches the fixed schedule on one thread.
Rapier's internal parallel solving, 60 Hz simulation and physical rigs remain
unchanged. [Controlled measurements and limits](docs/testing/issue25-performance/REPORT.md)
show local loading and frame-time gains; sustained 60 FPS and broader hardware
remain open. Diagnostic controls are `ROADDASH_TERRAIN_CACHE=0`,
`ROADDASH_FIXED_EXECUTOR=multi` and `ROADDASH_LOAD_JOBS=2`.
Hills now uses conservative centerline block bounds during off-road placement;
the matched frozen release survey reduced required-assets-ready from 25.86 s
to 8.25 s with unchanged structural census. [Projection measurements and
limits](docs/testing/issue25-projection/REPORT.md) keep Metropolis on its
original route scan and leave the 16.7 ms frame target open.
Atmosphere controls: `ROADDASH_CLOUDS=full` (default, 12 steps), `low` (6 steps), or `off` (baked sky fallback). The existing `ROADDASH_HILLS_CLOUDS=0` alias still works unless the new control is set. `ROADDASH_BIRDS=0` disables birds independently in Hills and Metropolis. These startup controls do not change sun, shadows, collision or physics. Review with `--atmosphere-survey` (add `--hills` for Hills); `ROADDASH_ATMOSPHERE_PERF=1` suppresses screenshots during timing.

Try the [visual depth pilot](docs/testing/visual-depth/REPORT.md) with
`ROADDASH_DEPTH_LIGHTING=1` for the daylight grade and Hills haze, and
`ROADDASH_CONTACT_SHADOWS=1` for short contact shadows.

## Controls

| Key | Action |
| --- | --- |
| Enter / menu button | Start / race again; interact to remount while walking manually |
| W / Up | Throttle; move forward on foot |
| S / Down | Brake, then hold to reverse slowly; move backward on foot |
| A, D / Left, Right | Steer; move sideways on foot |
| Left or Right Shift | Nitrous temporarily disabled |
| J / K or left / right mouse | Punch left / right; swing when holding a club |
| Space | Kick nearest reachable target to either side |
| E / Q | Pick up nearby unobstructed club / drop (queues until contact completes) |
| C | Cycle three camera distances |
| Esc | Pause / resume |
| M | Mute / unmute audio |
| F2 / controller LB | Open settings |
| V (rebindable) | Talk when Push-to-Talk is selected |
| F3 | Toggle developer frame/tick/physics/entity diagnostics |
| F4 | Toggle track spline/normal/bounds/spawn inspector |
| F5 / F6 | Cycle handling preset / adjust road assist (developer tuning) |
| F7 | Toggle optional biomechanical ragdoll diagnostics |
| R | Restart from the grid |

The dynamic bike has assisted road-relative steering and independent physical momentum. Holding a direction builds steering force; release and countersteering unwind it. Bike and rider lean together only from that steering input. The camera stays within compact chase distances at speed. Steering chooses a line across the road; tight bends push the bike toward the shoulder at high speed. Brake before sharp corners. Player nitrous is disabled in both physics adapters; the input binding is retained for later re-enabling. Grass reduces traction and speed while remaining driveable; it does not drain armor or cause a crash by itself. Traffic collisions, hard bike collisions, and melee damage can knock you off. After a crash, the camera follows your physical ragdoll until it lands. Your rider gets up and seeks the actual fallen bike. WASD or the left stick immediately takes over movement; after 0.35 seconds of neutral input the assist resumes. Walk away to finish on foot with valid checkpoints, or approach a slow bike and press Enter/menu-start to remount manually. Disable automatic seeking with `--manual-recovery`. The rider lifts the bike upright and remounts. Moving traffic and other racers can knock a rider down again during recovery.

Controller: left stick steers (both axes move on foot), RT throttles, LT brakes, X/B punch left/right,
Y boost is temporarily disabled, A starts, Start pauses, Select restarts and right-stick click changes
camera. Right stick freelooks and returns to chase when released. LB opens settings;
Guide is an alternate. Remap buttons/keys in the F2 panel; its up/down selects,
left/right adjusts, Enter/A activates, Tab/Y changes binding device, and Esc/Start
cancels a binding or saves/closes. Reserved LB/Guide and F2 always open settings.

Comfort defaults to 75° FOV, configurable 60–95°, with adjustable camera response
and shake. Anti-nausea disables shake, speed FOV, turn anticipation and speed lines.
Preferences save under `$XDG_CONFIG_HOME/roaddash/settings.json` (fallback
`~/.config/roaddash/settings.json`) or `%APPDATA%/roaddash/settings.json` on Windows.
Override with `ROADDASH_SETTINGS`; unknown/corrupt files are preserved read-only.
Keyboard JSON through `ROADDASH_BINDINGS` still overrides the loaded keyboard map.
Offline rivals default to Medium, the former Normal pace. Open F2 → Rider Gear → Rival difficulty to select Hard for the next race or retry. Hard rivals have a 175 km/h drive ceiling and can initiate more side-by-side fights.

Open **Voice Settings** in the online lobby or race menu. Nearby riders can
hear each other during online countdowns and races. Voice activation is the
default mode. Enable **Microphone** to transmit in either voice activation or
Push-to-Talk mode.
Online players need matching protocol 4 builds. [Demo settings comparison and
release gates](docs/testing/demo-settings-voice/REPORT.md).

Gamepad support uses Bevy's Gilrs backend; Linux now also needs the libudev development
package listed above. Multiple pads use the lowest entity ID; disconnect clears input.

The [biomechanical ragdoll](docs/testing/RAGDOLL_BIOMECHANICS.md) defaults to the selected velocity-muscle controller:16 physical bodies, anatomical constraints, passive tissue resistance and bounded angular muscle corrections. The native-motor comparison candidate is not integrated. [Selection and facade-streaming follow-up](docs/testing/velocity-popin/README.md). Run `cargo run --release` normally; no B press or extra flag is required. Use `--ragdoll-baseline` to compare the original eleven-body rig, or `--ragdoll-lab-view` for the standalone lab (B switches modes there). [Integration evidence](docs/testing/ragdoll/integration/README.md).

See the dedicated [animation production plan](#animation-production) for the full reference/keyframe and runtime-animation backlog.

## Original crash comparison (separate branch)

`cargo run --release -- --original-crashes` opts into recovered original bike/bike
and bike/car contact calculations. `cargo run -- --original-crash-report` prints
the formulas' numeric scenarios without graphics. See the [calculation report](docs/research/ORIGINAL_CRASH_CALCULATIONS.md)
for original boosts, damage and signed velocity rules, retail verification and
explicit 3D adaptation limits. This does not include the biomechanical PR12;
full native trajectory/caller parity remains CRASHREF-004.

## Included

- A 6.85 km authored point-to-point course: open farmland, dense city streets, then rolling hills. Fifteen racers, nine ordered gates, one finish.
- A separate approximately 2 km handling test fixture, headless track validation and F4 spline/normal/bounds/spawn inspection.
- Seeded farms/fences and solid cows that react physically on contact; city cross traffic and walking sidewalk pedestrians; elevated hill terrain and guardrails.
- Authored textured rider and sport motorcycle meshes, plus original procedural cars, road markings, trees, farms, buildings, cows, pedestrians and start/finish markers. Human skins follow the existing ragdoll joints.
- PBR materials, directional shadows, atmospheric distance fog, and a speed-sensitive chase camera.
- Fourteen role-free AI rivals with full-corridor passing, nearby opportunistic combat, incident-based fight or flee, traffic avoidance and shared recovery. Nearby targets do not reduce a rider’s race pace.
- Twelve traffic vehicles traveling in both directions.
- Three direct side-by-side punches knock out a target when each consecutive hit is within three seconds; misses, gaps and duplicate contact do not count.
- Armor, nitro, collision detection, crash recovery and camera shake.
- Sixteen rider bodies with anatomical limits, directional elbow/knee hinges and bounded passive/active joint motors. The eleven-body control remains available with `--ragdoll-baseline`. This approximates tissue resistance; it is not biological muscle simulation.
- Independent bike wrecks slide on slopes and retain stopping friction on flat ground. Boost release/exhaustion slows gradually, and steering is about 20% tighter.
- Solid cars, bikes, riders, cows, pedestrians, trees, buildings, fences, curbs, guardrails and road/terrain surfaces. Road markings are visual decals.
- Equal-speed motorcycle contact and gentle side taps transfer momentum; fast rear/side impacts cause measured knockoffs. NPC hits can produce separate human or quadruped ragdolls.
- Crash entry uses measured approach velocities and explicit vehicle/civilian speed-loss rules, without scripted upward launch or spawn spin. The separated rider and wreck fall independently. Mounted yaw follows steering input; contacts can translate the bike without steering it.
- The recovery camera follows the ragdoll and then the running rider. A collision-aware character controller handles the run back and remount at the bike’s actual location.
- Recorded engine, ambience, impacts and race cues. M mutes the mixer. [Source credits](docs/third_party/IMPACT_RECORDINGS.md).
- Full-footprint scenery checks keep props clear; collision rays verify terrain does not cover banked road lanes.
- Garage/start menu, countdown, pause/restart, race position, nearest-rival gap, speedometer, and results.
- Persistent race count, wins, credits, and personal-best time.

![City graybox](docs/testing/part-04/08-city.jpg)

Handling target: [arkits/road-rash investigation](docs/research/ROAD_RASH_HANDLING.md).
Progressive steering is implemented; **the entire original handling is not yet
reproduced**. Original bike/table data is absent, and current physics/profile
values remain RoadDash-authored. [Correction evidence](docs/testing/HANDLING_CORRECTION.md).

For a mounted animation review, run `cargo run -- --animation-lab-view`: keys 1–8 select mounted motions, 9 selects standing, 0 walking, R running, and C changes view. [Part 03 implementation and limits](docs/testing/animation-part03/README.md). Asset IO workers now have an explicit stack budget; both native Valley and City Run load without RUST_MIN_STACK. [Loader and surface follow-up](docs/testing/world-polish/README.md).

## Current scope

Four courses are available: Hills, Metropolis, Valley and City Run. The original shipped rider is selected. Polished menu artwork, localized foliage motion, grid revs, podium gestures, solid crossing actors and nearby rival attacks are integrated. Latest matched performance results: Hills loading 35% faster and City Run p95 frame time 8% lower; Metropolis and Valley are effectively unchanged. [Evidence and limits](docs/testing/all-map-performance/REPORT.md).

The native frontend now uses the selected polished artwork: splash → main → Thrash/current course, or Big Game/current rider → street hub → race. Shop/bar visits and existing options/results are connected; campaign, purchases and online modes remain deferred. [Controls, artwork and limits](docs/ui/NATIVE_FRONTEND.md).

This is an arcade prototype, not a finished commercial remake. Native riding now uses an assisted dynamic chassis with two raycast wheels, suspension, combined grip limits, torque/gears and upright feedback. A retained kinematic adapter is available for regression comparison. Ragdolls and wrecks are physically simulated. The environment remains procedural; authored rider/bike meshes now replace the primitives, with connected anatomical visual bindings and the accepted physical ragdolls. There are four selectable courses and three handling presets. Police deployment is temporarily off by default; `ROADDASH_POLICE=1` enables the retained warning, pursuit/interception, search, arrest and escape subsystem. Bespoke police art and human balance remain open. Career events, purchasable upgrades, production animation/art and broad multiplayer acceptance remain open. Private online races exist; Internet/NAT, stress and hardware gates remain unfinished. Credits are saved but cannot yet be spent.

## Development roadmap — completed first, remaining work in order

**299 verified tasks complete; 353 tasks remain open.** Completed work is folded below. Open requirements retain their stable IDs and acceptance checks.

**Current Epic01 checkpoint (2026-12-04 UTC):**31/81 original requirements verified plus two separate regression corrections;50 original requirements remain. Publishedf734bb15 now has all ten Linux/Windows CI jobs successful. Publishedf734bb15/e07d178a software checks pass786 application/753 offline tests (four ignored each),235 core (one ignored),74 content/22 Python and all required formatting, strict Clippy, debug/release builds, offline compilation and audit. Its source/binary are separately fenced. Observer source3c21493c passes focused checks; final camera-ordering source5d18dc59 is undergoing full checks, with native verification pending. HILLS-VERGE-ESCAPE-01 now passes its strict current-world native reconstruction. Cow near60 passes; both distinct Cow impact cases remain failed. This closure follows actual native evidence, not software passes. Human, animal-contact, matched-performance and other unmet gates remain open. [Current evidence, exact receipts and historical limits](docs/testing/epic01-completion/REPORT.md).

[RoadDash project](https://github.com/users/ImadMashhood/projects/2) · [Current TODO and execution order](TODO.md) · [GitHub tracking index](docs/roadmap/GITHUB_TRACKING.json) — 16 phase epics plus 2 verified correction tickets

**One live checklist:** every task is now in this README, exactly once. Stable IDs retain their historical numbers; their current section determines execution order. An old `P06` ID under Part 03 does not mean work must wait for Part 06. The [historical blueprint checklist](docs/roadmap/BLUEPRINT_PARTS_01_08.md) is a frozen reference, not a second live backlog. [Progress](docs/PROGRESS.md) is generated from this README.

**Current Epic01 scope exception (2026-12-02):** the user explicitly waived real Windows hardware launch/input/audio and human gamepad playtests (“thats fine ignore that”). Those portions are excluded from this completion scope. Original IDs and unverified hardware clauses remain recorded; this waiver is not a test pass. Other software, physics, native, performance and human acceptance requirements remain in scope.

**Status:** `[x]` means implemented and verified; `[ ]` includes partial and unverified work. Moving a task does not change its status or close a gate. Carried-forward requirements retain their full original wording: some subfeatures already work, but their remaining tests, polish or acceptance keep the whole requirement open. The [execution contract](docs/roadmap/EXECUTION_V2.md) defines the new V2 acceptance criteria; the [supporting blueprint contracts](docs/roadmap/SUPPORTING_CONTRACTS.md) retain dependency proposals, environment/audio inventories, budgets and rights context. [Known issues](docs/KNOWN_ISSUES.md), [decisions](docs/DECISIONS.md) and [history](docs/CHANGELOG_DEV.md) retain evidence and limitations.

Upright rear-bike contacts now share normal momentum without a hop; closing speed of 60 km/h or more knocks the front rider down. Downed-object ride-over remains separate. Crash motion uses a bounded, energy-paid grounded roll and brief frontal leg-release motors. [Fixes, screenshots and limits](docs/testing/recovery-polish/README.md).

PR16 is merged. Soft-actor/wreck contacts, temporal facade transitions, shared material microdetail, semantic Valley props and original cloud/daylight sky are integrated on the follow-up branch. [New evidence and open art gates](docs/testing/part05-world/README.md).

High-rise/infill fallback detail, mipmapped asphalt and ready-scene LOD swaps are integrated. Unseen rear NPC crashes now use the requested five-second recovery approximation; visible/player physics remain physical. [Behavior and limits](docs/testing/world-polish/README.md).

Part 04 now applies the existing authored 3D building drafts to Valley with repeated storeys, deterministic role pools and bounded detail loading. [Native views, test results and remaining gates](docs/testing/architecture-valley/README.md).

This runtime pins **Rust 1.97.1, Bevy 0.20.1, bevy_rapier3d 0.37.0 and built-in Bevy audio**. The old-engine commit remains a historical comparison control; native parity and performance gates are open.

| Part | Work | Status |
| --- | --- | --- |
| [00](#part-00) | Completed and verified foundations | 299 verified complete |
| [01](#part-01) | Remaining handling, crash response and runtime corrections | 44 open |
| [02](#part-02) | Animation A — reference study, labeled keyframes and pose approval | 16 open |
| [03](#part-03) | Animation B — interpolation, terrain locomotion and active recovery | 32 open |
| [04](#part-04) | World A — facade study, original textures and procedural buildings | 34 open |
| [05](#part-05) | World B — props, materials and procedural dressing | 14 open |
| [06](#part-06) | World C — NPCs first, then sky/terrain/landscape art | 61 open |
| [07](#part-07) | Weapons and complete riding combat | 14 open |
| [08](#part-08) | Police, pursuit and arrest/escape loop | 11 open |
| [09](#part-09) | Vertical-slice playtest gate | 22 open |
| [10](#part-10) | Networking feasibility spike | 10 open |
| [11](#part-11) | Remaining production-art integration and acceptance | 3 open |
| [12](#part-12) | Garage, economy, progression and saves | 7 open |
| [13](#part-13) | Authoritative online races and lobbies | 12 open |
| [14](#part-14) | Content expansion and modes | 9 open |
| [15](#part-15) | Presentation, audio, UI and accessibility | 37 open |
| [16](#part-16) | QA, performance, platform, dependency and release gates | 27 open |

The remaining checklist is grouped by the next decision or deliverable:

- **Finish the ride and crash feel.** Close the outstanding steering, contact, recovery and rival behavior checks in [Part 01](#part-01).
- **Finish rider animation and gear.** Keep the original shipped model. Generated replacements were rejected and remain archived locally; resume replacement art only on a new request. Complete the remaining animation/contact and gear acceptance gates. See [Parts 02 and 03](#part-02).
- **Finish the race world.** Complete building and prop coverage, pedestrian and landscape behavior, weapons and police in [Parts 04–08](#part-04).
- **Make the slice ready to share.** Complete the vertical-slice playtest and networking spike, then the remaining production and platform gates in [Parts 09–16](#part-09).

<a id="part-00"></a>

### Part 00 — Completed and verified foundations

<details>
<summary>Completed and verified tasks</summary>

<details>
<summary>Epic 01 verified core corrections</summary>

- [x] **AI-METRO-01** Share approved Hills rival traffic flow with Metropolis. Reason: user explicitly wants the same racing AI on both modern courses; part:01; dependencies: AI-HILLS-01/02, route-relative geometry and real car colliders; acceptance: identical local horizon, physical-gap/centre/sidewalk selection and ordered search, actual car bounds, physical two-car encounters at city entry/dense city, split-aware native race/recovery and existing regressions; verification: [Metropolis race-flow evidence](docs/testing/metropolis-race-flow/REPORT.md). Verified: current c801/d49 common-policy/actual-car bounds and3250m/10000m two-car physical controls pass; both original unteleported Metro routes pass official retained finish/solid stopped run-out with zero exceptional rescues, alongside all eight current map/rig recoveries and all ten check13 commands. Long sampled rival stops and adverse recovery views remain preserved under separate AI/queue/balance gates; no all15-finish, human difficulty/combat or matched-performance claim. [Root scoped technical acceptance](docs/testing/epic01-completion/metro-flow-c801/ROOT_ACCEPTANCE.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [x] **RFU-MOUNT-02** Make impacted horses, cows and mounted cowboys fall physically. Reason: the mounted horse/cowboy currently remains upright after impact; part:01; dependencies:HILLS-05, NPC contact/knockdown and accepted rider recovery; acceptance: confirmed solid impacts create quadruped and separate cowboy ragdolls with bounded cleanup and no rider-rig change; verification: contact/lifecycle tests and both-rig native recovery. Partial: [animal follow-up](docs/testing/feedback-animals/REPORT.md); close art review remains open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: fresh main c801/d49 original mounted hit60 default/baseline pass solid contact, separate physical batches, bounded retirement/recovery/restoration and four acknowledged captures each; all eight images reviewed with visible first horse and later distinct cowboy. Actual Cow5d samples independently prove physical retirement despite false aliased broader cleanup/standing verdict. Cow whole-case failures, full16/120carry, human/full-course art and performance gates remain unclaimed. [Root scoped technical acceptance](docs/testing/epic01-completion/standing-identity-main-c801/ROOT_ACCEPTANCE.md).

- [x] **RFU-MOUNT-01** Ground mounted hooves and animate walking cattle. Reason: mounted horses sink into Hills terrain and crossing cows look stiff; part:01; dependencies:HILLS-05, resident terrain triangles and existing cow skin drivers; acceptance: four-hoof terrain/road support through patrols and visible four-beat cow leg movement without changing physical rigs; verification: path/hoof/animation tests and native close motion review. Partial: [animal follow-up](docs/testing/feedback-animals/REPORT.md); visual acceptance remains open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: current D0 four-foot support/source/error controls, all11 sampled path/reservation fixtures and native scenic8/9/10 plus crossings5/7 pass; actual32-frame/two-period cow gait review transfers through exact gait/skin/GLB and unchanged physical-spec source bridge. Crossing6 inactive-cycle and whole-six/full25 failures remain failed; no fall-skin, human/full-course art or FPS claim. [Root scoped acceptance](docs/testing/epic01-completion/desert-mounted-d0/ROOT_MOUNT01_ACCEPTANCE.md).

- [x] **V2-01-007** Compare the reference crash/control code and evaluate bounded physics changes. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: pinned caller/behavior research, bounded before/after comparisons and ADR/rejected-alternative history reviewed; current D0 required checks and exact finite paired18 retained-passive outcomes pass. This closes scoped comparison/evaluation only, not full reference parity, human feel, legal or performance gates. [Root scoped acceptance](docs/testing/epic01-completion/reference-comparison/ROOT_ACCEPTANCE.md).

- [x] **RFU-MOUNT-03** Add mounted cowboys in the later Hills desert. Reason: mounted life disappears after the western town; part:01; dependencies:HILLS-05 and reserved clear patrol envelopes; acceptance: several grounded moving desert patrols, no static or road overlap and unchanged existing crossings; verification: route/clearance census and native later-course views. Partial: [animal follow-up](docs/testing/feedback-animals/REPORT.md); full-course art review remains open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: three current D0 desert patrols each pass480 actual four-mesh support rows and two actually reviewed loaded-scene captures, with current route/reservation controls and unchanged authored crossing definitions. The six-case matrix still fails crossing6 inactivity;7 remains unrun, and full25/full-course human art are not certified. [Root scoped acceptance](docs/testing/epic01-completion/desert-mounted-d0/ROOT_ACCEPTANCE.md).

- [x] **RFU-HILLS-06** Add moving cars near 0.5 km in the imported Hills city opening. Reason: the city approach feels empty; part:01; dependencies: Hills city street sampler and existing traffic/network/reset identities; acceptance: several supported and clearly spaced ordinary cars around 0.5 km with both travel directions and unchanged collision/saves/reset; verification: exact spawn census, pavement clearance, native opening view and moving-traffic regression. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: exact1c55/1312078b native fixed-opening supplement passes600 samples/two ready captures; both original20/30s PNGs reviewed with spaced ordinary vehicles. Six typed cars move in both directions;13 civilian factory/support/reset/collision regressions and all required checks pass. Original failed player-arrival framing remains failed; no human/performance or full-course claim. [Literal technical acceptance and exact limits](docs/testing/epic01-completion/hills-opening-1c55/ACCEPTANCE.md).

- [x] **HILLS-VERGE-ESCAPE-01** Recover Hills rivals stalled outside the opening city carriageway. Reason: Diamond stopped near 831 m with a zero-speed sidewalk plan; part: 01; dependencies: AI-HILLS-CADENCE-01 and swept escape; acceptance: reachable paved escape goal under a blocked sidewalk target and a native replay of the reported stop; verification: authored-track fixture and native replay. [Evidence](docs/testing/hills-herd-verge-tuning/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: authored-track blocked-old-goal/reachable-paved controls and an actual2400-tick native reconstruction pass with933.946411m progress,1415 sustained paved ticks, reentry1113 and zero foreign overlaps/non-support contacts/gaps. Current world/roster retained; actual escape observed. This is one healthy current-world reconstruction, not an exact replay of unrecorded historical crash/contact state. Paved/final images show loaded pavement; approach image does not establish loaded-scene readiness. [Literal acceptance, exact receipts and visual limits](docs/testing/epic01-completion/HILLS-VERGE-ACCEPTANCE.md). Earlier strict failures remain unchanged.

- [x] **RFU-HILLS-03** Add mounted pedestrians who visibly cross western-town streets. Reason: five off-road mounts miss the requested street activity; part:01; dependencies: mounted kinematic contact, town frontage reservations and route timing; acceptance: several grounded deterministic crossings with solid contact and clear storefronts; verification: full-path geometry/collision checks, native crossing views and both-rig recovery. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: all three original mounted crossings have scoped1500-row active/visible current-hoof-clear native cycles (5 independently,6/7 in the failed full-world run), five actual street images reviewed, source path/support/reservation controls and two fresh both-rig solid impact/recovery passes. [Exact mixed-history acceptance and limitations](docs/testing/epic01-completion/MOUNTED-CROSSING-ACCEPTANCE.md). The full25-stage mount5 failure remains failed; cow gait, broader cleanup/art/human/performance gates remain open.

- [x] **RFU-HILLS-02** Populate the imported Hills city kilometre with more walking pedestrians and varied curb props. Reason: this city section feels empty; part:01; dependencies: city-slice translation, walkable sidewalk polygons and NPC contacts; acceptance: supported non-overlapping furnishing, active walkers/crossings, unchanged source buildings and clear access; verification: source/placement census, physical walking/crossing and native street views. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: actual206-prop factory preserves IDs/models/shapes,196 source placements/201 poses and318 buildings; five corrected additions pass full-base/static/access checks. Eleven ordinary walkers remain active/solid and move11.48–17.94m; an imported crossing completes under production control. All17 fresh city captures retain readiness; six actual street images reviewed. [Scoped acceptance and exact mixed-snapshot evidence](docs/testing/epic01-completion/hills-furnishing-correction/ACCEPTANCE.md). The full25-stage observer remains failed on mount5; separate density/full-course/human/performance gates stay open.

- [x] **RACE-TIMING-LINES-01** Use decorated timing lines and preserve solid braking run-out. Reason: intermediate gates invalidated Hills finishes and completed bikes ghosted; part: 01; dependencies: RACE-FINISH-01 and current finish awards; acceptance: each built-in point-to-point course finishes from either valid route after crossing the start, with retained time, place and solid bike braking; verification: timing, rear contact and native smoke. [Evidence](docs/testing/hills-race-polish-and-planning/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: strict native timing/run-out proof exists for all six actual course/route cases: five original3ff/d283 passes (Hills0/1, Metropolis0, Valley0, City0) plus the corrected b785/c0ff Metropolis1 pass. Timing/braking/decorations, authority and the entire content tree are byte-identical through3354; eight current timing/rear-contact/solid-braking/result guards pass. [Scoped acceptance, exact raw hashes and source audit](docs/testing/epic01-completion/timing-acceptance/README.md). This is mixed-snapshot evidence, not six fresh3354 races or identical trajectories. The original5/6 false matrix, failed Metro1 attempt and Metro0 combat-only failure remain preserved; broader current engine/recovery/combat, human and performance gates remain open separately.

- [x] **RFU-RAIL-01** Separate guardrail road-relative height from post grounding. Reason: user reports low rails and floating feet; dependencies:HILLS-01 and resident shoulder/terrain collision; acceptance: raised readable rails and every support reaches actual ground across crests, dips and cross-slopes; verification: all-post ground rays, geometry measurements and native close views. Part:01. Verified: current all-post ground/rail geometry and intended-footprint bidirectional gap sweeps plus both-side/midrun real controller return pass; fresh frozen source1f80/e504 Hills and Valley native gap surveys each complete two physical foot crossings with zero rescues, with all eight close PNGs inspected. The separate seven-case recovery plan remains4passed/1external-SIGTERM interruption/2unrun; original outcomes remain preserved. [Guardrail work](docs/testing/guardrails/REPORT.md) and [literal technical acceptance audit](docs/testing/epic01-completion/GUARDRAIL-ACCEPTANCE.md). RFU-RAIL-05 human full-course and broader hardware/performance acceptance remain open separately. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [x] **RFU-RAIL-02** Provide deliberate practical re-entry openings in long guardrail runs. Reason: riders trapped outside barriers; dependencies:RFU-RAIL-01 and existing recovery; acceptance: full-width openings traversable on foot and by intended bike footprint without exceptional rescue; verification: physical controller return, bidirectional shape sweeps and native traversal. Part:01. Verified: current all-post ground/rail geometry and intended-footprint bidirectional gap sweeps plus both-side/midrun real controller return pass; fresh frozen source1f80/e504 Hills and Valley native gap surveys each complete two physical foot crossings with zero rescues, with all eight close PNGs inspected. The separate seven-case recovery plan remains4passed/1external-SIGTERM interruption/2unrun; original outcomes remain preserved. [Guardrail work](docs/testing/guardrails/REPORT.md) and [literal technical acceptance audit](docs/testing/epic01-completion/GUARDRAIL-ACCEPTANCE.md). RFU-RAIL-05 human full-course and broader hardware/performance acceptance remain open separately. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [x] **RFU-SURF-02** Align sand classification with authored ground on Hills and Metropolis. Reason: rendered sand was Dirt and lane coordinates can differ from pavement; part: 01; dependencies: RFU-SURF-01, terrain authoring; acceptance: sand only where authored, asphalt precedence at blended edges and both branches, no texture-pixel inference; verification: surface/schema tests and native surface/road support captures. [Evidence](docs/testing/sand-speed/REPORT.md). Verified: current schema/classification tests preserve both Hills pavement branches and Metropolis street-offset asphalt without invented sand; fresh frozen source1f80/e504 native Hills/Metropolis surveys pass the complete original two-row supported road/offroad validator with all four PNGs inspected. [Literal technical acceptance audit](docs/testing/epic01-completion/SURFACE-CLASSIFICATION-ACCEPTANCE.md). RFU-SURF-01/03 player-feel acceptance, recorded steep-uphill reverse coverage and broader hardware/performance gates remain open separately; no every-branch rendered or human terrain-edge approval is claimed. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [x] **FOOT-SPAWN-01** Validate collision-clear get-up origins without moving legitimate rooftop/car-supported riders. Reason: production GettingUp uses a centre support ray without building-interior/capsule-volume validation; an invalid native setup demonstrated a fully enclosed start, but ordinary-crash incidence is unverified; part: 01; dependencies: shared recovery, world navigation and FOOT-004; acceptance: reproduce actual invalid production placement, retain safe original origins, bound any nearby stand-up search, preserve roof/car support and solid walls, and explicitly handle deep invalid states without silent wreck teleport or indefinite recovery; verification: real-world closed-envelope/near-wall/roof/car and crash/run/remount tests. Verified: actual resident closed-envelope/near-wall/roof/car production-placement controls, bounded local/prone routes, safe-origin bit preservation, contact-qualified support and airborne/stale/deep-invalid negatives pass35 focused guards. Eight fresh moving recovery cases pass both rigs across City/Valley/Hills/Metropolis with original crash/run/remount assertions, natural exit0 and stable hashes. Deep invalid states terminate explicitly without wreck teleport. [Acceptance audit](docs/testing/epic01-completion/FOOT-SPAWN-ACCEPTANCE.md) and [native matrix](docs/testing/epic01-completion/recovery-native/registered-matrix.json). Historical failures and rejected support-order experiments remain preserved.

- [x] **P01-011** **Exit gate:** independent 60 Hz ticks are measured, both platform launches are verified, and the required CI matrix passes. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: actual Fedora44/NVIDIA Vulkan launch, targeted synthetic X11→Winit→Bevy input/release and exact-owned-process stereo output; physical keyboard/hearing unclaimed, actual Windows hardware explicitly user-waived. The V4 ten-job Linux/Windows CI receipt passes; published9d has a separate Windows furnishing-test snapshot failure and its local portability fix awaits new CI; executed 30/60/120-render-FPS fixture observes120 fixed ticks over two simulation seconds. [Scoped platform acceptance and raw proof](docs/testing/epic01-completion/platform/V4.md).

- [x] **P01-018** Obtain actual Windows and Fedora/NVIDIA native launch/input/audio receipts in addition to the CI build matrix; record the measured adapter and keep unmet hardware gates open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: actual Fedora44/NVIDIA Vulkan launch, targeted synthetic X11→Winit→Bevy input/release and exact-owned-process stereo output; physical keyboard/hearing unclaimed, actual Windows hardware explicitly user-waived. The V4 ten-job Linux/Windows CI receipt passes; published9d has a separate Windows furnishing-test snapshot failure and its local portability fix awaits new CI; executed 30/60/120-render-FPS fixture observes120 fixed ticks over two simulation seconds. [Scoped platform acceptance and raw proof](docs/testing/epic01-completion/platform/V4.md).

- [x] **REG-RAGDOLL-01** Resolve the tracked wall-impact/high-speed ejection bounds regression. Reason: the engine upgrade exposed a high-speed ankle bound failure; part:01; dependencies: RFU-ENGINE-02 and accepted velocity muscles/baseline; acceptance: the existing `biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded` passes without weakening assertions or changing accepted rig behavior without user approval; verification: both-rig fixed-step/lab/native recovery and strict locked workspace checks. [Ticket #68](https://github.com/ImadMashhood/RoadDash/issues/68). Verified: unchanged enabled assertion passes in the 687-app/658-offline strict locked checks; both rigs pass fixed-step/lab and fresh Hills/Metropolis native recovery, all nine baseline lab rows remain exact, and all ten Linux/Windows CI jobs succeed at `b785f4a4`. [Acceptance and receipts](docs/testing/epic01-completion/REPORT.md#reg-ragdoll-01-verified-current-query-checkpoint).

- [x] **RFU-RIVER-02** Raise the bridge river surface to roughly halfway up the canyon. Reason: bed-level water is barely visible; part:01; dependencies: resident canyon and bridge geometry; acceptance: broad bank-intersecting water below deck with no hidden physical support plane or changed fall physics; verification: geometry/collision tests and native bridge/under-bridge views. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Verified from resident geometry/no-support-plane tests, bank overview and genuine beneath-deck health captures. The world observer overall remains partial and its under-bridge label is not used as camera proof. [Combined river review](docs/testing/epic01-completion/world/encounters-7ef-r3/river-review/REVIEW.md).


- [x] **RFU-RACE-HEALTH-01** Track bike and rider condition and handle Hills river wipeouts. Reason: repeated damage and river crashes need a terminal outcome; part: 01; dependencies: recoverable combat, crash rig and Hills river; acceptance: independent condition, restart reset, positioned splash and wasted outcome; verification: health, water contact and native review. [Implementation and evidence](docs/testing/hills-race-outcomes/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Verified on both rigs in the frozen14-case native matrix, with preserved interruptions and independently accepted continuations. [Native review and exact evidence](docs/testing/epic01-completion/NATIVE_CONTACT_HEALTH.md).

- [x] **RFU-NPC-02** Make drive-through contact with walking pedestrians dependable. Reason: rider sometimes visually passes through a walker without a hit; part:01; dependencies: NPC kinematic collider and Rapier event path; acceptance: body-sized contact, high-speed sweep coverage and one knockdown per physical hit while sidewalk near misses stay misses; verification: physical crossing/contact fixtures and native drive-through review. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Verified on both rigs in the frozen14-case native matrix, with preserved interruptions and independently accepted continuations. [Native review and exact evidence](docs/testing/epic01-completion/NATIVE_CONTACT_HEALTH.md).


- [x] **RIGHTS-006** Sessions 01-02: workspace, CI, debug metrics, clean Fedora scene. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Technical feature summary verified; human/overall exit gates remain separate. [Exact evidence](docs/testing/epic01-completion/TECHNICAL_SESSIONS.md).

- [x] **RIGHTS-008** Sessions 05-08: acceleration/brakes, two wheel rays, stable camera/turns. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Technical feature summary verified; human/overall exit gates remain separate. [Exact evidence](docs/testing/epic01-completion/TECHNICAL_SESSIONS.md).

- [x] **RIGHTS-009** Sessions 09-10: lean, surface grip, three distinct presets. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Technical feature summary verified; human/overall exit gates remain separate. [Exact evidence](docs/testing/epic01-completion/TECHNICAL_SESSIONS.md).




- [x] **HILLS-ESCAPE-RETRY-01** Return an unavailable escape to the ordinary race planner so a stalled rider can resume driving when traffic clears. This Part 01 task builds on HILLS-VERGE-ESCAPE-01 and traffic snapshots. Verify that a failed escape yields control and replay a queued racer in a native session. [Stopped semitrailer and rider log](docs/testing/hills-slope-infill/REPORT.md). [Earlier evidence](docs/testing/hills-contact-and-scenery/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). Verified: physical rear-truck red/green and same-binary complementary native matrix cover ordinary hold when all three routes are unavailable, later resumption and contact-free flow. The original open-rear receipt retains raw passed=false solely for missing negative coverage; the additive sealed case strictly passes all six coverage snapshots. [Matrix](docs/testing/epic01-completion/ai/sealed3ff-targeted-native/matrix.json). Synthetic initial placement is not an exact missing historical snapshot.


- [x] **P01-009** Extend CI to a validated Windows build plus content/license audits and workspace-wide checks; verify the dependency migration separately. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md). CI extension verified on actual source9c/a86 Windows and Linux builds: full linking, content/world/license audits and workspace-wide checks execute correctly. The enabled #68 failure and subsequent trap regression keep overall CI/Part01 acceptance open; P01-011 and migration acceptance remain separate. [CI receipt](docs/testing/epic01-completion/ci-source9c-final.json).


- [x] **RFU-RENDER-01** Keep following rivals visible near the chase camera. Reason: close trailing riders sometimes disappear behind the player; part:01; dependencies: RIDE-01 and camera presentation; acceptance: riders more than 1.4 m from the camera remain rendered while direct camera overlap can still be hidden, with collision/combat unchanged; verification: camera-distance regression, native rear-grid and moving-follower review, measured render budget. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **P01-010** Validate a native Fedora/NVIDIA launch, Windows launch, and 100 pause/reset cycles without state corruption. Current accepted scope: Fedora/NVIDIA launch and100-cycle state safety verified; Windows hardware launch explicitly waived by the user on2026-12-02 and remains unverified. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).


- [x] **RFU-ENGINE-01** Pin a compatible Bevy 0.20.1, bevy_rapier3d 0.37.0 and Rust 1.97.1 toolchain. Reason: user requests the 0.20 upgrade and current 0.17.3 APIs cannot use its rendering improvements; part: 01; dependencies: ADR149 and an isolated old-engine control; acceptance: exact dependency/lockfile/feature/CI pins, native audio backend accounted for, and Linux/Windows compilation gates; verification: locked feature matrix, strict workspace checks, native launch and CI. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).


- [x] **P06-006** Add independent stamina, bike durability, balance/wobble, police-hit and bad-landing crash thresholds, and one authoritative `CrashStarted` event. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).


- [x] **REG-STATIC-01** Resolved the tracked Metropolis standalone static-chunk contact parity regression. Reason: static chunk construction changed contact trajectories; part:01; dependencies: RFU-ENGINE-02 and resident collision; acceptance: the existing `world_gen::metropolis::geometry::tests::standalone_static_chunks_keep_contact_ccd_and_support_trajectories` passes without weakening CCD/support checks or removing resident hazards; verification: contact trajectory regressions and native Metropolis recovery/survey. [Ticket #83](https://github.com/ImadMashhood/RoadDash/issues/83). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).


- [x] **AI-ENGAGE-01** Retain moving melee opponents and predict timed strike contact. Reason: fighters drop a target when overtaking and swing without allowing for windup; part: 01; dependencies: RFU-COMBAT-02, shared strike clock and traffic safety; acceptance: acquire reachable neighboring-lane opponents, finish lateral/speed alignment before a short moving exchange, safely hand off stale passing intent once, bounded catch-up using real drive, timed return to racing, downed/stopped-target rejection, authored contact-time admission and an actual20m physical catch-up ending in an AI-generated confirmed hit; verification: domain, physical pair/queue/contact tests and native sampled attack counters in [pace/combat report](docs/testing/rival-pace-combat/REPORT.md). The final-source physical fixtures include a real20m catch-up, confirmed authored contact and safe handoff; two-minute native Hills/Metropolis runs also record positive attack and confirmed-incident counters with no runtime errors or rescues. The earlier zero-contact runs remain historical evidence. Full-course fight balance and human review remain RFU-COMBAT-02/AI-11. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).


- [x] **ARCH-001** Isolate `client`, pure `sim`, `physics`, authoritative `server`, typed `content`, and developer `tools` responsibilities; clients never adjudicate hits/results from reported transforms. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **ARCH-002** Define stable bike/rider/weapon/track IDs, cosmetic-versus-physics IDs, schema versions, validators, and migration-safe saves/protocols. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **ARCH-003** Define `AttackIntent`, `AttackResolved`, `CrashStarted`, `RecoveryCompleted`, racer-level `RaceFinished`, and `PoliceBusted` contracts with IDs/ticks and single-result semantics. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **ARCH-007** Tick/control simulation at 60 Hz, AI perception at 5-15 Hz, interpolate independently, and use explicit adapter-observed components/events rather than renderer or animation authority. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **P01-003** Split the single-crate prototype into client/server/core/vehicle/combat/race/AI/content/network/tools responsibilities, with a plugin per subsystem and conventional commit rules. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **P01-004** Keep pure simulation independent of UI/rendering; isolate the physics adapter, presentation, typed content, dev tools, and later server authority. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **P01-006** Add action mapping/input contexts, stable content IDs, schema versions, and the intent -> simulation -> authoritative event -> presentation contract. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

- [x] **P01-007** Add `devtools`, `debug_physics`, `offline`, and `netplay` feature boundaries and reproducible quality modes. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198). Verified: [current integration evidence](docs/testing/epic01-completion/REPORT.md).

</details>


<details>
<summary>Rider selection and verified menu artwork</summary>

- [x] **RIDER-STOCK-01** Restore the original shipped rider after rejected generated-model trials. Reason: the user selected the original model; part:02; dependencies: ART-03 and accepted physical rigs; acceptance: standard rider selected for normal play, no generated-preview override, existing colors/animation and stock contacts retained; verification: native Hills restoration capture, model differential physics/recovery tests and disabled preview loader. [Evidence](docs/testing/rider-trials/README.md).

- [x] **UI-MENU-MOTION-01** Display the polished menu artwork, matching Hills key art and outcome art. Reason: user wants the archived polished artwork and foliage motion; part: 15; dependencies: UI-02, UI-04 and display motion settings; acceptance: readable menus, localized wind with static fallback, correct Hills/outcome art and intact navigation; verification: native menu walkthrough, motion inspection and outcome-selection regression. [Evidence](docs/testing/polished-menu-art/REPORT.md).

- [x] **ART-LOCAL-PREVIEW-01** Review a locally supplied replacement rider using the native skin and a fitted helmet crash hitbox. Reason: inspect the model and contact shape on the bike; part:02; dependencies: ART-03 and a locally baked standing/seated mesh; acceptance: opt-in native visuals, measured helmet hull and Hills crash/recovery/remount; verification: locked build and native smoke fixture. [Preview and evidence](docs/RIDER_PREVIEW.md).

</details>

<details>
<summary>Recent verification audit — 21 completed tasks</summary>

- [x] **HILLS-ROAD-DEPTH-01** Close visible gaps below the Hills asphalt and dirt shoulders. This Part 06 task builds on HILLS-BRIDGE-FLOOR-01 and the resident terrain mesh. Verify buried render walls, stable overlap ordering, and unchanged top geometry and collision in the dunes and on both routes. [Evidence](docs/testing/hills-road-thickness/REPORT.md).

- [x] **RIDER-LANDING-01** Wipe out a mounted rider who lands on another mounted rider. This Part 01 task builds on existing rear contacts and recovery. An actual descending contact must eject the upper rider while preserving ordinary side impacts. Verified through contact rules and a physical rig test. [Evidence](docs/testing/hills-contact-and-scenery/REPORT.md).

- [x] **COMBAT-KICK-PUSH-01** Increase the sideways push of a landed kick by one quarter so the rider moves farther. This Part 07 task builds on authored melee and swept limb contacts. Combat tests verify the 25% higher velocity and the original hit range. [Evidence](docs/testing/hills-contact-and-scenery/REPORT.md).

- [x] **HILLS-SAND-PACE-01** Raise usable Hills sand speed. Reason: sand slows riders more than requested; part: 06; dependencies: HILLS-SURFACE-POLISH-01 and shared surface policy; acceptance: higher terminal sand speed and retained sand coast, traction penalty, entry and reverse behavior in both adapters; verification: shared surface and real adapter tests. [Evidence](docs/testing/hills-herd-verge-tuning/REPORT.md).

- [x] **AI-HILLS-CADENCE-01** Reduce expensive Hills passing searches while preserving physical passing. Reason: repeated scans consume fixed-tick time and stopped riders form queues; part: 01; dependencies: AI-SHARED-SCAN-01 and RACE-RIDEOVER-01; acceptance: safe two-rival pass, fixed-rate hazard response and reproducible 60/20/10 Hz native measurements; verification: physical regressions and native paired survey. [Evidence](docs/testing/hills-race-polish-and-planning/REPORT.md).

- [x] **HILLS-HERD-02** Place two slower, drivable, staggered 4×5 cattle crossings. Reason: the previous formation was too small and regular; part: 06; dependencies: HILLS-POLISH-02 and solid herd contacts; acceptance: two groups of 20, safe individual gaps, ground support, whole-road traversal; verification: Hills wildlife and both collision adapters. [Evidence](docs/testing/hills-race-polish-and-planning/REPORT.md).

- [x] **HILLS-HERD-01** Keep two solid, staggered, slower Hills cattle crossings. Reason: herds cross too quickly in a grid; part: 06; dependencies: HILLS-03 and contact policy; acceptance: staggered groups occupy their road crossing and topple speeding riders on impact; verification: placement, grounded crossing and mounted contact tests. [Initial implementation](docs/testing/race-performance-hard-world/REPORT.md). [Verification](docs/testing/hills-race-polish-and-planning/REPORT.md).

- [x] **RACE-FINISH-01** Move each built-in point-to-point finish one kilometre earlier. Reason: shorten the races while retaining the physical roads; part: 01; dependencies: existing race intervals and ordered gates; acceptance: earlier finish on each course, retained split and shortcut checks; verification: route traversal tests and native smoke in the [race polish report](docs/testing/race-polish-followup/REPORT.md).

- [x] **RACE-RIDEOVER-01** Pass through soft targets with a hop and no contact speed loss, and pass a slow rider when a lane is clear. Reason: riders lose speed on soft impacts and rivals queue behind the player; part: 01; dependencies: existing crash, contact classification and passing planner; acceptance: preserve horizontal entry velocity, move targets, keep solid hazards, and pass the braking player when a safe line exists; verification: physical contact and passing regressions in the [race polish report](docs/testing/race-polish-followup/REPORT.md).

- [x] **HILLS-BEND-01** Curve the western main street and smooth low-speed AI lean. Reason: the merged western street was straight and slow rivals snapped into hard bank; part:06; dependencies: HILLS-01 and rival steering; acceptance: shared left-right road bend, flat town interior, bounded slow bank and gradual reversal in both adapters; verification: route and bank tests, native Hills revision survey and recovery smoke. [Evidence](docs/testing/western-bends/REPORT.md).

- [x] **GEAR-03** Rename the City roster and exchange offline grid slots on base suit selection. Reason: the player should be able to equip each named rider without duplicating their starting position or palette; part:12; dependencies: GEAR-02 and authored grid slots; acceptance: short race names, preserved palettes and slots, one-for-one exchange on start and retry, Classic palette matching and independent custom helmet finishes; verification: roster permutation, offline retry and gear material tests. [Evidence](docs/testing/rider-gear/REPORT.md#named-roster-and-offline-grid-swaps).

- [x] **GEAR-02** Expose the original Windows City roster’s fifteen named suit colorways and compare the three helmet models. Reason: user requests the original color variations and isolated helmet renders; part:12; dependencies: GEAR-01 and reference-informed rider palettes; acceptance: all fifteen colors on the existing suit, Classic helmet coordinated with the selected colorway, black Apex and white Rally, saved IDs supported and helmet-only renders; verification: gear selection regression and native preview. [Evidence](docs/testing/rider-gear/REPORT.md#original-roster-colors). [Full two-color suit sheet and faceted helmets](docs/testing/rider-gear/REPORT.md#two-color-leather-and-faceted-helmets).

- [x] **GEAR-01** Add independently selectable player suit finishes and helmet meshes. Reason: establish the first equippable cosmetics for career mode; part:12; dependencies: authored rider UV atlas and preferences; acceptance: two new textures on the existing suit, two new helmet models, live local selection and saved defaults, with render-only gear through recovery; verification: settings and skin-swap tests and native recovery captures. [Evidence](docs/testing/rider-gear/REPORT.md).

- [x] **UI-FLYOVER-01** Show the live looping 3D flyover behind the entry menus. Reason: the entry screen shows an opaque background; part:15; dependencies: UI-CITY-TOUR-01 and existing course/camera lifecycle; acceptance: visible map and camera movement, seamless repeat, static-menu setting honored and race camera restored on entry; verification: camera loop fixture and native frontend walkthrough. [Evidence](docs/testing/course-presentation-polish/REPORT.md).

- [x] **UI-COURSE-01** Select Metropolis and Hills from the native menu. Reason: user needs level access without command-line flags; part:15; dependencies:UI-02 and HILLS-01; acceptance: six offline map slots with Metropolis and Hills selectable and four blank reserved slots, preserved legacy maps, keyboard/controller/mouse navigation, selected course launches/retries correctly and preserves profiles/settings, online map changes not overridden by inherited CLI flags; verification: frontend/state/launch tests and native selection-to-race walkthrough. [Six-slot walkthrough](docs/testing/demo-combat-effects-audio/REPORT.md#six-slot-map-picker).

- [x] **DEMO-FIGHT-01** End AI exchanges on completion, a 40 km/h speed loss, the 40 km/h speed floor, or loss of safe contact. Reason: fighters should resume the race when a duel breaks down; part:01; dependencies: AI-ENGAGE-01; acceptance: captured entry speed, cooldown and natural in-race exchanges; verification: fixed rules and physical race fixtures. [Implementation and verification](docs/testing/demo-combat-effects-audio/REPORT.md). [Verified evidence](docs/testing/demo-combat-effects-audio/REPORT.md).

- [x] **HILLS-11** Add a visible river beneath the Hills suspension bridge. Reason: user requests a river in the canyon; part:06; dependencies:HILLS-08 and resident canyon terrain; acceptance: continuous original water surface seated in the canyon with readable banks and bounded presentation, no invisible bridge support or changes to accepted rider physics; verification: terrain/water bounds tests and native bridge/bank views. [Verified evidence](docs/testing/hills-delivery/REPORT.md).

- [x] **SKY-SUN-01** Make the visible sun distinct and coherent with separate volumetric clouds. Reason: user cannot see a real sun and rejects flat skybox-like clouds; part:06; dependencies:SKY-01 and HILLS-10; acceptance: clearly readable solar disc aligned with the directional light, spatial cloud depth separate from the display sky with bounded cost, consistent fog/exposure and other-map behavior; verification: sun-direction/cloud-volume tests and native sun/cloud views. [Verified evidence](docs/testing/hills-delivery/REPORT.md).

- [x] **DEMO-STRIKE-01** Register limb contact with the moving bike or rider throughout the active strike animation. Reason: the single strike instant misses late touches; part:07; dependencies: authored motion and authoritative simulation; acceptance: moving bike/body tests, one hit, obstruction and host ownership; verification: fixed-rate and native playtests. [Implementation and verification](docs/testing/demo-combat-effects-audio/REPORT.md). [Verified evidence](docs/testing/demo-combat-effects-audio/REPORT.md).

- [x] **DEMO-SETTINGS-01** Extend the functional settings menu for the demo. Reason: comparison with shipped racing and multiplayer games identifies missing player controls; part:15; dependencies: SETTINGS-01 and existing audio/display/HUD/menu adapters; acceptance: saved engine/wind/effects levels, window size/shadows, speed units, optional minimap/standings and reduced menu motion; verification: legacy settings, live keyboard/save/reload and native viewport walkthrough. [Comparison and evidence](docs/testing/demo-settings-voice/REPORT.md). [Verified evidence](docs/testing/demo-settings-voice/REPORT.md).

- [x] **SHADOW-RANGE-01** Extend readable city shadow coverage. Reason: user requests shadows farther through the city; part:15; dependencies:P15-004 and existing facade lifecycle; acceptance: broader bounded cascade coverage with preserved close contacts, no collision or facade-LOD regression, measured cost and a baseline comparison; verification: cascade policy tests, native city near/far views and matched timing. [Verified evidence](docs/testing/hills-delivery/PERFORMANCE.md).

</details>

<details>
<summary>Integrated foundations and follow-ups — 50 completed tasks</summary>

- [x] **AI-HILLS-02** Use physical city gaps around paired oncoming cars. Reason: rivals brake instead of weaving through a usable middle or clear sidewalk; original part:01; verified in Part00; dependencies: AI-HILLS-01, physical forecasts and static sweeps; acceptance: early reachable middle/sidewalk choices with actual bike clearance, blocked/tight/late routes still brake, real two-car physical encounter and regressions pass; verification: [gap and startup report](docs/testing/hills-weaving-startup/REPORT.md). Human full-course risk/fairness remains AI-11.

- [x] **AI-HILLS-01** Correct overly conservative Hills opening traffic flow. Reason: user can reach fourth during the start with little driving effort; part:01; dependencies: AI-PACE-01, AI-LAUNCH-01 and real predictive traffic/static clearance; acceptance: same-direction local planning admits safe incremental acceleration and walking-speed departure from a close follower comfort envelope, oncoming/crossing and near hazards stay protected, full physical regressions and matched native Hills opening evidence pass; verification: [Hills investigation and receipts](docs/testing/hills-opening-ai/REPORT.md). Literal hold-W control hits the first wall; human fourth-place/challenge acceptance remains RFU-RACE-03 and AI-11.

- [x] **AI-PACE-01** Restore sustained competitive rival drive. Reason: the 155 km/h clamp and partial throttle make the field too slow; part: 01; dependencies: RFU-RACE-03/04, shared bike adapter and traffic planner; acceptance: original-reference speed-control study, full drive below goal, shared unboosted class ceiling with profile variation, unchanged player/police and safety gates, competitive physical straightaway at 30/60/120 Hz plus native two-map comparison; verification: [pace/combat investigation and receipts](docs/testing/rival-pace-combat/REPORT.md). Human race difficulty remains RFU-RACE-03 and AI-11.
- [x] **AI-LAUNCH-01** Keep a clear accelerating grid in its initial lanes. Reason: forecasting terminal velocity at rest triggers premature passing and slow sideways motion; part: 01; dependencies: AI-PACE-01 and predictive traffic/static sweeps; acceptance: first-five-second planning uses a bounded current-speed forecast while preserving full engine drive, spaced14-rider physical grid accelerates without unnecessary steering, real stationary blockers still trigger avoidance; verification: pure forecast/blocker test, dynamic grid drift/speed fixture and both-map native opening traces in [pace/combat report](docs/testing/rival-pace-combat/REPORT.md).
- [x] **POLICE-PAUSE-01** Temporarily remove the resident officer from ordinary races. Reason: user observes a stopping field and requests isolating police; part: 01; dependencies: existing police setup/lifecycle; acceptance: default deployment off, no resident officer/collider/patrol HUD on fresh race or retry, preserved opt-in subsystem and police smoke; verification: setup/retry test, both-map native rider census and opt-in police smoke in [pace/combat report](docs/testing/rival-pace-combat/REPORT.md). This is isolation, not proof that police caused every queue.

- [x] **RFU-RESEARCH-01** Investigate original Road Rash rival AI without changing RoadDash behavior from reference code. Reason: user asks whether original rivals rubber-band and how they overtake; part:00; dependencies: public manual and source identification; acceptance: distinguish 1991 Genesis from the inspected 1996 Windows port, explain evidence and uncertainty about catch-up, and import no reference code/media; verification: [dated source inspection and direct links](docs/research/road-rash-ai-1996.md). Verified: the 1996 port has gap-dependent desired-speed assistance, while the 1991 Genesis algorithm remains unconfirmed.

- [x] **RFU-MOVE-03** Reverse steering turns heading left for D and right for A. Reason: issue #28 reports wrong reverse heading; part: 01; dependencies: REVERSE-01/P03-019; acceptance: both Dynamic and Assisted paths, symmetric inputs, continuous zero crossing and unchanged forward handling; verification: integrated vehicle tests and native reverse/forward review. [Evidence](docs/testing/issue-28-movement/README.md).
- [x] **RFU-MOVE-04** Keep run cadence matched to measured movement. Reason: issue #28 forbids silent recovery-speed tuning; part: 03; dependencies: RFU-MOVE-01; acceptance: measured-distance phase, continuous speed changes, unchanged 6m/s controller and physical recovery; verification: gait trajectories, models differential checks and paired lab/native recovery. [Evidence](docs/testing/issue-28-movement/README.md).


- [x] **CITY-ACTIVITY-02** Increase urban main traffic by50%, double urban pedestrians and add occasional sidewalk-to-sidewalk crossings. Reason: explicit user city-activity request; part: 06; dependencies: approved Metropolis baker, NPC patrols and host authority; acceptance:144 main traffic vehicles and384 city pedestrians, rural counts unchanged, paced grounded crossings and preserved collision; verification: authoring/runtime tests, generated census and native Metropolis survey. Verified:144main cars/384urban pedestrians,10clear crossing routes, two completed native crossings, rural/structural preservation and full integrated checks. [Evidence](docs/testing/city-activity-02/README.md). Performance remains a separate open gate.

- [x] **RACE-TRIM-01** Move Metropolis start forward and finish backward by approximately 500m each, preserving the full map and removing visible race gates. Reason: user wants a tighter race without rebuilding the world; originating part: 01; dependencies: METRO-01, RACE-SETUP-01; acceptance: shifted starting grid and finish, correct race-relative HUD/results/retry/AI, no gate structures or gate HUD, both branches and physical world preserved; verification: start/finish/progress/retry/branch tests and native race/recovery captures. Verified:481-test workspace suite, interval/branch/false-win/retry tests and both-route release recovery/results captures; [integrated evidence](docs/testing/next-pass/README.md). Full-race user balance/performance remain separate gates.

- [x] **SETTINGS-01** Integrate grouped Camera, Controls, Audio and Display settings. Reason: replace the flat editor with usable persisted settings; originating part: 15; dependencies: UI-POLISH-01 and existing input/preferences; acceptance: four categories, live master volume/mute/window controls, safe legacy loading, rebinding, save failure handling and session-only close, pause/input preservation; verification: [automated checks and native keyboard/save/reload walkthrough](docs/testing/settings-menu/README.md). Independent audio buses, quality presets and human/controller/display acceptance remain open under UI-02/P15-006/P15-007/AUDIO-013.

- [x] **UI-POLISH-01** Replace the rejected literal-retro entry UI with modern art-led presentation. Reason: user rejected hard red/shadowed headings,black strips,letterboxing and yellow rails as dated; originating part: 15; dependencies: UI-RETRY-01 and existing approved art/font intake; acceptance: full-window proportional image cover/height-aware type,right-side main choices/inset secondary actions,native soft gradients/quiet focus,preserved4×4/dossiers and navigation/retry/physics; verification: [408tests,strict checks and native22-stage/all16portrait/five-viewport review](docs/testing/modern-ui-polish/README.md). UI-FORMAT-01 is retained as superseded history; human styling/crop approval and broad UI-02/UI-05/HUD/settings/hardware/performance gates stay open.

- [x] **UI-FORMAT-01** Apply original-table proportions to the native entry frontend. Historical verified pass; the user rejected its dated styling and ADR103/UI-POLISH-01 supersedes its presentation. Reason: wide cards and an inset action strip did not match the original UI formatting; originating part: 15; dependencies: UI-01/UI-RETRY-01 and existing approved entry/portrait art; acceptance: all-entry4:3 stage, source RR09/RR0F bottom-cell proportions, compact live copy/focus and licensed geometric typography, preserved16-card picker/dossiers/actions/retry and no retail media/font import; verification: [408 tests, native22-stage/all16portrait/five-viewport review and font intake](docs/testing/original-ui-format/README.md). User art/font/crop approval and full HUD/pause/settings/dynamic-screen parity remain UI-02/UI-05 gates.

- [x] **UI-RETRY-01** Preserve captured R retry from Finished/Busted through the real frontend. Reason: native police integration exposed the results menu clearing restart before game authority could consume it; originating part: 15 (police integration08); dependencies: UI-02/P08-006 and buffered input; acceptance: one edge dispatches normal Ride/Starting with readiness guards, no repeated held-key/garage/settings launch, cleared arrest with retained roster/profile/no payout; verification: two actual-frontend input/context regressions, [407-test suite and final native police arrest/R retry](docs/testing/combat-police-downtown/README.md). Broader UI art/controller/viewport and police fairness gates remain open.

- [x] **DOWNTOWN-01** Populate the complete urban race corridor with trees, parked side-street cars and physically supported walking pedestrians. Reason: no avenue trees, sparse parking coverage and unchecked walker patrols left downtown empty; originating part: 05 (NPC support06); dependencies: STREET-LIFE-01/SIDEWALK-01/DESTRUCTION-01; acceptance: deterministic bounded district allocation, retained main4/3/4 race lanes/all building footprints, original-road curb bays with1.5m clear outer walks, whole capsule/furniture-clear authored patrols and native movement/residency evidence; verification: [coverage, authoring tests and native survey](docs/testing/downtown-street-life/README.md), [combined407-test/native pass](docs/testing/combat-police-downtown/README.md). Final density/art, crowd animation and user-hardware performance remain open.

- [x] **AI-12** Predict car approaches, swept crossing conflicts and occupied passes before braking or steering. Reason: rivals repeatedly drive into vehicles; part: 01; dependencies: AI-09/AI-10 and shared traffic/vehicle adapters; acceptance: actual car motion and map-correct outbound bounds, speed-aware yielding/following/passing and hazard-only rider occupancy, unchanged player/crash/contact/role rules; verification: deterministic pure and real dynamic stop/follow/crossing/field scenarios plus integrated native/recovery regressions in [AI repair evidence](docs/testing/ai-traffic-repair/README.md). Broad race balance/human review remains AI-11.

- [x] **ROAD-WALK-01** Make the approved four/three/four roads legible and restore physical road/sidewalk access on foot. Reason: city entry appears two-lane and grounded walkers stick at support edges; part: 04 (recovery support 01); dependencies: RACE-SETUP-01/METRO-01 and shared foot recovery; acceptance: continuous divider/edge paint, regular lane dashes with real pavement support, historical four-lane entry proof (superseded by ADR123’s verified4→2entry alignment), grounded adhesion fix with original capsule/step/rig/collisions retained, actual two-way terrain/sidewalk crossings and solid-wall rejection; verification: authoring audit, real-source Rapier crossing fixtures and both-route native walk/remount evidence in [road/walkability evidence](docs/testing/roads-walkability/README.md). Full map art/hardware gates remain open.

- [x] **WEAPON-MODELS-01** Author original chain, whip, pizza rolling pin and baseball bat models for the existing hand sockets. Reason: user requests actual 3D assets for the new weapon concepts; part: 07; dependencies: P05-003/ANIM-15; acceptance: four editable sources, twelve meter-scale GLBs across three bounded LODs, validated source/binary geometry and grip frames, native viewer/equipped proof and safe optional held/pickup skin lifecycle with working club/physics retained; verification: [model catalog, native renders, hashes and regression evidence](docs/testing/new-weapon-models/README.md). Flexible chain/whip mechanics, distinct family attacks, character loadouts, automatic runtime LOD and final art/performance approval remain V2-07 gates.

- [x] **ANIM-15** Integrate visual glove grip/fist profiles and typed hand sockets. Reason: rigid open fingers ignored punch/grip contexts; originating part: 02; dependencies: ANIM-14, existing model/contact rig; acceptance: independent side-specific shapes, interpolated weights, relaxed fallback, shared bounded glove-only GPU targets, validated grip/weapon frames and unchanged physical rig; verification: socket/mesh/shape/blend/content tests, physics differential checks and [native review](docs/testing/hand-contacts/README.md). This completes technical integration only; final art and authoring round-trip stay open under ANIM-02/16.

- [x] **RECOVERY-01** Remount at the live wreck pickup position and support height. Reason: the riding chassis snapped away after pickup; originating part: 01; dependencies: existing recovery/physics adapters; acceptance: live wreck coordinates, backend current/next pose, velocity/state/history synchronized without stale crash restoration; verification: displaced/elevated-wreck tests in both adapters, repeated dynamic ticks and two native zero-error remounts in [receipt](docs/testing/remount-reverse/README.md). Full obstruction/art acceptance remains P06-009.
- [x] **REVERSE-01** Back out with the existing brake input after stopping. Reason: a solid obstacle could trap a mounted player; originating part: 01; dependencies: existing drive intent/tire force; acceptance: forward braking before bounded parking reverse, no throttle/reverse conflict, throttle returns forward, solid-wall backout and both adapters retain recovery/checkpoints; verification: 30/60/120 Hz domain tests, dynamic wall and assisted integration, native reverse in [receipt](docs/testing/remount-reverse/README.md).
- [x] **ANIM-14** Reconcile context-first draft sequences with shipped runtime clips. Reason: next animation work needs an explicit source-to-runtime gap inventory; originating part: 02; dependencies: ANIM-05/08 and existing catalogs; acceptance: hash-bound sequence/pose/contact/entry/exit/interrupt mapping, unmatched keys and absent clips explicit, no invented native timing or pose approval; verification: reproducible [coverage report](docs/animation/RUNTIME_COVERAGE.md), --check and six context tests; [next review](docs/animation/NEXT_REVIEW.md). V2-02 and ANIM-02/03/04/06 approval gates remain open.

- [x] **PERF-09** Enable supported multicore physics with a serial fallback and measured comparisons. Reason: user requests parallel physics after logged simulation slowdown; part: 11; dependencies: PERF-07 and pinned Rapier feature/license review; acceptance: default parallel_physics forwards native island parallelism, logs identify compiled backend, unchanged physical tuning passes regressions, exact serial/parallel lab/native comparisons are recorded and new transitives audited; verification: [feature graphs,307 physical tests, paired crash labs and native logs](docs/testing/parallel-physics/README.md). This does not close PERF-08's full-race frame budget.

- [x] **RACE-SETUP-01** Align default rider color schemes, disable player nitrous and widen the starting route/grid. Reason: user requests original-style colors, no player boost, more starting clearance and four/three/four lanes; originating part: 01 (world support04/05); dependencies: REPAIR-01, STREET-LIFE-01 and shared authored rider materials; acceptance: reference-informed fifteen-slot swatches and readable neutral leather, boost disabled in both adapters,20m station gaps/player last, supported extended grid, four3m lanes before/after the fork and three on each branch with matched pavement/traffic/paint, preserved paths/buildings/rigs; verification: [364tests, clearance audit, native road views and recovery](docs/testing/race-setup/README.md). Technical integration verified; full race balance and color/art/performance approval remain open.

- [x] **REPAIR-01** Correct seated knee stance, fence ends, opening road/traffic, skyline transition and low-speed car wipeouts. Reason: user reports inward knees, missing posts, start pileups, abrupt city and touch-triggered ejection; part: 01 (world support04/05); dependencies: mounted IK, approved Metropolis compiler and contact policy; acceptance: outward seated bend with held pegs and unchanged unheld anatomy, both fence ends, matching10m farm pavement/handling with shoulders,64 delayed-start cars, gradual city-edge heights preserving paths/footprints, gentle solid contacts without ejection and preserved high-speed crash/recovery; verification: anatomy/contact regressions, authoring/clearance audits and native both-route/survey views in [evidence](docs/testing/startup-world-diagnostics/README.md). Full art/balance remains open.

- [x] **PERF-07** Capture local bounded frame and scene diagnostics. Reason: low FPS is unexplained by aggregate CPU/GPU utilization; part: 01; dependencies: existing fixed diagnostics and Bevy render app; acceptance: nonblocking1Hz rotated JSONL with wall/main/gameplay/physics/render extraction/render CPU-wait, visibility/assets/bodies and Linux memory/paging, printed path, disable/directory controls and a summary tool, without false GPU attribution; verification: bounded producer/source tests, native real-file parse/timing samples and build/regression receipts in [evidence](docs/testing/startup-world-diagnostics/README.md).

- [x] **AI-10** Split rivals evenly into racers and killers with exact-attacker retaliation. Reason: user requests passive overtaking racers and aggressive hunters instead of shared personality hostility; part: 01; dependencies: roster pursuit, direct combat and existing steering; acceptance: seven/seven roles, racers pass without initiating fights and only retaliate against actual attackers, killers actively pursue and fight, auto-kick respects permissions, restart clears memory, existing handling/crash/recovery retained; verification: [domain identity/role/passing tests, integrated hit/innocent-bystander regression and both native routes](docs/testing/racer-killer-ai/README.md). Historically verified; ADR159 supersedes permanent roles with RFU-AI-10/11. Human balance remains AI-11.

- [x] **DESTRUCTION-01** Make every placed Metropolis sidewalk prop persistently destructible. Reason: impacts should leave the race visibly damaged; part: 05; dependencies: STREET-LIFE-01 and original prop/physics/navigation systems; acceptance: all995 props/13 types accumulate collision or direct melee damage, original models topple/crumple with solid matching geometry, bounded active debris persists until restart, poses/colliders/health/navigation reset, cars remain intact and rider/ragdoll gameplay passes regressions; verification: [real-model collision/reset views, headless contact/melee/budget/settling/navigation tests and native recovery](docs/testing/prop-destruction/README.md). Scope excludes cars, buildings, roads and legacy-map retrofit; coarse damage is not finished fracture art.

- [x] **STREET-LIFE-01** Populate main streets with lane-aware traffic, parking/furniture and distinct roof heights. Reason: sparse main-road activity, uniform lane count and block-level heights miss the requested living city; part: 05 (road/height integration04); dependencies: METRO-01, SIDEWALK-01, AUTHORED-01 and existing traffic/prop assets; acceptance: actual96-car American main-street flow, data-driven2/3/4-lane sections with100m tapers and following/yielding, racer-centred170/220m collision interest, full vehicle-pavement clearance, more checked furniture/parking, pronounced per-building height variety and intact footprints/race/sidewalks/accepted physics; verification: [domain/schema/authoring tests,3,480-point pavement audit, native flow/height census, views and recovery](docs/testing/metropolis-street-life/README.md). Verified:288 Rust tests, five authoring fixtures,3,480 chassis-clearance samples, native lane/fleet/height census and both release recovery branches; full-course art/platform/performance acceptance remains open.

- [x] **AUTHORED-01** Use the earlier detailed3D facade kit on source-mapped Metropolis polygon faces. Reason: flat source-derived atlas walls omitted the authored storefront/window/crown meshes; part: 04; dependencies: METRO-01, KIT-01 and SIDEWALK-01; acceptance: actual original GLB primitives on nearby faces, repeated ground/upper/crown bays, unique signs not repeated by floor, fully prepared resident sources, smooth bounded additive detail with retained physical envelopes and recovery; verification: [source/atlas audit, edge/height/sign tests, native draw-handle/cap census and visual/recovery views](docs/testing/metropolis-authored/README.md). Verified:283 Rust tests, original kit/atlas audits, native original-mesh/cap census and both-branch recovery/restart; full art/palette/performance acceptance remains open.

- [x] **SIDEWALK-01** Widen Metropolis sidewalks and populate curb bands with reusable street furniture. Reason: user requests more sidewalk space and a populated streetscape; part: 05; dependencies: METRO-01 and existing original prop catalog; acceptance: typical3.4m walks, unchanged building IDs/routes/farms, physical furniture on pavement,2m building-side walk,20m priority-junction setbacks, original slab paving, preserved recovery and bounded static placement; verification: [authoring geometry fixtures, preservation manifest, schema tests and native captures](docs/testing/metropolis-sidewalks/README.md). Verified:281 Rust tests, two authoring fixtures, identical rebake, preservation checks and native survey/recovery/restart on both branches; production performance and subjective art approval stay open.

- [x] **METRO-01** Integrate the approved metropolis as a separately selectable playable course. Reason: user approved construction of the race-first layout; part: 04; dependencies: LAYOUT-03/04/05 approved source, existing facade/prop art and fixed gameplay; acceptance: exact source building IDs/heights, full solid envelopes, both routes with ordered gates and branch-aware AI/camera/recovery/HUD, native restart/crash/remount/results and unchanged legacy content; verification: [bake identity, tests, native receipts and screenshots](docs/testing/metropolis/README.md). Verified on both native branch recovery fixtures, fifteen-rider grid restart and automated gate/schema/navigation regressions. Broader art/performance and production playtest gates remain separate.

- [x] **WORLDPLAN-01** Export measured street/property/current-height plans before city rearrangement. Reason: the city needs an explicit layout; part: 04; dependencies: generated world inspection; acceptance: all 657 stable parcels, entrances, proposed owner/fence/access identities, full-route sheets and readable block study; verification: [plans and source fingerprint](docs/planning/world-redesign/README.md). Fence placement, new heights and city rearrangement are not implied.
- [x] **LOD-05** Keep both opaque backup cores behind every scaled facade band. Reason: full-size far shells and fixed-depth near insets could hide authored faces; part: 04; dependencies: LOD-04; acceptance: cross-LOD depth after bay scaling, static near/far insets, no collider changes; verification: all-lot depth regression and 79 native large-facade transitions in [repair evidence](docs/testing/world-repair/README.md). Broad pop-in acceptance remains LOD-03.
- [x] **ANIM-KNEE-01** Correct visual knee bend planes and same-side ankles during pickup and locomotion. Reason: sideways knees/crossed pickup feet; part: 03; dependencies: existing contact IK; acceptance: stable forward pole, unchanged segment lengths, same-side unheld ankle targets; verification: 100 samples each of pickup/mirrored/run/getup plus held-contact/length regressions in [evidence](docs/testing/world-repair/README.md). Physical ragdoll extremes remain separate.
- [x] **COLLISION-08** Gate static-wall wipeouts by normal closing speed. Reason: parking touches caused crashes; part: 01; dependencies: existing contact classification; acceptance: 1 km/h touches and fast parallel scrapes stay mounted, hard direct hits detach, existing car policies preserved; verification: integrated contact tests, car regressions and native recovery smoke in [evidence](docs/testing/world-repair/README.md).
- [x] **AI-09** Adapt ranked roster pace to the modern player bike class. Reason: all original-unit cruise targets were slower than normal player speed; part: 01; dependencies: authored personality profiles; acceptance: shipped roster 94–106 percent of unboosted player top speed without positional rubber-banding or aggression changes; verification: pure roster-pace test and native racing smoke in [evidence](docs/testing/world-repair/README.md). Human race-balance approval remains open.
- [x] **COMBAT-09** Resolve kick-facing outside hit reach and sharpen attack presentation. Reason: wrong-side misses and slow clips; part: 03; dependencies: animation clips/direct-strike geometry; acceptance: nearest opponent within 12 m selects visual leg while unreachable targets take no hit, 1.8× clip playback, distinct original kick transient and confirmed-hit feedback; verification: kick-side/reach and tuck/return tests, PCM validation and native audio/recovery smoke in [evidence](docs/testing/world-repair/README.md). Contact timing/subjective feel remains COMBAT-FEEL-01.
- [x] **ROAD-02** Narrow rural carriageways and verges while retaining the route and lots. Reason: back roads looked like broad urban pavement; part: 04; dependencies: validated track profiles; acceptance: 7.2 m farms / 6.8 m hills carriageway, 0.8 m verges, wider urban road, proportional traffic lane placement and unchanged lot IDs/quotas; verification: width validation, actual-width road-support rays, inspect-world and native route smoke in [evidence](docs/testing/world-repair/README.md).
- [x] **TRAFFIC-04** Double route traffic and yield/honk for a downed rider in lane. Reason: requested traffic density and recovery interaction; part: 06; dependencies: projected recovery targets and existing traffic/audio; acceptance: 24 cars, bounded braking to 5 m clearance, 3 s horn cooldown, resume on clearance and signed actual speed retained for collisions; verification: ten-second integrated queue/horn/resume test, pure braking rule and native 24-car census in [evidence](docs/testing/world-repair/README.md). General intersection and car-to-car queuing remain future work.

- [x] **LOD-04** Integrate model-derived distant facade identity and bounded City Run scene crossfades. Reason: generic far windows changed facade identity and the alternate map still swapped scenes; part: 04; dependencies: LOD-02 and immutable authored source catalog; acceptance: all 128 designs/383 bands, provenance/mip guards, bounded resident proxies/cache/overlap, face-aware coverage, actual native transitions and preserved world/physics; verification: [source, unit, native and census evidence](docs/testing/facade-lod/README.md). User visual/long-streaming approval remains LOD-03.

- [x] **RAG-12** Adopt the user-selected velocity muscles as the default without the native-motor candidate. Reason: user selected velocity after A/B comparison; part: 03; dependencies: shared continuous release and Method B; acceptance: normal launch uses velocity, anatomical constraints/passive resistance and baseline remain intact, paired lab and crash/recovery pass; verification: [selection evidence](docs/testing/velocity-popin/README.md).

- [x] **LOD-02** Remove fallback flashes and incorrect dither during authored facade replacements. Reason: severe user-reported texture pop-in; part: 04; dependencies: LOD-01 and KIT-05; acceptance: direct ready-to-ready transitions, complementary pixel coverage, final-camera range synchronization, material/tangent readiness, early requests and bounded overlap/cache; verification: shader-equivalent regression, native route survey/census and recovery smoke in [evidence](docs/testing/velocity-popin/README.md).

- [x] **RAG-11** Audit original crash animation/control and open-source active-ragdoll approaches before changing gameplay. Reason: requested realistic roll-to-back, protective arms and continuous combat ejection, then findings before implementation; originating part: 03; dependencies: RAG-10, V2-01-006 and existing physical rig; acceptance: identify current teleport/support/roll gaps, pin actual source/licenses/compatibility, distinguish original behavior from proposals, adopt no runtime changes; verification: [source audit and file hashes](docs/research/crash-behavior/README.md). This completes research only; V2-01-006 and V2-03-005 remain open.

- [x] **DRESS-02** Vary roadside scenery through biome-specific groups and independent seeded sides. Reason: repeated mirrored single-object placement; part: 05; dependencies: DRESS-01 and PROP-03; acceptance: at least28 actual roles and16 groups in all five zones, broad zone coverage, bounded224 owners, guarded road/access/support and unchanged tree counts; verification: deterministic/group validation tests, native mesh/role/zone census and farm/city/hill captures ([evidence](docs/testing/roadside-variety/README.md)). Finished prop art and broad performance acceptance remain separate.

- [x] **COLLISION-07** Preserve forward motion through pedestrians, recovering riders and downed bikes. Reason: post-solver stopped velocity erased speed; part: 01; dependencies: COLLISION-04 and entry motion snapshots; acceptance: attacker remains mounted, soft target falls, downed-bike lift spends remaining linear kinetic energy, no backward response; verification: three-preset and pre-sync contact regressions plus native recovery smoke ([evidence](docs/testing/part05-world/README.md)).

- [x] **LOD-01** Transition ready authored facade groups through the detailed fallback over 0.30s. Reason: abrupt scene replacement remained visible; part: 04; dependencies: KIT-05; acceptance: native shader dither, no blank replacement, one displayed group/lot, actual display and hidden budgets enforced; verification: opacity tests and native 15-section displayed-mesh census ([evidence](docs/testing/part05-world/README.md)). Full silhouette morphing and long streaming QA stay open.

- [x] **DRESS-01** Place existing prop models in guarded Valley sidewalk, field-edge, rural and hill sockets. Reason: the restored map lacked semantic dressing; part: 05; dependencies: PROP-03 and structural layout; acceptance: deterministic IDs, whole-footprint road/access/building guards, solid supported owners and bounded counts; verification: placement tests and native 131-owner/376-mesh census ([evidence](docs/testing/part05-world/README.md)). Full prop/category art and behavior gates remain open.

- [x] **MAT-01** Add shared original palette micro-normal/roughness maps, missing tangents and repeated concrete paving. Reason: flat surfaces and missing glTF tangents; part: 05; dependencies: KIT-02 and verified original palettes; acceptance:34 exact source profiles, bounded asynchronous derivation, shared maps, original colors/positions/skinning preserved; verification: all 34 source/decode hashes, PBR/tangent tests and native 934-material census ([evidence](docs/testing/part05-world/README.md)). Bespoke albedo painting stays open.

- [x] **SKY-01** Add an original seamless cloud sky, daylight environment, warm sun, exposure and fog. Reason: user explicitly requested sky/cloud/lighting before the full landscape pass; part: 06; dependencies: current native renderer; acceptance: bounded typed settings, cube mips/seams, rendered drifting clouds and native recovery smoke; verification: cube/config tests and native screenshots ([evidence](docs/testing/part05-world/README.md)). Volumetric weather and full landscape art are not included. [Polish04](docs/testing/polish-12/pass04/README.md) coordinates warm late-afternoon sunlight, cool fill and explicit exposure/tonemapping; human art and hardware acceptance remain open. [Polish09](docs/testing/polish-12/pass09/README.md) adds bounded near-readable aerial haze and shared exposed horizon colour without changing geometry or LOD; [Polish10](docs/testing/polish-12/pass10/README.md) matches the supported non-HDR display horizon, adds layered cloud shading and fixes world sun direction. Clouds are stationary pending independent motion; full landscape/art/hardware acceptance remains V2-06-007.

Everything checked off lives here, grouped by the original system. These are verified requirements, not a claim that every broader feature or production milestone is finished. Expand a group for the exact IDs and evidence.

</details>

<details>
<summary>World detail, loading and unseen-crash follow-up — 4 verified tasks</summary>

- [x] **KIT-04** Improve high-rise/infill and road surface detail. Reason: fallback towers/infill were visibly plain and roads were flat gray; part: 04; dependencies: KIT-02 and immutable structural geometry; acceptance: measured-scale batched window reveals/mullions/floor bands/cornices, owner-family infill masonry and original mipmapped asphalt albedo/normal/roughness across main/side roads without collider changes; verification: [relief/PBR tests, native street views and unchanged support/recovery](docs/testing/world-polish/README.md). Full art approval and bespoke roles remain open.
- [x] **KIT-05** Keep facades visible while replacement LODs load and instantiate. Reason: asset/cache changes and early scene swaps caused missing-detail frames; part: 04; dependencies: KIT-02 and native scene intake; acceptance: finite coarse/masonry residency, bounded high-LOD cache and hidden preparation, old scene retained until every replacement instance is ready, spatial hysteresis and displayed-budget assertions; verification: [native instantiated-mesh/preparation census and full-route survey](docs/testing/world-polish/README.md). Perfect geometry crossfades and production streaming stress remain open.
- [x] **PERF-06** Abstract unseen rear NPC crashes to a five-second delay. Reason: the user requests skipping ragdoll simulation for racers behind them; part: 01 performance/contact; dependencies: current crash entry, fixed simulation and reset; acceptance: distant rear/out-of-view mounted NPCs allocate no ragdoll/wreck, wait exactly300 active ticks and return at road centre at the recorded crash station, pause/restart work, player/visible/already-physical crashes unchanged; verification: [eligibility/no-body/timer/pause/return/reset tests and native recovery regression](docs/testing/world-polish/README.md).
- [x] **ANIM-12** Resolve and verify default-stack asset loading. Reproduced the IO worker overflow, configured only asset IO workers with16MiB stacks while retaining Bevy's1–4 thread policy, and verified native Valley and City Run startup/crash/recovery/finish without RUST_MIN_STACK. [Before trace, design and native receipts](docs/testing/world-polish/README.md). Broader platforms/loader memory optimization remain open; no upstream parser stack reduction is claimed.

</details>

<details>
<summary>Part 04 Valley architecture integration — 3 verified tasks</summary>

- [x] **KIT-01** Compile and validate reusable authored facade storeys. Reason: Valley needs the existing modeled assets with real repeated floors rather than whole-building vertical stretching; part: 04; dependencies: original 100 facade/28 structure drafts and source provenance; acceptance: 128 designs, three ground/upper/crown GLB LODs per ID, shared own-textures, unchanged source hashes and independent binary geometry validation; verification: [384 GLBs, 34 shared textures, source/export hashes and band bounds](docs/testing/architecture-valley/README.md). Final art approval remains MESH/V2-04 work.
- [x] **KIT-02** Integrate bounded authored geometry on every existing Valley building lot. Reason: the default Valley still used generic shells despite the modeled City Run assets; part: 04; dependencies: KIT-01 and existing supported lot generator; acceptance: all 657 existing lot IDs mapped through 19 role pools, deterministic in-envelope storey assembly, bounded pending/active scenes and cache, actual native GLB geometry with no added colliders; verification: [all-lot tests, native mesh census, 15-section survey and recovery smoke](docs/testing/architecture-valley/README.md). The measured frame-time target is unmet and remains V2-04-006; this task does not certify production performance.
- [x] **V2-04-005** Retain supported ground, roads, collision and navigation. Verified canonical quotas/IDs/rights of way and geometry fingerprint unchanged; visual kit remains independent of colliders and pad support, with existing route/walk/recovery tests and native smoke passing. [Evidence](docs/testing/architecture-valley/README.md). New building interiors/navigation remain ENV-005.

</details>

<details>
<summary>Baseline and dependency decisions — 1 verified task</summary>

- [x] **BASE-003** Record dependency versions, purposes, licenses, and notices in `docs/third_party/REPOSITORIES.md`; record media provenance in `docs/third_party/ASSETS.csv`.


</details>

<details>
<summary>Camera, collision, motion and map follow-up — 5 verified tasks</summary>

- [x] **CAM-02** Prevent actor proximity and low ceilings from collapsing/flipping the chase camera. Reason: reported nearby-body/under-object camera jumps; originating part: 01; dependencies: static obstruction cast and recovery focus; acceptance: moving/owned/NPC bodies do not shorten the boom, low-ceiling flat/lower candidates retain a usable chase direction and degenerate look vectors keep orientation; verification: mounted/on-foot ceiling plus foreign-ragdoll tests at 60/144 Hz, wall regression and native race in [receipt](docs/testing/recovery-polish/README.md).

- [x] **COLLISION-06** Replace upright rear-bike hops with momentum sharing and a 60 km/h closing-speed knockoff. Reason: latest user supersedes the earlier rear-hop request; originating part: 01; dependencies: contact classification and pre-solver velocity snapshots; acceptance: mass-weighted normal-speed exchange, no scripted rear lift, front victim knocked down at threshold, side/head-on/downed routing retained; verification: pair momentum/energy, below/above threshold, both entity orders and real-contact regressions in [receipt](docs/testing/recovery-polish/README.md).

- [x] **ANIM-13** Rewrite the gait and correct downward elbows and neutral wrist alignment. Reason: user rejected walking, raised tuck elbows and sideways wrists; originating part: 03; dependencies: ANIM-11, RAG-09 and shared FK/IK; acceptance: continuous opposing foot/arm cycle, stable forward knee poles, downward held-arm poles and parent-relative neutral distal binds with straight hanging wrists; verification: cycle continuity/chain tests, standing/seated wrist-axis tests and native eleven-motion/three-view review in [receipt](docs/testing/recovery-polish/README.md). Full production/user motion acceptance remains ANIM-09.

- [x] **RAG-10** Add a bounded grounded roll and brief frontal leg-release prototype. Reason: requested side rolling, forward somersault tendency and kick-back variation; originating part: 03; dependencies: accepted biomechanical rig and crash energy guard; acceptance: one-shot support/speed-gated angular cue paid from at most 8% of current horizontal COM energy, direction follows slide, frontal hip/knee targets use capped motors and no direct ejection impulse, baseline/limits preserved; verification: forward/side energy and one-shot tests, unsupported/baseline rejection, motor-only velocity parity and native comparison demo in [receipt](docs/testing/recovery-polish/README.md). Contacts may interrupt rolls; final feel review remains RAG-05/ANIM-09.

- [x] **MAP-01** Restore the original Valley route as the launch default while retaining City Run. Reason: user wants the original mixed-environment map instead of the city test route; originating part: 01; dependencies: both existing track definitions and structural generators; acceptance: bare launch selects Valley, explicit valley/city aliases work without altering geometry/quotas/IDs; verification: default native farm/city/hill recovery/results smoke and retained city tests in [receipt](docs/testing/recovery-polish/README.md).

</details>

<details>
<summary>Part 03 animation and manual recovery — 10 verified tasks</summary>

- [x] **FOOT-001** Crash 5 m before the finish; manually run forward across it -> finish once with valid prior checkpoints. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **FOOT-002** Crash 5 m before the finish; run away from the bike across the line -> manual control wins and foot finish succeeds. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **FOOT-004** Hold left/right/back after a crash -> independent chosen movement immediately; release -> assist resumes only after the configured neutral delay. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **FOOT-005** Walk deliberately away near the bike -> no forced remount or teleport; camera follows rider and HUD shows bike arrow/distance. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **FOOT-006** Bike and rider cross in the same tick -> exactly one racer-level finish event and payout. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **FOOT-007** Walk backward through finish or skip a checkpoint -> reject until ordered forward progress is valid. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **P06-007** Add immediate camera-relative 360-degree WASD/stick manual walking override, including running away from the bike; resume assist only after 0.25-0.5 s neutral input. Evidence: [Part 03 receipt](docs/testing/animation-part03/README.md), integrated fixed-loop tests and native recovery/HUD review.

- [x] **ANIM-10** Correct resolved punch/kick side and draw elbows inward during tuck/lean while retaining grips. Reason: user-reported side inversion and flared elbows; originating part: 03; dependencies: ANIM-08; acceptance: both attacks select the matching gameplay side and both elbows move inward without stretched chains or grip release; verification: four-side selector, endpoint/length tests and native rear/front/side review in [Part 03 receipt](docs/testing/animation-part03/README.md).

- [x] **ANIM-11** Integrate a visual terrain-gait and physical-landing prototype. Reason: time-only running and a generic get-up start ignored actual displacement/landing; originating part: 03; dependencies: ANIM-08 and physical pose snapshots; acceptance: traveled-distance stride, stop blend, support-normal sole IK, stance locks and captured-pose get-up blend stay renderer-only; verification: slope/chain tests, paired physical parity and native recovery in [Part 03 receipt](docs/testing/animation-part03/README.md). Production terrain/clearance metrics remain V2-03-003/006.

- [x] **RAG-09** Drive the pilot skin with independent wrist/foot/spine joints. Reason: sixteen physical bodies were presented through eleven skin joints; originating part: 03; dependencies: RAG-07 and ART-03; acceptance: sixteen normalized skin influences, independently rotated distal skin joints and unchanged no-input body simulation; verification: skin-weight, distal articulation and paired 180-tick physics tests in [Part 03 receipt](docs/testing/animation-part03/README.md). Prop NPC skins/fingers/final art approval remain RAG-05/ANIM-09.

</details>

<details>
<summary>Research, scope, and rights — 9 verified tasks</summary>

- [x] **P00-001** Document the original-successor approach and exclude the reference port's code, original game data, sprites, and soundtrack. Evidence: introduction and License sections of this README.
- [x] **P00-002** Establish a top-level production backlog from the blueprint. Evidence: this progress tracker.
- [x] **P00-003** Write a GDD v0.1 under 12 pages with P0/P1/P2 priorities, player fantasy, session length, fun metrics, and performance targets.
- [x] **P00-004** Lock the slice definition: one road, one bike plus two variants, at least three AI, punches/kicks, traffic, crash-to-foot control, valid foot finish, results, and retry.
- [x] **P00-005** Create at least 20 confidence-rated reference observations with source URL, build/version, date, recording description, and independent implementation notes.
- [x] **P00-006** Build bike, weapon, rider/outfit/palette, track, shop, progression, and UI content sheets; distinguish historical observation from new design.
- [x] **P00-007** Maintain research fields `source_id`, `observed_behavior`, `confidence`, `asset_owner`, `allowed_usage`, and `follow_up`.
- [x] **P00-008** Complete a rights register covering code, art, sound, fonts, contributors, attribution, and redistribution; remove unknown-license runtime content.
- [x] **P00-009** **Exit gate:** original-content policy, content schema, backlog, and one-page slice definition exist, with the reference and rights inventories reviewed.

</details>

<details>
<summary>Stabilize restart, rival steering and crash entry — 7 verified tasks</summary>

- [x] **V2-01-001** Restart at the authored grid, including on a zero-physics-tick frame.
- [x] **V2-01-002** Give AI proportionate, gradual steering and lean.
- [x] **V2-01-003** Use pre-contact world momentum for physical knockoffs. Pass02 also aligns downed-body/wreck lift eligibility to paired pre-solver samples; [focused contact/recovery audit](docs/testing/polish-12/pass02/README.md).
- [x] **V2-01-004** Repair visual skeleton attachments and anatomical bending. [Verification for corrections 001–004](docs/testing/MOTION_REPAIRS.md).

- [x] **CRASHREF-001** Independently implement original integer contact, damage, entry and scalar drag calculations. Reason: compare actual original crash rules; part: 01; dependencies: pinned R01 and retail facts; acceptance: explicit fixed-point rounding, mass/order, signed velocity, damage scaling, caller-specific boosts and clamps; verification: nine domain tests and [calculation report](docs/research/ORIGINAL_CRASH_CALCULATIONS.md).
- [x] **CRASHREF-002** Verify recovered arithmetic against the local retail executable. Reason: reconstruction comments can differ from native fields; part: 01; dependencies: CRASHREF-001 and user's hashed EXE; acceptance: compare Rust outputs to bounded native x86 execution without distributing original bytes; verification: 23 passing [retail checks](docs/testing/ORIGINAL_CRASHES.md), signed-field discrepancy recorded.
- [x] **CRASHREF-003** Integrate an opt-in bike/bike and bike/car crash comparison while preserving the passive rig. Reason: compare independently of biomechanical PR12; part: 01; dependencies: CRASHREF-001/002 and existing collision/recovery; acceptance: separate rider/wreck entry velocities, persistent comparison condition, explicit SI/geometry adaptation, default behavior retained, remount resets state; verification: adapter tests, native-window smoke and fixed-simulation contact-to-remount regression in [test receipt](docs/testing/ORIGINAL_CRASHES.md).


</details>

<details>
<summary>Scenic world and original asset production — 2 verified tasks</summary>

- [x] **P11-001** Provide placeholder road, trees, mountains, ocean, bikes/riders/cars, solid scenery proxies, and full-footprint road-clearance validation. Evidence: [world](src/world.rs), [track](src/track.rs).
- [x] **P11-011** Use one human mesh/proportion/outfit definition for seated bikers, pedestrians, recovery runners and ragdolls; change pose without swapping appearance. Evidence: [shared model and four-state test](src/human.rs); the new authored skins use [four-state/physics parity tests](src/models/tests.rs) and [native receipts](docs/testing/MODELS.md).

</details>

<details>
<summary>Garage, economy, progression, and saves — 2 verified tasks</summary>

- [x] **P12-001** Award and persist credits, wins, race count, and a best time; write profile updates through a temporary file and atomic rename in the user data directory. Evidence: [profile](src/game.rs).
- [x] **P12-002** Test that a finished race pays once across subsequent updates. Evidence: `finish_awards_results_once_and_button_starts_next_race` in [game tests](src/game.rs).

</details>

<details>
<summary>Presentation, audio, UI, and accessibility — 6 verified tasks</summary>

- [x] **FX-BRAKE-SKID-01** Add visible rubber marks and smoke to hard paved braking for clearer traction feedback. Part 15, depends on brake input, rear tire contact, and map effects quality. Accept a grounded rear trail, short-lived smoke and fixed budgets. Verify hard braking, normal braking, reverse, and matched native views. [Evidence](docs/testing/brake-skids/REPORT.md).
- [x] **UI-01** Catalog original UI/media and deliver an editable artist skeleton. Reason: user will create replacement art and needs all source references, IDs and screen context first; originating part: 15; dependencies: P00-006 and the user-supplied local game/reference R01; acceptance: complete supplied IMAGES/embedded-icon inventory, original screen/popup/native-dialog geometry, external-only reference gallery, frozen IDs/dimensions/replacement briefs and functioning standalone preview/progress workflow; verification: [142 UI resources,29 populated screen entries,13 popups,7 unique Windows dialogs,28 draft pages,63 SVGs,17 Python tests and browser checks](docs/ui/README.md). No original media shipped and no game UI replaced; artwork/Bevy integration remain UI-02/P15-006.
- [x] **UI-03** Provide original-art generation prompts for every UI screen and source-image replacement. Reason: user will generate the art independently; originating part: 15; dependencies: UI-01 catalog and current rider/bike references; acceptance: all 28 proposed screens and 142 UI image IDs / 66 master families have specific subject, composition, quiet UI areas, aspect/export and identity/variant guidance without baked text or premature approval; verification: [screen and per-image prompts](docs/ui/SCREEN_GENERATION_PROMPTS.md), machine-readable coverage and deterministic rebuild tests in [performance/UI evidence](docs/testing/performance-ui-prompts/README.md). All production art and UI-02 integration gates remain open.
- [x] **UI-04** Generate and place all 28 proposed screen drafts in the artist preview. Reason: user requests ChatGPT image generation and usable screen placement; originating part: 15; dependencies: UI-03 prompts and existing project model views; acceptance: one saved traceable PNG per screen, real alpha for HUD/pause/confirmation, persistent matching-page art, live separate labels/buttons, gallery/download/review metadata and retained wireframe/source-resource workflows; verification: [28 decoded browser pages, PNG/alpha/hash checks and review/download workflow](docs/testing/generated-ui/README.md). The first batch’s art direction was subsequently rejected; the user approved the grotesque painted style and four additional original scene variations are saved for individual review (docs/ui/UI_ART_DIRECTION.md). This verifies historical draft availability only; user art approval, layered/high-resolution masters and native Bevy integration remain UI-05/UI-02.
- [x] **P15-001** Provide baseline PBR lighting, shadows/fog, menus/HUD/results, engine/wind/nitro/braking loops, impacts/footsteps/countdown/finish cues, and mute. Evidence: [world](src/world.rs), [UI](src/ui.rs), [audio](src/sound.rs).
- [x] **P15-002** Generate original PCM sounds in memory; verify valid non-silent WAV data and initialized/playing audio sinks in the native smoke check. Evidence: [sound test](src/sound.rs), [render/audio check](src/verification.rs).

</details>

<details>
<summary>QA, performance, packaging, and release — 2 verified tasks</summary>

- [x] **P16-001** Maintain functional regression tests for steering, circuit/projection, countdown/nitro/pause, combat, physical contacts, repeated knockdowns, camera tracking, full recovery, payouts, and scenery clearance. Evidence: tests in [game](src/game.rs), [track](src/track.rs), [world](src/world.rs), [sound](src/sound.rs).
- [x] **P16-002** Build and run a local Linux release; smoke-check garage -> riding -> crash -> get up -> run -> remount -> results with active audio. Evidence: [verification script](src/verification.rs).

</details>

<details>
<summary>Audio acquisition, event inventory, and mix acceptance — 1 verified task</summary>

- [x] **AUDIO-014** Exclude proprietary original Road Rash music, voices, and sound files from the current build; replacement sources are credited in the [recording ledger](docs/third_party/IMPACT_RECORDINGS.md).

</details>

<details>
<summary>Rights, delivery evidence, and work-session order — 12 verified tasks</summary>

- [x] **CITY-01** Add side-road grids and denser urban blocks; compare road/sidewalk/frontage proportions against the verified original disc. Evidence: [city/combat verification](docs/testing/CITY_COMBAT.md), 657 solid buildings, native city captures and 9.56 ms p95 survey.
- [x] **COMBAT-01** Space auto-side kick pushes bikes and animates the selected leg; mouse buttons punch left/right. Evidence: nearest-side/push/input tests and native left/right kick captures in [verification](docs/testing/CITY_COMBAT.md).
- [x] **RIDE-01** Correct rival camera obstruction and supported contact-yaw instability; add symmetric input-only lean presentation. Evidence: crowd-camera/yaw tests, seven native bank captures and crash/recovery smoke in [verification](docs/testing/CITY_COMBAT.md).
- [x] **CITY-02** Join neighboring city buildings into continuous street fronts. Reason: the user rejected detached six-metre gaps; part: world development; dependencies: CITY-01, solid lots and recovery routing; acceptance: shared-edge infill, clear streets, exposed-perimeter recovery paths and road-height screenshots; verification: 347 shared-edge sections, physics rays for every infill, 113 passing tests and native road-height survey; [evidence](docs/testing/FRONTAGES.md).
- [x] **CITY-03** Improve sidewalks, plant solid street trees and raise urban buildings. Reason: user requested better pavement and a taller, greener city; part: world development; dependencies: CITY-01/02 and shared ground; acceptance: flat sidewalk shading, clear walking strip, solid trees outside junctions, taller whole-floor buildings without lot changes; verification: geometry/physics tests, native survey and crash/recovery smoke; [evidence](docs/testing/STREETSCAPE.md).
- [x] **COMBAT-02** Strengthen kick displacement and adopt the fifteen-racer CITY roster with reference-inspired shirt, helmet and bike colors. Reason: user requested original roster/color schemes and stronger kicks; part: combat/world; dependencies: COMBAT-01 and shared human meshes; acceptance: 14 named rivals, consistent minimap/ragdoll colors and stronger signed physical shove; verification: combat/UI tests and native captures; [evidence](docs/testing/RIDERS.md).
- [x] **CITY-04** Thin sidewalk trees from 22 to 44 m spacing. Reason: user found the avenue overplanted; part: world; dependencies: CITY-03; acceptance: roughly half the sites with existing clearances/collision; verification: placement tests and native survey.
- [x] **RIDE-02** Require player steering through curves, increase turn strength 50%, and topple abandoned bikes. Reason: user reported automatic driving and upright wrecks; part: Parts 03/04; dependencies: dynamic chassis and recovery; acceptance: neutral heading stays independent of road, stronger turn settings and physical roll without linear launch; verification: heading/roll/momentum/remount regressions and native smoke.
- [x] **AI-01** Add measured rival pursuit, speed matching and selective attacks on downed riders. Reason: user requested reference-inspired fighting/chaos; part: AI follow-up; dependencies: relative contacts and crash recovery; acceptance: start grace, bounded approach, alongside spacing, gradual speed matching, limited downed hunts and attack cooldowns; verification: deterministic pursuit scenarios, regression suite and native survey. Original relationship-table parity remains future work.
- [x] **AI-02** Match individual level-zero rival pace/stats and relationship-driven race/follow/fight choices; start YOU last with 12 m gaps. Reason: user rejected uniform aggression and crowded/front starts; part: AI follow-up/track setup; dependencies: AI-01 and supported dynamic grid; acceptance: distinct validated profiles, selective hostility and hit reactions, per-rider pace/strength/stamina/weight, solid separated rear grid and retry; verification: profile/decision/physical-grid tests plus native smoke/survey; [evidence](docs/testing/PERSONALITIES.md).
- [x] **ART-01** Research rigged character sources matching the user's faceted, natural-proportion references and biker gear. Reason: user requested a visual upgrade; part: character art; dependencies: reference images and shared human lifecycle; acceptance: sourced shortlist, format/rig claims and license review; verification: publisher/marketplace pages reviewed 2026-10-31; [findings](docs/third_party/CHARACTER_CANDIDATES.md).
- [x] **ART-03** Integrate the approved authored rider and motorcycle as presentation-only replacements, retaining all accepted ragdoll bodies/joints and crash/recovery behavior. Reason: explicit user request; part: 11 art; dependencies: authored GLBs/seat pose and existing visual joints; acceptance: shared rider through riding/walking/ragdoll, bike/wreck replacement, unchanged physics trajectories, complete recovery, native visual check; verification: [tests](src/models/tests.rs), [evidence](docs/testing/MODELS.md).

</details>

<details>
<summary>Workspace, CI, and runtime architecture — 11 verified tasks</summary>

- [x] **P01-001** Pin a Rust toolchain and dependencies; provide formatting, Clippy with warnings denied, and Linux headless tests in CI. Evidence: [toolchain](rust-toolchain.toml), [manifest](Cargo.toml), [CI](.github/workflows/ci.yml).
- [x] **P01-002** Launch a native Fedora/Linux 3D build with ground, lighting, camera, keyboard input, menus, pause, and reset. Evidence: [app](src/main.rs), [render smoke check](src/verification.rs).
- [x] **P01-005** Implement Boot/MainMenu/Loading/Race/Results lifecycle and fixed 60 Hz gameplay/physics scheduling, with independent render interpolation.
- [x] **P01-008** Add FPS, average/P95 frame time, 60 Hz tick count, entity/collider counts, physics timing, toggleable debug UI, logs, and panic reports.
- [x] **P01-012** Verify 30/60/120 render-FPS simulation equality and 100 crash/pause/resume/reset cycles without actor leaks. Evidence: [game tests](src/game.rs).
- [x] **P01-013** Preserve and consume short attack inputs once across zero/multiple fixed ticks. Evidence: [core buffer](crates/rr_core/src/lib.rs), [input tests](src/game.rs).
- [x] **P01-014** Version prototype profiles while retaining legacy progress and rejecting unsupported/corrupt data. Evidence: [profile tests](src/game.rs).
- [x] **P01-015** Provide a headless content-validation CLI and local panic report process probe. Evidence: [entry point](src/main.rs), [test receipts](docs/testing/PARTS_00_01.md).
- [x] **P01-016** Keep the complete README/tracker task index synchronized by stable IDs. Evidence: [sync checker](tools/sync_progress.py).
- [x] **P01-017** Audit declared dependency/media provenance, font notices, source hashes and excluded unverified embedded LUTs. Evidence: [audit](tools/audit.py), [inventory](docs/third_party/ASSETS.csv).
- [x] **P01-019** Decode Cargo metadata and repository text explicitly as UTF-8 across host locales; regress the Windows cp1252 audit failure. Evidence: [audit tests](tools/test_audit.py), [CI follow-up](docs/testing/PART_02.md).

</details>

<details>
<summary>Scenic road graybox and track format — 13 verified tasks</summary>

- [x] **P02-001** Build a closed driveable circuit with lanes, shoulders, solid road surfaces, and canonical arc-length progress. Evidence: [track](src/track.rs), [world](src/world.rs).
- [x] **P02-002** Validate circuit closure, distance wrapping, camera-right lane direction, progress projection, and full-footprint scenery clearance in headless tests. Evidence: tests in [track](src/track.rs) and [world](src/world.rs).
- [x] **P02-003** Document meter units, +Y up, spline-tangent forward, origin, and any future origin-rebasing policy.
- [x] **P02-005** Define typed track IDs, control points, surfaces, ordered checkpoint IDs, prop placement, spawn points, and safe foot/verge regions.
- [x] **P02-006** Build simplified collision meshes separately from render meshes, initially sampling around 2-3 m; add curbs, guardrails, fencing, and reliable highway boundaries.
- [x] **P02-007** Implement ordered gates and forward crossing validation; validate checkpoint order, intersections, NaNs, negative widths, and spawn overlap.
- [x] **P02-008** Add asphalt/dirt/gravel/grass/water metadata and traction/friction modifiers, animal crossings, and cliff hazard zones.
- [x] **P02-009** Add a track inspector for spline normals, triangle count, driving line, bounds, and spawns; load authored tracks headlessly.
- [x] **P02-012** Build the user-directed point-to-point map with distinct start/finish, no endpoint wrapping, canonical route HUD and safe endpoint/retry behavior. Evidence: [track](src/track.rs), [race tests](src/game.rs).
- [x] **P02-013** Populate seeded farm openings/fences/cows, city buildings/cross traffic/walking pedestrians, and elevated hills with physical guardrails. Evidence: [environment](src/environment.rs), [native captures](docs/testing/PART_02.md).
- [x] **P02-014** Keep terrain below banked road lanes and verify route support, render/collision winding and independent collision resolution. Evidence: [geometry tests](src/environment.rs).
- [x] **P02-015** Verify actual hill crash/get-up/run/remount at elevation without resetting the bike to sea level. Evidence: [recovery](src/recovery.rs), [native receipt](docs/testing/PART_02.md).
- [x] **P02-016** Keep hill guardrails on outer curves, open the straights, and add varied trees in all zones plus window/door/roof, cross-vehicle and pedestrian detail. Evidence: [environment](src/environment.rs), [native captures](docs/testing/PART_03.md).

</details>

<details>
<summary>First-map structural world - B00–B10 — 14 verified tasks</summary>

- [x] **BW-B00** Capture existing track/world statistics, measured legacy building census, reproducibility and native baseline views.
- [x] **BW-B01** Validate 15 sections, 19 archetypes, lot rules and exact 247/177/70/family budgets; allocate stable seeded planning IDs headlessly.
- [x] **BW-B02** Bind districts to baked road stations, resolve/blend all boundaries and final endpoint, reject mismatched courses and expose F4 preview.
- [x] **BW-B03** Generate field parcels and farm/suburban/city/hill ground classification across all sections.
- [x] **BW-B04** Build at least seven reserved junctions, side-street foundations and continuous accessible curbs/sidewalks.
- [x] **BW-B05** Generate non-overlapping, reachable frontage/secondary lots outside every road/junction/gate/spawn reservation.
- [x] **BW-B06** Place exactly 247 structural building roots with mass/roof/collision and validated full-footprint clearance.
- [x] **BW-B07** Grade supported pads and hillside foundations with shared render/collision heights and local cut/fill.
- [x] **BW-B08** Prove farm/city-alley/hill on-foot recovery and escape paths without geometry traps.
- [x] **BW-B09** Implement spatial building LOD/chunks while preserving collision/IDs and measure representative 1080p performance.
- [x] **BW-B10** Complete the full-map survey, plan export, count/geometry hashes, provenance, regressions and all base-world exit criteria.
- [x] **BW-X01** Protect paired LOD origins and local terrain vertices against disappearing ground; verify all 160 tile pairs and building children plus the native atlas.
- [x] **BW-X02** Record actual survey resolution/focus and use continuous uncapped benchmark updates so background idle timers cannot masquerade as frame cost.
- [x] **BW-X03** Clear recovery motion/routes on exceptional rescue and apply one visible five-second penalty; verify normal capsule routes and rescue state transitions.

</details>

<details>
<summary>Motorcycle physics and controls — 19 verified tasks</summary>

- [x] **P03-001** M0: reach the finish with a kinematic road-following arcade controller, throttle, braking, steering/lean visuals, and nitro. Evidence: [racing controller](src/game.rs).
- [x] **P03-002** Integrate collision-driven knockoff, continuous movement checks against solid geometry, and impact launch/landing/bounce behavior. Evidence: [controller](src/game.rs), [impacts](src/recovery.rs), steering/collision/bounce tests. Rider-to-rider contact is now severity-based (P06-019); historical universal hops are superseded.
- [x] **P03-003** M1: implement a dynamic chassis with mass, center of mass/inertia, upright assist, and separate rider/wheel visuals behind `VehiclePhysicsAdapter`.
- [x] **P03-004** M2: add front/rear wheel contact rays, spring-damper suspension forces, engine braking, service braking, and a torque/RPM/redline/gear model.
- [x] **P03-005** M3: implement surface-dependent combined longitudinal/lateral traction budget, slip, controlled drift, speed-sensitive steering, aerodynamic drag proportional to speed squared, and low-speed self-righting.
- [x] **P03-006** Define a simulation-facing `BikeState` with pose/velocity, yaw/lean, slip, grounded wheels, actual RPM/gear, damage, and rider condition references.
- [x] **P03-007** Author three data-driven handling presets: light/agile, balanced, and heavy/powerful; initially target 150-290 kg dry plus rider, 0-100 km/h in 3.5-6.5 s, and a roughly 50-60 degree lean clamp.
- [x] **P03-008** Expose live tuning and per-tick telemetry: bike ID, tick/dt, pose, velocity, inputs, yaw rate, lean, wheel contacts, spring forces, slip, surface mu, damage, and crash state.
- [x] **P03-009** Benchmark acceleration, braking distance, steady turns, lean recovery, and curb hits; compare numeric results at 30/60/120 render FPS and collect 100 Hz traces where needed.
- [x] **P03-012** Decelerate smoothly when boost is released or exhausted; preserve excess speed instead of clamping to the ordinary top speed. Evidence: [regression](src/game.rs).
- [x] **P03-013** Allow player/AI forward movement in grass, with reduced traction/speed and no grass-only health loss or knockoff; AI can return to the road. Evidence: [four-scenario regression](src/game.rs).
- [x] **P03-014** Tighten lateral handling approximately 20% using validated authored steering rates, retaining older schema-1 catalogs with defaults. Evidence: [tuning](content/catalog.json), [schema tests](crates/rr_content/src/lib.rs).
- [x] **P03-015** Reduce road assistance without pulling the rider to lane zero; expose F6 adjustment and preserve free lane choice. Evidence: [stationary-offset regression](src/vehicle_tests.rs).
- [x] **P03-016** Feed AI and human tick intentions through the same dynamic adapter, retaining AI traffic avoidance and launch grace. Evidence: [controller](src/game.rs), [dynamic grid regression](src/vehicle_tests.rs).
- [x] **P03-018** Investigate the C++ reference's steering, drive/braking, traction, gear, nitro and motion paths at an exact revision, separating source facts from missing calibration data. Evidence: [investigation](docs/research/ROAD_RASH_HANDLING.md).
- [x] **P03-019** Accumulate player steering force while held, unwind on release/reversal, scale the target with speed, and prevent parked sideways driving. Evidence: [pure rules](crates/rr_core/src/steering.rs), [integration tests](src/vehicle_tests.rs). Timing values remain provisional RoadDash tuning.
- [x] **P03-021** Double full-lean response left/right by halving steering buildup/return times and doubling visual bank response, retaining angle/force limits. Evidence: [symmetric rate test](crates/rr_core/src/steering.rs), [full lean/neutral test](src/vehicle_tests.rs).
- [x] **P03-022** Increase full-lean turn strength by 25% in each handling class, with shared profile gain in both driving adapters and unchanged visual bank. Evidence: [left/right comparison](src/vehicle_tests.rs), [verification receipt](docs/testing/HANDLING_CORRECTION.md).
- [x] **P03-017** Preserve selected dry bike mass in abandoned wrecks and clear stale velocity on dynamic remount. Evidence: [mass/recovery regressions](src/vehicle_tests.rs).

</details>

<details>
<summary>Chase camera, speed feel, and input — 13 verified tasks</summary>

- [x] **P04-001** Provide smoothed follow/look-ahead, near/default/far chase views, speed-sensitive FOV, impact shake, and scenery collision avoidance. Evidence: [camera](src/game.rs).
- [x] **P04-002** Provide keyboard throttle/brake/steering, pause/reset, and correct left/right steering in chase-camera space. Evidence: [input and regression tests](src/game.rs).
- [x] **P04-003** Add speed-linked engine pitch and wind feedback. Evidence: [sound](src/sound.rs).
- [x] **P04-005** Add gamepad stick steering/freelook, analog throttle/brake triggers, attack bindings, deadzones, and key/controller rebinding.
- [x] **P04-006** Provide persistent FOV/smoothing/anti-nausea settings; target configurable 60-95 degrees, about 75 degrees default, with optional reduced shake.
- [x] **P04-007** Add readable slip/traction feedback and optional speed lines; allocate the independent on-foot input context.
- [x] **P04-011** Verify camera continuity at 60/120/144 Hz, swept-volume obstacle clearance and safe large-warp snapping using automated scenarios. Evidence: [camera tests](src/camera_tests.rs).
- [x] **P04-012** Preserve malformed/future settings files, reject conflicting bindings, and prevent modal settings input leaking into racing. Evidence: [settings](src/settings.rs), [input tests](src/controls.rs).
- [x] **P04-013** Carry analog triggers into chassis forces and clear input on controller disconnect while retaining keyboard fallback. Evidence: [adapter test](src/vehicle_tests.rs), [device tests](src/controls.rs).
- [x] **P04-015** Historical correction: keep the character upright during steering. This was verified in Part 04, then superseded by the user’s coordinated, input-only bike/rider lean request in P04-016. [Historical receipt](docs/testing/PART_04.md).
- [x] **P04-016** Bank bike and rider together from accumulated steering input only; remove road/chassis bank from rendered roll and preserve the shared human model. Evidence: [bank/road-neutral test](src/human.rs).
- [x] **P04-017** Keep near/default/far camera views close at high speed, eliminate follow-lag zoom-out, and reduce optional speed FOV to three degrees. Evidence: [27 camera scenarios](src/camera_tests.rs), [native receipt](docs/testing/HANDLING_CORRECTION.md).
- [x] **P04-010** Color only racer minimap dots by their shirt palette, sharing the model color source. Evidence: [palette test](src/ui.rs), [shirt colors](src/world.rs).

</details>

<details>
<summary>Riding melee and weapons — 5 verified tasks</summary>

- [x] **RIVAL-WEAPONS-01** Equip a seeded random subset of rivals at race start/retry. Reason: user requests starting weapons on random riders; originating part: 07; dependencies: P05-003, validated weapon content and existing reset/held-socket paths; acceptance: default seven of fourteen rivals armed, player/police excluded, reproducible seed/order-independent selection, reroll only on new grids, retained AI grace/retaliation, drop/recovery and bounded resident visuals; verification: [375 workspace tests, seeded native equipped/held census and isolated entry receipt](docs/testing/random-rival-weapons/README.md). Full arsenal and human balance gates remain open.

- [x] **P05-001** Implement left/right punches, directional range checks, damage, cooldown, simple arm animation, hit sound, and HUD feedback. Evidence: [combat](src/combat.rs), [animation](src/world.rs), [sound](src/sound.rs).
- [x] **P05-002** Test directional damage and a single takedown reward. Evidence: `directional_melee_damages_the_target_and_awards_one_takedown` in [game tests](src/game.rs).
- [x] **P05-003** Add left/right kicks, then one simple held weapon and pickup rules. Evidence: [first-club implementation and actual native keyboard pickup/contact/drop](docs/testing/part07-weapons/README.md), fixed moving contact/LOS/range/AI/drop/crash/reset tests; broad arsenal, grip art, balance and exit gates remain open.
- [x] **P05-009** Require three direct side-by-side hits with no more than three seconds between hits, with reach/side/height/heading/occlusion checks, one target per attack and duplicate-hit protection. Evidence: [core rules](crates/rr_core/src/lib.rs), [melee](src/combat.rs), [regressions](src/game.rs).

</details>

<details>
<summary>Damage, ragdoll, and controllable recovery — 14 verified tasks</summary>

- [x] **P06-001** Trigger physical knockoff from attacks, vehicle contacts, and solid roadside obstacles; maintain rider health and crash state. Evidence: [impacts](src/recovery.rs), [controller](src/game.rs).
- [x] **P06-002** Use separate owner-linked ragdoll, abandoned bike, and on-foot actors; implement falling -> getting up -> assisted run -> right bike -> remount. Evidence: [recovery](src/recovery.rs).
- [x] **P06-003** Provide an 11-body jointed ragdoll, CCD, friction/restitution, collision filtering for the hidden riding body, and a solid on-foot capsule with step/slope handling. Evidence: [recovery](src/recovery.rs).
- [x] **P06-004** Follow the physical torso and on-foot rider with the camera; allow traffic/rivals to knock a recovering rider down again without duplicate ragdolls. Evidence: [camera](src/game.rs), recovery-camera and repeat-knockdown tests.
- [x] **P06-005** Provide impact/footstep cues and verify the rendered crash/get-up/run/remount sequence. Evidence: [sound](src/sound.rs), [render check](src/verification.rs).
- [x] **P06-014** Preserve current crash momentum without synthetic upward launch and visibly separate the rider from the riderless wreck. Evidence: [crash tests](src/game.rs), [recovery](src/recovery.rs), [native receipt](docs/testing/PARTS_00_01.md).
- [x] **P06-015** Remount against the actual fallen bike collision shape, including sideways, upside-down and vertical poses, without the runner pushing it away. Evidence: twelve automated approaches in [game tests](src/game.rs) and native recovery smoke.
- [x] **P06-016** Apply post-remount protection to shoulder damage so recovery does not immediately drain health. Evidence: end-to-end recovery regression in [game tests](src/game.rs). Historical behavior: P03-013 now removes grass-only damage entirely.
- [x] **P06-017** Replace universal ball-joint limits with anatomical stops, directional hinges and bounded passive tissue resistance; verify 100 high-speed drops without detached joints or twisted hinge axes. Evidence: [articulation](src/recovery.rs), [stress test](src/game.rs).
- [x] **P06-018** Make fallen bikes slide on steep solid terrain while retaining flat-road stopping friction. Evidence: [slope contact friction](src/recovery.rs), [ramp regression](src/game.rs).
- [x] **P06-019** Classify motorcycle wipeouts by relative closing speed: >=50 km/h longitudinal or substantial side impact; lighter contacts nudge without universal launch/knockoff. Evidence: [severity rules](crates/rr_core/src/lib.rs), [contact tests](src/game.rs).
- [x] **P06-020** Add distinct pedestrian/cow ragdolls with direct-hit and solid-impact paths, an eight-actor budget, safe delayed standing and complete reset cleanup. Evidence: [NPC systems/tests](src/npc.rs), [native actor capture](docs/testing/PART_03.md).
- [x] **P06-022** Launch a mounted biker above cows/pedestrians using obstacle-height and mass-aware clearance impulses; preserve horizontal approach momentum and civilian ragdolls. Evidence: [six clearance cases](src/vehicle_tests.rs), [measurements](docs/testing/part-04/hazard-clearance.json).
Historical note: P06-022 records the earlier verified clearance-jump request. The latest user request supersedes that behavior under COLLISION-02: no scripted collision launch. The old receipt remains history.

- [x] **P06-021** Treat sidewalks as rideable support so low curb contact raises the bike instead of causing an obstacle wipeout. Evidence: [suspension](src/vehicle.rs), [curb-transition test](src/vehicle_tests.rs).

</details>

<details>
<summary>Race rules, HUD, and results — 3 verified tasks</summary>

- [x] **HUD-INSTRUMENTS-01** Consolidate speed and RPM in a bottom-right race cluster for easier reading. Part 15, depends on the race HUD and bike telemetry. Accept a speed arc with centered speed and configurable units, and an engine RPM bar that also responds to stationary countdown revs. Verify the native HUD and independent speed and RPM inputs. [Evidence](docs/testing/hills-shimmer-hud/REPORT.md).
- [x] **P07-001** Implement countdown, laps/progress standings, race clock, speed/armor/nitro readouts, minimap, results/payouts, and restart. Evidence: [race](src/game.rs), [HUD](src/ui.rs).
- [x] **P07-002** Persist basic race count, wins, credits, and personal-best time; test one-time finish rewards and restarting. Evidence: [profile and finish tests](src/game.rs).

</details>

<details>
<summary>AI racers, traffic, and police — 4 verified tasks</summary>

- [x] **P08-001** Populate seven rival racers with curve-speed planning, lane changes, traffic avoidance, attacks, and recovery through the shared recovery system. Evidence: [AI controller](src/game.rs), [recovery](src/recovery.rs).
- [x] **P08-002** Populate two-way civilian traffic with solid vehicle colliders. Evidence: [traffic setup/update](src/game.rs).
- [x] **P08-006** Add police patrol, violation assessment, chase/intercept/bust, loss of target, and return-to-patrol states with testable transitions. Evidence: [resident police implementation, deterministic transitions, safe contact/priority and native all-state bust/escape/retry](docs/testing/part08-police/README.md). This verifies the narrow police-state requirement; bespoke art, moving-foot capture, discretionary encounters, human fairness and full offline/performance exit gates remain open.
- [x] **P08-011** Treat crossing traffic as an explicit wipeout hazard with continuous/all-type contacts, including a moving car striking a stopped bike. Evidence: [four physical collision cases](src/vehicle_tests.rs).
- [x] **P08-010** Use American right-hand traffic lanes and separate one-way cross-traffic lanes; stop automatic AI fights/weaving during grid launch. Evidence: [traffic](src/game.rs), [cross streets](src/environment.rs), [grid tests](src/vehicle_tests.rs).

</details>


<details>
<summary>Collision heading, velocity and energy corrections — 3 verified tasks</summary>

- [x] **COLLISION-01** Keep mounted heading input-owned through contacts. Reason: contact spin steers the bike; part: 01; dependencies: dynamic chassis and fixed input; acceptance: neutral input cannot acquire collision yaw, gradual intended steering and recovery still work; verification: repeated spin at 30/60/120 Hz, handling/camera regressions and native smoke.
- [x] **COLLISION-02** Remove scripted collision launches and spawn spin. Reason: latest request supersedes civilian clearance jumps; part: 01; dependencies: separated rider/wreck and civilian knockdowns; acceptance: zero added upward/spin velocity at entry, gravity-led wreck toppling, civilian momentum sharing and working recovery; verification: six civilian/bike-class cases, entry snapshots, slope/toppling tests and native actor/race smoke.
- [x] **COLLISION-03** Apply measured arcade vehicle speed loss and a dissipative crash envelope. Reason: player/AI crashes reverse or gain energy; part: 01; dependencies: pre-contact samples and physical body mass/inertia; acceptance: 120 km/h rider versus either direction of 40 km/h car seeds 80 km/h forward, never negative retained speed, no added aggregate energy beyond gravity or reverse crash centre-of-mass motion; verification: player/AI directional cases, kinetic/potential/rotation budget checks, cross-traffic contacts and native recovery.

- [x] **COLLISION-04** Separate fallen rider/wreck ride-over contacts from mounted wipeouts. Reason: any detached limb or bike triggered another crash; part: 01; dependencies: separated bodies and contact events; acceptance: solid downed contacts do not script another wipeout, low shapes support passage, mounted glances nudge, standing runners and car crashes remain functional; verification: player/AI and own/foreign body matrix in both crash modes, physical wreck traversal, full regressions and native crash/recovery smoke. [Evidence](docs/testing/contact-routing/README.md).

- [x] **PROP-01** Deliver exhaustive scoped world-prop reference extraction and review infrastructure. Reason: the building workflow must extend to all roadside props and actors without hidden exclusions; originating part: 05; dependencies: local source resources and building catalog; acceptance: every indexed CEL in all families, five vehicle libraries and global CELs is accounted for, stable IDs/aliases/views retained, labeled 3×2 sheets/searchable gallery and explicit rebuild stages; verification: [4,172 source CELs, 1,310 images, 597 review banks, 105 sheets, independent coverage/image/zip validation and browser checks](docs/testing/prop-catalog/README.md). This verifies extraction, not completed prop models or production art.

- [x] **PROP-02** Deliver source-mapped draft volumetric prop exports and an isolated GLB inspector. Reason: move the full bitmap catalog into editable 3D authoring; originating part: 05; dependencies: PROP-01 and the 369-ID concept queue; acceptance: all IDs have actual volumes, three reduced geometry LODs, original self-contained materials, editable category sources, independently re-imported render proofs and a working native viewer; verification: [binary/LOD/material/ID checks, authoring regressions and native smoke](docs/testing/prop-meshes/README.md). This closes draft export infrastructure only; V2-05-002 retains concept fidelity, finished art, rigs, collider/placement and performance gates.
- [x] **PROP-03** Apply selected draft props in the playable maps. Reason: connect the 3D catalog to gameplay; originating part: 05; dependencies: PROP-02, existing traffic/NPC/physics and city reservations; acceptance: working moving/cross traffic, trees/lamps, clear sidewalk/parallel-street sockets, consistent human/cow visuals through knockdown, independent preserved body definitions and momentum, validated LOD skins, native survey and recovery smoke; verification: [integration tests, actual-game screenshots and selected-ID receipts](docs/testing/props-in-game/README.md). This verifies development integration, not all 369 banks placed or final art/performance/release approval.


[Verification and limitations](docs/testing/COLLISION_RESPONSE.md).

</details>

<details>
<summary>Animation foundations and initial playback — 5 verified tasks</summary>

- [x] **V2-02-004** Investigate animation, IK and active-ragdoll repositories. Evidence: [five pinned source comparisons, licenses and compatibility](docs/research/ANIMATION_AND_RAGDOLL.md); no library or source imported.
- [x] **ANIM-01** Deliver the first reviewable static pose catalog and authoring validator. Reason: Animation A needs reproducible review assets before playback; originating part: 02; dependencies: existing authored rider/bike/contact rig; acceptance: 247 numbered draft candidates across 27 use cases, offline gallery, editable single-frame pose assets and independent connected-rig/contact validation; verification: [140 Rust / 14 Python tests, all-pose Blender round trip and gallery review](docs/testing/ANIMATION_A.md). This completes the review infrastructure, not pose approval or final animation coverage. V1 semantic labels were rejected and are superseded by the context-first trace below.

- [x] **ANIM-05** Recover source-ordered action/phase/view context before reconstruction. Reason: V1 misclassified inspection-helper slots; originating part: 02; dependencies: supplied retail build and pinned reference selectors; acceptance: all 104 bank/code slots, 194 ordered descriptors and 371 sprite-slot usages include semantic IDs, mirror/view variants, controls, timing counters and explicit fallbacks/unknowns; verification: independent decoder versus separately compiled reference (194 descriptor/rear matches), reproducible metadata and semantic/bounds tests. [Corrected catalog and limits](docs/animation/context/README.md).
- [x] **ANIM-07** Correct torso and support motion in the source-linked mounted action keys. Reason: limb-only poses missed the original silhouettes; originating part: 02; dependencies: ANIM-05 and shared authoring contacts; acceptance: punch lean/target look, raised kick hips/released seat, full-body tuck and mirrored phases, with retained fixed-length support contacts; verification: 138 static Action reloads, 20 Python tests and regenerated labeled review renders. [Evidence and art limits](docs/testing/ANIMATION_B.md).
- [x] **ANIM-08** Integrate the first full-body normal/tuck/turn/combat/recovery clip set. Reason: static keys need continuous presentation; originating part: 03; dependencies: ANIM-07 and existing visual skin adapter; acceptance: 36 keys / 13 clips, current-pose action entry/exit, steering-only turns, reference-informed tuck selection, held-contact constraints, pause/crash interruption and pickup space handoff without physical writes; verification: Rust sampler/state/contact/parity tests, nine authoring GIFs and native crash/remount/finish smoke. [Evidence and remaining production gates](docs/testing/ANIMATION_B.md).
</details>

<details>
<summary>Biomechanical ragdoll comparison — 4 verified tasks</summary>

- [x] **RAG-01** Audit the current rig and five requested biomechanics references. Reason: the existing system already had limits and must be diagnosed before replacement; originating part: 03; dependencies: current source/lockfile and reference source access; acceptance: actual joint/CCD/mass/bind/control causes, five pinned source and license decisions, no unlicensed imports; verification: [investigation](docs/research/RAGDOLL_BIOMECHANICS.md), repository register and ADR-036.
- [x] **RAG-02** Implement the 16-body anatomical articulation and passive resistance. Reason: wrists/ankles/split spine and bounded resistance were missing; originating part: 03; dependencies: RAG-01 and native Rapier; acceptance: calibrated local frames, elbow/knee hinges, bounded neck/spine/shoulders/hips/wrists/ankles, safe quaternion chart, 70 kg distribution/shape inertia, persistent passive motors and predictive collision; verification: native joint/torque tests and [nine dual-mode fixtures](docs/testing/ragdoll/lab-results.json). Original eleven-body control remains selectable.
- [x] **RAG-03** Integrate capped muscles and coherent crash release. Reason: crash states lacked smooth loss of strength and animation/spin handoff; originating part: 03; dependencies: RAG-02 and animation bind frames; acceptance: configurable native PD pose tracking, bracing/ejection/tumble/rest curves, bind-calibrated initial pose with coincident anchors, COM/pre-impact spin preservation, unchanged ejection events, no forced upright motion and natural sleep; verification: pose-hold/external-force/state/bind/momentum tests, bounded energy and 15-rider settling results in [report](docs/testing/RAGDOLL_BIOMECHANICS.md).
- [x] **RAG-04** Deliver the reproducible ragdoll comparison and tuning tools. Reason: the overhaul must be reviewable before merging; originating part: 03; dependencies: RAG-02/03; acceptance: central validated JSON, F7 shape/axis/limit/motor diagnostics, nine headless and native scenarios, B/reset baseline comparison, native clips and recovery/actor regressions; [automatic launch selection](docs/testing/ragdoll/default-launch/README.md) with explicit baseline override (2026-11-02); verification: 164 Rust tests, 20 tooling tests, native comparison/race/actor smoke, build/Clippy/format/audit [receipts](docs/testing/ragdoll/receipt.json).
- [x] **RAG-07** Integrate the approved biomechanical rig with current City Run, props and contact routing. Reason: comparison branch predates the live race; part: 03; dependencies: RAG-04, CITYGEN-01, PROP-03, COLLISION-04; acceptance: automatic new mode, explicit original baseline, current human/cow skins and recovery, original-crash direction policy retained; verification: [200 Rust tests, native paired race/actor/view and 18 lab runs](docs/testing/ragdoll/integration/README.md). User authorized merge on2026-11-06; distal art and broad performance gates remain open.
- [x] **RAG-08** Strengthen passive hip/knee resistance and constrain inward leg crossing. Reason: user reported crossing knees and loose legs; part: 03; dependencies: RAG-02/07; acceptance: mirrored hip adduction/twist limits, persistent stronger leg motors, knees remain separated under paired inward torque, improved equal-load deflection and bounded high-speed settling; verification: [physical knee-load/separation tests and native settled capture](docs/testing/ragdoll/integration/README.md). Baseline control articulation remains selectable.
- [x] **COLLISION-05** Hop over rear/downed rider and bike contacts without ejecting the attacking rider. Reason: user requested ramp-like arcade contacts; part: 01; dependencies: COLLISION-04; acceptance: bounded speed-gated hop, fast rear hit knocks target down, downed/runner impacts push or knock target over, own bodies and tiny taps excluded, repeated limb hits deduplicated by cooldown, head-on/car behavior retained; verification: [both entity orders, actual dynamic contacts, no duplicate bodies and native recovery tests](docs/testing/ragdoll/integration/README.md). This user-requested hop supersedes the earlier no-launch policy for these contact classes only. Upright rear hops are superseded by COLLISION-06; downed-body/wreck hops remain.


</details>



<details>
<summary>Architectural district organization — 1 verified task</summary>

- [x] **DISTRICT-01** Organize all 146 modeled IDs into district/support sets and original-course eligibility indexes. Reason: procedural scenery needs coherent local pools instead of a global random mix; originating part: 04; dependencies: complete draft mesh catalog and local resource research; acceptance: exactly one primary group per ID, five measured course-family views, labeled previews, canonical mesh links and explicit evidence/inference separation; verification: [146 name matches, 13 groups, 438 unchanged linked LODs, parser/coverage tests](docs/testing/building-districts/README.md). District placement and transitions remain under V2-04-003.

</details>

<details>
<summary>Playable generated city — 1 verified task</summary>

- [x] **CITYGEN-01** Assemble full-depth buildings from the modeled facades and generate the playable 5.3 km City Run. Reason: district catalogs need a real race-world implementation rather than another isolated preview; originating part: 04; dependencies: DISTRICT-01, geometric facade assets, shared physics/recovery; acceptance: complete facade/roof/rear/end assemblies, coherent districts, exact 5,300 m open race, solid support/buildings, all 15 grid starts, working recovery/restart/checkpoints/finish, preserved Valley fallback; verification: [deterministic bake, per-building Rapier rays, foot routes, all gates, native city and Valley smoke, nine actual-game survey views](docs/testing/city-5300/README.md). Production fidelity, fine collision/art review and broad performance/platform acceptance remain V2-04 gates.

</details>

<details>
<summary>Racer decision follow-up — 4 verified tasks</summary>

- [x] **RFU-AI-03** Target the closest rider ahead, pursue beyond10m and seek moving side-by-side combat inside10m. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: eligible targets, stable side and bounded speed matching; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). Verified: deterministic targeting/hysteresis, equal-station ordering, moving-speed intent and physical pair/chain regressions; 647 integrated workspace tests and strict code/build/audit gates pass. Broader gameplay balance remains RFU-AI-01/02/06 and AI-11.

- [x] **RFU-AI-04** Race cleanly while leading until another rider approaches within10m. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: rear engagement never creates braking feedback; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). Verified: deterministic targeting/hysteresis, equal-station ordering, moving-speed intent and physical pair/chain regressions; 647 integrated workspace tests and strict code/build/audit gates pass. Broader gameplay balance remains RFU-AI-01/02/06 and AI-11.

- [x] **RFU-AI-05** Trace leading-killer/follower braking through target, pace and avoidance. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: reproducible diagnostics distinguish combat matching from obstacle stops; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). Verified: deterministic targeting/hysteresis, equal-station ordering, moving-speed intent and physical pair/chain regressions; 647 integrated workspace tests and strict code/build/audit gates pass. Broader gameplay balance remains RFU-AI-01/02/06 and AI-11.

- [x] **RFU-AI-07** Define combat, passing, avoidance and race-progress priorities. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: explicit radius, eligibility, target/side hysteresis and forward preference; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). Verified: deterministic targeting/hysteresis, equal-station ordering, moving-speed intent and physical pair/chain regressions; 647 integrated workspace tests and strict code/build/audit gates pass. Broader gameplay balance remains RFU-AI-01/02/06 and AI-11.

</details>

</details>

<a id="part-01"></a>

### Part 01 — Remaining handling, crash response and runtime corrections

<details open>
<summary>44 remaining requirements — expand checklist</summary>

[Initial Epic 01 five-agent correction pass](docs/testing/epic01-2026-12-02/REPORT.md) fixed nearby combat target continuity, bodyless-terrain recovery support, mounted NPC contact/respawn lifecycle and stale remount input after settings. Its [81-requirement inspection](docs/testing/epic01-2026-12-02/VERIFICATION.md) is historical: no requirements were completed by that inspection. The continued implementation below owns current acceptance evidence.

Historical frozen0e41463a checkpoint: integrated checks pass760 application/727 offline,234 core/74 content/22 Python and all required builds/lint/audit. Direction-aware captured-stall production-planner qualification passes; original native replay and current-map controls remain pending at that checkpoint. Published9d Windows test snapshot failure is preserved with a reviewed test-only portability correction; its new committed CI was pending. Current evidence follows below.

[Continued Epic 01 implementation](docs/testing/epic01-completion/REPORT.md) verifies37 of the original81 requirements plus REG-STATIC-01 and REG-RAGDOLL-01;44 original requirements remain. Scoped V2-01-007 research/evaluation and RFU-MOUNT-01/03 support, cow gait and desert patrols are now verified from reviewed evidence and current D0 all-ten-command software/passive gates (804 application/771 offline,235 core/74 content/22 Python). Three distinct desert patrol windows pass480 current hoof rows each and six reviewed native images; the separate six-case matrix remains failed at crossing6 inactivity, with7 unrun in that original matrix; a separate original7 continuation passes1500 rows/five reviewed captures. RFU-MOUNT-02 now meets literal technical scope on fresh main c801/d49: both original hit60 rigs pass physical lifecycle/recovery with actually reviewed visible first horse and later cowboy; all ten commands pass808 application/775 offline,235 core/74 content/22 Python. Earlier D0 invisible-horse captures and Cow whole-case failures remain failed. Original arrival, Cow-impact, full25/crossing and camera failures remain preserved. No new IDs;299 verified/353 open globally. Epic01 remains in progress; human, reference-parity, full-course, recovery and matched performance gates remain open. Both current c801 Metropolis routes now pass original unteleported retained-finish/solid-stopped-run-out with zero exceptional rescues; AI-METRO-01 technical sharing is verified, with real long rival stops retained under open queue/balance gates. A new [Assisted resident-support regression](docs/testing/epic01-completion/surf03-assisted-admission-c801/README.md) reproduces a0.677m shoulder burial after one fixed tick from a valid pose; private correction work is unpromoted and RFU-SURF-03 remains open.




- [ ] **CROSS-IMPACT-01** Make live crossing actors and herd cattle crashable with ragdoll response. Reason: crossing cattle were excluded and other actors yielded to mounted bikes; part:01; dependencies: NPC knockdowns, herd contacts and accepted crash recovery; acceptance: solid live actors, both cow and rider fall at speed, mounted cowboy separation, bounded cleanup and signed vehicle carry including 120 versus 60; verification: domain and both-adapter contact tests plus native recovery smoke and full-course review. [Evidence](docs/testing/crossing-impacts-combat/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).



- [ ] **AI-SHARED-SCAN-01** Share static obstacle discovery across the race field. Reason: the busy Hills forecast makes hundreds of obstacle sweeps per fixed tick; part: 01; dependencies: RFU-AI-01 and PERF-08; acceptance: one shared discovery scan per active tick with conservative clearance and fewer exact casts; verification: geometry, physical queue and native matched reports. [Evidence](docs/testing/shared-rival-obstacles/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).


- [ ] **AI-HARD-01** Preserve the former Normal rival pace as Medium and offer a faster Hard. Reason: Medium race ended with a 16-second lead; part: 01; dependencies: AI-NORMAL-01 and normal race controls; acceptance: saved preference migration and a competitive Hard field; verification: settings, 175 km/h drive ceiling, bounded corner and matched human finish tests. [Hard speed and combat](docs/testing/hard-ai-combat/REPORT.md). [Evidence](docs/testing/race-performance-hard-world/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).



- [ ] **FEEL-DOWNED-01** Broaden downed rider/wreck ride-over contact and double its hop height. Reason: user reports tight downed contacts and weak lift; part:01; dependencies: accepted ride-over response; acceptance: swept bounded margin, own-body/scenery exclusions, audible cooldown-limited contact, bounded arcade hop with preserved horizontal speed per ADR199 and unchanged upright rear-contact/rig policy; verification: core hop-height tests, physical contact/recovery regressions and native playtest. In progress: [implementation and evidence](docs/testing/menu-combat-polish/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).



- [ ] **PERF-START-01** Bound repeated AI static work and finish initial scene expansion before play. Reason: startup expands the world and subsequent CPU hitches coincide with repeated collision forecasts; part:01; dependencies: existing loading/readiness, AI forecasts and performance logs; acceptance: exact per-rider/per-tick static-query reuse, no stale safety results, complete scene instances/materials plus settled mesh frames before menu, matched cache-enabled/disabled work/timing and authoritative-state comparison, native recovery and checks; partial: early sampled states match with fewer casts; later native trajectories diverge, so sustained matched profiling stays open; verification: [source-matched profiler receipts](docs/testing/hills-weaving-startup/REPORT.md). Full nonblocking generation, GPU and broad hardware/loading gates remain RFU-PERF-01/02/04. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **RFU-ENGINE-02** Port rendering, scenes, UI, shaders, assets and the fixed physics adapter to Bevy 0.20. Reason: 0.18–0.20 have breaking APIs and Rapier solver changes; part: 01; dependencies: RFU-ENGINE-01; acceptance: all existing maps, facade lifecycle, save/control/audio/recovery paths and the accepted velocity-muscle/default and eleven-body baseline rigs work without intentional physics retuning; verification: strict tests/build, all-map native/LOD/survey checks and paired recovery/NPC regressions. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-ENGINE-03** Establish whether the upgraded engine improves RoadDash performance before replacing the baseline. Reason: upstream renderer benchmarks do not measure this game and physics remains a material CPU cost; part: 01; dependencies: RFU-ENGINE-02 and frozen old-engine controls; acceptance: matched cold-load and warm-frame CPU/GPU measurements for Hills and Metropolis, visual parity and no material regression; verification: recorded native comparison, hardware and human review. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-RACE-03** Make first place catchable while giving rivals a stronger, safe grid launch. Reason: latest Hills playtest reaches seventh quickly but cannot reliably catch the lead pack; part:01; dependencies: shared vehicle physics, RFU-AI-09 and race setup; acceptance: full-course human race balance and safe launch without collision or launch queues, no positional rubber band; verification: matched native launch/finish receipts and human race review. The earlier player-relative 5 km/h ceiling is superseded by RFU-RACE-04. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-RACE-04** Use full launch throttle and a 155 km/h rival ceiling. Reason: player reaches seventh almost immediately while front rivals remain hard to catch; part:01; dependencies: RFU-RACE-03, shared vehicle adapter and safety planner; acceptance: each rival requests 100% throttle for the first five racing seconds whenever drive is permitted, rival physical and AI speed ceilings agree at 155 km/h, player/police limits and safety braking stay intact; verification: pure cap/intent tests, dynamic grid fixture, native launch and full-race review. Historical 155 km/h ceiling superseded by the latest user request and AI-PACE-01; retain the safe full-throttle launch, but use the bike-class ceiling. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-COMBAT-02** Assign five persistent fighters that pursue the next nonfighter ahead, drop downed targets immediately, and make all other rivals retaliate after confirmed contact. Reason: too few fights are visible; part:01; dependencies: RFU-AI-09, contact events and roster reset; acceptance: exact five identities, acquire the next moving nonfighter ahead within reachable neighboring lanes and retain it through a short nearby overtake (AI-ENGAGE-01), no speed-matching stop loop, deterministic response/restart and physically confirmed attacks; verification: pure decision tests, native fight/contact counts and full-race queue review. Hard additionally admits close moving strikes from other rivals. [Hard speed and combat](docs/testing/hard-ai-combat/REPORT.md). This supersedes the RFU-AI-10/11 role-free and 50/50 proposals without deleting their history. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-SKY-05** Put more spatial cloud banks into Hills, Metropolis and Valley. Reason: clouds look too sparse or remain in the flat backdrop; part:01; dependencies: shared WESL cloud material and RFU-SKY-04 budget; acceptance: moving-camera parallax and route-wide coverage with frustum-limited cost; verification: bank/height tests, three-map native views and matched release GPU/frame measurements. Partial: Hills banks now spread over both sides of the route at varied heights. [Hills evidence](docs/testing/hills-cloud-field/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-WILD-06** Bring herds into view and give later Hills animal groups real road crossings. Reason: scenic herds are too remote and never create roadside encounters; part:01; dependencies: RFU-WILD-01..04, cow knockdown and traffic interaction; acceptance: bounded visible groups, solid timed crossing hazards, no static prop overlap and no new per-frame herd allocation; verification: authored swept paths, native contacts, both-rig recovery and matched cost. This supersedes RFU-WILD-04's off-road-only policy for authored crossing groups. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-GROUND-01** Make grass visually denser in Metropolis and Hills without breaking paths or the frame budget. Reason: open ground looks bare; part:01; dependencies: visual-only grass batches and RFU-ENGINE-03; acceptance: thicker near blades and longer readable Hills verge with unchanged collision and bounded batches; verification: generated geometry/census, native near/far views and matched release frame cost. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-GROUND-02** Improve desert sand shading and animate restrained, sand-coloured translucent dust without onset popping. Reason: flat sand and abrupt opaque dust reduce visual quality; part:01; dependencies: Hills authored sand surface and fixed dust pool; acceptance: smooth terrain colour variation, fading/rotating drift, lower alpha, no paved-road emission and no late meshes; verification: pure alpha/placement tests, temporal native views and matched frame cost. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-GROUND-03** Give Hills western and desert terrain finer original surface detail and dust that matches local sand, keeps a stable footprint and fades into view and behind the player. Reason: flat sand, a mismatched plume tint and expanding dust distract from riding; part:01; dependencies: RFU-GROUND-02, resident ground mesh and fixed dust pool; acceptance: deterministic repeated detail uses no imported media or extra terrain draws, dust samples the ground palette at emission, remains fixed size and fades with time/rear distance; verification: texture/palette and alpha tests, temporal native western/desert views and matched frame cost. Partial: procedural texture and bounded dust update integrated; visual/performance review open. ADR183 adds coarser road aggregate, mottled meadow and rock on steep Hills faces. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-HILLS-04** Improve the later Hills course pacing beyond the western town. Reason: the last half lacks memorable encounters and landmarks; part:01; dependencies: RFU-WILD-06, RFU-GROUND-02, Hills dressing and traffic; acceptance: distinct roadside beats through the desert without blocking the route or losing performance; verification: full-course human ride, station-by-station scene survey and matched release cost. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-HILLS-05** Halve imported Hills city pedestrian density for the next playtest. Reason: latest feedback says the city pedestrian population pops too much; part:01; dependencies: RFU-HILLS-02 and source city slice placement; acceptance: retain a deterministic alternating half of authored city walkers while keeping crossings and collision for retained walkers, without changing Metropolis; verification: exact city pedestrian census, native street traversal and full-course balance review. This latest density request supersedes the earlier Hills-city count target in RFU-HILLS-02; confirm whether visible spawn distance also needs tuning. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-TRAFFIC-03** Make ordinary civilian cars encounter and pass slower Hills tractors and semitrailers. Reason: sparse same-direction starts leave cars trailing heavy vehicles without visible overtakes; part:01; dependencies: RFU-TRAF-01–04, HILLS-09 and solid traffic collision; acceptance: collision-clear starts lead to physical opposing-lane passes when oncoming motor traffic permits, with no teleport or collision exemption; verification: core horizon/abort rules, physical car/heavy and oncoming fixtures, native Hills fleet survey and human traffic review. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-AI-09** Let rival riders choose any usable line across road, sidewalk and a narrow clear verge near buildings. Reason: an outbound lane gate still makes queues pile up; part: 01; dependencies: AI-QUEUE-02, physical road/sidewalk geometry; acceptance: no racer right-side restriction, no building/solid overlap, bidirectional and branch-aware passing with traffic collision checks; verification: pure planner and physical/native blocked-lane cases on Hills and Metropolis. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-AI-10** Replace fixed racer/killer roles with racing and opportunistic nearby strikes. Reason: role pursuit causes two attackers to slow one another to a stop; part: 01; dependencies: RFU-AI-09 and existing combat contact rules; acceptance: all rivals keep race pace without a chase target, nearby eligible riders may be struck, no role label or permanent hostility; verification: pure decisions, attack-contact and native queue trace. Current policy: RFU-COMBAT-02 supersedes this historical role-free proposal with five persistent fighters; preserve this ID/history and the remaining full-race progress and balance gates. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-AI-11** Choose a bounded fight-or-flee response after each confirmed hit. Reason: retaliation should depend on the incident rather than a fixed rider class; part: 01; dependencies: RFU-AI-10; acceptance: a deterministic, reproducible 50/50 incident decision, fight only within contact range, flee at race pace, no speed matching or stop cycle; verification: incident/replay tests and paired native queue/full-race checks. Current policy: RFU-COMBAT-02 supersedes universal 50/50 retaliation with confirmed nonfighter retaliation; preserve deterministic incident/replay and full-race balance acceptance. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-SURF-01** Give sand the strongest driveable-surface speed penalty. Reason: issue29 reports insufficient sand slowdown; part: 01; dependencies: shared handling/Surface contract; acceptance: lower matched-grade acceleration and sustained speed than asphalt, dirt, gravel and grass, with stronger coasting slowdown; verification: both physical adapters, same bike/input/grade, native authored terrain and player-feel review. [Implementation/evidence](docs/testing/sand-speed/REPORT.md). Integrated flat-grade adapter and exact-binary native functional checks pass; human feel and broader hardware/performance acceptance remain open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-SURF-03** Preserve predictable sand entry, exit and reverse. Reason: a hard speed clamp or excessive resistance can trap riders; part: 01; dependencies: RFU-SURF-01/02; acceptance: gradual energy loss, recoverable road pace, forward/reverse and AI traversal with accepted rigs unchanged; verification: adapter entry/exit/reverse regressions, native both-rig recovery and player-feel review. [Evidence](docs/testing/sand-speed/REPORT.md). Integrated adapter reverse/entry/exit/AI and both-rig native recovery checks pass; steep-uphill parking reverse and human feel remain open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-PERF-01** Measure and reduce Hills and Metropolis loading. Reason: issue25 reports excessive startup; part:01; dependencies: existing course construction/readiness; acceptance: repeated cold/warm samples separating generation, assets, collision, construction and playable readiness, fewer measured seconds with unchanged content/collision; verification: stage profiles, matched native runs and geometry/recovery regressions. Controlled cold-asset/warm repeats and both-rig/map recovery pass; see docs/testing/issue25-performance/REPORT.md. Partial: [Hills projection index](docs/testing/issue25-projection/REPORT.md) reduces matched warm readiness 25.86→8.25s with identical structural survey fields; final combined native surveys pass. Full cold-boot/presentation timing, combined-source recovery and broader hardware remain open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **RFU-PERF-04** Evaluate offline baking/caching, streaming, instancing, culling and bounded simulation against measured bottlenecks. Reason: issue25 requests substantial performance improvements; part:01; dependencies: RFU-PERF-01/02 and preserved world/physics contracts; acceptance: measured gains without removing resident hazards, source identities or required content; verification: matched profiles, deterministic geometry/collision and long-route recovery/streaming checks. Partial: [bounded Hills route index](docs/testing/issue25-projection/REPORT.md) is a measured spatial-pruning step; broader offline-bake/streaming/instancing and long-route acceptance remain open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **RFU-AI-01** Seek overtaking opportunities and race progress around slow/stopped riders. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: stopped-player followers must pass when a reachable route exists; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). The city/guardrail-integrated branch passes 647 tests, strict checks, locked builds and a release Metropolis race with both recovery rigs. Avoidance-driven stops up to 33 sampled seconds, all-map lane behavior, quiet cost and human balance remain open. A bounded station-3040 follow-up traced a real oncoming car and an occupied rear merge; an outbound-refuge candidate reduced sampled Riding zero-plan stops 20→14 over matched 7,500-frame native windows, while rider 1/11 queues still occurred. Keep this requirement open; [paired receipts](docs/testing/issue26-racer-ai/native-queue-3040-after/README.md) remain partial. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **RFU-AI-02** Let racers and killers choose any physically drivable lane, including a clear opposite lane for passing, then merge back after a committed pass. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: predict outbound/return clearance, yield to oncoming/rear obstacles and preserve collision; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). The city/guardrail-integrated branch passes 647 tests, strict checks, locked builds and a release Metropolis race with both recovery rigs. Avoidance-driven stops up to 33 sampled seconds, all-map lane behavior, quiet cost and human balance remain open. A bounded station-3040 follow-up traced a real oncoming car and an occupied rear merge; an outbound-refuge candidate reduced sampled Riding zero-plan stops 20→14 over matched 7,500-frame native windows, while rider 1/11 queues still occurred. Keep this requirement open; [paired receipts](docs/testing/issue26-racer-ai/native-queue-3040-after/README.md) remain partial. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).




- [ ] **RFU-AI-06** Remove mutual-killer braking and multi-rider combat queues. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: bounded progress in passable scenarios and legitimate yielding in sealed corridors; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). The city/guardrail-integrated branch passes 647 tests, strict checks, locked builds and a release Metropolis race with both recovery rigs. Avoidance-driven stops up to 33 sampled seconds, all-map lane behavior, quiet cost and human balance remain open. A bounded station-3040 follow-up traced a real oncoming car and an occupied rear merge; an outbound-refuge candidate reduced sampled Riding zero-plan stops 20→14 over matched 7,500-frame native windows, while rider 1/11 queues still occurred. Keep this requirement open; [paired receipts](docs/testing/issue26-racer-ai/native-queue-3040-after/README.md) remain partial. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).


- [ ] **RFU-AI-08** Add reproducible scenario and decision receipts. Reason: issue26 follow-up reports stopped racer/killer queues; part: 01 (NPC/combat06/07 integration); dependencies: AI-10, AI-QUEUE-02, shared vehicle controls and performance baseline; acceptance: headless rules/physical cases plus native full-race and measured cost evidence; verification: [rules, physical regressions and native decision receipts](docs/testing/issue26-racer-ai/REPORT.md). The city/guardrail-integrated branch passes 647 tests, strict checks, locked builds and a release Metropolis race with both recovery rigs. Avoidance-driven stops up to 33 sampled seconds, all-map lane behavior, quiet cost and human balance remain open. A bounded station-3040 follow-up traced a real oncoming car and an occupied rear merge; an outbound-refuge candidate reduced sampled Riding zero-plan stops 20→14 over matched 7,500-frame native windows, while rider 1/11 queues still occurred. Keep this requirement open; [paired receipts](docs/testing/issue26-racer-ai/native-queue-3040-after/README.md) remain partial. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **AI-QUEUE-02** Resolve multi-rider slow queues with safe committed overtakes and escape from blocked approaches. Reason: user observes racers piling up despite the earlier single-queue fix; part: 01; dependencies: traffic avoidance and shared vehicle controls; acceptance: multiple rivals make progress around slower traffic when a reachable gap exists, without entering sidewalks or bypassing collision; verification: deterministic multi-rider physical regression and native queue observation. Implemented; four-rider physical regressions pass, dedicated rendered queue/human balance review remains open. Civilian circular-wait correction and verification are tracked in [traffic stall follow-up](docs/testing/traffic-stall/README.md); legitimate obstacle yielding is retained. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).



- [ ] **CAST-AI-01** Use the approved portrait cast for race names, description-based equipment and distinct driving/combat traits. Reason: dossiers and race opponents were disconnected; part: 01; dependencies: AI-12, WEAPON-MODELS-01; acceptance: stable save IDs, fourteen distinct active opponents with matching dossier names/loadouts, bounded lane decisions, safe reverse recovery and obstacle-aware mounted/on-foot escapes; verification: cast/core tests, real dynamic reverse fixtures and native races; human balance remains open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).





<!-- DEVELOPMENT_PASS_01 -->
<details>
<summary>Reviewed development pass — 13 open requirements retained (expand)</summary>

- [ ] **AI-NORMAL-01** Validate the Medium comeback window and comparative Hard pace. Reason: one early crash can end a player’s chance of catching the field; part: 01; dependencies: AI-PACE-01, AI-11 and saved settings; acceptance: default Medium and selectable Hard, reproducible post-remount gain and practical comeback on full courses; verification: preset, physical race fixture and human race evidence in the [balance report](docs/testing/normal-impact-audio/REPORT.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **AI-11** Review full-race role-free rider balance with human playtests. Reason: the new nearby-strike and incident fight-or-flee policy supersedes permanent racer/killer roles but does not yet establish fair aggression; part: 01; dependencies: RFU-AI-09/10/11 and historical AI-10; acceptance: completed races on both branches with visible free-line overtaking, readable nearby threats, practical escapes/recovery, no unavoidable spawn pileup and user-approved difficulty; verification: recorded human races and tuning feedback with crash/attack counts. Current policy: RFU-COMBAT-02 supersedes the historical role-free proposal; five persistent fighters remain selected, with full-race threat/recovery/difficulty acceptance open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

- [ ] **CRASHREF-004** Extend original-crash coverage and establish trajectory parity before changing the default. Reason: native 2.5D geometry, other callers and post-entry laws exceed the first 3D comparison; part: 01; dependencies: CRASHREF-001–003, retail trajectory fixtures and explicit gameplay review; acceptance: low/static object, combat, downed-body/traction/wall caller routing, original condition/regeneration tables, pair ordering/reciprocal traffic response, and justified native-vs-Rapier bounce/drag trajectories documented and tested; verification: reproducible original-vs-modern traces, multi-rider contact/energy/recovery scenes and user comparison. Current comparison boundaries remain explicit in [research](docs/research/ORIGINAL_CRASH_CALCULATIONS.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).


Part01 runtime review: measured vehicle contact observations and low-speed solid-obstacle interruption during combat loss of balance are integrated. Over-car nose-down/vault trajectories, full reference calibration and gameplay acceptance remain open. See the [29-task audit and evidence](docs/testing/part01-runtime/README.md). Preserve the accepted player handling and passive ragdoll. The gradual AI steering, pre-contact velocity handoff, anatomical visual chains and grid retry fixes are already completed in Part 00. Older control/platform/architecture requirements below remain open where their full acceptance has not passed.


- [ ] **V2-01-005** Design and implement measured vehicle-impact and over-car crash responses. Partial: bounded tick/entity contact observations record both pre-solver world velocities, normal closing speed, rear/oncoming/side/grazing/stopped approach and solid collider height. Existing dissipative entry/CCD remain; measured over-car trajectories, bounded nose-down/vault response and user acceptance remain open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **V2-01-006** Add a combat knockoff loss-of-balance sequence. Partial: the default velocity-muscle path already performs mounted away-from-hit swerve/countersteer, three-hit release, seated-pose continuity and protective arms. Solid wall/vehicle contacts at ≥1m/s normal closing now interrupt either mounted phase without added launch or a new ordinary-riding threshold; both sides/phases and baseline are regression-tested. Full obstacle/terrain/multi-rider matrix, release velocity/pose trajectory measurements and recorded user gameplay approval remain open. [Audit and evidence](docs/testing/part01-runtime/README.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **V2-01-008** Exit gate: accept corrections before authoring motion. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

#### Carried-forward requirements — still unfinished

- [ ] **P03-010** Run a ten-minute aggressive-turning soak without NaNs/tunneling/unexplained flips; record at least ten test rides and controller feedback. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P03-011** **Exit gate:** three presets feel distinct, a beginner can finish, and handling is fun and stable with placeholder art. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P03-020** Reproduce and numerically verify the entire reference handling, including original bike specs, drive/brake ramps, gear thresholds, nitro charges, surface tables and fixed-point effects. Verified local-disc calibration tables are available; complete numerical calibration and source reuse permission remain unresolved. See [precise remaining work](docs/research/ROAD_RASH_HANDLING.md). [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P04-004** Drive camera motion from interpolated fixed-step poses; verify no jitter at 120-144 Hz and readability through tight turns, impacts, and jumps. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P04-008** Validate camera clipping, both input devices, comfort-setting persistence, and responsive handling with an external tester. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P04-009** **Exit gate:** riding is fast, comfortable, responsive, and finishable with keyboard and gamepad without unintended auto steering. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).
- [ ] **P04-014** Verify the default mapping for the OS-discovered controller that Gilrs reports as unmapped; exercise real buttons/axes and add a licensed mapping only if needed. Evidence: [native receipt](docs/testing/PART_04.md); physical mapping acceptance remains open. [Ticket #198](https://github.com/ImadMashhood/RoadDash/issues/198).

</details>

<a id="animation-production"></a>

</details>

## Animation production — complete reference-to-game pipeline

**Status: unfinished.** The authored rider/bike, seat/contact reference pose and connected visual joints are a starting point. They are not a complete animation library. This work is split into **Part 02: study, create and approve keyframes**, then **Part 03: animate, interpolate and integrate them**. The current request finishes Part 01 before another major part starts. Existing keyframe drafts remain available; Part 01 crash choreography acceptance is still open. Buildings, props, NPCs/landscape, weapons and police follow this animation work.

The player handling already feels right: preserve it. Motion must express gradual steering, grounded movement and readable contact without driving authoritative physics from cosmetic poses. Keep the accepted passive ragdoll as the regression fixture. Any active recovery is a separate, bounded, tested option.

### Required animation coverage

Every row needs reference observations, labeled original 3D keyframes, contact/state metadata, approved screenshots, interpolated clips/transitions and in-game verification. This is the coverage of the existing V2-02/V2-03 checkboxes, not a claim that any row is already finished.

| Family | Required actions and key poses | What must feel right |
| --- | --- | --- |
| Riding and banking | Neutral seat, shallow/medium/full left and right banks, release to upright, countersteer, throttle tuck, braking and gear changes | Small AI corrections stay shallow; banks ease through neutral without repeated full-lock left/right snaps. Lean follows control input, not the road's curve. |
| Shared bike contacts | Mount approach, sit, grips, foot pegs, steering reach, tuck and hand/foot release | Universal seat/grip/peg anchors work across future bikes; hands and feet stay attached until the action explicitly releases them. |
| Unarmed combat | Left/right punch and kick: anticipation, windup, contact, follow-through, recoil, recovery, miss and interrupted attack | Side selection, reach, cooldown and hit windows remain gameplay-owned. An arm or leg cannot detach, twist through its joint or clip through the body. |
| Hits and combat knockoff | Light hit, flinch, stagger, decisive blow, outward swerve, smaller countersteer, separation and forward tumble | The loss-of-balance sequence retains useful forward momentum and can be interrupted by real obstacles; animation never adds an arbitrary launch. |
| Vehicle impacts | Rear, oncoming, crossing, side/grazing, stopped obstacle, nose-down pitch and proposed over-car vault | Label approach/contact/separation/landing poses against measured velocities and contact geometry. A pose is not permission to teleport or create kinetic energy. |
| Ragdoll reactions | Brace, tuck, reach, protect head, attempt to roll/right oneself, failed recovery, settle and repeated hit | Compare bounded active control against the accepted passive body. Solid contacts, anatomical limits and an energy budget always win over target poses. |
| Ground locomotion | Idle, walk, run, sprint, accelerate, decelerate, stop, turn, reverse, strafe and directional transitions | Stride follows actual speed; planted feet do not skate. Starts/stops and weight shifts read naturally from the chase camera. |
| Terrain locomotion | Uphill/downhill, cross-slope, steps/curbs, uneven ground, ledges and obstructed stride | Foot placement, knee direction, pelvis height and body balance follow the surface while collision/navigation remain authoritative. |
| Recovery and remount | Landing, slide, roll, stumble, front/back/side get-up, orient, seek bike, approach, lift bike, mount and resume | Blend from the actual ragdoll pose and ground, respect a fallen bike's orientation, allow manual movement, and avoid snapping or forced remount. |
| Weapons and police hooks | One/two-handed sockets, draw/hold/swing/recover/drop, police gestures, arrest/escape transitions | Reserve labeled contacts/transitions now; gameplay/content implementation remains Parts 07/08. |
| Pedestrians and animals | Human idle/walk/run/react/fall/get-up; quadruped idle/graze/walk/run/startle/cross/react/recover | Share the human model through all human states; use separate animal anatomy and gait rather than stretching human poses onto cows. |

### Research, labels and deliverables

Study every original Road Rash rider sprite category and relevant reference-code state/timing. Link each observed frame to a semantic use case; label missing, duplicate and view-dependent frames. Use original frames as research/keyframe references, then author our own poses on the approved 3D character. Keep local retail media out of runtime assets.

For every pose/clip record a stable number/name, action/state/side, original frame reference where known, confidence, bike/contact anchors, joint constraints, event phase, duration basis, entry/exit poses, interruption rules and blend neighbors. Do not guess recovered timing and present it as an original-game fact. Publish front/back/side and action/contact sheets with the same numbering used by the authored files.

Investigate verified games using the Synty/POLYGON character family for readable starts/stops, stride, terrain adaptation and weight. Our current rider is independently authored. Initial publisher examples and limitations are in [the research notes](docs/research/ANIMATION_AND_RAGDOLL.md); identify the actual pack or technique only when supported by evidence.

Compare these pinned research candidates before adopting an algorithm or dependency: [Sergio Abreu active-ragdolls](https://github.com/sergioabreu-g/active-ragdolls), [Hairibar.Ragdoll](https://github.com/hairibar/Hairibar.Ragdoll), [JoltPhysics](https://github.com/jrouwe/JoltPhysics), [bevy_mod_inverse_kinematics](https://github.com/Kurble/bevy_mod_inverse_kinematics) and [ozz-animation](https://github.com/guillaumeblanc/ozz-animation). Record licensing, separate asset rights, exact versions, Bevy compatibility, maintenance, integration cost and prototype measurements in the [repository register](docs/third_party/REPOSITORIES.md). A listed repository is not an adopted dependency or permission to copy code.

Part 02 delivers the complete use-case catalog, original numbered pose files, contact metadata, comparison notes and approved gallery. Part 03 delivers the state/blend graph, interpolated clips, terrain/contact solvers, bounded recovery prototype, event integration and regression/visual evidence. Part 02 requires reference-backed coverage and explicit pose approval. Part 03 additionally requires in-game verification; gallery renders alone cannot close its runtime gates.

<a id="part-02"></a>

### Part 02 — Animation A — reference study, labeled keyframes and pose approval

<details>
<summary>16 remaining requirements — expand checklist</summary>

- [ ] **MENU-RIDER-01** **Deferred:** the user rejected the replacement trials and restored the shipped rider; a new model is not an active deliverable. Author a detailed skinned rider matching the polished menu driver. Reason: user requests a substantially more detailed actual 3D character; part:02; dependencies: ART-03, original rider rig and polished menu references; acceptance: editable source, portable textured skinned model, faithful angular low-poly helmet/suit/glove/boot details, reviewed multi-angle and seated views, preserved presentation bindings and user art approval; verification: GLB reload, material/skin/hash validation and comparison renders, followed by native differential recovery and LOD profiling before live promotion. The generated rider trials were rejected. The original shipped rider is selected again. Experimental art remains local for history, and further generated-rider development is deferred. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).

<!-- DEVELOPMENT_PASS_02 -->
<details>
<summary>Reviewed development pass — 15 open requirements retained (expand)</summary>

First study every original rider animation category, use sprites as reference keyframes, label every pose and use case, and publish a numbered gallery. Compare verified Synty/POLYGON-style games and animation/IK/ragdoll repositories; record licenses and compatibility. Initial research and static poses are starting points, not completion of this animation library.

**Current correction:** V1's slot-based action labels are superseded. Use the [context-first source catalog](docs/animation/context/README.md) and [new action-grouped gallery](art/animation/context/gallery/index.html): 104 action slots / 194 temporal descriptors, with 138 new draft human poses and 16 bike-only layouts. Ordered phases, actual mirror/view flags and native logical counters are recorded separately. The earlier 247 candidates remain historical drafts. Pose fidelity/approval, unknown callers and native execution validation stay open; the initial Part 03 runtime subset is already integrated under ANIM-08.

- [ ] **V2-02-001** Build a complete animation/use-case catalog. ANIM-14 resumes source-to-runtime coverage review; unresolved caller/timing and full pose approval remain open. See [next review](docs/animation/NEXT_REVIEW.md). [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-002** Inspect all original rider animation categories. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-003** Research Synty/POLYGON-style games and authentic locomotion. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-005** Author and label the full original 3D keyframe set. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-006** Cover running, on-foot recovery and non-rider characters. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-007** Publish a numbered pose gallery with anatomical review. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **V2-02-008** Exit gate: keyframes and catalog approved. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).

- [ ] **ANIM-02** Refine fingers, grips, fists and weapon sockets. Runtime glove shapes and visual sockets are integrated under ANIM-15; shared authoring profiles and GLB reload are implemented in the [Part02 pass](docs/testing/part02-authoring/README.md); final thumb/finger silhouettes, reviewed clearance and exact source/runtime normal/tessellation parity remain open. Reason: the current twenty-bone rig has rigid hands; part: 02; dependencies: rider mesh/rig and contact catalog; acceptance: believable closed fists, wrapped grips and compatible held-weapon points without changing passive physics; verification: front/rear/side hand close-ups and rig/contact validation. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **ANIM-03** Resolve reference sequence linkage, timing and ambiguous labels. Reason: sprite slots include view/depth variants and do not establish timing; part: 02; dependencies: local reference metadata and CANS/RRAN/EXE research; acceptance: evidence-backed phase/side/weapon labels and timing or explicit unknowns for every reference family; verification: source-linked sequence audit, no guessed native durations. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **ANIM-04** Complete and review recovery/support and specialist poses. Reason: get-up kneel/sit candidates are preliminary crouches and arrest/equip/drop coverage is missing; part: 02; dependencies: catalog and hand refinement; acceptance: supported get-ups/lifts/mounts, reviewed vault/knockoff proposals, weapon equip/drop, police restraint and refined quadruped anatomy with clothing/body/bike clearance; verification: multi-angle art review, endpoint/chain checks and user pose approval before Part 03. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **ANIM-06** Review context-first pose fidelity and finish unresolved action bindings. Reason: correct sequence metadata alone does not prove faithful 3D silhouettes; part: 02; dependencies: ANIM-05 and new source-linked draft poses; acceptance: review every action/phase, source mirroring, fixed grip/fist/weapon placement, grounded get-up/mount support, crash/bike silhouettes, additional camera views and unknown caller aliases; verification: labeled source/recreation strips, joint/contact tests, multi-angle art review and explicit approval before interpolation. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).

- [ ] **ANIM-16** Round-trip the glove profiles and sockets through the static authoring library. Shared profile/assembly/socket authoring and actual Blender export/reload are implemented; exact source/runtime silhouettes/normals and user approval remain open (ADR080). Reason: existing Blender Context_Fist drafts use a different compression recipe from the new runtime hinge shapes; part: 02; dependencies: ANIM-15, original source rig and context poses; acceptance: one profile source for open/grip/fist and sockets, preserved UVs/normals/contacts, matching source/runtime silhouettes and user review; verification: Blender export/reload, source/hash audits, per-hand multi-angle comparisons and unchanged physical trajectories. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).

#### Carried-forward requirements — still unfinished

- [ ] **P11-003** Establish tested Blender -> glTF/GLB scale, axes, rig/bone names, PBR materials, collision naming, LODs, and source/export folder separation. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **P11-006** Introduce asset validation for triangles, skeleton paths, textures/material references, ownership metadata, release clearance, and content hashes. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).
- [ ] **ARCH-006** Define evidence/classic-reference/new-design/rights/QA catalog fields; keep original-source observations distinct from new stats/unlocks/visuals. [Ticket #199](https://github.com/ImadMashhood/RoadDash/issues/199).

</details>

</details>

<a id="part-03"></a>

### Part 03 — Animation B — interpolation, terrain locomotion and active recovery

<details>
<summary>32 remaining requirements — expand checklist</summary>

- [ ] **FEEL-LEAN-01** Show whole-body inward rider weight, coordinated shoulder/arm lean, inside knee and high-speed rival corner bank. Reason: requested readable turning; part:03; dependencies: V2-03-002 and current contact IK; acceptance: pelvis/torso/shoulders lean together with elbows adapting around held grips, both AI adapters bank through road bends, player steering feel preserved, grips/pegs and chain lengths retained; verification: signed bank, pose/contact, physics differential tests and native visual review. In progress: [implementation and evidence](docs/testing/menu-combat-polish/REPORT.md). [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

- [ ] **RFU-MOVE-05** Set the urgent run hand roll so both thumbs face the travel direction and palms do not stay flat toward the rear. Reason: user visual playtest of issue #28; part:03; dependencies: RFU-MOVE-01 and authoring bind; acceptance: anatomically readable bilateral swing/fist orientation at run speed while stopped pose remains neutral; verification: local hand-axis pose assertions and close native front/side/rear gait frames on flat and uneven ground. Visual pose and scripted captures pass; human approval remains open. [Evidence](docs/testing/issue41-running-hands/REPORT.md), [issue](https://github.com/ImadMashhood/RoadDash/issues/41). [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **RFU-MOVE-06** Keep the running hand correction through terrain IK and recovery transitions. Reason: user reports the motion looks awkward on changed elevation; part:03; dependencies: RFU-MOVE-02/05; acceptance: no wrist pops, hand/body disconnection or physics/control change across run, stop, slope and remount; verification: pose continuity, differential rig/recovery tests and native gait review. Scripted uneven animation and paired native physical recovery pass; broad terrain and human review remain open. [Evidence](docs/testing/issue41-running-hands/REPORT.md), [issue](https://github.com/ImadMashhood/RoadDash/issues/41). [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).



- [ ] **RFU-MOVE-02** Align recovery feet/body over slopes, crests and uneven elevations. Reason: issue #28 terrain-contact defects; part: 03; dependencies: RFU-MOVE-01 and existing physical support locks; acceptance: bounded swing clearance, stable stance, continuous transitions and no physical rig changes; verification: translated up/down/cross-slope contact tests, native uneven-ground/manual/automatic/remount captures and user review. [Evidence](docs/testing/issue-28-movement/README.md). [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

- [ ] **RFU-MOVE-01** Present urgent bike-return running. Reason: issue #28 reports a slow-looking recovery walk; part: 03; dependencies: V2-03-003/ADR130; acceptance: readable run at unchanged actual movement speed with user visual review; verification: distance-matched gait tests and native flat/slope sequences. Implementation pending acceptance; [evidence](docs/testing/issue-28-movement/README.md). [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

<!-- DEVELOPMENT_PASS_03 -->
<details>
<summary>Reviewed development pass — 27 open requirements retained (expand)</summary>

- [ ] **COMBAT-FEEL-01** Synchronize strikes to visible contact keyframes and review impact feel/audio. Partial: fixed-clock windup/contact and interruption/pause/reset handling are integrated in the [Part03 pass](docs/testing/part03-runtime/README.md). [Polish12](docs/testing/polish-12/pass12/README.md) adds bounded confirmed-hit directional punch/kick recoil with held contacts and attack priority; subjective impact/audio, full geometry and user playtest approval remain open. Reason: faster playback alone does not align input-tick hit resolution; part: 03; dependencies: COMBAT-09 and fixed input buffering; acceptance: one strike at contact, interruption/pause safe, strong readable left/right impacts and approved sound/feel; verification: timed contact/miss/recovery tests, native recording and user playtest. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).


- [ ] **RAG-B-01** Implement and verify reciprocal angular-impulse muscle control on the existing constrained rig. Reason: user requested a second method for comparison; part: 03; dependencies: RAG-11 and shared crash lifecycle; acceptance: tensor reciprocal momentum, no authored linear/position correction, torque/rate/work caps, real support, finite attempts and baseline/sleep preservation; verification: focused/backend/full regression and native evidence in [Method B](docs/testing/crash-comparison/method-b/README.md). Automated subset implemented; native/user gates remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

- [ ] **RAG-B-02** Verify complete Method B combat/crash/recovery integration. Reason: compare both methods using identical triggers; part: 03; dependencies: RAG-B-01 and shared A/B lifecycle; acceptance: real three-hit swerve/countersteer, continuous release, obstacle interruption, safe own-wreck grace, manual foot finish/remount/reset/pause, comparison saves disabled; verification: headless integration, native smoke and F8/F9/F10 review. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

- [ ] **RAG-B-03** **Decision recorded:** velocity muscles were selected on 2026-11-07; the unapproved native-motor candidate remains deferred, and only its outstanding comparison/integration evidence is open. Choose the preferred crash behavior after A/B gameplay review. Reason: the user will select the winner; part: 03; dependencies: RAG-B-01/02 and Method A; acceptance: identical20/60/120/200km/h cases, documented keep/change decisions, approved feel and no critical regressions; verification: user playtest and recorded comparison. Velocity was selected by the user on 2026-11-07; prototype B acceptance and broad tuning gates remain open. The native comparison candidate is not integrated. User selection is now recorded: velocity on 2026-11-07 (RAG-12); remaining integration/tuning acceptance depends on RAG-B-01/02, not another selection question. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

The user authorized the initial clip integration after correcting torso motion; ANIM-08 records that verified subset. Full keyframe approval and the production gates below remain open. Animate and interpolate the full set. Make walking/running feel grounded through terrain-aware stride, foot planting, starts/stops and turns. Preserve universal seat/grip/peg contacts, improve get-up/remount, and prototype bounded attempts to regain control during ragdoll. Include manual on-foot control and valid foot finishes; keep the accepted passive ragdoll as the comparison fixture.

- [ ] **V2-03-001** Implement a data-driven animation state/blend graph. Initial riding/attack/recovery graph verified under ANIM-08; fixed contact scheduling now shares the authored clip clock and validates explicit contact keys (ADR081); full weapon/police/locomotion coverage and approval remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-002** Interpolate approved keyframes and combat/recovery transitions. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-003** Make walking/running match velocity and terrain. Partial: distance-driven stride, velocity blend, support-ray sole alignment, finite swing release, fresh stance capture and physics-local moving-support locks are integrated; pelvis/stair/turn-in-place and measured terrain slip acceptance remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-004** Keep hands and feet on bike contacts when required. Initial four-contact render solver passes fixed-length/endpoint tests; full runtime hand/foot deformation and clearance approval remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-005** Prototype bounded active ragdoll and player attempts to recover. Partial: supported player input raises only existing capped joint motors to 0.12 activation; neutral restores the passive crash curve. Controlled work/energy, conscious/unconscious policy and user feel approval remain open. RAG-11 proposes true ground-normal support checks, posture-aware directional bracing, bounded attempts to roll supine, physical back sliding, timeout/yield under speed/spin/obstruction and work-budget integration with the existing energy guard. No such changes are implemented; retain passive fallback and verify high-speed/airborne/wall contacts, failed attempts, momentum, joint integrity and recovery. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-006** Blend physical landings into terrain-aware get-up and remount. Partial: capture the settled physical pose and blend into get-up, followed by terrain-aware feet and existing mirrored remount. Confined clearance, recovery direction selection and full terrain approval remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-007** Add motion/audio polish without changing gameplay outcomes. Partial: footsteps follow measured travel instead of elapsed recovery time. Contact-event timing, breathing/look and broader motion/audio polish remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **ANIM-09** Finish native full-body animation acceptance. Reason: authoring renders and numeric constraints do not certify every runtime deformation/transition; part: 03; dependencies: ANIM-08, ANIM-02/04/06 and terrain locomotion; acceptance: native multi-angle normal/tuck-to-all-attacks, mirrored pickup and physical-pose get-up review, fingers/feet and cloth/bike clearance, Windows hardware and user approval; verification: labeled native video matrix, contact/deformation checks and regression parity. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **RAG-05** Approve native biomechanics silhouettes and finish distal skin articulation. Reason: pilot distal skin articulation and impact peaks require human review; prop NPC skins still use eleven joints; part: 03; dependencies: RAG-02/03, ART-04 and ANIM-02/09; acceptance: independently visible wrists/feet/spine, reviewed source-pose release and multi-angle drop/car/terrain/knockoff clearance, acceptable distal impact velocities and remaining multi-angle art approval; the user approved default integration on2026-11-06; verification: native videos, deformation/contact metrics and explicit user review. Partial: pilot wrists/feet/spine now use sixteen independent visual joints. Prop pedestrian skins, finger detail, all impact-camera views and final art approval remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **RAG-06** Profile and approve worst-case race ragdoll performance. Reason: additional bodies/solver work cost more than the baseline and instrumented headless timing is not race FPS; part: 03; dependencies: RAG-04 and representative traffic/environment load; acceptance: compare frame/physics p95 and allocations across15 racers plus bounded NPC crashes, sleeping/wakeup, Windows hardware and quality presets without regressions; verification: repeatable native profiling on target hardware and user acceptance, recording remaining production performance acceptance separately from the2026-11-06 default integration approval. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **V2-03-008** Exit gate: motion is responsive, coherent and physically readable. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).

#### Carried-forward requirements — still unfinished

- [ ] **P11-008** Animate riding, fighting, crash, walking, and remount through a production rig; add lightweight animal animation/AI and safe cliff recovery. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **FOOT-003** Crash with neutral input -> seek bike around a known obstacle; verify safe proximity/facing/low-speed remount. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **FOOT-008** Run off a cliff or become trapped between a fence and car -> recover without an invisible-wall/terrain softlock. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **RIGHTS-012** Sessions 16-18: manual foot movement, optional assist, foot finish, remount, no softlocks. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **ART-02** Acquire a licensed pilot rider and integrate one shared skinned avatar across riding, fighting, walking and ragdoll. Original authored pilot integration is tracked under ART-03; complete production deformation/animation/LOD acceptance remains open. Reason: researched assets are not yet working models; part: character art/animation; dependencies: ART-01, model selection/acquisition and exact archive license; acceptance: biker outfit/color zones, coherent rig and recovery, unchanged physics/controls, 15-racer performance/LOD acceptance; verification: deformation/animation/ragdoll tests, native visual checks and profiling. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **ART-04** Polish the visual retarget and authored animation transitions without changing simulation. Partial ADR119: [helmeted matte clothing](docs/testing/stylized-humans-grass/README.md) preserves authored surfaces, skin influences and physical rigs; user chose helmets, while final appearance remains for review. Partial: [polish11 ankle pivot correction](docs/testing/polish-12/pass11/README.md) aligns boot articulation with the authored chain and preserves source geometry/weights, neutral wrists and both physical rigs; full deformation, civilian seams, motion/art and hardware acceptance remain open. Reason: authoring rig has 20 bones and the current fingers/pose drivers are prototypes; part: 11 art/animation; dependencies: ART-03 and static pose library; acceptance: clean grip/fist/deformation and contact-aware transitions at gameplay speeds; verification: pose review, native clips and repeated physics parity tests. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P05-006** Implement idle/lean/punch/kick/hit/stagger animation states, input buffering/priorities, anti-spam, and gameplay-owned timing. Partial: buffered intent and one fixed contact per attack share the visible clip clock; polish12 adds replaceable confirmed-hit presentation pulses with attack/knockoff priority and no input lock. Complete priority/state coverage and user acceptance remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P06-008** Separate OnFootAutoSeekBike and OnFootManual states; support FinishedOnFoot and BustedOrRecover outcomes. Auto/manual/FinishedOnFoot and the Part08 busted/no-payout/retry outcome are implemented; explicit production outcome/state separation and broader manual/human acceptance remain open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P06-009** Make remount safe: proximity, facing/interaction option, low bike speed, animation/collision checks, and no unwanted snap while deliberately walking away. Partial: proximity, facing, low-speed and explicit interaction gates are tested; final animation/obstruction clearance acceptance remains open. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P06-010** Tune control handoff toward 1-3 s after a crash; add optional delayed stuck recovery with penalties and no automatic finish-line teleport. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P06-012** Run 100 high-speed crashes without frozen physics/terrain clipping; audit trapping around fences, buildings, curbs, cliffs, and traffic, and tune repeated-hit protection/time loss. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).
- [ ] **P06-013** **Exit gate:** knockoff, manual foot movement, optional assist, valid foot finish, and safe remount all work smoothly. [Ticket #200](https://github.com/ImadMashhood/RoadDash/issues/200).


</details>

</details>

## World production and subsequent gameplay

Continue here after the animation gates: buildings → props → NPCs → sky/landscape → weapons → police → existing Parts 09/10.

<a id="part-04"></a>

### Part 04 — World A — facade study, original textures and procedural buildings

<details>
<summary>34 remaining requirements — expand checklist</summary>

- [ ] **VIS-DEPTH-02** Evaluate a deeper Metropolis storefront pilot. Reason: repeated shaded frontage reads flat; part:04; dependencies: MAT-03 and existing storey kit; acceptance: distinguish glass, cavity and trim across near/far detail and evaluate stronger recess geometry on a representative block; verification: material parity, regenerated atlas and native street comparison. [Evidence](docs/testing/visual-depth/REPORT.md). [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **ELEVATION-01** Make Metropolis elevation moderately more pronounced. Reason: user requests stronger terrain relief; part: 04; dependencies: METRO-01, LAYOUT-03 and shared elevation/support; acceptance: 20–25% greater longitudinal relief, smooth grades below4%, exact planar/identity/lane preservation, support and recovery on both branches; verification: [authoring/preservation/support receipts](docs/testing/next-elevation/README.md), integrated native survey/recovery and user feel review. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **CITY-WIDTH-01** Preview a narrower Metropolis retaining all race-road frontage and removing about half of non-frontage blocks. Reason: the city is overbuilt laterally; part: 04; dependencies: METRO-01, CITY-CIVIC-01; acceptance: actual-source before/after map, explicit whole-block IDs/counts, both race branches and civic sites retained; runtime deletion is pending map selection; verification: read-only geometry/count audit, then source bake/navigation/recovery and measured native performance if implemented. [Proposal](docs/testing/civic-greenery/README.md). [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **CITY-CIVIC-01** Build original City Hall, fountain park, covered cafe frontages and a gradual farm-to-city approach. Reason: reserved city sites and rural entry feel empty; part: 04; dependencies: METRO-01, WORLDART-01; acceptance: grand City Hall in park3 near the driving street with arches facing it and surrounding buildings, dense trees and grass, detailed full-block fountain park in park5 with sidewalk-connected paths, increasing standalone frontage density, safe access and persistent collision; verification: authoring geometry audits, native civic/route captures and recovery. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **CITY-WALK-02** Expand urban sidewalks by approximately20% while preserving declared lanes and car/pavement fit. Reason: narrow walks and lane/traffic mismatch; part: 04; dependencies: ROAD-WALK-01, METRO-01; acceptance: measured expansion, retained building IDs/closed envelopes and carriageway, legible lane paint and pedestrian crosswalks; verification: baked geometry/whole-car audits and native street views. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).



<!-- DEVELOPMENT_PASS_04 -->
<details>
<summary>Reviewed development pass — 29 open requirements retained (expand)</summary>

- [ ] **PALETTE-01** Extend Metropolis beyond its twelve source-mapped facade families with curated city-district pools. Reason: reusing the currently mapped3D assets does not integrate every eligible earlier facade draft; part: 04; dependencies: AUTHORED-01, MESH-01 and MAT-03; acceptance: type-appropriate expanded catalog coverage, deterministic district/role assignment, matching full/coarse source identity, unique signage rules and retained ready/collision/performance budgets; verification: catalog/role/atlas hashes and coverage tests, close/far native district views and measured budgets. Partial: [Part04 district pass](docs/testing/part04-world/README.md) expands12→24 source families with deterministic district/tower pools and matching three-band coarse/detail fitting. [Polish08](docs/testing/polish-12/pass08/README.md) adds a height-aware roadside/workshop/neighborhood blend within existing approach envelopes, with unchanged taller/distant assignments and access geometry. Final palette/signage/art, extended streaming and performance acceptance remain open; no claim that all128 designs are instantiated in Metropolis. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).


- [ ] **LAYOUT-05** Review the race-centered city and primary-avenue intersection plan. Reason: user reference requires the whole city to be built around the race line, with intersections track first; part: 04; dependencies: LAYOUT-03 street-first parcels and LAYOUT-04 height/detail/access rules; acceptance: balanced whole-block development around both legal race alternatives, unchanged race/farm alignment, primary-avenue junction priority and protected fork throats, no competing secondary runs within110m for48m at under40degrees, connected secondary grid, fitted straight-edged buildings and retained height/detail hierarchy; verification: [centered whole map, junction close-up, centering/connectivity/junction/geometry/negative-case and deterministic checks](docs/planning/farms-long-city/RACE_FIRST.md), user review and later construction/traffic/native verification. User approved construction; runtime implementation and current limitations: [Metropolis evidence](docs/testing/metropolis/README.md). Full construction/traffic/performance acceptance remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **LAYOUT-04** Finalize height zoning, scattered taller buildings and route-distance detail before 3D rendering. Reason: the street-first plan lacked a skyline/detail hierarchy and interior buildings; part: 04; dependencies: LAYOUT-03 street/property plan, access reservations and existing facade identity rules; acceptance: taller central Market Quarter tapering to outskirts, seed-stable frontage accents/interior towers, clear six-metre access with affected parcels recorded, per-building heights and detail tiers measured from both race alternatives, complete distant silhouettes and user-reviewed maps before 3D; verification: [height/detail/downtown plans, overlap/access/zone/tier/negative-case and deterministic checks](docs/planning/farms-long-city/MASSING.md), user review and later native LOD/construction validation. Approved heights/detail tiers are baked into Metropolis; wider native construction/art acceptance remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **LAYOUT-03** Review the entire farm-to-extended-city route with one split, elevation and street-derived polygon blocks. Reason: the user replaces the hills ending/two-fork concept and clarifies the NYC/Flatiron principle: roads define land, and straight-edged buildings fit its shape; part: 04; dependencies: current farm trace, density/city-center goals and layout-only scope; acceptance: recognizable farm approach, longer city through urban finish, one early split rejoining near the first city quarter, 180 × 360 m regular grid, curved/diagonal streets cutting triangular/trapezoidal blocks, fitted parcels/corner buildings, detailed property/landmark plan and elevation study; verification: [whole map, corner/property close-up, profile and geometry/graph/grade/determinism checks](docs/planning/farms-long-city/README.md), user review and later construction validation. Approved ~12 km spine / 8.85 km city is now integrated as Metropolis; final construction acceptance remains open. The earlier all-rectangles rule and forced right-angle junction approach are superseded. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **WORLD-EXTEND-01** Bake an accepted extended farm-to-city map in a later implementation step. Reason: the current game still uses the earlier hills-ended world; part: 04, deferred beyond layout; dependencies: LAYOUT-03, LAYOUT-04, LAYOUT-05, explicit validated ID/quota migration, terrain/rights-of-way and rendering budgets; acceptance: farm start, continuous enlarged city to finish, supported graded roads/sidewalks/lots, straight undeformed building geometry and preserved gameplay/physics/saves; verification: content/geometry/access tests, inspect-world, world survey, crash/recovery/finish native checks and performance review. Metropolis runtime now implements the accepted source without migrating legacy quotas; performance/support review remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **LAYOUT-02** Review the city-center footprint and connected neighborhoods. Reason: user rejected a corridor-shaped city; part: 04; dependencies: LAYOUT-01 density goals; acceptance: accepted downtown/civic places, connected districts, close rigid street fronts and a validated city/route/access plan; verification: [earlier city-center study](docs/planning/city-center/README.md) and latest LAYOUT-03 review. Historical two-split topology is superseded by the user’s one-split, farm-to-long-city brief; city-center goals carry forward. No runtime or 3D changes. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ROUTE-SPLIT-01** Integrate the accepted single split/rejoin into the extended city in a later implementation step. Reason: the current single-centerline game cannot load the proposal; part: 04, deferred beyond layout; dependencies: LAYOUT-03, WORLD-EXTEND-01, P02-004 and validated junction/terrain authoring; acceptance: both legal alternatives, ordered branch gates/shared progress, AI choices, branch-aware recovery/camera/HUD, safe merges and no shortcut finish credit while preserving controls/physics/saves; verification: two deterministic race/foot/recovery scenarios, schema/transition/traffic tests and native review. Latest one-split brief explicitly supersedes the earlier two-split/four-combination target. Implemented in Metropolis; full production merge/traffic/playtest acceptance remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **LAYOUT-01** Review the dense road-hugging city layout before any 3D changes. Reason: user rejected sparse/dispersed placement and explicitly restricted this step to layout; part: 04; dependencies: measured race centerline and WORLDPLAN-01; acceptance: touching primary frontages, narrow sidewalks/minimal setbacks, rear courts/service access, dense secondary blocks and accepted street/property plan; verification: [2D plans, dimensions, parcel continuity checks and limits](docs/planning/dense-city-layout/README.md), user layout review and later corner/overlap/access validation. Earlier draft: 752 concept parcels and close frontage; user rejected the corridor-only approach. Density goals carry forward into LAYOUT-02. No runtime geometry or asset changes. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

- [ ] **LOD-03** Match distant facade identity and extend direct fades to optional City Run. Reason: initial generic-to-authored geometry still differs and City Run uses a separate scene-swap renderer; part: 04; dependencies: LOD-02 and approved facade families; acceptance: matching window/trim/material layout across distance levels, ready complementary transitions on both maps, prolonged high-speed and reverse-camera review without visible facade identity changes; verification: repeated native moving-camera captures, stream/cache census and user visual review. Technical implementation is now integrated under LOD-04, including matching far proxies and optional City Run. This checkbox remains open for user visual acceptance and extended streaming review. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).


Study the original building/facade textures locally, rebuild them as original art in the approved RoadDash style, define the procedural city/world grammar, then generate detailed building families and whole blocks. Existing structural graybox and dense street fronts are completed foundations, not final facade art.

- [ ] **V2-04-001** Catalog every reference building/facade family locally. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **V2-04-002** Create original facade textures in the RoadDash style. A first realistic AI reference batch covers 25 sheets / 146 source IDs; [manifest](art/buildings/realistic_sheets/MANIFEST.json) and [prompts](art/buildings/realistic_sheets/PROMPTS.json). Production textures, exact layout/text cleanup and art/rights acceptance remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **V2-04-003** Plan a data-driven city/world construction grammar. Valley now maps all 657 unchanged lots through 19 role pools and actual ground/repeated-upper/crown geometry; [grammar and limits](docs/art/BUILDING_GRAMMAR.md). Broader acceptance stays open. Earlier partial: the [playable 5.3 km City Run](docs/testing/city-5300/README.md) now builds 977 complete exterior lots across 53 blocks and eight district zones using 85 City-eligible geometric facade designs, shared closed roofs, recessed rear openings and cross-street facade returns. Canonical Valley quotas/IDs remain unchanged. Broader terrain grammar, final transitions/site variety and full world acceptance remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **V2-04-004** Generate detailed building archetypes and whole blocks. The default Valley now uses the derived storey kit with bounded streaming (KIT-01/02); final infill/role fidelity and material/user approval remain open. [Complete draft model catalog](art/buildings/mesh_assets/README.md) now covers 100 facades, 28 structures and 18 surface modules with editable Blender sources and 438 embedded GLB LOD files, real apertures/storefronts/canopies/bays/roof geometry, independent binary validation and native placement in the 5.3 km playable city. Earlier palette/flat-facade previews were rejected and do not satisfy this task. Draft mesh coverage and city runtime assembly are implemented; full material/art fidelity, user review, optimization and production acceptance remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **V2-04-006** Validate city life, visual density and performance. The latest Valley native survey meets its local 16.7 ms wall-frame p95 target at15.83 ms after ornament-shadow trimming; [measurement and limits](docs/testing/world-polish/README.md). Broader racing/memory/platform acceptance remains open. [Native playable-city survey and crash/recovery/retry evidence](docs/testing/city-5300/README.md) available; production art/LOD, encounter tuning and broad racing performance acceptance remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **V2-04-007** Exit gate: coherent procedural buildings are accepted. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **KIT-03** Finish Valley infill skins and bespoke role geometry. Reason: native views expose plain party-wall infill and parking/service roles using generic industrial cladding; part: 04; dependencies: KIT-02, immutable lot/rights-of-way constraints and material/art review; acceptance: infill joins visually match neighbors without street intrusion, and parking/service/farm roles have appropriate full exterior geometry rather than misleading reused fronts; verification: join-envelope tests, per-role coverage and native multi-angle riding/on-foot review. Performance remains V2-04-006. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **MESH-01** Model the remaining 94 facade designs from the approved three-quarter renders. Reason: the first sheet supplies six genuine meshes, not the full catalog; part: 04; dependencies: six-model kit, per-design reference review and material authoring; acceptance: every remaining facade ID maps to a distinct editable 3D model with actual openings/details/roof/sides and verified GLB LODs; verification: catalog coverage, mesh/material/bounds validation, native multi-angle renders and user art review. Partial: all 94 additional facade drafts exported with editable sources and three LODs; artist/user fidelity approval remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **MESH-02** Author the 46 structure/surface references appropriately. Reason: barns, churches, tanks and surface samples must not be miscounted as completed facade buildings; part: 04; dependencies: structure classification and reference/model grammar; acceptance: each ID becomes its appropriate volumetric structure or usable material asset with scale, provenance and export metadata; verification: type-aware coverage, geometry/material intake and native visual review. Partial: 28 standalone structures and 18 volumetric surface modules exported; final material/art and production intake gates remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).

#### Carried-forward requirements — still unfinished

- [ ] **P11-002** Create a road-world art bible for distinct town, farm, cliff, coast, and woodland identities before polishing bike/rider art. Partial: [Valley architecture vocabulary and construction contract](docs/art/BUILDING_GRAMMAR.md); cliff/coast/woodland and full art direction remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **P11-004** Author modular roads/intersections/sidewalks, storefronts/homes, barns/silos/fields/fences, cattle/tractors, cliffs/rocks/barriers, signs, poles, and landmarks. Partial: [polish06 road/paving materials](docs/testing/polish-12/pass06/README.md) connects original mipmapped asphalt to Metropolis, with restrained repairs, opaque faded paint and weathered paving seams; full modular content, authored drainage and human art/temporal acceptance remain open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **P11-005** Build the route-zone/lot/terrain/encounter pipeline and foot-accessible collision/navigation surfaces described in the environment checklist below. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ENV-001** E0: author spline, widths, shoulders/sidewalks, vertical curves, checkpoint and finish volumes. Partial: [polish pass03](docs/testing/polish-12/pass03/README.md) adds a shared authored C2 Metropolis profile, tiled apron/fields and both-route support checks; full-course human/terrain acceptance remains open. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ENV-002** E1: author distance-station zones (example: town 0-2 km, farm 2-5 km, cliffs 5-8 km) with smooth art/audio transitions. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ENV-003** E2: stamp roadside lots/terrain cells; reserve 10-30 m of critical visibility at bends and intersections. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ENV-005** E4: validate bike and on-foot collision/navigation through curbs, barns, fences, buildings, and cliffs; remove trapping/invisible barriers. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ENV-007** Define `WorldZone` ID/from/to/biome/road style/speed profile/scenery/audio/music/encounters/hazards/safe-spawn fields and corresponding schema validation. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **ARCH-005** Author track bundles containing road, ordered checkpoints, spawn groups, props/LOD, original source art, runtime GLB, and separate collider GLB. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **RIGHTS-007** Sessions 03-04: spline mesh/collision road and valid start/finish/checkpoint gates. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).
- [ ] **P02-004** Replace the generated flat polyline with an authorable Catmull-Rom/Bezier centerline supporting widths, banking, elevation, sectors, and optional route splits/merges. [Ticket #201](https://github.com/ImadMashhood/RoadDash/issues/201).


</details>

</details>

<a id="part-05"></a>

### Part 05 — World B — props, materials and procedural dressing

<details>
<summary>14 remaining requirements — expand checklist</summary>

- [ ] **RFU-WILD-05** Keep wild herds distinct from mounted cowboys/static animals and record original asset provenance. Reason: issue32 adds wildlife without replacing existing content; part:05; dependencies:HILLS-03/HILLS-05; acceptance: original recognizable horses/bison, no saddles/riders, retained existing animals and complete source/license records; verification: model/asset audit, native close views and user art review. Partial integrated evidence: [issue #32 wildlife report](docs/testing/wildlife/REPORT.md); remaining acceptance gates stay open. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).


- [ ] **RFU-RAIL-03** Place ordinary guardrails on the requested turn side. Reason: explicit right-turn/right-side and left-turn/left-side request; dependencies:HILLS-01; acceptance: stable horizontal signed turns through grades, open straights/opposite side and separate authored bridge policy; verification: signed-yaw rules and placed collider survey. Part:05. Physical, integrated and seven native functional checks pass; human full-course and broad hardware/performance acceptance remain open: [guardrail work](docs/testing/guardrails/REPORT.md). [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

- [ ] **RFU-RAIL-04** Terminate every guardrail run and gap end with solid end hardware. Reason: exposed thin beam ends; dependencies:RFU-RAIL-02/03; acceptance: readable flared terminals with matching collision and useful gap clearance; verification: terminal census/contact tests, native close views and traversal. Part:05. Physical, integrated and seven native functional checks pass; human full-course and broad hardware/performance acceptance remain open: [guardrail work](docs/testing/guardrails/REPORT.md). [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).
- [ ] **RFU-WORLD-04** Add substantial appropriate western settlement props. Reason: user reports barren Hills/western surroundings and low river in issue31; part:05; dependencies:HILLS-06 and HILLS-07; acceptance:supported shop goods, lights and outskirts scenery with clear roads and resident solids; verification:placed-geometry/clearance tests and close/wide native views. Partial shop-front and outer-lot dressing with clearance checks; remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

<!-- DEVELOPMENT_PASS_05 -->
<details>
<summary>Reviewed development pass — 10 open requirements retained (expand)</summary>



- [ ] **DESTRUCTION-02** Author dedicated broken prop variants and review damage readability. Reason: runtime crush/topple retains original meshes but is coarse damage art; part: 05; dependencies: DESTRUCTION-01, V2-05-002 and approved prop art; acceptance: original severed/broken/deformed variants for all13 Metropolis types with matching solid colliders, clear before/after silhouettes and budgeted debris, preserving racer physics and restart; verification: per-role native contact sheets, collider/reset tests and measured damaged-street performance. Partial: [Part05 furniture pass](docs/testing/part05-props/README.md) adds12 original-source buckled variants for the six crush roles with ready/material-gated presentation, preserved solid bounds and contact-timed melee. Seven topple roles, finished art approval and full damaged-street performance remain open. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

- [ ] **WORLDART-01** Rebuild the world art around the confirmed 3D Come Bye direction and measured property plan. Reason: current city/terrain/sky assets and placement remain inconsistent; part: 05/06; dependencies: WORLDPLAN-01, LAYOUT-01, LAYOUT-02, LAYOUT-03, MAT-02/MAT-03, stable LOD and performance budget; acceptance: coherent properties/field borders/access/fences, intentional building height groups,2/3/4lane transitions, consistent building textures, improved terrain/clouds/sky and readable RoadDash identity; verification: plan-to-geometry/access audits, close/far and rural/city native views, measured performance and user visual acceptance. [Direction and plans](docs/planning/world-redesign/README.md). [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

- [ ] **MAT-03** Keep distant facade proxies synchronized with new texture families. Reason: runtime-only palette or PBR changes would reintroduce close/far identity shifts; part: 05; dependencies: LOD-04 and MAT-02; acceptance: rebake against delivered close material data, update source/output hashes and mip guards, preserve matching close/far appearance; verification: source/hash audit, material coverage and paired native distance views. Partial: [polish07 source material pass](docs/testing/polish-12/pass07/README.md) coordinates24 placed families, preserves geometry, rebakes all383source bands/mips and aligns effective roughness with runtime profiles. Human near/far art, extended streaming and hardware/performance acceptance remain open. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

- [ ] **MAT-02** Author bespoke detailed albedo/PBR texture families for remaining buildings, vehicles, props and riders. Reason: shared microdetail does not finish every requested texture; part: 05; dependencies: MAT-01, source provenance and approved art direction; acceptance: per-family approved source art, consistent texel density, mip/normal/roughness review, native close/far views with no missing maps; verification: asset hash/license audit, contact sheets and in-game visual approval. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).


Repeat the reference → original textures/models → procedural placement → collision/audio/QA pipeline for props after buildings are accepted.

- [ ] **V2-05-001** Inventory reference prop categories and gameplay roles. [Scoped source catalog and rebuild queue](docs/research/props/README.md) extracted across all five courses; category/role proposals and eleven visually reviewed unresolved banks remain subject to identity/archetype/source-use review. Includes pedestrians, animals, traffic/parked vehicles, lamps/utilities, trees/plants, signs, furniture, fences, rocks and ground hazards. Source view/color/size banks are not unique finished models. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).
- [ ] **V2-05-002** Author original prop meshes and texture families. [Actual draft mesh catalog](art/props/mesh_assets/README.md): 369 source IDs, 1,107 GLBs, 13 editable Blender scenes and exported-mesh proof renders. These are rough shared-archetype geometry drafts, not faithful finished reproductions of the [66 concept sheets](art/props/concept_3d/ALL_CONCEPTS.html). Significant silhouette/material/pictogram/actor refinement, finished deformation rigs, collider refinement, wider placement and final art approval remain open. Selected drafts now run in game through PROP-03. Inspect with `cargo run --locked --bin prop_preview`; accepted race physics remain unchanged. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).
- [ ] **V2-05-003** Place props through semantic rules. PROP-03 adds reserved city sockets, existing tree/lamp replacements and traffic/NPC attachment; DRESS-01 adds131 guarded Valley props across15 roles. Full category placement, variety and encounter review remain open. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).
- [ ] **V2-05-004** Give gameplay props reliable physical/audio behavior. PROP-03 preserves existing moving-owner and ragdoll collisions and adds solid furniture; Metropolis breakables and synthesized break cues are verified in DESTRUCTION-01; other category audio and comprehensive behavior/art QA remain open. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).
- [ ] **V2-05-005** Exit gate: dressed world remains playable. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).

#### Carried-forward requirements — still unfinished

- [ ] **ENV-004** E3: place memorable landmarks plus interactive fences, cows, cars, rocks, and tractors; make encounters readable rather than unavoidable surprise spawns. [Ticket #202](https://github.com/ImadMashhood/RoadDash/issues/202).


</details>

</details>

<a id="part-06"></a>

### Part 06 — World C — NPCs first, then sky/terrain/landscape art

<details>
<summary>61 remaining requirements — expand checklist</summary>

- [ ] **POLISH-ROAD-01** Compare render-only Hills asphalt materials for readable road texture at speed. Requires HILLS-ROAD-DEPTH-01. Poly Haven Asphalt Track is the selected default. Review road lighting and distance shimmer on the target GPU across a full run. [Evidence](docs/testing/graphics-polish/REPORT.md) [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-TREE-LOD-02** Add denser distant trees and a far woodland tier. This Part 06 task builds on SCENERY-LOD-01. Verify a larger grounded population with bounded triangles and independent collision through a placed census and a native benchmark. Hills uses its original woodland distribution with roughly triple the roadside, middle, and backdrop placement density. Roadside, town, and backdrop trees have three tiers. The planting pass applies crown spacing and slope checks across layers. [Tree clearance evidence](docs/testing/hills-tree-clearance/REPORT.md). [Slope infill evidence](docs/testing/hills-slope-infill/REPORT.md). [Tree family evidence](docs/testing/hills-tree-families/REPORT.md). [Placement evidence](docs/testing/hills-woodland-restored/REPORT.md). [Earlier work](docs/testing/hills-contact-and-scenery/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-BRIDGE-FLOOR-01** Close gaps visible through the bridge floor at race speed. This Part 06 task builds on HILLS-SURFACE-POLISH-01. Verify support across the span and approaches and inspect the deck in a close-up native ride. [Evidence](docs/testing/hills-contact-and-scenery/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-HERD-04** Shape both cattle crossings into irregular diagonal bands so the formations look less uniform. This Part 06 task builds on HILLS-HERD-03. Verify varied per-cow spacing and drivable gaps through placement sampling and a native race. [Evidence](docs/testing/hills-contact-and-scenery/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-HERD-03** Widen and vary both Hills herd formations. Reason: full-field riders spend long periods near the crossings at low speed; part: 06; dependencies: HILLS-HERD-02; acceptance: both 20-cow crossings remain solid with driveable gaps and fewer native queues; verification: synchronized formation, physical contact and matched race logs. [Evidence](docs/testing/hills-herd-verge-tuning/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-SURFACE-POLISH-01** Refine player dust, sand slowdown and bridge shoulders. Reason: local tire dust disappeared and the deck shoulders showed exposed geometry; part: 06; dependencies: HILLS-POLISH-02 and the tire plume pool; acceptance: local dust in crowded scenes, gentler sand, closed abutment geometry and a close-up visual review; verification: pool, surface and bridge regressions plus native image review. [Evidence](docs/testing/hills-race-polish-and-planning/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-MEADOW-01** Blend Hills city terrain and tuft density into the first open meadow. Reason: grass starts abruptly; part: 06; dependencies: HILLS-03 and existing terrain support; acceptance: coherent gradient at driving height; verification: coverage and native transition views. [Evidence](docs/testing/race-performance-hard-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **SCENERY-LOD-01** Add tiered tree, rock, and small scenery meshes. Reason: expand perceived depth within a stable frame budget; part: 06; dependencies: Hills and city dressing; acceptance: reduced far geometry with resident collision; verification: LOD geometry and representative native captures. [Evidence](docs/testing/race-performance-hard-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-HILLS-WOODLAND-01** Populate distant Hills slopes with batched woodland. Reason: sparse distant ridgelines in the Hills playtest; part: 06; dependencies: Hills terrain, route projection and existing woodland; acceptance: thousands of grounded distant trees with bounded render geometry and unchanged collision count; verification: placement tests, native screenshots and paired GPU frame timing. [Implementation and evidence](docs/testing/hills-race-outcomes/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **SCENIC-HORIZON-01** Give the courses distant skylines and ridges, with fuller Hills meadow and woodland. Reason: the horizon and slopes feel empty; part:06; dependencies: SKY-01, HILLS-03 and existing placement budgets; acceptance: distinct urban and rural layers, coherent fog, clear roads and stable performance; verification: skybox tests, native urban and rural views, and matched frame cost. [Evidence](docs/testing/scenic-horizon/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **COURSE-TERRAIN-01** Smooth the Hills terrain transitions and increase grass on Hills, Metropolis and Valley. Reason: visible seams and sparse meadow in the current playtest; part:06; dependencies: RFU-WORLD-07 and existing terrain/grass batches; acceptance: continuous terrain lighting and road-edge color, more grounded vegetation with clear paths and unchanged terrain collision; verification: mip and geometry tests, native meadow/dune views and selector capture. [Evidence](docs/testing/course-presentation-polish/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-POLISH-02** Improve Hills bridge approach, grass and mounted movement. Reason: repair the visible bridge seam and improve roadside presentation; part: 06; dependencies: HILLS-01 and HILLS-CATTLE-01; acceptance: closed visual join, bounded grass, slower cattle, animated mounted cowboy legs and measured cost; verification: geometry checks and native review in the [race polish report](docs/testing/race-polish-followup/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-CATTLE-01** Correct the Hills cattle formation and heading at two crossing sites. Reason: the original cattle slide sideways in one row; part: 06; dependencies: COURSE-CROSSING-01 and cow patrols; acceptance: two groups of six, two rows of three, correct heading in both directions, usable ground and road contact; verification: formation test, native smoke and race-speed review in the [Hills encounters report](docs/testing/hills-encounters/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **HILLS-TOWN-01** Stage three brawls and two shootouts in Western town. Reason: add activity to the shared main street; part: 06; dependencies: HILLS-03 and pedestrian rigs; acceptance: two roadside brawls and one in the road, two roadside shootouts, alternating actions with localized sound and readable poses; verification: scene fixture, native smoke and race-speed review in the [Hills encounters report](docs/testing/hills-encounters/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **COURSE-CROSSING-01** Ground Hills cowboys, expand the Hills herds and increase pedestrian crossings on all four courses. Reason: partially buried mounts and sparse crossings; part:06; dependencies: RFU-HILLS-05, RFU-WILD-06 and shared pedestrian admission; acceptance: half the previous Hills city walker count rounded up, retained crossings, more staged walkers on each course, mounted shoulder clearance and five farm cows per parcel/six cattle per crossing herd; verification: authored census, support tests and native route walkthrough. [Evidence](docs/testing/course-presentation-polish/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WILD-01** Add coherent moving wild horse herds to Hills. Reason: issue32 requests life beyond traffic; part:06; dependencies:HILLS-01, RFU-WILD-03/04; acceptance: distinct off-road regional herds, terrain-grounded continuous gait/group movement and no nearby frozen actors or population popping; verification: whole-path clearance/coherence tests and native near/mid/far/traversal motion captures. Partial integrated evidence: [issue #32 wildlife report](docs/testing/wildlife/REPORT.md); remaining acceptance gates stay open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WILD-02** Add varied bounded bison herds to Hills. Reason: issue32 requests regional herd variety; part:06; dependencies:RFU-WILD-01/03/04; acceptance: readable original bison, varied group sizes, coherent motion and suitable mountain/arid-transition placement; verification: population/path/gait bounds and native motion/art review. Partial integrated evidence: [issue #32 wildlife report](docs/testing/wildlife/REPORT.md); remaining acceptance gates stay open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WILD-03** Bound wildlife populations, distance work and LOD cost. Reason: performance is the highest priority; part:06; dependencies:PERF-08 and RFU-WILD-01/02; acceptance: explicit population/animation/render budgets, no distant per-animal terrain/path work, matched release enabled/disabled loading/frame/memory measurements with representative traffic; verification: runtime counters, matched quiet performance repeats and native distance traversal. Broad hardware acceptance remains open. Partial integrated evidence: [issue #32 wildlife report](docs/testing/wildlife/REPORT.md); remaining acceptance gates stay open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WILD-04** Specify and verify wild-herd road/contact policy. Reason: issue32 did not authorize new animal hazards; part:06; dependencies:existing collision/recovery and HILLS-01; acceptance: off-road scenic-only herds, no road crossing/colliders/damage, full swept road/fence/prop clearance and retained existing animal contacts; verification: authoring/placed-geometry tests, native contact inventory and both-rig recovery controls. Partial integrated evidence: [issue #32 wildlife report](docs/testing/wildlife/REPORT.md); remaining acceptance gates stay open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).


- [ ] **RFU-RAIL-05** Validate guardrail gap spacing, terrain access and bridge exceptions. Reason: openings must work in the actual landscape; dependencies:RFU-RAIL-01/02/03/04 and HILLS-08; acceptance: bounded long runs, practically traversable gaps, preserved open suspension edges/thick supports, both branch/rig recovery and human full-course acceptance; verification: native gap/route/recovery receipts, collision tests and full-course review; hardware/performance acceptance remains open. Part:06. Physical, integrated and seven native functional checks pass; human full-course and broad hardware/performance acceptance remain open: [guardrail work](docs/testing/guardrails/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-CITY-01** Increase Metropolis urban pedestrian population and purposeful crosswalk use. Reason: city still feels sparse; part:06; dependencies: CITY-ACTIVITY-02, patrol authoring and RFU-PERF-06; acceptance: measured higher resident count than384, more completed grounded crossings without crowd jams, rural counts and solid interactions preserved; verification: generated census, crossing progress tests, both-route native surveys and matched frame profiles. [Issue](https://github.com/ImadMashhood/RoadDash/issues/43). Authoring and scripted both-route native evidence: [issue #43 city-life report](docs/testing/issue-43-city-life/REPORT.md); matched frame and human review gates remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-CITY-02** Widen usable Metropolis sidewalks without shrinking the approved roadway. Reason: current walking bands look narrow; part:06 coordinating04; dependencies: ROAD-WALK-01, SIDEWALK-01 and RFU-CITY-01; acceptance: continuous capsule-clear walking routes, retained4/3/4 lanes and closed building envelopes/parking; verification: authored right-of-way geometry, physical two-way foot crossings and native street views. [Issue](https://github.com/ImadMashhood/RoadDash/issues/43). Authoring and scripted both-route native evidence: [issue #43 city-life report](docs/testing/issue-43-city-life/REPORT.md); matched frame and human review gates remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-CITY-03** Line suitable Metropolis sidewalks with more trees. Reason: avenues remain bare; part:06 coordinating05; dependencies: RFU-CITY-02 and existing vegetation/collision; acceptance: varied bounded supported tree placement with pedestrian clearance, no doorway/crosswalk blockage and distance LOD; verification: placement/collision census, close/far native views and render cost. [Issue](https://github.com/ImadMashhood/RoadDash/issues/43). Authoring and scripted both-route native evidence: [issue #43 city-life report](docs/testing/issue-43-city-life/REPORT.md); matched frame and human review gates remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-CITY-04** Broaden Metropolis curb and district prop variety. Reason: repeated furniture makes western/city blocks look plain; part:06 coordinating05; dependencies: RFU-CITY-02/03, prop catalog and RFU-PERF-06; acceptance: original varied district-specific props with solid/support-aware placement and readable crossing/doorway space; verification: source/rights audit, placed-geometry census, native views and frame cost. [Issue](https://github.com/ImadMashhood/RoadDash/issues/43). Authoring and scripted both-route native evidence: [issue #43 city-life report](docs/testing/issue-43-city-life/REPORT.md); matched frame and human review gates remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).



- [ ] **RFU-TRAF-01** Pass sustained slower civilian leaders. Reason: issue27 reports indefinite tractor/truck queues; part:06; dependencies:P08-005 and shared traffic support; acceptance: tractors remain slowest, semis next, cars faster, with eventual passing in an opening; verification: deterministic core/native multi-follower runs on Hills/Metropolis. Evidence: [civilian overtaking](docs/testing/civilian-overtaking/REPORT.md): native selected passes, full-fleet progress and corrected endpoint admission verified; human full-course acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-TRAF-02** Reserve opposing-lane passes using vehicle length, relative speed and merge room. Reason: opposing large traffic must prevent unsafe completion; part:06; dependencies:RFU-TRAF-01; acceptance: both directions reject blocked horizons and retain terrain/bridge support; verification: oncoming-car/long-trailer fixtures and native motion/support checks. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-TRAF-03** Allow civilian passing despite an upright oncoming biker. Reason: explicitly requested gameplay hazard; part:06; dependencies:RFU-TRAF-02 and physical contact/recovery; acceptance: biker presence alone does not veto a pass, no teleports/collision exemptions, downed-person yielding retained; verification: paired biker/no-biker native decision fixture and collision/recovery regressions. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-TRAF-04** Resolve competing civilian passes and new obstructions. Reason: prevent overlapping claims and perpetual queues; part:06; dependencies:RFU-TRAF-01/02; acceptance: deterministic reservation, bounded abort/merge and eventual progress with room; verification: multi-follower and mid-pass obstacle tests, measured planner cost and native motion; long-race/hardware performance acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-SKY-01** Verify convincing spatial clouds in Metropolis. Reason: issue30 user visual request; part:06; dependencies:SKY-SUN-01 and HILLS-10; acceptance: depth/parallax in native driving and distant views using the shared bounded renderer; verification: cloud density/budget tests and moving native captures, separate user art approval. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-SKY-02** Add visible natural bird groups to Metropolis. Reason: issue30 finds Hills-only bird spawning; part:06; dependencies:RFU-SKY-01 and existing atmosphere lifecycle; acceptance: bounded coherent flocks, inexpensive gradual distance behavior, pause/reset safety; verification: installed pool/flock/lifecycle tests and moving native rural/city views. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-SKY-03** Preserve coherent sunlight, final render-camera culling and Hills atmosphere. Reason: issue30 shared-renderer integration; part:06; dependencies:SKY-01 and HILLS-04; acceptance: one light direction/exposure profile, propagated-camera fade, unchanged physical rigs/content and Hills dust; verification: both-map install/lighting tests and native controls. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-SKY-04** Expose independent cloud/bird quality controls and measure their cost. Reason: issue30 prioritizes performance; part:06/16; dependencies:PERF-08 and RFU-SKY-01/02; acceptance: bounded full/low/fallback clouds and bird switch, matched release wall-frame/load/memory comparisons on both maps; verification: quality tests and independent-toggle native runs, GPU/broad hardware gates remain separate. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **RFU-WORLD-01** Extend hillside woodland onto distant slopes. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:HILLS-03 and PERF-08; acceptance:supported clustered trees at near and distant driving views, bounded spatial meshes and resident collision; verification:deterministic placement/road/support tests, native route views and measured render cost. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WORLD-02** Vary and widen under-dressed grass and vegetation. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:HILLS-03 and RFU-WORLD-01; acceptance:irregular meadow coverage and clear farms/roads, bounded rendering; verification:placement tests and matched driving views. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WORLD-03** Add western plateaus, mountains and varied landforms. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:HILLS-02 and HILLS-07; acceptance:continuous remote relief outside settlement lots and unchanged road profiles; verification:terrain continuity/support tests and both-branch native captures. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WORLD-05** Enrich desert Hills through landforms, scenery and wildlife coordination. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:RFU-WORLD-03/04 and issue32 wildlife; acceptance:distinct populated desert vistas without additional traffic budgets; verification:full-route views, wildlife integration and combined cost measurement. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WORLD-06** Raise the bridge river with coherent banks and support. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:HILLS-08 and HILLS-11; acceptance:water remains seated on raised resident canyon bed, open bridge edges and deep physical falls retained; verification:exact terrain/water tests and native bank/bridge/fall/recovery cases. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **RFU-WORLD-07** Blend road, sand and grass without hiding physical classification. Reason: user reports barren Hills/western surroundings and low river in issue31; part:06; dependencies:issue29 sand boundary and HILLS-03; acceptance:consistent per-vertex material transition and physical biome classification; verification:boundary assertions and matched native road/grass/sand captures. Partial implementation and remaining gates: [world follow-up](docs/testing/issue31-world/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-10** Add bounded volumetric clouds to Hills with measured cost. Reason: user requests volumetric clouds while prioritizing speed; part:06; dependencies:HILLS-04 and PERF-08; acceptance: visible spatial cloud depth, coherent daylight, fixed resource/step budgets and a measured low-cost option, no unverified FPS claim; verification: native cloud views, fixed-budget tests and matched release performance comparison. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-07** Replace the plain Hills composition with a clearly urban opening, developed rolling-hill farms and giant rocks, and dense close western frontage. Reason: user rejected the sparse result and requested the earlier farm concept; part:06; dependencies:HILLS-01/03/06; acceptance: city before hills, no opening farms, supported farm parcels on hills, visibly denser buildings close to both town roads without blocking roads or mounted paths; verification: actual footprint/support tests, driving-height city/farm/town captures and full-course review. Partial implementation and current checks: [revision evidence](docs/testing/hills-revision/REPORT.md); full acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-08** Add a suspension bridge over a physical canyon with open edges and thick square supports. Reason: user requests a memorable bridge where riders can fall or be kicked off; part:06; dependencies:HILLS-01 and existing collision/recovery; acceptance: supported suspended deck, deep canyon below, original towers/cables, open deck edges with no low railing or hidden blocking collider, thicker square vertical supports and working fall/recovery; verification: physical deck/open-edge/support/fall tests and native bridge views and fall fixture, preserving accepted rigs. Partial implementation and current checks: [revision evidence](docs/testing/hills-revision/REPORT.md); full acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-09** Add moving eighteen-wheel semitrailers and agricultural tractors to Hills traffic. Reason: user requests richer vehicle traffic; part:06; dependencies:HILLS-01/02/08 and existing traffic/network interfaces; acceptance: recognizable original/reused vehicles, full-size collision and articulated turning, safe supported course/branch traversal, consistent traffic avoidance and guest presentation, no other-map regression; verification: wheel/dimension/path tests, native moving-traffic views, bridge/town traversal and recovery controls. Partial implementation and current checks: [revision evidence](docs/testing/hills-revision/REPORT.md); full acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-04** Polish Hills atmosphere with grounded dust, flying birds, coherent clouds and improved lighting. Reason: explicit extra polish request; part:06; dependencies:HILLS-01/03 and existing sky/presentation systems; acceptance: bounded effects, dust tied to actual moving ground contacts/surfaces, pause/reset safety, coherent sun/fog/IBL, no other-map or physics regression; verification: effect budgets/state tests, native active views and recovery/legacy controls. Human art and full-course performance remain open. Partial: implemented and technically checked in [Hills polish evidence](docs/testing/hills-polish/README.md); final human acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-05** Add cowboys riding moving horses around Hills. Reason: explicit mounted-life request; part:06; dependencies:HILLS-03 and authoritative world-actor interfaces; acceptance: recognizable riders, horse gait, supported clear patrols, matched physical bodies, pause/restart and host/guest consistency without player-rig tuning; verification: path/body/animation tests, native movement/contact/recovery evidence. Full animal behavior/art remains open. Partial: implemented and technically checked in [Hills polish evidence](docs/testing/hills-polish/README.md); final human acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-06** Enrich Hills with original cacti, tree variation, rocks/deadwood and western street details. Reason: user grants agents room for environmental polish; part:06; dependencies:HILLS-03; acceptance: biome-specific original/reused assets, road-clear supported placement, bounded detail independent of solid collision and readable town/dunes; verification: actual-placement/support tests, provenance and native close/wide views. Final art and target-hardware performance remain open. Partial: implemented and technically checked in [Hills polish evidence](docs/testing/hills-polish/README.md); final human acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-01** Add a separate12.5km Hills course with city opening, winding elevated hills, flat western town and dune finish. Reason: user map request/reference on2026-11-10; part:06; dependencies: existing track, road/terrain collision and race systems; acceptance: selectable course, strong supported relief/guardrails, preserved legacy maps/default, complete race/checkpoints/retry and both physical rigs; verification: route/content tests, locked regression suite and native Hills survey/recovery. Human full-course feel and hardware review remain open. [Western main street bend and AI bank](docs/testing/western-bends/REPORT.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-02** Split Hills at town entry and rejoin inside the town before its exit. Reason: user's explicit correction to the reference diagram; part:06; dependencies:HILLS-01 and existing branch navigation; acceptance: fork around5.5km, merge around7.4km with town continuing to8.5km, two supported race corridors, correct AI/traffic/minimap/checkpoints and no shortcut wins; verification: route projection/choice/gate tests and native both-branch coverage. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **HILLS-03** Populate Hills with original western storefronts, cattle, horses, cowboys and trucks, plus trees, grass, farms and city/hill/dune scenery. Reason: requested setting, asset reuse and follow-up for a livelier countryside; part:06; dependencies:HILLS-01/HILLS-02 and original prop catalog; acceptance: buildings on both sides of both town branches and after merge, road-clear trees/grass/pastures/farms, solid supported props/railings, distinct requested silhouettes and retained collision/recovery; verification: asset provenance, placed-geometry tests and native visual review. Final art, animal animation and broad performance approval remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).


- [ ] **CROP-TRAIL-01** Add farm crops with animated persistent crash, walking and driving deformation. Reason: user wants visible interaction trails in fields; part: 06; dependencies: WORLDART-01, current fixed simulation and vegetation renderer; acceptance: actual field crops, contact-only continuous footprints and trails, smoothly animated bends retained through the race and cleared on restart, bounded state/uploads/geometry; verification: contact/reset/sweep tests, native visual sequences and measured memory/CPU/render cost with documented method comparison. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

- [ ] **CITY-LIFE-02** Increase only urban traffic/pedestrian density and eliminate kinematic recycle-speed spikes. Reason: city is underpopulated and crossing cars occasionally jump at extreme speed; part: 06; dependencies: DOWNTOWN-01, AI-12; acceptance: extra cars stay in city, increased capsule-clear urban patrols, backend-safe recycling, preserved farm density and legacy maps; verification: fixed-step recycle regression, authoring counts and native actor/traffic surveys; broad hardware performance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

<!-- DEVELOPMENT_PASS_06 -->
<details>
<summary>Reviewed development pass — 11 open requirements retained (expand)</summary>

- [ ] **NPC-SEAMS-01** Repair civilian source binds/weights and visible segment seams. Reason: user reports floating NPC pieces; part: 06; dependencies: current actor skin catalog and preserved physical drivers; acceptance: connected-looking torso/limbs throughout walking, impact and ragdoll poses without replacing physics; verification: per-family bind/weight/attachment tests and close-up native visual review. Actor lifecycle smoke alone is insufficient. Partial: [Part06 civilian weight pass](docs/testing/part06-npcs/README.md) adds shared source-space multi-bone fields, a continuous pelvic midline and bounded conforming neutral-surface refinement across55 families/two LODs; exact physics/cow assets remain unchanged. Mean posed attachments improve, but some coarse torso/shoulder samples worsen, original volume seams/art approval and full performance remain open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

Repeat the same pipeline for pedestrians, riders, animals and believable NPC activity first. Then study and rebuild skyboxes, atmosphere, landscape textures and terrain materials; integrate them into the first map.

- [ ] **V2-06-001** Build NPC reference catalog and original character variants. Pedestrian/animal source banks are included in the [shared prop catalog](docs/research/props/README.md); PROP-03 binds draft human/cow appearances to existing walking and ragdoll frames; identity/species review, finished deformation and animations remain open. Preserve the accepted human/quadruped physical rigs when replacing visuals. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-002** Create animal-specific art, animation and physical responses. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-003** Populate the world with believable NPC activity. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-004** NPC exit gate before the landscape pass. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-005** Study skyboxes, atmosphere and landscape references. Partial: [landscape source/compatibility review](docs/testing/landscape-graphics/PROVENANCE.md) records three pinned open-source Bevy grass implementations and the supplied pastoral references; no external code/media imported. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-006** Author original sky and landscape textures/materials. Partial: [landscape follow-up](docs/testing/landscape-graphics/README.md) adds shared original mipmapped ground flecks, coherent pasture/grain/fallow tint and material-matched soil edges; full landscape art acceptance remains open. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-007** Integrate landscape art with the playable world. Partial: [bounded farm landscape pass](docs/testing/landscape-graphics/README.md) adds original deterministic grass, coherent field variation and irregular soil shoulders; full-map art, temporal/hardware/performance and user acceptance remain open. Follow-up ADR118 adds a gravel-to-grass verge, fence-clear cow placement and16 existing farm props; see [farm verge evidence](docs/testing/farm-verges/README.md). ADR119 adds thinner curved grass with bounded GPU wind; see [grass and clothing evidence](docs/testing/stylized-humans-grass/README.md). [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **V2-06-008** Landscape exit gate: the complete first-map art pass is accepted. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).

#### Carried-forward requirements — still unfinished

- [ ] **ENV-008** Implement cow grazing/startled/turn/cross/react states with simple critical collision proxies; animal ragdolls remain optional cosmetics. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).
- [ ] **P08-005** Add traffic gap keeping, braking, lane changes/intersections, and obstacle rerouting. [Ticket #203](https://github.com/ImadMashhood/RoadDash/issues/203).


</details>

</details>

<a id="part-07"></a>

### Part 07 — Weapons and complete riding combat

<details>
<summary>14 remaining requirements — expand checklist</summary>

- [ ] **AI-NEARBY-FIGHT-01** Increase nearby offline rival combat. Reason: normal and medium nonfighters could not start passing exchanges; part:07; dependencies: shared strike scheduler and rival mind; acceptance: nearby moving opportunities on each difficulty, shorter bounded cooldowns, unchanged hit geometry and no stopped-target queues; verification: rival intent and combat regressions, native race smoke and human frequency review. [Evidence](docs/testing/crossing-impacts-combat/REPORT.md). [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).

- [ ] **COMBAT-CONDITION-01** Apply authored bike and rider condition damage to confirmed strikes. Reason: set up a tunable combat foundation; part: 07; dependencies: RFU-RACE-HEALTH-01 and active weapon catalog; acceptance: separate targets, compatible content, preserved hit timing; verification: data validation and live confirmed contact. [Evidence](docs/testing/race-performance-hard-world/REPORT.md). [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).


- [ ] **FEEL-WEAPON-01** Keep both hands on grips and show weapons only during attacks. Reason: user rejects permanent armed ready pose; part:07; dependencies: V2-07-002; acceptance: inventory does not change idle grip pose, attack hand/weapon agree and idle/kick/recovery hide weapon; verification: animation/inventory regression tests and native left/right weapon review. In progress: [implementation and evidence](docs/testing/menu-combat-polish/REPORT.md). [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).

- [ ] **FEEL-HIT-01** Make unarmed contacts forgiving and impacts readable to attacker and victim. Reason: user reports tight hitboxes and weak feedback; part:07; dependencies: authoritative strike scheduler and hit reaction; acceptance: bounded expanded body envelope, preserved side/LOS/one-hit rules, flinch/audio/HUD feedback; verification: contact envelope, combat/reaction regressions and native feel review. In progress: [implementation and evidence](docs/testing/menu-combat-polish/REPORT.md). [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).



<!-- DEVELOPMENT_PASS_07 -->
<details>
<summary>Reviewed development pass — 10 open requirements retained (expand)</summary>

Add weapons after motion and world foundations: reference behavior, original assets, pickups, timing, contacts, animations and fair rival use. Existing punches/kicks remain working foundations. A [first-club development pass](docs/testing/part07-weapons/README.md) integrates pickup/drop, authored side attacks and shared rival contact rules; broad art/arsenal/balance/exit gates remain open.

- [ ] **V2-07-001** Research weapon behavior and define original data/assets. Partial: pinned R01 study, original Club/Chain/Whip/RollingPin/BaseballBat sources/GLBs and validated schema2 family reach/stamina/cooldown, with schema1 compatibility (ADR085/100); full specialist behavior/art and acceptance remain open. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **V2-07-002** Integrate weapon animations, contacts and outcomes. Partial: five typed inventory/pickup/drop families, frozen family contact rules and ready model fallback now integrate with existing side clips/recovery (ADR100); distinct/flexible attack motion, holster/equip art and acceptance remain open. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **V2-07-003** Teach rivals fair weapon use and tune combat. Partial: stable seeded family loadouts, per-family reach/cost/cooldown, shared pickup/LOS/tells and exact attacker retaliation; defense/personality tuning and human balance remain open. See [fresh arsenal evidence](docs/testing/part07-arsenal-fresh/README.md). [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **V2-07-004** Exit gate: weapons improve the race loop. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).

#### Carried-forward requirements — still unfinished

- [ ] **ARCH-004** Define weapon timing/range/stamina/damage/stagger/knockback/pickup data and bike class/mass/top speed/torque/grip/lean/durability/visual-asset data as authored files. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **RIGHTS-011** Sessions 13-15: punches/kicks, timing/range/stagger validation. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **P05-004** Define typed ability data for startup/active/recovery, range, stamina cost, impulse, damage, stagger, and cooldown; initial punch timing 0.15/0.12/0.30 s and kick timing 0.24/0.16/0.50 s are tuning proposals. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **P05-005** Use stable side/front cones and transient swept sensor volumes; resolve each attack once with attacker/target/attack ID/contact point/relative speed/tick/result fields. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **P05-007** Build a matched-speed side-by-side combat harness; test no double-hit, misses 0.5 m beyond range, and cooldown/stamina/immunity boundaries. Partial: first-club real-input moving fixtures at30/60/120/144Hz cover contact poses, misses/LOS/side/immunity, data changes and interruption; full harness presentation and exhaustive boundary matrix remain open. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).
- [ ] **P05-008** **Exit gate:** three minutes of enjoyable punch/kick combat without weapons, with timing and hit validation evidence. [Ticket #204](https://github.com/ImadMashhood/RoadDash/issues/204).


</details>

</details>

<a id="part-08"></a>

### Part 08 — Police, pursuit and arrest/escape loop

<details>
<summary>11 remaining requirements — expand checklist</summary>

- [ ] **POLICE-REINTRO-01** Validate police/rival traffic flow before restoring default deployment. Reason: police are temporarily disabled at the user's request after a stopping-field report; part: 08; dependencies: POLICE-PAUSE-01, AI-LAUNCH-01 and existing pursuit/arrest implementation; acceptance: slow/stopped/pursuing officer creates no persistent rider queue or invalid melee pursuit, full-course traffic/racing/recovery and human challenge review pass, default deployment is restored only when requested; verification: deterministic officer/rival encounters plus opt-in full-race native traces and human review. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).

- [ ] **POLICE-ART-01** Give the officer a distinct uniform texture and custom police motorcycle. Reason: user wants identifiable police presentation; part: 08; dependencies: COP-01, current rider/bike assets; acceptance: original readable officer/bike identity at gameplay distance, preserved rider/bike physical rigs and pursuit/arrest/recovery behavior; verification: model parity, police native captures and pursuit/recovery tests. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).

Add police after weapons: patrol, violations, pursuit/interception, knockoffs, on-foot chase, arrest/escape and fair feedback. Finish the offline loop before Part 09.

Partial: [Part08 resident police pass](docs/testing/part08-police/README.md) integrates one non-racing motorcycle through shared handling/combat/recovery, validated authored rules, witnessed violations, bounded LOS pursuit/search, safe arrest and retry. Fresh follow-up corrects unseen interception direction, last-seen Search braking and repeated pursuit cues, and adds warning/loss countdowns (ADR101; [evidence](docs/testing/part08-police-fresh/README.md)). Bespoke police art, broader target discretion, human fairness, full performance/hardware and exit acceptance remain open; P08-006 alone is verified in Part00; the other9 requirements retain unmet gates.

- [ ] **V2-08-001** Research original police behavior and author police content. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **V2-08-002** Implement bounded police pursuit and interceptions. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **V2-08-003** Integrate rider knockoff, on-foot pursuit and arrest/escape. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **V2-08-004** Tune police feedback and fairness. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **V2-08-005** Validate the complete offline loop before Part 09. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **V2-08-006** Exit gate: proceed to existing Part 09, then Part 10. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).

#### Carried-forward requirements — still unfinished

- [ ] **RIGHTS-014** Sessions 23-24: police, town/farm/cliff audio zones, placeholder soundscape. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **P08-004** Implement Cruise/SeekOvertake/Defend/Attack/Recover/Pursued/Arrested states with a blackboard and aggressive/cautious/opportunistic/reckless weights. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).
- [ ] **P08-009** **Exit gate:** fair, repeatable four-racer race with traffic, police, and melee, including opponent overtakes, hits, and recovery. [Ticket #205](https://github.com/ImadMashhood/RoadDash/issues/205).

</details>

<a id="part-09"></a>

### Part 09 — Vertical-slice playtest gate

<details>
<summary>22 remaining requirements — expand checklist</summary>

Then resume the original Part 09: full offline-slice validation, ten external play sessions, fun metrics, tuning and measured performance. Keep the original acceptance criteria.

First development pass: [isolated scripted entry/race/results receipts](docs/testing/part09-start/README.md). The approved 12km Metropolis default is retained; no human sessions or three-minute/four-racer gate is claimed.

- [ ] **P09-AUTO-01** Verify an isolated current-course scripted slice suite. Reason: reproducible failure-reporting is needed before external playtests; part: 09; dependencies: native frontend, club grid, police and recovery fixtures; acceptance: protected new receipt directories, isolated saves/preferences, pinned seeds, process failure/timeout reporting and actual native entry/police/recovery passes on the approved map; verification: CLI tests plus per-case native logs/reports. Partial: entry mode is implemented; the combined full suite remains unverified. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).

- [ ] **P09-001** Consolidate the three-minute town/farm/cliff route with player plus three AI, traffic/police, punch/kick, manual foot control, foot finish, checkpoints, results, and retry. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-002** Run at least ten external play sessions with recordings, handling A/B comparisons, perceived-speed/crash feedback, and failure/input notes. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-003** Measure finish rate, retries, voluntary replay, attack/hit counts, collisions, and time outside player control; record the five biggest frustrations. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-004** Test the proposed fun targets: 80% finish within three tries, over 50% voluntary replay, and time outside control below 12% of a session. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-005** Measure a 1080p Fedora/RTX 3080 slice with all P0 systems active against a stable 60 FPS baseline; store P95 frame-time evidence. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-006** Record keep/change/remove decisions and freeze the minimal controller/combat/race interfaces for the network spike. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P09-007** **Exit gate:** core loops need no debug intervention and external playtest evidence supports replaying the graybox; retune before expanding content otherwise. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **ENV-009** Verify a distinct silhouette/encounter every 10-25 s at 100-220 km/h and recognizable locations without reading the HUD; record the on-foot hazard audit and frame times. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **RIGHTS-010** Sessions 11-12: timer, standings, results, complete retry loop and evidence. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **RIGHTS-013** Sessions 19-22: AI and traffic budgets, repeatable full race. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **RIGHTS-015** Sessions 25-27: ten external playtests, metrics, tuning, frustration fixes. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P02-010** Build a short approximately 2 km handling road, then a roughly 6-9 km town -> farm -> cliff corridor tuned for a three-minute race, with straight, turns, hairpin, and hazards. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P02-011** **Exit gate:** an authored graybox supports a complete race with valid gates, stable collision, clear progress, and no terrain fall-through. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-003** Add seeded starts, ordered forward-crossed checkpoints, route segments, canonical racer-level progress, and out-of-bounds recovery. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-004** Accept a valid forward finish from either rider or bike with shared racer identity; record source OnFoot/Bike and a single finish tick/event/payout. **Correction:** bike/foot finish foundations already exist (FOOT-001/002/006); full Part09 race/edge-case acceptance remains open. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-005** Reject backward crossings, skipped gates, shortcuts, and finish teleports; handle same-tick rider/bike crossing exactly once. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-006** Add distance/progress, bike damage, weapon state, and on-foot bike-direction/distance HUD; retain stable placement on split routes and off-road movement. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-008** Verify retry retains settings while resetting all live race state, including traffic and recovery actors. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P07-009** **Exit gate:** repeatable approximately three-minute start-to-results-to-retry race with stable, checkpoint-validated bike and foot finishes. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P08-003** Route AI through the same `BikeControl`/vehicle physics interface as human input; remove hidden grip/acceleration differences unless explicitly presented as difficulty assists. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).
- [ ] **P08-008** Add AI debug goals, paths, desired speeds, and headless tournaments; complete 100 races without deadlock and test human/AI foot recovery separately. [Ticket #206](https://github.com/ImadMashhood/RoadDash/issues/206).

</details>

<a id="part-10"></a>

### Part 10 — Networking feasibility spike

<details>
<summary>10 remaining requirements — expand checklist</summary>

Then resume the original Part 10: a measured server-authoritative two-client networking spike. The original documentation change did not authorize networking. The 2026-11-09 user request now authorizes player-hosted multiplayer; engine migration and the remaining production acceptance gates are not implied.

- [ ] **P10-001** Introduce Lightyear only after the offline slice gate; run a headless authoritative server with two LAN clients on one graybox track. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-002** Send tick/sequence-numbered input batches covering bike controls, attacks, manual foot movement, and remount; server owns simulation, hits, rankings, and rewards. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-003** Predict local movement, buffer/interpolate remote snapshots, reconcile errors, and deduplicate confirmed combat/crash/result events. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-004** Test 2 -> 4 players, high-speed opposing collisions, and punch adjudication; consider server-owned simplified/cosmetic client ragdolls. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-005** Measure 60 Hz server simulation, 20-30 Hz snapshots, and an initial bandwidth target below 100 kbps/client for four players. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-006** Exercise 0/50/100/150 ms RTT, jitter, and 0/1/5% packet loss; record correction distances, response, recoverability, and consistent hit outcomes. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P10-007** **Exit gate:** two clients race at 100 ms simulated RTT, loss does not create a desync storm, and the authority/physics approach is documented with measurements rather than deterministic-lockstep assumptions. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **ARCH-008** Document snapshot/prediction/reconciliation assumptions and clock offsets; do not require cross-machine bit-identical physics or replicate individual cosmetic fragments. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **RIGHTS-016** Sessions 28-30: reproducible two-client/server Lightyear spike and 100 ms test report. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).
- [ ] **P06-011** Separate simulation-critical colliders from cosmetic debris; budget ragdoll bodies/joints and avoid per-fragment replication. [Ticket #207](https://github.com/ImadMashhood/RoadDash/issues/207).

</details>

<a id="part-11"></a>

### Part 11 — Remaining production-art integration and acceptance

<details>
<summary>3 remaining requirements — expand checklist</summary>

- [ ] **PERF-08** Profile and optimize the measured low-FPS bottleneck on the user's hardware. Reason: instrumentation and aggregate utilization alone do not establish root cause or60FPS; part: 11; dependencies: PERF-07, reproducible farm/edge/downtown and damaged-course logs; acceptance: identify dominant main/render/simulation/paging spans, capture GPU timestamps when needed, make justified focused optimizations and demonstrate target P95 frame budget without removing authoritative hazards; verification: before/after native logs, GPU profiler receipts when applicable and user hardware confirmation. Current user-authorized follow-up: controlled release profiling, collision-pair classification and cheaper pedestrian crossing admission on `codex/performance-profile-pass`; evidence and rejected experiments are recorded in [performance pass](docs/testing/performance-pass/README.md). Partial: [ADR089 performance pass](docs/testing/performance-ui-prompts/README.md) adds separate sync/step/writeback and catch-up diagnostics, stable render updates and exact semantic static-collider batching; full target-hardware city/crash frame-budget acceptance remains open. Sequential polish pass01 adds retained-only facade selection hysteresis and paired native profiling; see [pass01 evidence](docs/testing/polish-12/pass01/README.md). Hills follow-ups profile collision-probe reuse, traffic clearance math and mounted terrain sampling in native release fixtures. [Evidence](docs/testing/visual-depth/REPORT.md). [Ticket #208](https://github.com/ImadMashhood/RoadDash/issues/208).

Cross-cutting production-art acceptance left from the original blueprint. Carry its criteria into Parts 02–06 where they apply; this section is the final integration gate, not a second world-build pass.

- [ ] **P11-009** Validate readable scenery at racing speed, zero missing material/texture references, provenance/credits, and asset swaps without gameplay changes. [Ticket #208](https://github.com/ImadMashhood/RoadDash/issues/208).
- [ ] **P11-010** **Exit gate:** the original town/farm/cliff art replaces graybox assets without changing physics/race rules and fits measured budgets. [Ticket #208](https://github.com/ImadMashhood/RoadDash/issues/208).

</details>

<a id="part-12"></a>

### Part 12 — Garage, economy, progression and saves

<details>
<summary>7 remaining requirements — expand checklist</summary>

Retain these unfinished original blueprint requirements and acceptance gates. Schedule prerequisite work alongside the relevant earlier part; final acceptance remains here.

- [ ] **P12-003** Add real garage selection/ownership, prices, upgrade tiers, stat comparisons, repair costs, and cosmetic/loadout unlocks. The current garage is a start menu and credits cannot be spent. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P12-004** Define typed RON/TOML/JSON bike/rider/weapon/track/loadout/economy data; validate on load without recompiling tunables. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P12-005** Extend saves to owned bikes, finances, class/track records, unlocks, and options with explicit schema versions, migration fixtures, checksums, and rotating backups. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P12-006** Test interrupted writes, crash/quit/restart double-credit prevention, and save/load equality over 100 write cycles; keep absolute asset paths out of saves. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P12-007** Build an economy/progression simulator and play through starter -> upgraded bike without softlocks; keep offline/online trust models separate. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P12-008** **Exit gate:** purchasing a better bike changes play, saves/migrations are reliable, and repeated races have a working reward loop. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).
- [ ] **P07-007** Add penalties, practice/free-ride, best records per class/track, and data-driven race length/AI/traffic/police/difficulty settings. [Ticket #209](https://github.com/ImadMashhood/RoadDash/issues/209).

</details>

<a id="part-13"></a>

### Part 13 — Authoritative online races and lobbies

<details>
<summary>12 remaining requirements — expand checklist</summary>

- [ ] **DEMO-VOICE-01** Add proximity voice to player-hosted online races. Reason: players need to talk to nearby riders during the demo; part:13; dependencies: ONLINE-PLAY-01, protected preferences and native audio devices; acceptance: voice activation default with explicit microphone enable, proximity attenuation, push-to-talk, voice volume, player mute, live status and host-authored routing; verification: bounded packet and TCP routing tests, native audio and separate-network playtests. [Demo evidence and remaining release gates](docs/testing/demo-settings-voice/REPORT.md). [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).

Retain these unfinished original blueprint requirements and acceptance gates. Schedule prerequisite work alongside the relevant earlier part; final acceptance remains here.

- [ ] **ONLINE-PLAY-01** Implement player-hosted races with Host/Join codes, public/private custom lobbies and map selection, and Quick Play joining an available measured RTT <=250ms lobby or becoming host otherwise. Reason: explicit user request for real multiplayer across different internet connections without operating a separate lobby server; part: 13; dependencies: fixed input/authority separation, discovery and host reachability; acceptance: 15-second Quick Play countdown, randomized grid, bots replaced by joining humans, synchronized movement/combat/foot/recovery/results and honest disconnect/error handling; verification: domain/protocol tests, multi-process native races, separate-network discovery/connectivity and latency tests. In progress; LAN discovery alone does not satisfy internet acceptance. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).

- [ ] **P13-001** Add join/lobby/ready/bike selection, synchronized starts, disconnect handling, reconnect policy, and consistent results. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-002** Define unreliable-sequenced redundant input batches and delta snapshots; use reliable/bounded or ID-deduplicated combat/crash/pickup/bust/finish events and idempotent rewards. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-003** Validate input magnitude/rate, selected bike, weapon ownership, reach/cooldown, damage, transforms, checkpoint order, and foot-or-bike finish on the server. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-004** Implement interest culling, interpolation buffers, prediction smoothing, replication priority, CPU/egress/RTT telemetry, and lag-compensated melee history. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-005** Replicate rider-foot and abandoned-bike states separately; keep particles/cosmetic ragdolls separate from authoritative crash/recovery state. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-006** Add authenticated identity, abuse/rate limits, instance IDs, heartbeat/logs, replay/incident dumps, and a 30-60 s reconnect/spectator policy without retroactive placement. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-007** Validate four-player races at 150 ms RTT / 1% loss with identical results and no duplicated finish/prize or bypassed attack limits. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-008** Measure eight-player stress before enabling it: 60 Hz tick budget 16.67 ms, target server P95 below 8 ms, and bounded bandwidth/corrections. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **P13-009** **Exit gate:** stable private four-player races; eight players remain a stretch goal until measured headroom exists. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).
- [ ] **FOOT-009** Disconnect while on foot -> reconnect/AI timeout preserves authoritative rider/bike state and results. [Ticket #210](https://github.com/ImadMashhood/RoadDash/issues/210).

</details>

<a id="part-14"></a>

### Part 14 — Content expansion and modes

<details>
<summary>9 remaining requirements — expand checklist</summary>

Retain these unfinished original blueprint requirements and acceptance gates. Schedule prerequisite work alongside the relevant earlier part; final acceptance remains here.

- [ ] **P14-001** Add at least three further distinct original tracks spanning city, farm/livestock, coast/cliffs, and optional mountain woodland with unique hazards and passing opportunities. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-002** Build lightweight/balanced/touring/superbike/specialty classes, rider archetypes, cosmetics, loadouts, weapon pickups, and police variants. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-003** Add classic sprint, career/tournament, time trial, private multiplayer, and optional combat arena modes. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-004** Provide accessible difficulty controls and progression/unlock tests; only surface intentional AI assists explicitly. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-005** Use one versioned, validated content format across player/AI/network; separate cosmetics from physics and load new bikes/tracks without core-code edits. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-006** Add track/spawn editing tools when multiple contributors need them; verify packaged content hashes. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-007** Balance classes with 1,000 automated races plus human playtests; prevent career softlocks and regressions against the original slice gate. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **P14-008** **Exit gate:** several unique tracks/bikes work through the same data pipeline without breaking the quality gate. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).
- [ ] **AI-03** Extend original AI parity to all career levels, full three-axis relationships/events, seeded career speed jitter and rubber-band tables. Reason: normalized current-level rules do not prove full original behavior; part: future AI/career; dependencies: AI-02 and career/difficulty authoring; acceptance: independently implemented per-level scenarios and documented unit/random calibration; verification: pinned-reference scenario comparisons and human difficulty tests. [Ticket #211](https://github.com/ImadMashhood/RoadDash/issues/211).

</details>

<a id="part-15"></a>

### Part 15 — Presentation, audio, UI and accessibility

<details>
<summary>37 remaining requirements — expand checklist</summary>

- [ ] **POLISH-GRID-01** Compare stationary grid revving, piped exhaust and shift or landing camera feedback for stronger motorcycle cues. Requires the race input and mixer. Verify held and released throttle, stationary position, anti-nausea behavior and rider comfort. [Effects](docs/testing/graphics-polish/REPORT.md) and [Engine Simulator grid revs](docs/testing/start-finish-polish/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **POLISH-POST-FX-01** Compare daylight grading, peripheral wind and exhaust heat for visual depth and speed. Requires VIS-DEPTH-01. Verify matched frames, reduced-motion behavior, hazard visibility and frame cost on the target GPU. Daylight grading, wind and exhaust shimmer are enabled by default. Exhaust strength follows engine RPM with a half-strength cap. [Tuning](docs/testing/hills-woodland-heat/REPORT.md). [Evidence](docs/testing/graphics-polish/REPORT.md) [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **POLISH-EXTERNAL-01** Evaluate portable vkBasalt, Material Maker and Hanabi as optional graphics tools. Requires POLISH-ROAD-01 and POLISH-POST-FX-01. Verify runnable comparisons, provenance, target-device budgets and a Material Maker export. [Evidence](docs/testing/graphics-polish/REPORT.md) [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **FX-SAND-PLUME-01** Fade horizontally drifting sand and show rear-wheel kickback on loose surfaces. Reason: neutral shrinking clouds and weak dust; part: 15; dependencies: map FX and surface rules; acceptance: warm opacity-driven plumes and bounded wheel dust; verification: motion, contact and native art checks. Grass tire spray uses a warm soil tint. [Tree and dust follow-up](docs/testing/hills-tree-clearance/REPORT.md). [Evidence](docs/testing/race-performance-hard-world/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **RFU-RACE-RESULTS-01** Show all offline race standings and allow observing the remaining racers. Reason: players want current order, restart or continuation after finishing or being wasted; part: 15; dependencies: RFU-RACE-HEALTH-01 and frontend race flow; acceptance: correct sorted rows and red wasted strike, deterministic restart and no duplicate awards; verification: standings, lifecycle and native screen review. [Implementation and evidence](docs/testing/hills-race-outcomes/REPORT.md). [Podium timing and animation](docs/testing/start-finish-polish/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).



- [ ] **VIS-DEPTH-01** Evaluate contact shadows and a depth-oriented daylight grade. Reason: weak grounding and distance separation; part:15; dependencies: SKY-01 and P15-004; acceptance: readable shadows and hazards, coherent sky/fog and bounded cost; verification: matched Hills and Metropolis native views and frame measurements. The optional grade has been softened toward the baseline daylight curve. [Evidence](docs/testing/visual-depth/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **DEMO-ROAD-FX-01** Add surface-driven tire spray, location cues and recorded race sound. Reason: make surfaces, speed and impacts readable; part:15; dependencies: P15-003, wheel contact and mixer; acceptance: four engine bands, different surfaces, readable impacts and audible route identity; verification: provenance, native capture and human audio/visual tuning. [Implementation and verification](docs/testing/demo-combat-effects-audio/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **UI-CITY-TOUR-01** **Deferred option:** polished static/foliage artwork is the selected default; the flyover is opt-in. Add a tinted live city fly-through and passing motorcycles behind polished entry choices. Reason: requested menu presentation; part:15; dependencies: UI-POLISH-01 and ready world/model lifecycle; acceptance: bounded visual-only motorcycles, readable responsive menus, preserved navigation/race/save state and reduced-motion support; verification: menu lifecycle tests, native viewport/navigation captures and human art review. In progress: [implementation and evidence](docs/testing/menu-combat-polish/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **RFU-FX-01** Add localized Hills western-town/desert heat shimmer. Reason: requested biome identity; part:15; dependencies: Hills world content, RFU-PERF-06 and Bevy migration decision; acceptance: bounded effect near hot ground without distorting UI/traffic silhouettes or visibility; verification: native town/desert/other-biome comparisons and supported GPU/frame measures. Partial: screen-space ground shimmer replaces the sprite approximation and runs at one fifth of the initial strength; visual and full-route GPU acceptance remain open. [Evidence](docs/testing/hills-shimmer-hud/REPORT.md). [Issue](https://github.com/ImadMashhood/RoadDash/issues/42). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **RFU-FX-02** Add deterministic wind-driven blowing sand in Hills desert and western approaches. Reason: requested environmental movement; part:15; dependencies: RFU-FX-01 and authored sand surface; acceptance: readable bounded gusts, appropriate quality control, no physics/material classification change or late mesh spawn; verification: native temporal captures, source/rights and quality/performance receipts. Partial: terrain-seated feathered dust pool implemented; centered-chase visual and performance review remain open. [Issue](https://github.com/ImadMashhood/RoadDash/issues/42). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **RFU-FX-03** Add map-appropriate city shader/effects such as subtle vent steam, depth haze or a wet-road variation. Reason: requested city visual character; part:15; dependencies: RFU-PERF-06, RFU-SKY-01 and MAT-03; acceptance: coherent Metropolis/legacy-city presentation with restrained legibility, matching near/far material identity and opt-in quality budgets; verification: native views, source hash/provenance, GPU/frame comparison and visual review. Partial: bounded curb-steam pool implemented; native/GPU review remains open. [Issue](https://github.com/ImadMashhood/RoadDash/issues/42). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **RFU-FX-04** Add a restrained original effect to Valley so every existing map has distinct air movement. Reason: issue #42 requests visual effects on every map, including Valley; part:15; dependencies: RFU-FX-01–03 and Valley route/content; acceptance: quality-controlled, off-road air motes remain legible and presentation-only across the full route; verification: native Valley before/after and temporal views, original source audit and CPU/GPU frame comparison. Partial: fixed-budget motes are implemented; native visual and performance review remain open. [Issue](https://github.com/ImadMashhood/RoadDash/issues/42). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).




Retain these unfinished original blueprint requirements and acceptance gates. Schedule prerequisite work alongside the relevant earlier part; final acceptance remains here.

- [ ] **UI-RETRO-BG-01** Clean the entry/lobby UI and use the user-provided original-game background pictures locally. Reason: explicit user art/UI direction; part: 15; dependencies: UI-02, ONLINE-PLAY-01 and the external reference kit; acceptance: readable keyboard/controller/mouse flows, correctly fitted original backgrounds with project-art fallback, functioning multiplayer actions and no retail image redistribution; verification: native screen captures and actual host/join/lobby navigation. In progress. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **UI-02** Create/approve the replacement UI art and integrate the approved skeleton into Bevy. Partial: native entry flow, current-course launch, street visits and settings/results hooks now exist (ADR091); the approved sixteen-portrait Biker Bar browser has a 4×4 picker and full-page 4:3 biographies with retro typography (ADR094/095; docs/ui/APPROVED_PORTRAITS.md), with native visual acceptance pending; ADR102 source-table styling was rejected; ADR103 now uses full-window art/clean typography/soft gradients ([polish evidence](docs/testing/modern-ui-polish/README.md)); grouped functional settings now integrate via ADR104 ([settings evidence](docs/testing/settings-menu/README.md)); broader required art/HUD/pause/accessibility and hardware acceptance remain open. Reason: UI-01 is a reference/authoring kit, not production UI; part: 15; dependencies: UI-01, artist-approved required master families/components and existing lifecycle/settings/profile contracts; acceptance: original cleared art with correct slot identity, scalable typography/widgets, real garage/HUD/pause/busted/results and setting/input hooks, inactive career/network features clearly deferred, retained gameplay/saves/recovery, readable focus/accessibility and viewport behavior; verification: art review against the asset checklist, native keyboard/controller flows, saved-setting/error/retry cases and 1080p/1440p/4K/wide screenshots. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **UI-05** Review/refine generated screen art into production masters and reusable layers. Reason: UI-04 outputs native ~1672×941 full-screen drafts rather than requested 3840×2160 layered masters or every source-resource variant; part: 15; dependencies: UI-04 and user art feedback; acceptance: approved model/outfit/bike identity, anatomy/composition, clean alpha edges, adequate 1080p/1440p/4K texel density, separate required portraits/bikes/frames and deliberate mapping to needed source variants/components without claiming a resize adds detail; verification: [28 screen review rows](docs/ui/SCREEN_ART_REVIEW.md), master dimensions/layers/edges, small/large viewport comparisons and human art signoff before UI-02 native integration. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-003** Implement the licensed free-audio catalog, actual RPM/load-driven engine-band crossfades, spatial emitters/listener, surface sounds, location ambience, music buses, and audio QA below. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-004** Add scalable lighting/shadows, sensible optional SSAO/SSR/reflections, decals, anti-aliasing controls, and optional motion blur; do not require grain/blur/heavy shake. [Pass05 bounded contact-bias/cascade evidence](docs/testing/polish-12/pass05/README.md); presets, temporal/hardware and broad performance acceptance remain open. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-005** Evaluate optional Hanabi particles for dust/exhaust/skids/sparks and cosmetic debris; cap emitters, GPU cost, and overdraw per quality setting. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-006** Polish garage/race/results UI, subtitles/non-speech captions, colorblind affordances, persistent input/audio/comfort settings, and rebinding. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-007** Add quality presets; test HUD at 1080p/1440p/4K and wide/ultrawide displays; never rely on color alone for critical state. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-008** Measure stable 1080p medium 60 FPS with four players/busy traffic and the aspirational 1080p high 120 FPS RTX 3080 target; add replay/highlight tools only if performance permits. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **P15-009** **Exit gate:** presentation and audio are trailer-ready while meeting performance, legibility, accessibility, provenance, and saved-setting checks. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-001** Create `content/audio_manifest.ron` / the asset ledger: path, author, exact source URL/license copy, acquisition date, hash, edits, redistribution permissions, attribution, and approval timestamp. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-002** Motorbike inventory (~10 clips): idle, two mid bands, high band, rev hit, shifts up/down, two pass-bys, starter. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-003** Surface inventory (~6): asphalt, gravel, dirt, grass, skid, wind; drive from wheel slip and `SurfaceType`. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-004** Combat inventory (~5): light/heavy punch, kick, weapon, grunt; choose 3-5 licensed variants where appropriate from validated hit events. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-005** Crash inventory (~5): body fall, metal hit, scrape, fence break, glass/crumple; layer by contact severity once per confirmed event. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-006** World inventory (~6): city bed, farm insects/wind, cow, tractor, cliff wind, coast/surf; tie localized sources and ambience blends to zones. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-007** Police/UI inventory (~4): near/far sirens, checkpoint, menu/finish cues; keep audible threat/readability priorities. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-008** Implement an `AudioService` boundary with 3-4 seamless engine RPM/load bands, envelope crossfades, actual gear/transmission transients, and modest pitch changes. Partial: ADR179 adds the Engine Simulator 689 cc twin with six RPM anchors, closed-throttle layers and gearbox-driven cuts. ADR181 sustains the exhaust note through throttle release. Full-course mix acceptance remains open. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-009** Put the listener at the chase camera and emitters on bikes, police, cattle, and landmarks; test stereo/rolloff, opponent minimum volume, and distinct distance/gear cues. Partial: ADR180 adds spatial bike voices with Doppler, distance falloff and wreck idle. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-010** Blend town/farm/cliff/coast ambience; visible livestock/tractors must match their sounds; keep music on a separate licensed, duckable, streamer-safe bus. Local playtests can loop the supplied Asphalt Blur instrumental at a reduced gain. [Race music](docs/testing/asphalt-blur-race-music/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-011** Evaluate Kira only if needed; if chosen, avoid running conflicting default Bevy audio and Kira backends. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **RACE-MIX-HUD-01** Replace the race HUD, soften wind, and add low-RPM traffic audio. Reason: keep race information readable and the traffic mix distinct; part: 15; dependencies: grouped settings and spatial audio; acceptance: speed and nearby-rival readouts, softer wind and spatial car and heavy vehicle voices; verification: HUD and audio checks plus human race review in the [race polish report](docs/testing/race-polish-followup/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

- [ ] **AUDIO-IMPACT-01** Verify the recorded impact mix and contact placement. Reason: the synthesized impacts lack weight and audible location; part: 15; dependencies: AUDIO-004, AUDIO-005 and AUDIO-009; acceptance: licensed distinct impact and runover sounds, one-shot at the confirmed contact, stereo readability next to and behind the player and usable loudness in a pack; verification: contact and wire regressions, native smoke and headphone playtest in the [audio report](docs/testing/normal-impact-audio/REPORT.md). [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-012** Validate no loop clicks/gaps/clipping from idle to redline, distinguishable location ambiences, and no doubled combat/crash sound after prediction correction. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).
- [ ] **AUDIO-013** Persist master/engine/SFX/ambience/music sliders and input/audio options; caption critical non-speech cues and validate source release permissions. Partial: ADR104 persists master volume/mute with absolute live loop/one-shot gain and existing bindings/comfort; independent buses, captions and full audible/hardware acceptance remain open. [Ticket #212](https://github.com/ImadMashhood/RoadDash/issues/212).

</details>

<a id="part-16"></a>

### Part 16 — QA, performance, platform, dependency and release gates

<details>
<summary>27 remaining requirements — expand checklist</summary>

- [ ] **PERF-ALLMAP-01** Reduce measured recurring CPU/render work across Hills, Metropolis, Valley and City Run. Reason: user reports poor performance on every map; part:16; dependencies: current content/contact integration and RFU-PERF-02; acceptance: matched repeatable release gains without repeatable >5% map regression, preserved scenery/collision/input/audio/recovery and bounded work; verification: four-map seeded opening races, independent CPU attribution, raw frame/GPU evidence, required checks and native recovery. Full-course/hardware acceptance remains open. [Evidence](docs/testing/all-map-performance/REPORT.md). [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).

- [ ] **RFU-PERF-06** Compare four independent performance implementations on identical Hills/Metropolis baselines. Reason: user requests four fresh agents and measured selection; part:16; dependencies: RFU-PERF-02 and content integration; acceptance: same source/assets/seed/settings/hardware, clean repeated cold/warm runs, raw p50/p95/p99/max, readiness, memory and supported GPU samples, predeclared score and visual/correctness veto; verification: frozen binary provenance, contaminant-free receipts and four candidate reports. Four warm drafts are measured; final-source, full cold and combined-content comparisons remain open. [Evidence](docs/testing/issue40-selection/REPORT.md), [issue](https://github.com/ImadMashhood/RoadDash/issues/40). [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RFU-PERF-07** Integrate only the strongest verified performance candidate. Reason: user requests the winning gain; part:16; dependencies: RFU-PERF-06; acceptance: winner rerun on combined content, no repeatable >5% p95 regression on either map, preserved gameplay/collision/visuals and documented losers; verification: required Rust checks/audit, both-map native surveys/recovery and matched before/after profiles. No winner is merged; the nominal warm lead is within variation and integrated retest remains open. [Evidence](docs/testing/issue40-selection/REPORT.md), [issue](https://github.com/ImadMashhood/RoadDash/issues/40). [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).


- [ ] **RFU-PERF-02** Profile runtime CPU/GPU, raw frame-time distributions, stalls and memory on both courses. Reason: issue25 reports poor runtime; part:16; dependencies: PERF-07 and RFU-PERF-01; acceptance: populated areas, live traffic/combat and route traversal with p50/p95/p99/max, supported GPU timestamps, physics/AI/render attribution and measured improvements; verification: repeated release runs with pinned seed/settings/hardware, raw logs, recovery and full-route controls. Existing60FPS and broader hardware gates remain open. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RFU-PERF-03** Evaluate baked/hybrid stationary lighting. Reason: issue25 proposes baking as a candidate; part:16; dependencies: RFU-PERF-02 and MAT-03; acceptance: compare shadow cost, lightmap memory/load, visual quality and procedural-content compatibility before migration; verification: primary API/source review, measured GPU passes and documented tradeoffs, with no assumed FPS benefit or unapproved content replacement. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RFU-PERF-05** Establish explicit content budgets and quality/density controls. Reason: issue25 requires headroom before clouds/birds/vegetation/props/herds grow; part:16 coordinating05/06; dependencies: RFU-PERF-02 and content-family follow-ups; acceptance: bounded counts/draws/memory/work, appropriate presentation-only quality controls and preserved authoritative populations/collision; verification: budget tests, native census and matched per-quality profiles. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).

Retain these unfinished original blueprint requirements and acceptance gates. Schedule prerequisite work alongside the relevant earlier part; final acceptance remains here.

- [ ] **BASE-001** Verify the proposed dependency combination with locked Fedora/Linux and Windows builds; record the selected versions and migration decision. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **BASE-002** Preserve a working baseline while migrating; keep engine, physics, input, audio, and networking adapters independently testable. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P11-007** Give every scenery family LOD, collision, and audio metadata; reveal recognizable landmarks or encounters every 10-25 s without hidden active hazards/pop-in. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-003** Profile CPU/GPU/render stages, draw calls, animation, contacts, networking, server ticks, and repeatable 1080p/1440p frame-time percentiles. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-004** Add golden state/replay checks, reproducible crash reports, a bug template, automated 30-minute eight-bot soak, and high-latency/loss multiplayer soak. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-005** Verify clean Fedora KDE Wayland/NVIDIA and Windows NVIDIA/AMD installations, controller/reconnect matrix, ultrawide HUD, save migration, and network ports. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-006** Add dependency/content/license audit and compatible `cargo audit`/`deny` checks to CI; generate current SBOM/attributions and resolve all P0/P1 bugs. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-007** Review localization, accessibility, opt-in telemetry/crash reporting, privacy/moderation policy, source-asset permissions, and final public-title/trademark clearance. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-008** Package/install-test distributions; add Steam depots/achievements/cloud saves only if selected; rehearse hotfix/support and stage closed test -> demo -> launch. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-009** Verify beta crash-free sessions above 99%, 60 FPS preset P95 frame time <=16.7 ms, and server P95 tick <=8 ms on recorded target hardware. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P16-010** **Exit gate:** functional, platform, performance, stability, rights, clean-install, support, and release-signoff evidence is complete; a successful build alone is not release approval. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **ENV-006** E5: stream/LOD by visibility/distance without unloading or hiding authoritative hazards. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **NFR-001** Store repeatable benchmark scenarios and results against every mandatory row above; distinguish requirements from aspirational targets and record intentional scope cuts. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **NFR-002** Validate adaptive scenery budgets: modular building boxes/low LOD, near-corridor tree/rock proxies, lightweight distant animals, stable cliff collision, and batched road furniture. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RIGHTS-001** Obtain written commercial-use permission for acquired assets/contributions and proof for soundtrack, voices, logos, and any real motorcycle brands. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RIGHTS-002** Review the original-successor title/marketing and any close reproduction of protected expression; assume no permission for EA branding, exact tracks/characters/art, original retail files, or extracted media. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RIGHTS-003** Generate attribution/SBOM notices from the actual lockfile and asset manifests; audit installers, screenshots, trailers, and website material. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RIGHTS-004** Archive selected source/license versions for R01-R09 and the audio/art catalogs; research-only code stays research-only unless permission is established. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **RIGHTS-005** After each part, attach a tagged build, test results, recording, performance metrics, architectural decision, explicit remaining bugs, and source/rights notes. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **ART-05** Author distance LODs and validate the detailed rider/bike budget on more hardware. Reason: LOD0 replaces cheap primitives across 15 racers; part: 11 optimization; dependencies: ART-03 and profiler; acceptance: readable silhouettes, stable collision-independent swaps and measured frame budget; verification: native distance/performance surveys and Windows hardware review. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).
- [ ] **P08-007** Budget active racers/cars/police by visibility and distance; perception 5-15 Hz, controls 60 Hz, safe spawn/despawn outside view. [Ticket #213](https://github.com/ImadMashhood/RoadDash/issues/213).

</details>

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
python3 tools/audit.py
python3 tools/sync_progress.py --check
cargo run -- --smoke-test
```

The render smoke test opens a real window, captures the garage, farmland racing/recovery, city, hills, a second hill crash/recovery, track inspector and results into `screenshots/`, then exits. It needs a working display/GPU and audio output. It verifies that audio playback sinks initialize and racing audio is playing. It does not modify the saved profile. CI runs format, lint, and headless tests; screenshots are a separate local check.

Source layout:

- `crates/rr_core`, `crates/rr_content`: pure rules, stable IDs, input buffering and typed content validation.
- `src/lib.rs`, `src/runtime.rs`: app assembly, subsystem plugins, lifecycle, fixed schedules and render interpolation.
- `src/controls.rs`, `src/content.rs`, `src/diagnostics.rs`: bindings, authored content, F3 metrics and local panic reports.
- `tools/`: declared-license/media audit and roadmap synchronization.
- `src/track.rs`: authored Catmull-Rom baking, 3D arc length, projection, endpoint rules and physical ordered gates.
- `src/environment.rs`: road/terrain meshes, collisions, zone dressing, gameplay actors and track inspector.
- `content/tracks/`: validated track files; override with `ROADDASH_TRACK`.
- `src/world.rs`: scenery, materials, and procedural bike models.
- `src/game.rs`: racing, AI, combat, traffic, camera, and persistence.
- `src/vehicle.rs`, `content/handling.json`: dynamic chassis, suspension, drivetrain, grip, presets and telemetry.
- `src/combat.rs`, `src/npc.rs`: direct-hit chains, actor knockdowns and bounded lifecycle.
- `src/recovery.rs`: articulated crashes, physical impacts, on-foot recovery, and remounting.
- `src/sound.rs`: recorded effects and ambience, positional cues, engine voices and mute control.
- `src/ui.rs`: garage, HUD, minimap, and results.
- `src/verification.rs`: scripted render smoke check.

The audio backend needs ALSA development headers on Linux (`alsa-lib-devel systemd-devel` on Fedora, `libasound2-dev libudev-dev` on Ubuntu/Debian). No sound files need downloading. A missing audio device leaves the game playable with a backend warning.

Profiles now declare schema version 1; previous versionless profiles retain credits and records. Unsupported or corrupted existing profiles are preserved read-only instead of overwritten. Profiles are written atomically to `$XDG_DATA_HOME/roaddash/profile.json` on Linux (default `~/.local/share/roaddash/profile.json`), or `%LOCALAPPDATA%/roaddash/profile.json` on Windows. Set `ROADDASH_SAVE_DIR` to choose another directory. A malformed or unsupported existing save produces a warning and disables saving until that file is moved or restored.

## License

MIT for this project's source. Bevy and Rapier retain their respective upstream licenses. `vendor/cpal-0.17.3` is Apache-2.0 licensed CPAL 0.17.3, with the ALSA underrun recovery patch documented in `vendor/cpal-0.17.3/ROADDASH-PATCH.md`. The earlier `vendor/cpal` 0.15.3 source remains in this branch for baseline comparison and is not linked. Road Rash is a trademark of its respective owners; this project is an independent game prototype.
