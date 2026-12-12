# First completed backend inspection — no additional repair

Actual original old3732/new9a/StageB rlibs, exact source/rlib fencesPASS, all6instrumented900step anchor maxima match original typedf32bits. External-only observer captures FIRSTcompleted bodies+colliders afterSyncBackend/beforeStepSimulation, then afterStep/beforeWriteback. No observer physics writes. Initial private-field API compilation failure is retained in v1; v2/v3 correct only observer getters. v3adds actual joint handles, allbackend body records, KCCcount and integrationdefaultdebug. No Cargo rebuild or native game-window/GPU run was needed; the tiny Rustc-linked headless CPU diagnostic DID execute.

## Actual geometry/pose/binding facts

ALL6cases:0typed pose/binding mismatches. Backend body/collider world translation+quaternion equal currentECS AND original creation-rest; GlobalTransform affine translation also matches; collider-parent and backendjoint body bindings correct. AllOwnedbodies parentless; actualKCCcount0. FirstpostStep backend versusECS displacement is expected: capture is BEFOREWriteback, not a creation/dirty-tree fault. Actual Bbackend joint charts:10Modern baseline,15Legacy anatomy. Original unextended types have no explicit enumfield; their conventions are source-proven, not fabricated serialized values. v3supersedes v2’s over-specific no-enumlabel for stock0.36.

Baseline11 body/collider/joint orders are fully listed by actual unique creation-restXYZ+f32bits and Entity/handle identities in SUMMARY.json. For source-index shorthand (matching those unique sourceSPECSpositions), relative BODY and COLLIDER orders are[1..10,0] in all3profiles; JOINT[1..10] in all3. Absolute bodyhandles old1..11(fixedfloor0), new/B0..10(fixedfloor11). Owned colliderhandles old0..10 versusnew/B1..11. Actual jointindices0..9same. Do not call the new collider relativeorder[0..10]; that earlier message shorthand was corrected.

Anatomy BODYhandle role order old[0,11..15,1..10], new/B[1..15,0]; COLLIDER old[11..15,1..10,0], new/B[0..15]; JOINT[11..15,1..10] SAMEall3. Actualrawhandles/rows are retained, not allocation-count substitutes. Main sorts pending body/collider/joint registrations byliving Entity.index_u32(); that canonical choice is NOT identical to old arbitrary archetype ordering.

Thus this lab provides NOinitialpose/dirty-tree evidence. It DOESshow a pending body insertion-order difference. Approved nextCexperiment is ONLYbody collect/sort/iterate, not full main adaptercopy, collider/jointsort, or transform chain change. Its effects remain unmeasured here; baselineCbitidentity is not presumed.

## Source paths and actual defaults

Installed stock0.37plugin SyncBackend configures character control, transform propagation and init_rigid_bodies→init_colliders→init_joints. Main adds mark_dirty_trees and sorts3pending registration kinds, but neither parented physical bodies nor initial transform errors were observed in this fixture. Main rigid_body.rs also includes CCD compatibility field plumbing, intentionally excluded from C.

Actual integrationdebug: max_ccd_substeps1 in allcases. Olddefaults include contactdamping5/allowedlinearerror.001/prediction.002/maxcorrective10; new/Bdefaults10/.005/.02/3 plus separate staticcontactsoftness. These are REALunderlying engine defaults, not tuned or aligned byA/B/C. Exactfullparams are retained. Same authored rig/flags does not mean every installed SDKdefault is equal.

Stock0.31 CCDactivation gates onrb.ccd.ccd_enabled. Stock0.36 ccd_solver.rs55..99autoactivates fastDynamic bodies; hardCCDflag affects sweep scope, not activation. Physics_pipeline/substep.rs584..612checks enabled/active then run_ccd_motion_clamping; ccd_solver fixed-target pass calls sweep_fast_body; sweeps.rsclassifies supportedCapsule/Cuboid as convexproxy and fixedCuboid targetproxy. This path is not KCC; unsupported shapes fall back nonlinear. Existing main buffercertificate is in this dynamicCCDproxy path, but applicability alone is NOTproof of a badreturnedfraction or falsebufferhit.

No actual per-cast returnedfraction/status/proof witness was captured here; do NOTattribute residualBspike tocertificate or import it yet. Nextcastdiagnostic needs a bounded read-only event at actual cast/acceptedclamp for actualbody/target bindings and phase, without changing querypredicates/CCDflags or forcing poses. No Triangle/Cuboid dispatch bundle is justified by this flatCuboidfixture.

Alloriginal/A/Bnegatives, including B0.1086325m anchor and awake/angular endpoint remain. No numericretune, no native/GPU/performance/art/feel/ENGINE03closureclaim.
