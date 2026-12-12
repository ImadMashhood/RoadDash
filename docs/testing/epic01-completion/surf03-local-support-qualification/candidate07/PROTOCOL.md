# C7 source-only proposal — UNIMPLEMENTED / UNRUN

Base: C5 moving-pass source, retaining both reviewed fixes (intendedq only inside qualified Assisted branch; Existing soft deferral executes ORIGINAL finalGroundray/contact path). C5 stationaryFAIL and C6 allClear/cap VETO remain immutable. No adjacentBoolean search, cap increase, collision cache, metricepsilon, skin, shape/control/force or main edit.

## Scope and exact key

This stores ONLY an optional root-reference QUERY-ORIGIN Y for a strictly stationary Assisted segment. Root-reference start means C5 root_start.y BEFORE subtracting qSDK*Y*actualShape.localAABB.minY. It does not mean the shifted physical query centre.

Reuse requires ALL exact conditions:
- Existing grounded eligibility: active nonDynamic Riding, no hop/no bridge, unparented/unit scale, actually synced current body, current physical body independently clear.
- RequestedXZ equals actual current physicalXZ and equals the previous stationary requestXZ, by exact f32 bits.
- Requested nominalq and once-projected SDKq exactly match the prior request keys; projectedq exactly equals actual current bodyq. No re-decomposition of physicalq.
- Actual current backend pose exactly equals the last fully accepted SDK target (verification only, not a held destination); body/context handle generations, actor Entity generation/id/route and collider change version match.
- Consecutive fixed tick and same race/track lifecycle; reset/recovery/hop/bridge/pending teleport/unsyncedpose/shape or actor identity changes invalidate. Track/reset/adapter changes invalidate even if coordinates happen to match.

No epsilon speed/stationarity or physicalkey tolerance. On movement or actual rotation, clear the anchor and use source-identical C5 fresh-origin queries; all moving support/safety remains fresh.

IMPORTANT interpretation for root review: expectedCurrent is the PREVIOUSLY accepted SDK pose used only to verify that the next physical state is the expected continuation. It is updated after an actually accepted, freshly queried target. It is not an immutable Y constraint and never supplies a destination. If “previously accepted pose remains same” instead means immutable Y across the whole anchor lifetime, every fresh support-height correction invalidates it and this proposal collapses to C5 feedback; no stability improvement could be claimed. The intended validation-chain interpretation must be explicit before implementation.

## Acquisition / bounded state

First legitimate stationary support uses C5's ORIGINAL fresh reference origin fl(currentRootY+0.7f32), with maxTOI1.2. Acquire an anchor only after that current is genuinely synced and all original requested/projected physical-pose and actual SDK/COM all-solid motion guards accept. Never acquire from pending one-time initialization/teleport; its original unchanged oneTick setup remains on the fresh path.

Store one bounded Option on runtime Rider (not a new ECS entity/world Resource/map, not a save/network field): actor/body/context identity keys, exact requestXZ/q keys, last accepted SDK pose + fixedtick, collider/track/reset versions, originY. Approximately a small fixed120byte record, zero per-frame allocation. Rider::new/retry already replaces Rider and defaults this OptionNone. Relevant lifecycle paths explicitly clear it before skipping Riding processing. Ownership is per rider/body generation; no cross-actor shared cache.

Pure key/finite/window math belongs rr_core; SDK identity observations and bounded per-rider record belong adapter. ActiveDynamic gets no new orientation/query/anchor calculations; adapter-switch invalidation is checked only on entry to Assisted. No solver state, Ground result/entity, TOI, height, clearance or safe-motion result is cached.

Every reused-anchor call performs fresh Groundcasts using the actual same virtual-reference shape and all unchanged current/endpoint/motion queries. Retaining origin does not retain support or collision truth. Missing/changed Ground is observed anew.

## Envelope proof, only downward range clipping

Let r be ACTUAL current rootY (not analytic routeY), o the anchored ROOT-reference startY, f=fl(r+0.7f32), and d=qSDK*Y*actualMinLocalY. q/XZ must be exact stationary keys.

1. Require finite o and o≤f. Otherwise invalidate and use the original fresh-origin C5 call for this tick; never clamp o down while pretending the same anchored query was used.
2. The ROOT-reference interval must be a subset of the original current-root observation interval. Start with m64=min(f64(1.2f32), f64(o)−(f64(f)−f64(1.2f32))). This preserves the actual original f32-add root-start envelope exactly.
3. Also enforce the parent-declared conservative nominal currentRoot−0.5 lower bound: m64=min(m64, f64(o)−(f64(r)−0.5)). This only SHORTENS observation; original height acceptance remains unchanged (including actual source f64(0.7f32)−f64(1.2f32) descent expression). No new physical margin or permission to move is introduced.
4. Account for the actual virtual translation rounding. Let qa=fl(o−d.y) and qf=fl(f−d.y), computed with the exact existing SDK query-origin expression. Require qa≤qf and additionally m64≤f64(qa)−(f64(qf)−f64(1.2f32)). Thus even the actual shifted physical-query interval is not wider than the original shifted query's interval.
5. Convert positive finite m64 to f32 by rounding DOWN when the nearest conversion exceeds m64 (one next_down only). Verify resulting m>0, m≤1.2 and all above inequalities in f64. Otherwise reject this anchor use. No added metricEPS or upward range rounding.
6. Pass this m ONLY as max_time_of_impact; origin/shape/q/direction/target0/stoptrue/normal≥.2 remain otherwise C5-identical. RootSupportY=f64(o)−f64(returnedTOI), not shifted-centreY−TOI. Reapply unchanged .35/descent height acceptance against ACTUAL current root.
7. Actual requested and once-projected UNTRANSLATED physical endpoints + true SDK/COM all-solid motion remain mandatory. A valid local observation window never certifies movement, a Ground hit never gets ignored, and soft/hop/bridge ownership remains original.

At C5 initial support rise≈.04m, the acquired old origin becomes≈.66 above new current; allowed range shrinks≈1.16, rather than keeping1.2 and probing lower than the current-root envelope. If current later moves DOWN enough that o>f, invalidate/fresh-origin; never retain a query start above current+.7. Fresh calls themselves retain original .7/1.2 options. No runtime overhead30/80 search.

## Unqualified observation / fallback

- A current cast that was never qualified remains original unsupported-current Existing, with no rescue claim.
- Once current Ground eligibility is qualified, missing/unqualified target/window, rejected bound or rejected fresh actual safety is pendingBlocked (after original intentional-hop/contact ownership), never analytic burial fallback.
- Invalidation means recompute one ordinary fresh C5 observation, not iteratively retry origins/candidates until green. If its qualified-current next result fails, hold as above. No retries past a rejected actual path.
- Existing intentional-soft deferral restores original finalGroundray. If this causes burial/contact loss in an actual positive control, veto; do not quietly skip the ray to protect the candidate.
- No current overlap rescue, heldY, force override or extrapolated floor from expectedCurrent.

## Installed maxTOI source result and remaining numerical limit

Pinned installed Parry cast_shapes_support_map_support_map calls GJK directional_distance WITHOUT the requested terminalbound; directional_distance internally uses Real::MAX. Only afterward does the wrapper reject time_of_impact>options.max_time_of_impact. For a fixed support-map pair/input and a hit inside both ranges, this source path therefore does not feed terminalbound into the GJK estimate.

HOWEVER Compound/TriMesh/world queries use BVH find_best with maxTOI as its initial bound and AABB ray pruning. A changed bound can change which candidates are visited or tie/feature selection near limits. Source alone does not prove whole-world bitwise hit invariance. No stable-origin=stable-result theorem is claimed. Actual world controls must compare returned collider/subshape/TOI/witness/status across the declared clipped maxima, with no output tolerance; differences are retained, not normalized away.

Anchor invalidations can still change origin over time (especially tiny downward changes). It is not proven that this cannot drift or oscillate; original1800 stationary test remains unchanged and decisive. No C6 adjacency search or widercap is used to rescue failure.

## Predeclared qualification after root review only

1. Unchanged original initial-footing helper/oneTick→Assisted360→Dynamic360 failfast, then originalpure and unchanged1800stationary. Preserve all sources/assertions and earlier verdicts. Same10740 is DOWNHILL backout.
2. Observe anchored/fresh origin bits and clipped range/actual inequality proofs per call, last-accepted/current binding, invalidation reason, actual query counts. No AI trace/stagger/cache changes and no timing/FPS claim.
3. Actual stationary same-site query controls: root-reference starts and clipped terminalbounds before/after support correction; identical Ground geometry gets actual returned pair/TOI/feature/witness comparison. If clipped bound changes a still-in-range hit, report it and veto stability claim.
4. Moving Ground/collider removal: fresh results must respond; cached height/contact cannot conceal it. Only ordinary collider lifecycle/sync in isolated controls, no experiment-time riderY/force writes.
5. Roof/actor/ownwreck/steepstep/missing-current/missing-next negatives, real lower/raised footing, no-hover-root-policy and zero-input positive; original actual physical endpoints/motion mandatory. High hover outside local observation cannot be called grounded rescue.
6. Pending teleport/body regeneration/recovery→remount/reset/adapter switch/hop/bridge and requested one-ULP XZ/q changes must invalidate. Exact source original lowprop/downed-soft positive must show original event/hop/progress/health and finalGroundray branch; helper-only Existing is not sufficient.
7. Broad original flat/sand/wall/queues/bridge/recovery/models controls remain necessary before promotion; C6 direct-SDK overlap parity is not a dependency of this no-Boolean-search design, but current standard actual-query safety remains mandatory.
8. True uphill reverse is later separate PREDECLARED most-negative actual resident16m Ground grade in same Sand lane10/grid5600..<12000 step20. No Ypi shortcut, behavior search or negative-site execution now.

No implementation, Cargo/test/native execution, source promotion or live checklist change in this proposal.
