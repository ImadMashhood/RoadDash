# Agent review of the frozen 7ef-r3 encounter run

The run attempted all 25 stages and wrote32 PNGs; its overall observer result is false. This review does not convert it to a pass, human approval, or performance evidence. Exact image SHA256s, capture ticks, source/camera positions and relevant failed-stage states are in [agent-image-observations.json](agent-image-observations.json). The original 190MB report remains outside tracked evidence; summary/execution records identify it.

## Images actually inspected

All eight named images below were opened and visually inspected, not inferred from screenshot acknowledgements.

| Files in the original captures directory | Actual visual observation |
|---|---|
|20-mount-8-route0-9550-00.png and 20-mount-8-route0-9550-01.png | Brown horse with a mounted cowboy in dunes. The background and shadows change between views; actor position records change 8.572m over 479 ticks. |
|21-mount-9-route0-10600-00.png and 21-mount-9-route0-10600-01.png | Distinct pale horse and blue-shirt cowboy on a dune slope. Actor position records change 5.745m over 479 ticks. |
|22-mount-10-route0-11600-00.png and 22-mount-10-route0-11600-01.png | Another mounted brown horse beside the visible later-course road. Actor position records change 6.856m over 479 ticks. |
|23-river-deck-overview-00.png | Broad blue water visibly intersects the sloped canyon banks and lies below the rendered suspension-bridge deck. Bridge, towers, cables and water are plainly rendered. |
|24-river-under-bridge-00.png | Also an elevated bank/bridge overview. Water below deck and bank intersection remain visible, but this is not an under-deck view despite its filename. |

All six desert captures record active NPC roots and ready-through-ack geometry; their paired positions establish real later-course movement independently of the tracking camera. These are three distinct production Mounted indices 8/9/10, not one reset actor. The facts satisfy the narrow native visibility/movement portion of RFU-MOUNT-03. They do not establish all four animated hoof endpoints, a full elliptical patrol, contact response, full-course art/feel approval, static-clearance proofs or matched cost. Hoof/ground-shadow gaps in still images prevent a claim of continuous hoof contact. The first mount 8 and mount 10 images also contain large flat gray foreground regions; this review does not identify their cause or call the surrounding scenery complete.

Both river images satisfy the narrow native observation of broad bank-intersecting water below the deck in RFU-RIVER-02. Source RiverCensus records 7680 water triangles, maximum width 208m, lift 35.0444m and minimum deck clearance 34.6844m; these are recorded source/scene facts, not measurements derived from pixels. The deck-center/rootY is 129.6384m, while actual final cameraY values are 187.5928m and 177.8636m: the supposed under-bridge view remained above the deck. Its canyon-ground+25m camera clamp can explain why the planned lower eye was raised, but the missing under-deck observation remains open. Absence of a hidden support collider and unchanged falls still require physical evidence; views alone cannot prove them.

## Failed stages and observer overhead

The raw one-Hz production census distinguishes inactivity from mere loading:

- City walker 160 starts active, then becomes inactive with collider/body disabled during its stage.
- City walker 304 and Mounted 5 remain inactive with collider/body disabled throughout their sampled stages.
- Mounted 7 starts inactive and later recovers active; its stage still fails completion.

Readiness correctly rejects the hidden/culled target geometry in these cases. Do not force recovery, teleport actors, ignore missing meshes, or weaken the 8 ready-frame/ack chain to obtain captures. Mounted 6 independently records 1500 consecutive active fixed samples and lateral extrema ±14m; the other two street-crossing cycles remain unverified by this run.

The old observer duplicated full-scene JSON while checking readiness every render and embedded detailed scene data in capture requests and the final report.660 wall seconds for 144 simulation seconds includes this instrumentation and cannot be treated as game performance. The observational-only v2 source now shares typed readiness predicates/counts between fast and detailed passes, writes detailed mesh facts only on actual capture requests to separate raw files, and keeps raw census/fixed arrays outside its bounded main report. It preserves all original readiness/visibility/ack/watchdog predicates and actual actors/clocks. Same-frame count equality guards fail on any fast/detailed mismatch. Two focused tests cover missing/hidden descendant gates and the explicitly labelled noncryptographic digest. Compilation and a new native run are still pending under the parent's ownership.

V2 raw references contain filename, byte count and FNV1a64-noncryptographic digest. The archival runner must add SHA256s to its file manifest; this digest is not labelled cryptographic provenance. No new dependency or per-capture hashing subprocess was introduced. A faster observer may reduce watchdog interference, but it cannot guarantee that naturally inactive actors become eligible.
