# Hills opening fleet fixture correction (UNAPPLIED / UNRUN)

Patch: /tmp/epic01-fleet-fixture-methodology.patch
Only repository targets: src/civilian_tests.rs and the cfg(test) fleet helper
in src/world_gen/hills/bridge.rs. No shared source was edited by this agent.
`git apply --check` passed against the current checkout. Temporary Rust files
were syntax-formatted with rustfmt; no Cargo or native job was run.

## Diagnosed invalid fixture assumptions

1. hills/geometry::spawn intentionally skips the imported -300..=1000 metre
   road. bridge::tests::scene calls that producer but never city_slice::spawn.
   Missing opening rays therefore cannot establish an authored road defect.
   The patch calls the exact production city_slice::spawn, retaining its source
   polygons, triangulation, road/sidewalk offsets and actual Ground/RoadChunk
   tags. It adds no alternative road, ground plane or custom pavement triangles.
   Existing bridge::tests::scene remains unchanged; only the new fleet wrapper
   obtains the extra production call.
2. Heavy compound AABB min-Y is not a contact surface at every x/z corner.
   Cab, chassis, trailer body and tire sub-shapes have different lower faces.
   The full bound combines those unrelated extrema. Solver allowed_linear_error
   is also not an authoring clearance contract for position-driven traffic.
3. Hills ribbon vertices are sampler position + local up*0.025m; ordinary stock
   boxes start 0.05m above their root. Heavy tires are centred at exactly their
   radius, so their authored rolling datum is local Y=0. Negative 0.025m values
   against the road skin and positive stock-body clearance were expected source
   geometry, not proof that the solver penetrated or failed to support an actor.
4. The borrowed fixture was not invoking the production heavy_traffic::update:
   initial semitrailer compounds retained a straight -7.5m placeholder rather
   than the actual road-following trailer pose. The correction invokes the same
   update before backend synchronization, without changing its implementation.
   Therefore the prior pair-distance pass must be rerun on this stronger fixture.

## Corrected observations and contract

- Test-only attachment calls production heavy_traffic::attach with inert art
  handles. No GLB loading/GPU is required. Every HeavyTire transform is obtained
  from the real authoring function, including each articulated trailer. Production
  update aligns both its visible transform and owning compound.
- world.rs uses Cylinder::new(0.40,0.20). heavy_traffic::wheel scales its radius
  and width and rotates its axle onto local X. Transforming cylinder points
  (-0.40, -0.10/0/+0.10, 0) therefore probes genuine centre/edge tread locations.
  Tire count is asserted per owner: 18/semi and 4/tractor. No compound-bound empty
  corners or invented axle/overhang positions are accepted as tire contacts.
- Ordinary stock traffic uses nine points from the actual sole cuboid's lower
  face. Its own authored raised bottom is retained for physical-gap reporting
  and subtracted in local coordinates to evaluate the sampler rolling datum.
  The fixture explicitly rejects unknown multi-hull/opt-in profiles instead of
  claiming these box points describe them.
- Rays require actual upward Ground AND RoadChunk/BridgeDeck hits. Both raw
  physical-bottom gap and normalized rolling gap are printed per point.
- The unchanged heavy route regression already enforces wheel_error <0.2m
  (heavy_traffic.rs full_truck_and_tractor_geometry_stays_in_the_carriageway_on_
  both_routes). The patch reuses that existing rolling-relief authoring bound,
  rather than tuning a solver tolerance or inventing a wider clearance margin.
  The test does not claim exact continuous tire contact or realistic suspension.
  Parent should retain that distinction when describing this fleet-wide check.
- All 44 vehicles are covered (774 real/physical-footprint points), both signs,
  and the inclusive 1000m import seam. Absence of asphalt at any genuine point
  still fails. Existing curved-road misses for stock actors 3/5 and tractor33
  might remain genuine defects after the imported street and sample fixes; no
  lane, position, collider, road width, wheel location or controller changes are
  proposed to hide them.

## Required next action

After preserving the current first compiler receipt, parent may apply the patch
and rerun the new fleet/grid/support/reset/identity tests. The old support failure
log remains evidence of the original invalid test method; do not overwrite it.
If the corrected test fails, inspect those actual contact coordinates before
changing anything. No passing result or visual/native acceptance is claimed.
