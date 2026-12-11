# Mounted first-fall render witness — before any pipeline correction

This is the **unfixed** D0 plus read-only observer checkpoint. Frozen source manifest `2b7d029cbe6ff6a65696a998e6024fd6fff41e2bb1cde5ee0add6253376b2fbd`; release binary SHA256 `6ecdfcbf37ec004537508324dbd89df0d7f9d88ca33426eb5cfa4b9e74b1bf6c`. No identity skin/prewarm, capture delay, gate change, actor/physics/clock/input write or invisible placeholder was introduced.

## Actual outcome and preserved failure

Native `render-witness-baseline-attempt02` completed with exit0 and all original four capture/40s/contact/cleanup/remount predicates passing. Nevertheless, actual image01 has two humans/bike and **no visible horse**. Image02 later shows the horse and a separate fallen cowboy. Functional PASS is not first-frame visual acceptance. The earlier D0 baseline image had the same visible symptom; its GPU state was not observed retrospectively.

The first attempted launch failed before spawning native because the output parent directory was absent. `qualification/native-launch-preflight01.json` preserves that no-native failure. The root created only the output parent, then used a separate fresh attempt02 tag; source/binary remained unchanged. No retry occurred inside the measured native case.

## Exact correlation

Contact174, knockdown175; separation requested175 and acknowledged177. Primary ChaseCamera MainEntity4294951940 rendered the normalized primary window72v0. At extraction176/main frame176/fixed tick175 and extraction177/tick176:

- All nine exact HorseFallSkin entities had prepared render meshes/materials and skin allocations.
- All current joint globals and inverse binds were finite; complete CPU world-LBS bounds were available.
- All nine primary-view records referenced pipeline82 in `Creating`, with `pipeline_object_available=false`, **after the actual render system**.
- Evaluated union center was approximately camera-local(−0.109,−0.634,−11.392), not an identity/origin-zero placement.

Pipeline82 became `Ok`/available at tick177. The later recovered image is visibly horse-rendered. ACK177 is later image delivery, not proof that image01 was rendered at tick177. Installed `SetItemPipeline` returns Skip when the pipeline object is absent, so the uncompiled primary pipeline is an independently sufficient draw blocker in this observed blank-image run. Public data does not expose private GPU skin-buffer contents or directly instrument draw success/GPU completion; those remain unknown.

[ASSESSMENT.json](ASSESSMENT.json) retains the exact nine records, camera/view linkage, request/ACK times, actual CPU bounds and image hashes. Main/render data-drop counters are0; the explicitly bounded prelude rings each discarded seven older setup observations. This is not continuous coverage of all prior rendering.

## Qualification and reproduction scope

The exact private observer overlay is in `overlay/`, its D0 anchors in `base-anchors/`, and [qualified-overlay.patch](qualified-overlay.patch) reproduces only those changes. No full D0 source, vendor, art or binary is copied. The frozen receipt contains complete source-file hashes; the D0 base remains the separately preserved immutable checkout.

Actual qualified checks: locked workspace/all-target check, strict all-target Clippy, final fmt, three observer tests,13 existing model tests, six fallen-presentation tests,11 NPC controls and release build. All requested33 tests passed. Failed first check/API source is retained: two consuming visibility getters needed closures when mapping references. No old assertion or original native predicate was changed. The observer tests establish headless unknown-state handling, bounded prelude behavior and CPU-LBS arithmetic; they are not GPU tests.

Main observations run in Last after the original capture-review function and final transforms. ExtractSchedule copies actual main frame/tick plus an independent extraction sequence. Render observations run after `RenderSystems::Render` and before Cleanup. The installed renderer polls its pipeline cache then renders inside that set; sampling before it would have been an invalid readiness premise. Counts are actual observations, not invented GPU frame/completion IDs.

Large raw JSON is lossless gzip of exact original bytes; the separately reformatted runner copy is retained too. Their parsed values match, but byte hashes may differ. `MANIFEST.json` records source paths and original/curated hashes. Four original PNGs were decoded with dimensions matching ACK metadata; only images01/02 were actually reviewed here. Root separately confirmed the missing horse in01. [VISUAL_REVIEW.json](VISUAL_REVIEW.json) records those limited technical observations.

No human art approval, RFU-MOUNT-02 closure, performance claim, all16-case refresh or retrospective identification of older unknown events is made. The later identity-skin prototype is separate and unpromoted by this directory; Cow restoration/foreign-event failures and unrun120 cases remain outside this checkpoint and open.
