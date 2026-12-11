# Retained registered full-plan review

Read-only review of the frozen `1f80ac00` native run. The original failed result, all raw files and watchdogs are preserved. This review makes no requirement closure, performance certification, continuous hoof proof or human art/feel claim. No rerun, source edit, build or native launch was performed for this review.

`summary.json`, `execution.json`, `observer-report.json` and `native.txt` are copied verbatim from the frozen checkout's curated directory. `RAW_SHA256.json` pins the original run files and relevant frozen source; large census, geometry and performance files remain at their original paths. `DIAGNOSIS.json` contains the bounded derived transition and timing data.

## Mount5: genuine interrupted activity

The 1,500 fixed rows are gapfree, but only 604 are active. The single active→inactive transition is tick3191, race time51.182724s. Census tick3180 is active with no parts and enabled root; tick3240 is inactive with10 ragdoll parts and both root collider/body disabled. Those states persist through census tick4260; tick4320 is active with zero parts again. The report does not record the initiator: no player/traffic/contact-source attribution is justified.

This matches the production knockdown/retirement lifecycle: frozen `src/npc.rs:306–349` spawns actual parts, hides/disables the standing root; `:416–425` retires parts and restores it. Mounted animation/synchronization separately follows `Npc::active` in `src/world_gen/hills/mounted.rs`. Crashability itself is intended; suppressing this knockdown to make an observer pass is unwarranted.

The cycle records896 inactive samples,1,081 geometry-unready render frames, incomplete transverse coverage and no completed reversal. The collector stops at1,500 rows even if inactive; its uninterrupted predicate remains false. The last three valid screenshots are requested at ticks4272/4274/4276, after readiness returns, whereas the last fixed row is4086. These restored views cannot repair the interrupted original cycle. All five screenshots have valid ready-through-ack receipts. The actor's moved ragdoll-root position while inactive is not proof of authored crossing motion.

## Mount7: wall watchdog before enough simulation samples

All1,403 retained rows are active and gapfree. Four screenshots are acknowledged; a fifth at stage age1,500 is never requested. At failure the source actor is active, no parts exist, both root disable flags are absent, the scene is ready with zero pending roots, and all13 target meshes are loaded/eligible-visible. There is no recorded pending-root or capture-ack failure to blame.

The unchanged completion watchdog is45s readiness allowance +25s nominal cycle +20s =90 wall seconds, counted from stage advance. It expires before1,500 fixed samples. Frozen smoke launch explicitly uses `ManualDuration(1/60)` (`src/lib.rs:185`), so slow wall frames reduce progress per wall second; this is not evidence of virtual-time delta clamping. Four screenshot requests were at ticks5840/6214/6590/6964; the last fixed sample is7242. Mount6 independently records all1,500 active samples, ±14m movement, both directions and zero visible gaps; it does not make the failed whole plan pass.

## Bounded slowdown attribution

Frozen diagnostics starts its gameplay timer in `FixedFirst` and ends it in `FixedUpdate` after `SimSet::Gameplay`, before physics synchronization (`src/diagnostics.rs:65–72,198–204`). The observer's fixed row collection runs later in `FixedPostUpdate`; its camera work is `PostUpdate`, and geometry/JSON review is `Last`. Those observer operations therefore are **outside the measured gameplay interval**. The interval is broad and includes preceding fixed work/schedule overhead; it does not isolate a production subsystem.

At race115.610s the49-frame window averages7.369ms gameplay,5.364ms physics and20.847ms wall/frame. At116.627s a two-frame window averages589.757ms gameplay,6.198ms physics and604.358ms wall/frame. At118.711s the values are622.116ms gameplay,6.898ms physics and636.683ms wall/frame. Frame and fixed-step counts match in these windows. Loading material/tangent queues are settled.

Colliders increase6721→6753→6755, dynamic bodies31→63→63, and rider state counts change14Riding/1Falling→12Riding/3Falling→10Riding/3Falling/2Running. These are correlations, not attribution. AI drive time per frame is approximately1.565→1.176→1.011ms; static casts/frame approximately330.80→282.5→209.0. No retained per-system recovery timing or mounted-support query counter identifies which production work caused the gameplay spike. Ground-support query cost cannot be inferred from allocation counts or this aggregate interval. A targeted timing investigation would be separate work, preserving these failed receipts and watchdogs.

## Actual images reviewed

Only these3 of39 PNGs were visually reviewed, using the actual raw files listed in `RAW_SHA256.json`:

- `17-mount-5-route0-6060-01.png`: standing mounted actor on the sandy shoulder, road on the left; HUD47.35s, before the recorded activity transition.
- `17-mount-5-route0-6060-02.png`: standing mounted actor on the paved road after restoration; HUD69.20s. This is a later valid image, not an uninterrupted cycle.
- `19-mount-7-route0-7740-03.png`: standing mounted actor on sand beside the curved road, another pedestrian at left and herd/fences behind; HUD114.08s. It does not establish the unrecorded last97 samples.

All39 capture acknowledgements report ready-through-ack=true. The run still fails its two original gates. An independent exact-stage uninterrupted cycle may supply distinct bounded evidence, but cannot be relabeled as this full-plan pass. No watchdog extension, actor reset, visibility bypass or forced lifecycle change is proposed here. The frozen observer has no actual current-foot mesh measurement, so its animated-hoof acceptance remains false. Later integrated observer instrumentation needs its own measured receipt.
