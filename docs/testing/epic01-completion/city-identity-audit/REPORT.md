# Hills city identity audit: partial source result

No Cargo, engine compilation, native execution, density change, or runtime edit was performed. This curated packet retains hashes, exact manifest facts/ID lists, comparisons, and the reproducible script; large pinned source snapshots remain only in `/tmp/epic01-city-identity-audit`. `pins.json` identifies those exact source files/manifests; `audit.py` records the translated calculation; `comparison.json` and per-version calculated JSON retain all rows and geometric margins.

## Exact facts from git and JSON

The historical source is c8d9d688f857689cca7fc4477cd79c47a4087d44, immediately before density change 4c2aa44135cb0d4b1b46488e1727327aee83872b. Current uses actual worktree file bytes pinned in pins.json. The exact ordered 480 manifest pedestrian IDs are unchanged: no IDs added or removed, no positions, headings, stations, routes or extents changed. All top-level manifest records except pedestrians are JSON-equal, including traffic_paths. `exact-manifest-id-lists.json` retains all raw IDs.

Five pedestrian crossing_end fields changed: 304/305/349/365 gained endpoints; 366 lost its endpoint. Of these, only 304 is inside the translated imported-corridor candidate list. Its original position/station are unchanged; the newly supported crossing changes current priority selection. Outside-corridor endpoint changes do not account for the Hills ID changes in this calculation.

The selector itself changed from retaining candidate index 0,2,4,... to ceil(candidate_count/4) with supported crossings first and evenly distributed ordinary actors. Historical selection precedes endpoint translation/filtering; current selection follows it. Production code and complete manifests for all three snapshots are retained in the /tmp source packet; hashes and exact pedestrian facts/IDs are curated here. The density-change and current selector/manifest files are byte-identical.

## Translated calculation; not factory proof

Two separately rounded arithmetic modes(float64 scalar and per-operation rounded scalar f32) agree on all candidate and retained IDs. They produce 54 corridor candidates in both versions, historical alternating 27 and current 14. This contradicts the historical prose claim 28 in `docs/testing/course-presentation-polish/REPORT.md:19`; no exact factory-ID receipt supporting 28 was found in the reviewed source/test/report evidence. The historical factory test checks only population >=8, not 28. Do not silently adopt 27 as a verified native/factory count.

All following suffixes mean `metro-walker-NNN`; each list preserves authored order.

Calculated corridor candidates(54): 015, 016, 017, 033, 034, 035, 051, 052, 053, 069, 070, 071, 087, 088, 089, 105, 106, 107, 123, 124, 125, 141, 142, 143, 159, 160, 161, 177, 178, 179, 195, 196, 197, 213, 214, 215, 231, 232, 249, 250, 267, 268, 285, 286, 303, 304, 321, 322, 339, 340, 357, 358, 374, 375.

Calculated historical retained(27): 015, 017, 034, 051, 053, 070, 087, 089, 106, 123, 125, 142, 159, 161, 178, 195, 197, 214, 231, 249, 267, 285, 303, 321, 339, 357, 374.

Calculated current retained(14): 016, 017, 051, 071, 105, 125, 160, 179, 214, 250, 286, 304, 340, 375.

Calculated historical retained[::2](14): 015, 034, 053, 087, 106, 125, 159, 178, 197, 231, 267, 303, 339, 374.

Intersection of historical and current retained(4): 017, 051, 125, 214.

Current IDs absent from historical retained(10): 016, 071, 105, 160, 179, 250, 286, 304, 340, 375.

Therefore the calculated current selection is not even a subset of the calculated historical selection and is not its literal alternating half. Only 125 is shared with literal old_retained[::2]; the other 13 differ. Retaining fourteen IDs does not satisfy this identity clause.

## Separate manifest and policy effects

Calculated supported candidate crossings are 016/017 historically, 016/017/304 currently. Historical alternating retention contains 017 only. Current retention contains 016/017/304. Literal old_retained[::2] would omit 017, so preserving all current crossing IDs cannot be reconciled with that exact literal historical parity without a requirement decision.

| Input manifest | Historical alternating selector | Current crossing-priority quarter selector |
|---|---|---|
| Prior | 27 retained, list above |016, 017, 051, 070, 089, 124, 143, 177, 197, 231, 267, 304, 340, 375 |
| Current | same 27 IDs as prior | 14 retained, current list above |

Applying the current policy to the old exact input versus current exact input removes 070, 089, 124, 143, 177, 197, 231, 267 and adds 071, 105, 125, 160, 179, 214, 250, 286. That is the manifest-driven priority effect of 304 becoming a crossing. The historical alternate policy's IDs do not change under the manifest edit because positions/order/candidate inclusion do not change. The remaining difference from historical retained output is policy-driven. This matrix remains a translated calculation; the integer selection operations are exact Python integer arithmetic over those calculated candidate lists.

## Bounds and required next step

The f32 translation's nearest candidate/rejection bounding margin in the station-filtered source set is 3.827m (ID233 outside max-z); nearest included candidate bounding margin is 3.986m (ID215). The smallest absolute 125m distance-threshold margin in that set is 52.345m. Agreement of two arithmetic models and these margins makes a simple numerical-boundary explanation unlikely, but does not authorize claiming Rust factory output: glam/SIMD interpolation/rounding and the real Track pipeline were not executed.

Next: a parent-controlled diagnostic in the existing current Rust test build should emit ordered IDs and manual field records from actual content().pedestrians plus its exact pre-density candidate list. Do not compile a historical engine. The pinned source comparison shows the historical/current pedestrian positions, traffic paths, origin/shift/near/street-sampling methods are unchanged; the Track changes are projection-cache initialization and unrelated tests. Validate that source equivalence explicitly, then apply the exact historical integer alternating selector to the genuine current Rust candidate list to establish historical retained identities without a historical engine build. If equivalence cannot be established, keep the historical factory identity unresolved instead of substituting this translated calculation. rr_content::Pedestrian is Deserialize-only, so construct explicit JSON records rather than relying on Serialize. Keep both 27-vs-reported-28 and the identity mismatch open until these receipts exist. Native observer city names must then match the current factory list and visibly loaded actors; screenshots cannot retroactively prove the historical list.

Do not modify density/content or close RFU-HILLS-05 based on this partial audit. A decision about literal half retention versus preserved/new crossing identities requires the concrete exact receipts.

Exact source-method and manifest equivalence checks are recorded in [candidate-pipeline-equivalence.json](candidate-pipeline-equivalence.json). The prepared Rust inspection hook remains isolated under `/tmp/epic01-city-identity-rust-hook`; it has not been applied or executed.
