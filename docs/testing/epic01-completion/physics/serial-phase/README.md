# Serial ankle phase observation

The unchanged exact #68 test still exits101. It runs exactly once using the main
checkout test executable recorded in execution.json. No rig, threshold, force,
CCD flag, solver parameter or collision decision was changed.

At high ejection fixed67, adapter substeps0–2 retain anchor error below0.00004m.
Substep3 leaves0.0000269m after solving, then the executed foot-body CCD clamp
(fraction0.39739984, pose_changed=true) produces0.16175804m. Position commit and
the later ECS/backend peak agree. This identifies the clamp's contribution;
it does not establish whether its target, witness or TOI is geometrically valid.
The wall control has no selected-body clamp at this tick. Actual current contact
impulses and warmstart values are separately labelled; warmstart tangents cannot
be reported as current friction work.

Installed Rapier0.36 intentionally sweeps every fast Dynamic body against Fixed
targets, even when ccd_enabled is false. That flag broadens the bullet target tier;
soft prediction independently expands predictive contacts. Pinned0.31 required
the flag for hard CCD origins. This measured migration difference is not an
eligibility correction or permission to disable protection. All38 existing
physical guards remain binding. Winning cast target/status/witness observation
is the next measurement; no solver candidate is promoted.

[Complete trace](anchor-trace.txt), [parsed phase summary](phase-summary.json),
[execution](execution.json), [parser provenance](parser-manifest.json).
The separate walker-volume control confirms a raised-road intersection at both
factory creation and production patrol0.25s; it is an observational rejection
control, not native contact acceptance. [Actual geometry](walker-static-volume.json).
