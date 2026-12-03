# RoadDash adapter compatibility patch

Base: crates.io `bevy_rapier3d` **0.37.0**. Registry archive SHA-256:
`549d1806101690b7b3076189dfaa6e2aec392d601dfea3249c6c18fb1105dafa`.
Upstream VCS metadata: `{'git': {'sha1': '475caa3ff4646fd9a796b67d14116256f4962bc7', 'dirty': True}, 'path_in_vcs': 'bindings/bevy_rapier/bevy_rapier3d'}`.
License: Apache-2.0; original upstream authors and source retained. The exact
upstream license is archived in `LICENSE` and
`docs/third_party/licenses/bevy_rapier3d-0.37.0-APACHE.txt`.

ADR226 authorizes this same-version patch. `src/plugin/systems/collider.rs`
sorts pending collider initialization by stable live Bevy Entity index (ascending authoring allocation order) before creating
backend handles. No physical bodies, constraints, masses, CCD, solver or muscle
settings are modified. This prevents archetype-dependent contact side/order.

Only runtime source, manifests, README and license/provenance are retained.
Explicit example target entries are stripped from the normalized build manifest;
examples and media are not included. Five upstream runtime files now change:
`src/plugin/systems/collider.rs`, `src/plugin/plugin.rs`,
`src/plugin/systems/rigid_body.rs`, `src/plugin/systems/joint.rs` and
`src/plugin/context/mod.rs` (passive diagnostic label only).

ADR233 adds Bevy's public `mark_dirty_trees` system to the existing manual
transform propagation chain in `src/plugin/plugin.rs`, after KCC writes local
transforms and before parent `GlobalTransform` propagation. Bevy0.20's parallel
propagator skips unmarked trees even when a root transform changed. Without the
marker, an idle visual child makes KCC movement/writeback lag one fixed tick;
animated descendants accidentally mask the defect. This corrects adapter
schedule compatibility; no controller dimensions, settings, forces, mass or
solver values change. Source implementation is an API call, not copied Bevy code.
RoadDash's renderer-free idle/animated-child KCC regression verifies the boundary.


ADR235's stable pending body/impulse-joint initialization is restored under
ADR236 after the actual noArt/client factories proved identical physical
component sets but different archetype/table chronology. The ordering change
alone exposed the authored angular-chart mismatch; ADR236's separate Rapier
per-joint chart explicitly preserves baseline Modern and selects the authored
sine-half chart only for anatomical velocity joints. No physical numeric values
or unused multibody initialization change. The constructor/request-queue
cleanup remains, but no fake child entities or archetype placeholders are used.


## Passive serial peak diagnostic label — 2026-12-03

`src/plugin/context/mod.rs` labels each existing Fixed adapter substep for the
Rapier diagnostic-only helper described in the Rapier PATCHES.md. Existing Time
elapsed/delta label the selected integer tick; index/count distinguish outer
adapter substeps from Rapier inner passes. A local guard restores the previous
diagnostic label after the same unchanged step call. No physics parameter,
kinematic target interpolation, schedule, body, shape, force or solver behavior
changes. The gate is cached by Rapier; when disabled no formatting/snapshot/TLS
state is created. Source author/license/registry provenance above is retained.
This is original observer glue, not copied external implementation. Compilation,
exact strict regression and matched gated/ungated controls remain pending root.
