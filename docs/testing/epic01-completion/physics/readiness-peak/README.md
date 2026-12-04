# Exact peak and source-identity observations

The single unchanged strict #68 test runs exactly once and retains exit101.
Both snapshots match the public peak bits and have complete backend joints.
High ejection peaks at fixed step67 /1.116666689s, measurement iteration68,
right ankle child part15 / parent part10. ECS and backend anchor errors both
read0.1617580354m: this is a real backend separation, not a render/ECS-only
measurement discrepancy. The foot has one active fixed-floor manifold with
four solver contacts; the lower leg has no active external manifold at that
observation. All four solver-contact signed distances are positive (0.0071–0.0293 m), so these active contacts do not establish penetration or touching; speculative contact remains possible. Latest contact state does not identify the responsible substep or
prove a solver/CCD cause. No threshold, force, rig or algorithm is changed.

The original snapshot schema labels is_ccd_active as hard_ccd_active. That label
is too strong: it is the engine's raw motion-activity flag, which is observed
true here while is_ccd_enabled is false and soft prediction is0.35m. Preserve
the raw data; current code calls the field ccd_motion_active and explicitly
disclaims hard-algorithm execution. These flags alone cannot prove a CCD path.

The current Rust city content inspection passes as an observation, not a
requirement check: actual54 candidates/14 retained, inferred historical integer
selector27. Current IDs are not the inferred historical subset or literal
alternating half. Historical candidate-pipeline equivalence and the five changed
crossing endpoints are separately pinned in [the audit](../../city-identity-audit/README.md).
This is current-factory/source evidence, not a historical native receipt or
permission to change density. RFU-HILLS-05 remains open, including native street
traversal/full-course balance.

[Execution](execution.json), [exact snapshots](peak-snapshots.json),
[actual city identity report](actual-city-identity.json). Full matched gated/
ungated18-row lab comparison and final native checks remain pending.
