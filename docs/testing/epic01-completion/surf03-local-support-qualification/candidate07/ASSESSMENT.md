# C7 — VETOED by unchanged stationary bound

Private C7 does not qualify for promotion. C5/C6 and all preceding failures remain immutable. No extra settling, epsilon, range widening, held bodyY, cap extension, hidden result cache or automaticC8.

## Once-only actual outcomes

- Compile PASS with recorded private_interfaces warning (Rider field/type visibility). No strict Clippy claim; no visibility cleanup applied to the frozen source.
- Original oneTick PASS1/816filtered.
- Original Assisted360 PASS1/816filtered, downhill backout11.343384743m; all360 geometry/health valid.
- Original Dynamic360 PASS1/816filtered, downhill backout11.912473679m; all360 valid.
- Original pure3 PASS3/238filtered.
- Original stationary1800 FAIL0/1/816filtered atindex3/completed4 total ticks. It did not execute1800 ticks or30seconds.
- ALL FOUR exported receipts (oneTick/Assisted/Dynamic/stationary) are byte-identical to their C5 counterparts. This covers exported fields only, not hidden anchor state, substeps, timing or full-world identity.

StationaryY:
104.23866271972656,
104.23865509033203,
104.23863220214844 (anchor after3ordinary ticks),
104.2386474609375.

The final value is two f32 steps/+15.2587890625µm above the test's fixed anchor, outside its unchanged immediately-adjacent representation band. All4 geometry/health/input/fixed-clock guards remain true. No continuing/unbounded ratchet is inferred beyond the failure.

## Exact observed lifecycle/window cause

Collider_version1, track_version81, adapter_version81, body(0,0), context4294967227 and actor identity stay stable. No metadata-churn explanation is supported.

- Actualclock4: first synced stationary acquisition, root104.23866271972656, reference-origin104.93865966796875; original fresh query.
- Clock5: current root decreases to104.23865509033203; previous origin is above current fresh+.7. It invalidates as required; new fresh origin104.93865203857422.
- Clock6: current root decreases again to104.23863220214844; origin again invalidates; fresh origin104.93862915039062.
- The resulting nextRoot is104.2386474609375, causing the unchanged index3 failure.

All8 stationary current/next Groundcasts used ORIGINAL1.2000000476837158 range and fresh origins. ZERO anchored/clipped queries were exercised before the failure. This validates strict invalidation execution, not the proposed clipped-window result stability or SDK invariance.

Observed query receipt counts (not total game work/FPS):
oneTick2freshGroundcasts; Assisted360720freshGroundcasts; Dynamic360zero newGroundcasts/anchor records; stationary4ticks8freshGroundcasts and3anchor metadata records. Actual anchored-next count is zero across these cases.

## Unverified gates

Two new pure key/window tests compiled in fresh private core test artifact but were UNRUN (only originalpure3 selected). Clip-max hit invariance, movingGround freshness, lifecycle/teleport/hover/footing/roof/actor/wreck/support negatives, original soft-contact positive and broader physics/model controls remain UNRUN duefailfast. Restoring the original finalGroundray on Existing is source evidence, not an actual soft-contact positive pass.

Actual moving code remains on fresh C5 queries. Anchor state stores only runtime validation/origin metadata, defaultNone; no new World entity/resource, saved/network field or cached Ground/TOI/height/clearance result. ActiveDynamic does not compute new intended orientation, metadata keys or Groundqueries. These source boundaries do not substitute for broader regression verification.

## Provenance / environment

Actual source and compiler-artifact features/profile, copied executed app/core ELF hashes and fingerprints retained. All1209 MAINcanonical/915vendor+crate/lock/private pins remain exact. Main code and live checklist untouched.

Preparation encountered full imad/tmp tmpfs quota before Cargo; drivers and TMPDIR were placed under the owned physical candidate folder. No other artifacts were deleted, no source bytes/pins lost, no dependency/feature/RUSTFLAGS change. That setup failure and selected temporary-path change are preserved. /tmp quota remains unresolved.

Same10740 is positive-route-grade DOWNHILL backout, not actual uphill reverse/native/hardware/human/performance evidence. ROOT debug target returned; main owner should refresh src/core mtimes before main Cargo and may need a physical TMPDIR.
