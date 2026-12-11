# Original soft positive PASS — specific Existing coverage UNMET

Original mounted_bikes_jump_downed_bodies_without_horizontal_collision_loss ran ONCE, exit0,1pass/816filtered, four combinations:
- Assisted/Ragdoll and Assisted/Wreck: hopped, peak1.19537735m,5.780128m past target,target displacement.7029761m,health100/Riding.
- Dynamic/Ragdoll and Dynamic/Wreck: hopped, peak.84499449m,1.362558m past target,target displacement.5217794m,health100/Riding.

Original allassertions/inputs/24ticks/geometry/mass/setup are unchanged. The fixture uses75kg OwnedBody cuboids tagged Ragdoll/Wreck; this is not a full11/16 rig test. Fullrig recovery/models remain pending.

Read-only observer adds no action queries/options/shape/event injection:
- Each Assisted combination issued20 original finalGroundrays.
- BOTH have ZERO new-helper soft-defer and ZERO LocalGroundStep::Existing acknowledgements.
- Dynamic correctly has no Assisted deferral/ray branch. Its original positive passed without forced acknowledgement.

Therefore the ordinary downed positive is preserved, but the specific Existing→original-finalGroundray coverage requirement is UNMET. No runtime defect is inferred from lack of branch coverage; no false pass is claimed. The normal lower/wider ride-over probe can preempt this branch, but these receipts alone do not isolate every exact eligibility reason.

Parser method finding: the first CASE_BEGIN shares the Rust test harness line prefix. The original parser lost it, producing a three-case incomplete result. Preserve that original result/driver. Corrected substring extraction reparsed ONLY the existing same raw log and recovers all4cases; there was no test rerun or assertion change. Corrected result still fails the required coverage acknowledgement.

Source is a separate C8 test-only observer overlay. Runtime actual queries/order/options/branches are unchanged; let-bound existing returned entity and cfgtest logs/readonly case labels are the only changes. No runtime fullstate passivity claim, no main promotion/native/performance/hardware/human claim.

The next scene is SOURCE-ONLY proposal, not executed: an exact production-shaped naturally falling forearm above the1.3probe band yet centred below1.5policy cutoff, with predeclared fixed-step timing and actual reaction/ack requirements. No changes to this passed scene, no postsetupY/force/hop/speed writes or BodyKind change are authorized by this report.
