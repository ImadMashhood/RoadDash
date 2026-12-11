# Minimal historical compatibility qualification proposal

**Proposal only; no repair candidate applied.** Both original full profiles, locks, sources, assets and frozen executables34d749…/18aa49… stay immutable. Main/ROOTtarget remain untouched. Before-patch decision/source pins are retained in REPAIR_PROPOSAL_BEFORE_PATCH.json and this PINS.json.

## Measured original negatives and actual poses

Original old: all4unmodified optimized impact/model/recovery tests pass,18finite lab rows. Original new:3pass, high-speed anatomical anchor test fails0.1662408m versus unchanged<0.05m;18rows finite. Baseline high-speed anchor changes old0.046063438m→new0.065090716m; anatomical old0.0039207176m→new0.1662408m. Max joint-limit metric old0.21973735rad→new0.8921564rad (new maximum is anatomical pileup). Full metrics retain every non-timing difference in ORIGINAL_LAB_COMPARISON.json; no performance interpretation.

The tiny readonly public lab::fixture EjectionHigh probe runs the exact900ordinary updates with no observer physics writes and matches ALL4 original peak f32bits. V1 failed only on observer API field names; V2/V3 actual sources/compiler/rlibs/outputs and before/after fences are preserved. Initial11/16body sets match exact typed-f32 poses/velocities, shape types, mass components, damping, CCD flags/prediction, local joint anchors and numeric limits; source joint/specs/drive functions remain unchanged. Debug snapshots also retain original motor rows. This initial-properties comparison does not assert arbitrary later solver states are equivalent.

New anatomy peak occurs tick110/fixed1.816666703s, part11 upper-torso versus part0, almost entirely longitudinal anchor separation. Its current authored angular coordinates[-.09670037,.17826480,-.01354627] remain inside unchanged limits. SoftCCD prediction is0.35m with hardCCDdisabled; backend motion-active=true is NOT proof hard CCD ran. Its Cuboid floor pair is inactive/has0solver contacts at that exact endpoint. Old anatomy peak is part1/tick56/3.9207mm with an active predictive Cuboid floor contact. These facts do NOT prove chart or query code caused the linear spike. Baseline peak and contact facts are separately retained.

## Proposed first experiment A — three simplex swaps ONLY

Create a separately named full CoW derivative of new9a, using its own isolated target seeded only from that original target. Vendor pristine exact parry3d0.31.1 source+licenses, add a same-version Cargo path override, and apply stage-a-simplex-only.patch. Three assignments become existing self.swap calls, preserving prev_vertices association during tetrahedron reduction. No numeric shape/rig/mass/solver/CCD/controller fields change. Record Cargo.lock source/checksum-only delta; reject unrelated package version/resolution changes.

Rationale: this is a proven current-source query correctness repair potentially affecting support-map/CCD queries; this experiment will establish whether it repairs the original negative. We do NOT pre-attribute this spike to it. Do not bundle the independent Triangle/Cuboid dispatch change: this exact flat-floor fixture uses Cuboids, so that second fix needs its own relevant control.

Run the SAME four optimized original assertions and frozen candidate18row lab with exact source/binary fences. Compare every old/original-new/candidate non-timing metric and original baseline rows, not merely exit0/finiteness. Original RED and original binaries remain. Candidate GREEN is UNRUN, not promised.

## Conditional next experiments, NOT pre-applied

The engine source independently proves old Rapier3D uses sine-half angular limit coordinates/Jacobian while new0.36 uses recentered atan2/plain-axis rows; authored anatomy still computes sine-half motor/limit inputs. If A leaves a physical/fidelity gap, isolate the proven explicit per-joint LegacySineHalf compatibility support from current main:4Rapier joint/helper files plus only the anatomy constructor selector, unchanged numeric limits/targets/stiffness/damping/maxforces. The eleven-body baseline/default engine joints stay Modern. This semantic mismatch is real; current peak alone does not prove causality.

Only if measured remaining CCD error requires it, separately qualify current actual-query-buffer certificate/adapter propagation fixes. Preserve hard/soft flags,0.35prediction, shapes/filters and every unsupported/unknown fallback. No global disable/default legacy switch, extra solver iterations/substeps, numeric retuning, later AI/NPC/recovery/gameplay/content import, or admission relaxation.

Until original red→candidate green AND all paired lab/baseline differences are assessed, the historical engine comparison is NOT qualified. Native/readiness/timestamp/hardware and current-final-game controls remain separate. No GPU/performance run has happened.
