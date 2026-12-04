# Active content identity — Epic 01

`rr_content::identity` registers the IDs from the existing typed rider/bike
catalog, handling presets, active authored track and weapon families. Explicit
suit/helmet namespaces describe cosmetics independently from `PhysicsIdentity`.
The physics namespace includes the active chassis definition, handling profile,
dynamic versus assisted adapter, and velocity-muscle versus eleven-body rig.
Unknown IDs, mismatched rider/bike references, cross-kind substitutions and
unsupported metadata schema versions are rejected.

`RoadContentPlugin` validates those sources at startup and binds actual runtime
selections before vehicle attachment. Bindings read the rider's current roster
slot, actual selected handling, active course, current inventory and existing
adapter/anatomy settings. Selection keys avoid recreating unchanged components.
A post-writeback refresh precedes telemetry so equipment changed during that
fixed tick is represented immediately. Guests do not synthesize authoritative
bindings. Existing character and bike IDs are retained; the resident officer
has an explicit role/uniform identity while sharing the existing chassis.

The gear ID accessors preserve every existing enum spelling and old alias.
Model presentation and metadata now share the same appearance-selection helper;
no mesh, material, model choice, geometry, physical force or solver code changed.
Cosmetic changes cannot select a different physics namespace. The current drive
adapter uses catalog bike zero; unsupported per-rider bike references are
rejected rather than falsely reported as the active physical bike.

`vehicle::telemetry` consumes `ResolvedIdentity` and emits stable rider, active
track, weapon, handling, rig and adapter IDs plus the complete typed selection.
The original numeric `rider_id` remains intact for existing readers;
`racer_slot` now makes that meaning explicit. `ContentIdentity` and its existing
constructors remain compatible. The catalog's prototype default track no longer
masquerades as the current Hills/Metropolis/legacy course in these records.

The generic `PROTOCOL_SCHEMA_VERSION` compatibility constant now aliases the
actual `rr_core::online::PROTOCOL`. The actual wire remains **4**; no packet,
preference, save or authored content schema was changed. Existing save schema 1,
content schema 1, suit aliases (`classic`, `ember`, `glacier`) and weapon wire
serialization (`Club`) remain intact. This is validated metadata for current
content, not a future protocol migration or WAN certification.

## Verification

- `cargo test --locked -p rr_content identity:: -- --nocapture`: **2 passed**.
  All authored rider/profile/weapon combinations resolve. Unknown namespace,
  rider/bike, track, weapon and schema substitutions are rejected. Cosmetic
  selections preserve the exact physics identity and serialize round-trip.
- `cargo test --locked --lib content::identity_tests -- --nocapture`:
  **4 passed**. Actual bindings follow roster selection, active authored track,
  handling, inventory, cosmetics and both rig/adapter choices without changing
  actor transforms/velocities. The real telemetry function preserves old fields
  while consuming registered IDs, including an authored bike ID replacing the
  old hardcoded fallback. A same-tick equipment change reaches telemetry in the
  same tick. Alias/serialization cases preserve existing meanings and versions.
- `cargo check --locked --lib`: passed on the initial integrated binding tree.
  The final focused run rebuilt the application successfully with the post-
  writeback refresh and all four integration cases.
- Scoped `rustfmt --edition 2024 --check --config skip_children=true` and
  `git diff --check`: passed.

[Pure test output](identity-pure-tests.log),
[application adapter tests](identity-native-tests.log).
Parent owns combined workspace, native, feature-matrix and asset/provenance
checks, including refresh of the existing registered `src/vehicle.rs` and
`src/models/gear.rs` source hashes. No Windows, GPU, WAN or performance claim is
made by these metadata tests.
No new task IDs, external code/media or dependencies were introduced by this
identity change. Scope is ARCH-002/P01-006; future content additions still need
registered stable IDs, validation and explicit migration decisions.

## Whole-suite correction

The full default suite exposed a cosmetic/behavior coupling: the preserved model
physics differential deliberately dresses a non-police rider in the officer
palette. Runtime identity initially treated that supported cosmetic as an
unregistered suit because it tested the police role. The adapter now identifies
the uniform from the same resolved palette used by the renderer. Police behavior,
rider ID and physical identity remain independent. A focused regression covers
this case; the unchanged complete model crash/run/remount differential remains
required in the final suite. No existing fixture or rig is changed.
