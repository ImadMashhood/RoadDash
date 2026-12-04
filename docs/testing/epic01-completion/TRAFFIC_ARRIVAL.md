# Hills opening traffic arrival — RFU-HILLS-06

Status: implemented placement candidate, not verified complete.

The exact-window views near425m/573m show no clearly identifiable nearby
ordinary-car cohort. This does not prove absence, a culling defect or exact actor
identity. Source inspection explains why the original six cars disperse before
the observed26–30second arrival. The [design](traffic-arrival/initial-design.md)
contains constant-cruise projections, not a simulated or observed guarantee.

The candidate changes only existing IDs38–43 initial stations to
[880,80,920,960,150,1000]m. Signed cruise, routes, models, counts, collision,
controllers and reset/save/network identity stay unchanged. It introduces no
new actors or player-relative activation. ADR247 records the choice and limits.

The first compiled focused run has one pass/one failure. Actual44-fleet versus
every fleet neighbor and15rider-grid collision distances pass. The pavement test
fails: its borrowed fixture omits the production imported-city slice, so the
changed opening cars have no imported road geometry in that fixture. The test
also treats empty compound-AABB corners as physical support points and must be
checked against existing authored truck/tire datums and road offsets. This is
not a passed support census or a demonstrated production paving defect.
[Exact failed output](traffic-arrival/first-fleet-checks.txt).

Fixture corrections must use production city geometry and genuine physical
support points, retain real conflicts and preserve accepted colliders/forces.
Native moving arrival views, visual readiness and the appropriate regression
checks remain pending. Nothing here establishes performance or human approval.

The corrected test fixture additionally runs the production trailer articulation
before synchronization. Its collision-distance result must therefore be rerun;
the earlier pass describes the initial straight-placeholder fixture only.
Production tire transforms and stock-body contact samples replace empty
compound-AABB corners, using the existing authored rolling-relief contract.
[Method correction](traffic-arrival/fixture-methodology.md) retains the exact
reason; corrected results are still pending.

The corrected suite records12 passes and one new reset-fixture failure. All774
actual support samples and articulated fleet/grid envelopes pass; source/model
identity and existing civilian cases pass. The reset compared post-backend
normalized poses with pre-backend poses, producing only quaternion roundoff.
Running the same full trailer/backend phase on both snapshots makes the focused
reset pass. Collider geometry is compared independently of allocation identity
and BVH caches. [Corrected first output](traffic-arrival/corrected-fixture-first-checks.txt),
[support census](traffic-arrival/corrected-support-summary.json),
[synchronized reset](traffic-arrival/synchronized-reset-check.txt). The final
combined suite and native arrival evidence remain pending.

The final full application run includes all13 civilian checks passing, including
the synchronized reset and canonical child-shape geometry comparison. Full
software results are recorded in [the report](REPORT.md). Native arrival views
are still required; RFU-HILLS-06 remains unchecked.
