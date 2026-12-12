# Renderer-independent fixed KCC propagation (ADR233)

A real model-boundary regression appeared after presentation was deferred to
Update: the unchanged full recovery differential reached Running/Mounting at
different fixed ticks. Wreck pose, runner X/Z/heading, capsule dimensions, root
scale and requested/effective KCC motion matched. The primitive runner applied
the same controller delta one tick later, leaving a different Y at the mount gate.
Neither rig nor capsule tuning is needed to explain or fix this.

The adapter's manual SyncBackend propagation ran KCC control, then
`sync_simple_transforms` and `propagate_parent_transforms`, but omitted Bevy 0.20's
`mark_dirty_trees`. The installed parallel Bevy propagator skips a root whenever
`TransformTreeChanged` is not changed; it does so before considering the root's
new local transform. Bevy's own TransformPlugin runs all three systems and its
source explicitly requires third-party callers to do the same.

A physical root with any visual child is excluded from `sync_simple_transforms`.
KCC therefore changes its local transform but the unmarked tree can retain an old
GlobalTransform; rigid-body synchronization/writeback then overwrites movement.
Animated skin descendants happened to dirty the tree in PostUpdate and mask the
defect. Idle primitive descendants did not. This was genuine visual-to-physics
schedule coupling, not a capsule-scale difference or permission to relax parity.

The narrow same-version vendored adapter change calls the existing public
`mark_dirty_trees` API in the same chain, after KCC and before propagation.
No copied Bevy implementation, dependency version, solver value, controller
setting, collider dimensions, body specification, mass or motor is changed.
`vendor/bevy_rapier3d-0.37.0/PATCHES.md` now records both modified runtime files:
the earlier collider ordering fix and this plugin scheduling correction.

The new renderer-free regression runs identical physical KCC input through bare,
idle-child and animated-child hierarchies for 12 fixed ticks. It verifies actual
controller effective motion, same-tick local/global writeback, and matching
physical trajectories. It needs no Art, meshes, window or renderer.

Failing-before evidence: the exact new regression, compiled against matched
existing uncorrected adapter/Bevy artifacts, passes the bare case then fails the
idle child's first tick: effective X movement 0.1 m, authoritative root X still 0.
See [before.txt](kcc-propagation/before.txt) and
[exact provenance](kcc-propagation/provenance.json).

After-fix shared artifact `road_dash-89d3f9659bd90ae0`:

- KCC regression: 1 passed ([after.txt](kcc-propagation/after.txt)).
- All 13 unchanged model tests passed, including strict full recovery timing and
  both rigs' 180-tick physics traces with maximum error 0.
- Actual renderer-free startup/inventory/crash/recovery passed for both rigs.
- All 23 recovery tests passed.
- Static chunk contact/CCD/support parity: 1 passed, 240/240 bit-identical
  rotations ([static-parity.txt](kcc-propagation/static-parity.txt)).

The recovery agent independently ran the model/headless/recovery suites from
that same shared artifact and records their logs in ACTOR_BOUNDARIES.md.
No parity tolerance or existing assertion changed. Standard native recovery
and the separately enabled extreme-landing fixture remain independent gates.
