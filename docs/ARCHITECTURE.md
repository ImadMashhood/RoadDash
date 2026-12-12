# Runtime architecture and developer entry points

- Root package `road-dash`: the native offline client and player-hosted online adapter.
- `rr_core`: no Bevy/Rapier; stable IDs, phase/intent contracts, buffered edges,
  reward rules and save/protocol version constants.
- `rr_content`: serde authoring validation and the built-in typed catalog.
- `tools/audit.py`: headless provenance, source hashes, declared-license and
  reference-field checks; no production dependency on developer tools.

Plugins: content -> lifecycle -> simulation/input -> world -> presentation/audio
and diagnostics. Startup sets order world/validation, racers, UI, audio. Boot ->
Loading validates built-in content -> MainMenu. Offline Phase controls gameplay;
AppScreen derives menu/race/results views without awarding outcomes.

PreUpdate captures remappable held actions and edge buffers, then applies menu,
pause/reset/camera/mute intentions. FixedPreUpdate remembers body poses. FixedUpdate
runs collision events, recovery, vehicle/AI/combat/race and transient cleanup,
then Rapier SyncBackend -> StepSimulation -> Writeback with 1/60 s and three
substeps. Post-writeback captures current poses and fixed/active tick counters.
Update interpolates *visual child roots*, animates, displays HUD and emits audio.
PostUpdate follows interpolated rider/torso focus before transform propagation.
No render interpolation is written into physical body transforms.

F3 toggles bounded diagnostic history (240 wall-frame samples), average/P95 frame
ms, measured fixed tick count, entity/collider counts and last gameplay/physics
cost. These CPU/wall metrics are not GPU timings or hardware acceptance claims.
`debug_physics` enables Rapier's collider visualization. Default features include
`offline`, `devtools`, `parallel_physics` and `netplay`.
`--no-default-features --features offline` omits developer overlays and the actual
socket/discovery/NAT/live-voice transport. The offline facade rejects network
actions without creating sockets or workers. Default builds retain player-hosted
multiplayer. Production networking acceptance remains P10/P13.

`quality::Budget` makes low/medium/high presentation settings reproducible through
`ROADDASH_QUALITY`; high retains previous defaults. Lower modes change MSAA,
shadow maps/distance and cloud ray steps, preserving collision and simulation.
Explicit diagnostic cloud/shadow overrides keep their established precedence.

Input bindings: `content/input.json`; override with `ROADDASH_BINDINGS=/path.json`.
Unknown actions/keys, duplicate keys, empty actions and schema mismatch are rejected
with a visible warning/fallback. Keyboard/gamepad action paths, contexts, rebinding and persisted settings are
integrated; actual device/reconnect, comfort and unmapped-controller acceptance
remain P04 gates. F3 is a developer control outside the gameplay action map.

Catalog: `content/catalog.json`, stable IDs and physics/cosmetic separation. Current
player tuning consumes its validated speed/acceleration/braking values; rider IDs
are attached at spawn. Remaining prototype constants move in their gameplay parts.
Profile schema 1 accepts previous versionless aggregate saves. Unsupported or
malformed existing profiles are preserved and new writes disabled; inspect/move
or restore the file explicitly before saving new progress.

Panic reports: default temp-dir `roaddash-crashes/`, override ROADDASH_LOG_DIR;
include local backtrace, OS and app version. No network telemetry. Test via
`--verify-panic-report` (intentional nonzero exit, never a gameplay run).

`runtime::gameplay` composes nonempty recovery, combat, racer control, racer
perception, race, traffic, NPC, police and vehicle plugins. Outer phases preserve
the established pre-physics order. Within the former shared drive step, explicit
DriveSet phases advance the clock, acquire opponents, control racers, adjudicate
fractional finishes and move traffic, then apply deferred commands. Pre-controller
traffic targets/routes and finish counts retain their original observation tick.
Whole-pipeline developer observers use DriveSet::Complete.

`AuthoritativeActorsPlugin` installs real physical roster/traffic/officer startup.
Physical crash/recovery, NPC, inventory and guest replay APIs queue typed client
presentation requests and require no Art, GPU assets, camera, UI or input-device
resources. ActorPresentationPlugin attaches the original geometry in Update.
Fixed authoritative animation metadata is independent of model readiness;
client interpolation remains separate. A genuine both-rig no-client-resource
startup/inventory/crash/run/remount test covers this boundary. Production WAN,
server packaging and broad hardware/performance retain separate gates.

RacerPerceptionPlugin samples acquisition at 10 Hz by default; only identity is
retained. The controller reconstructs target motion/eligibility and checks current
dynamic/resident-static safety at 60 Hz. New motion/confirmed incidents wake
perception immediately. Diagnostic rates do not establish a performance claim.

The same-version physics adapter runs Bevy's dirty-tree marking before manual
parent propagation after character control. Without this required Bevy 0.20 pass,
idle and animated visual children caused different physical KCC writeback timing.
No body/controller numerical settings changed; idle/animated/bare-root and strict
model recovery regressions verify the correction.

`rr_core::events` defines bounded, tick/epoch/ID authoritative lifecycle contracts.
`authority::AuthorityPlugin` observes native fixed transitions and receives actual
combat/crash/recovery publishers, enforcing one result per accepted attack,
crash episode and racer terminal outcome. A retry resets the race epoch in
PreUpdate even without a fixed tick. Renderer and guest transport cannot adjudicate
these records. Presentation retains its existing immediate feedback path.

`rr_content::identity` validates rider/bike/weapon/track and separate cosmetic/
physics namespaces. `content` binds actual current selections before chassis
attachment and refreshes after writeback before telemetry; metadata reflects the
active track, handling, adapter, rig and equipment. Save schema 1 and actual
wire protocol 4 retain existing meanings and compatibility aliases.

## Part 02 additions

`rr_content::track` validates track authoring without Bevy. `track::Track` bakes
Catmull-Rom points, true 3D distances, local road frames and metadata. Valley Run
is an open point-to-point route; Track::default retains a closed handling fixture
for headless regression tests, while build_app defaults to approved Metropolis and preserves both legacy maps
and Hills through ROADDASH_TRACK.
See [track contract](tracks/AUTHORING.md). Input never changes gate authority.
Rider owns GateProgress; fixed movement validates gates before one-time results.

`environment` builds independent road render/collision ribbons, terrain and
seeded zone dressing. Patrols and slope-dependent wreck friction run in the fixed
simulation chain. Terrain sampling accounts for bank and road clearance. Cameras
still follow physical rider/runner state; mounting uses actual terrain elevation.
F4 visualizes track geometry; headless --inspect-track/--validate-track validate
both supplied track files in CI. No new engine/physics dependency or external
asset pack is introduced. Surface friction/traction and steering tuning are typed.

## Part 03 additions

`rr_core::HitChain` and contact-severity/strike-geometry functions are pure rules.
`rr_content::handling` validates schema-1 three-preset handling catalogs.
`vehicle` owns the dynamic one-body/two-wheel-ray client adapter and `BikeState`;
`game::drive` still produces shared player/AI intentions and validates race gates.
`combat` resolves one direct/visible target per attack. `npc` owns bounded
pedestrian/cow articulated bodies and safe delayed restoration.

FixedPreUpdate attaches/configures the selected chassis before pose history.
FixedUpdate consumes collision messages, recovery, shared drive intentions,
melee/NPC hits, patrol/cleanup/slope friction and vehicle forces, then Rapier.
Post-writeback reads authoritative BikeState and pre-next-impact velocity cache,
records bounded tick telemetry, then captures interpolation poses/counters.
Update interpolates visual roots before wheel/lean presentation. Physics mass,
center of mass and inertia are independent from rider/wheel visual transforms.

Native defaults to Dynamic; `ROADDASH_VEHICLE=assisted` retains comparison and
legacy headless coverage. New adapter tests explicitly select Dynamic. F5 cycles
validated presets; F6 adjusts assistance; F3 displays RPM/gear/slip/support.
See [contract](VEHICLE_AND_COMBAT.md) for limits and rollback.

## Part 04 additions

Pure rr_core::comfort owns normalized deadzone, comfort ranges/FOV and input
contexts. VehicleIntent preserves digital fields and adds defaulted analog amounts.
controls captures one deterministic native Gamepad plus keys into the same fixed
buffer; context separates on-foot intent. settings owns validated local versioned
preferences and a modal settings/rebinding panel before gameplay input. Native
build_app loads preferences; tests/smoke do not touch real user settings.
Camera reads interpolated position and heading, with volume collision sweeps;
feedback reuses a bounded set of HUD entities. Bevy's pinned Gilrs feature adds
native discovery without migrating input/physics libraries. See CAMERA_AND_INPUT.md.

Handling correction: pure SteeringMemory in rr_core accumulates player turn force;
rr_content validates optional response settings with older schema-1 defaults.
Rider owns raw steering and resolved memory; drive consumes it at fixed ticks,
crash/reset clears it, and telemetry distinguishes raw/force values. Bike and
human share a visual bank driven only by steering; presentation removes chassis
road roll and keeps grade. No human-only counter-roll system remains. Chase
positions use velocity lead and bounded distance. Full original handling parity
is not established; missing reference tuning is tracked in P03-020.

Structural base-world foundation: `rr_content::world` owns GPU-independent
schema/quota/lot validation and versioned deterministic planning allocation.
`world_gen::WorldPlan` binds to the existing open track/seed/baked length and
resolves section ownership/district presentation. Its F4 overlay is separate
from the current three gameplay sectors. `world_gen::report` measures the real
legacy environment and exports it separately from target allocations. The completed follow-up adds WorldLayout, bounded parcel reservations, indexed
shared earthworks, exact pad cuts, structural masses/collision, streets/alleys,
visibility-range LOD and cached recovery routing. See ADR-019/020 and
world/BASE_WORLD_COMPLETE.md; foundation evidence remains historical.

Construction dimensions, street reservations and sampling/LOD authoring validation
are GPU-independent in rr_content::construction. The client construction wrapper
adds only Track binding/cross-section helpers; it serializes transparently.

## Player-hosted online adapter (ADR128/129; integration in progress)

`rr_core::online` holds pure input bounds, endpoint encoding, RTT eligibility and
randomized-grid rules. `src/online` owns bounded framed TCP, sequence/ownership
validation, lobbies and a native listen host. The host advances the unchanged
60Hz gameplay/Rapier path; guests send intentions and apply host snapshots.
Remote interpolation offsets visual children only; guest gameplay/physics
advancement is gated. Rider, abandoned bike, runner and articulated poses have
separate lifecycles. Host/guest results and local pause overlays must not stop
the authoritative world for other players. Online awards are not local offline
profile rewards. Source module tests are not Internet acceptance.

Quick Play probes candidates from LAN, configured peers and an existing public
DHT, selecting available hosts at measured RTT <=250ms or creating a host.
Private endpoint-plus-capability codes are unlisted. Optional temporary UPnP
leases and observed external addresses assist hosting; they cannot bypass CGNAT
or prove remote reachability. Public discovery and router work stay off the
render/fixed threads. The initial20Hz complete snapshots have no production
prediction/lag-compensation or bandwidth certification. Verification and limits:
[online integration](testing/online-pass/README.md).
