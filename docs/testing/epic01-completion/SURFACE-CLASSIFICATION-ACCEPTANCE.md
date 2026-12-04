# SURF02 classification acceptance audit — 2026-12-03

No checklist row is closed by this report. RFU-SURF-02 has current technical
tests and fresh authored native support/capture evidence; root owns coordinated
integrated checks and final checklist review. RFU-SURF-01/03 explicitly require
player-feel review and remain open, as do their separately recorded steep-uphill
parking reverse and broader hardware/performance limits.

Original README95c8904b/fc258d3d defines SURF02 as authored sand classification,
asphalt precedence at blended edges/both branches, no texture-pixel inference,
surface/schema tests and native surface/road support captures. Its original
acceptance does not require human terrain-edge approval. That appended caveat
appears in deaa8c5f. Original01/03 explicitly include player-feel review; do not
erase those genuine human gates or transfer them into02. [Exact history/source](surface-native/registered-e504-two/literal-source-audit.json).

The current source1f80 integrated test log passes:

- `hills_sand_respects_both_authored_pavement_branches`: both routes, seven
  authored stations and three paved lateral positions stay Asphalt; authored
  offroad western/desert positions are Sand.
- `metropolis_soil_is_not_invented_sand_and_offset_pavement_stays_road`: both
  routes across12km at25m intervals retain actual street-offset asphalt and
  non-sand offroad ground.
- Legacy surface-name/schema round-trip and shared surface rules.

These are actual classification tests; rendered pixels are never simulation
authority. Track classification, the native surface observer and pure surface
rules are byte-identical between current main and the frozen source below.
Root's pending integrated checks still apply to the newly changed working tree.

The exact two original authored native surface cases ran once on frozen
source1f80ac00, 1188-file source247f6f32… and binarye5041030…. Both passed the
complete original two-row validator: normal exit0, both wheels grounded and
speed>2m/s at240ticks, Hills asphalt/sand and Metropolis asphalt/non-sand.
Additional checks found no runtime ERROR/panic/shader failure, nonfinite data
or missing captures. All source/binary/wrapper/original-validator fences match.

| Native map | Road | Authored offroad | Wheel support |
|---|---|---|---|
| Hills | Asphalt25.8225m/s | Sand14.2592m/s | Both wheels on both samples |
| Metropolis | Asphalt26.1045m/s | Grass25.5199m/s | Both wheels on both samples |

Native slopes differ; these numbers are functional observations, not a
matched-grade handling comparison or performance measurement. The native
observer samples route0 near Hills11000m and Metropolis1200m. Both-branch
asphalt precedence is tested separately above; no every-branch rendered survey
or human edge approval is claimed.

The two-map sequence took48.10s of functional wall time within its predeclared
170s whole-sequence bound, with no retry. Both owned process groups were
verified empty before immediate release of the exclusive native window.

[Full matrix and original commands](surface-native/registered-e504-two/matrix.json),
[actual four-PNG review](surface-native/registered-e504-two/image-review.json)
and [byte-identical retained files](surface-native/registered-e504-two/retained-files.json)
preserve the unchanged raw native reports/logs/captures. All four PNGs were
actually opened with `view_image`: Hills asphalt and adjacent sand remain
visually distinct; Metropolis shows marked asphalt and green grass beside the
farm fence, with no invented sand. No source, asset, force, rig, classification
threshold or original validator was changed for these runs.
