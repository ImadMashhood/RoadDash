# Reason-only diagnostic: nonlinear Ground sweep rejects back-out

ONE separately labeled diagnostic of immutable candidate01; **0pass/1fail/815filtered**, exit101. No corrective algorithm, added geometry query, changed filter/threshold/short-circuit/input/fixed clock, native/GPU or main edit. Original candidate01 failed verdict/source/binary remains unchanged.

Exactly12 helper calls produced215 bounded events, one owner:

- Call0: **Supported**. No actual motion was requested in that initial quantized-position step; this explains the earlier one-tick GREEN.
- Calls1–11: **Blocked / novel_motion_hit**. Current/next support and pure height calculations succeeded. Final candidate actual-body overlap was false. Original nonGround first-hit was None and soft-target deferral false. No observed support-projection, height-bound, final-pose or foreign-solid rejection.
- All11 rejecting novel-motion queries used the existing true-rotation nonlinear path and returned **Ground355v0 / TriMesh / Converged / TOI9.5367431640625e−7 / subshape126/0**. Same-run existing ray metadata joins this exact entity to resident `shoulder/0/10700..10780`, geometry hash572235430899399280. It is not an inferred cross-run entity identity.

Representative call1: actual root[-378.8896484375,104.1984176636,9413.5634765625]; candidate[-378.8900756836,104.1982879639,9413.5625]. Current measured support104.1984035373, gap0.0000141263; desired height104.1982819438 rounds to104.1982879639 and passes existing bounds. Proposed linear movement[-0.0004272461,-0.0001296997,-0.0009765625]. Changed quaternion selects nonlinear motion; its angular vector is[1.49011594e−8,-5.96046377e−8,-3.72528985e−9] over the normalized0..1 motion interval (not a measured SI body angular velocity). Ground normal[0.08070881,0.98569369,-0.14796615], surface witness[-379.30947876,104.22047424,9413.56835938]; body-local witness[-0.38,0.03999996,-0.17541674]. Full details remain in events.json/raw log.

This identifies the actual rejection mechanism in the observed calls. It does **not** establish a numerical falsepositive, safe continuous motion, harmless contact, or vendor root cause. No independent interior-contact/fixed-rotation comparison queries were added. Do not ignore Ground, add an angular epsilon, raise a height/clearance threshold or rewrite the original failure from this evidence. Unlogged calls12..359 have no branch-cause claim.

## Bounded passivity comparison

The entire existing exported numeric report is byte-identical to the original uninstrumented candidate01 report: SHA806e7ffe0c75d6717e45c3a5319b73ff3bc9df8aea15389fc9fadf62d302cbf6 in both cases. All360 existing observation rows/admission/outcome fields match exactly; both still fail with0m back-out. This supports passivity for that exported field coverage. It does not prove hidden-state/substep/full-world equality or timing/performance equality. The new observer-default-off binary was not separately executed; no extra run was authorized.

Static query-call counts match original: one intersect_shape callsite, two cast_shape callsites, one nonlinear callsite. Runtime short-circuit order is preserved, including not sweeping when final overlap is true. Logs read only existing returns and raw collider metadata; source identity was joined afterward from the existing same-run report. No geometry work was added to decisions.

`PREPARATION.json`, `reason-only-observer.patch`, `BINARY.json`, `DIAGNOSTIC_RESULT.json`, `events.json`, `SOURCE_JOIN.json`, `PASSIVITY.json`, `RESULT.json` and frozen-source/ preserve actual provenance. Compiler succeeded first attempt, no API repairs. All1,209 Root canonical bytes,915 vendor/crate paths and4,487 assets/art unchanged. ROOT target is returned with no own jobs active; refresh main src/core crate mtimes before reuse. No candidate promotion or task closure.
