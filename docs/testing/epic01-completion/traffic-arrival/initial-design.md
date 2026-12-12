# RFU-HILLS-06 placement candidate — UNAPPLIED / UNVERIFIED

Scope: only six existing authored initial progress values; no activation schedule,
additional actors, player-relative relocation, cruise changes, or new exit gate.
No repository file, build, or native session was changed/run for this proposal.

| TrafficId | route | unchanged cruise m/s | current start m | proposed start m | nominal at 26.3831 s | nominal at 29.9497 s |
|---|---:|---:|---:|---:|---:|---:|
|38|0|-13|500|880|537.02|490.65|
|39|1|18|570|80|554.90|619.09|
|40|0|-13|640|920|577.02|530.65|
|41|1|-13|710|960|617.02|570.65|
|42|0|18|780|150|624.90|689.09|
|43|1|-13|850|1000|657.02|610.65|

The times are actual published race elapsed values adjacent to the existing
425 m / 573 m native captures. Positions in the last columns are ONLY start +
cruise*time, not observed production positions: curvature, passing, yields, and
other traffic can change them. This is a bounded candidate for the observed
arrival, not a guarantee of persistent density throughout an invented20–40s gate.

## Why this is minimal

src/game.rs hills_car_start currently assigns500+70*i; the four incoming cars
have mostly passed the view by26–30s, while the two outbound cars have reached
~1045–1319m. Only ID43 remains nominally nearby at the first capture. Change only
that helper's six-value lookup. Keep IDs0/3 starts350/2650, heavy24/33 starts
450/2750, and all other IDs0..37 unchanged. No metadata/content identity changes.

Both Hills route IDs use the SAME imported city street sampler through station
1000 inclusive (src/track/metropolis.rs), so route1 is not a parallel-street
explanation for the empty opening. Proposed incoming starts880..1000 all remain
on this imported opening. IDs39/42 begin80/150: both ahead of the front grid at-8,
not among the negative-station racers. No negative starts or activation mechanism
are needed for this candidate. Those two forward cars may be caught/passed during
the opening; actual launch/traffic safety and resulting arrival must be measured.

Same-direction starting spacing is40m incoming and70m outgoing. These are authored
placement choices, not changed physical clearance tolerances. They exceed ordinary
car length but do NOT by themselves prove curved-world envelope or ground clearance.
The incoming cohort is40m apart rather than the old70m. At1000 the imported seam
is inclusive; real support/collision must be checked specifically for ID43.

src/game/traffic_driving.rs advances cars only in active Racing. Its reset path
restores TrafficYield.start_progress and original cruise. Updating the existing
hills_car_start input therefore automatically supplies the new initial/reset
positions without save-schema, route, TrafficId, model seed, signed cruise, count,
network identity, collider or lifetime-policy changes. Existing source also wraps
only at whole-course ends, with no local opening refill.

## Proposed patch and necessary verification (NOT run)

See /tmp/epic01-hills-opening-placement.patch. It changes the six starts only;
test changes are deliberately not fabricated as passing evidence.

1. Update the existing exact44-car census test to the authored list. Preserve its
   IDs0/3/heavy24/33 controls. Replace its synthetic station+70 spacing assumption
   with checks between ACTUAL neighboring initial car transforms, including other
   ordinary cars and heavy traffic, their real collider extents, and the15-rider
   grid. Check support/pavement at actual collider footprint points at both signs
   and the1000m seam. A mathematical70m sample is not an actor-overlap test.
2. Verify reset returns all44 identities/routes/cruises/models/progress exactly to
   their authored state; no added/removed actor, and existing slow-leader encounter,
   collision, passing, near-miss and physical native queue guards remain intact.
3. Advance the actual production traffic controller on the actual Hills geometry;
   record actual cohort transforms and signed motion near the two observed arrival
   times. The constant-cruise table is a hypothesis, not this regression.
4. Refresh native opening window captures near400/550m with normal moving traffic,
   source/binary provenance and current simulation telemetry. Review several spaced
   supported ordinary cars in both directions. Existing spawn/motion regressions
   and images cover different clauses; no new runtime identity/cost gate is imposed.

Native visibility, support, collision-free launch, actual fleet arrival, and whether
the candidate is sufficient remain UNVERIFIED. Current images show the current gap,
not an accepted traffic-view gate. If real traffic interactions empty this cohort,
report that result before proposing a schedule or adding actors.
