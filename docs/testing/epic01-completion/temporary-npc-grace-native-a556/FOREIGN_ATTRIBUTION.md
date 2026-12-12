# Exact retained foreign attribution — a556

All rows below are actual production `CollisionEvent::Started` messages read by
an independent verifier cursor. They are not injected NpcHit, near-proximity
observations, Stopped messages or inferred screenshot contacts. They prove
reported solid-pair starts, not necessarily zero-gap interpenetration or impulse;
foreign rows do not include normals, distances, velocities or manifold data.

| Native run | Exact owners / current collider provenance | Starts and times |
| --- | --- | --- |
| Default original E-only | Member7 root4294953753 versus selected downed Cow12 owner4294953688; factory Dynamic cuboid parts8589885678/5680/5681/5682/5683 |44, ticks734–1232 (~race9.93–18.23) |
| Baseline extra S/W | Member6 root4294953766 versus player chassis4294951946 |26, ticks818–2107 (~race10.95–32.43) |
| Same baseline | Member7 versus selected downed Cow parts8589885686/5687 |3, ticks882–902 (~race12.02–12.35) |

Approximate race times use the nearby recorded fixed-clock samples; tick fields
are exact recorded events. Both selected Cow rigs use the unchanged ten-body
physical factory. The default44 occur entirely before physical retirement:
parts10 at sampled1230, parts0/retired-awaiting-clear at1245. No restoration event
occurs. Baseline3 precede natural restoration1257; player/member6 starts straddle
it. Baseline legal-input Done568 is long before first foreign818. All prior and
later foreign rows remain original overall failures.

Source-defined ordinary crossing roots are KinematicPositionBased, nonsensor
and all active collision types. Their authored patrol speed is.88m/s. Actual
native per-foreign-pair flags/poses/manifolds were not separately retained, so
these classifications are factory/source provenance, not an invented complete
foreign snapshot. Selected part Dynamic/cuboid ownership is independently present
in the initial actual backend batch for the same full entity generations.

`environment::patrol` currently writes each active crossing's authored target
without checking dynamic actor obstruction. `npc::knockdowns` keeps existing
BikeState-impact-first / Rider-motion-next TOTAL world source speed>=5m/s;
slow crossing contact need not knock a rider/Cow down. This can permit a
kinematic Cow to continue through slow physical actors. The evidence justifies
a narrow actual-geometry obstruction-response candidate, **not proof which side
caused each approach, a proven invalid fixture or a successful correction**.

The private, UNCOMPILED/UNRUN proposal is separately pinned under
`output/testing/crossing-obstruction-private`. It preserves fast solid impacts,
rig/force values and all original40s/foreign gates. Full current-to-next support/
shape queries, local phase pause, peer movement and startup/unknown handling need
real controls and native evidence before integration/claims. A root-reviewed
truck/Cindy visible in PNG02 does not match any retained foreign row attribution.
