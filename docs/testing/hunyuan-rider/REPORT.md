# Hunyuan rider skin and color pass

> Archived trial: rejected/deferred; the shipped rider is active. Model files and restricted review images remain local and are not published.

MENU-RIDER-01 / ADR220 follow-up. The local Hunyuan seed 42 mesh supplied the silhouette. This pass scaled it to the existing rider, reduced the triangle count, projected front and rear suit art into one packed base-color atlas, and fitted the skin to the original 20 authoring bones. The prior hand-built trial serves as a skin-weight and hand-shape donor. The exported rider geometry comes from seed 42.

- Editable Blender source (local-only artifact: `../../../art/hunyuan-rider/rider.blend`)
- Skinned GLB with embedded color atlas (local-only artifact: `../../../art/hunyuan-rider/rider.glb`)
- Export validation (local-only artifact: `validation.json`)
- [Local inference provenance and vendor terms](../../../output/hunyuan-rider/README.md)
- Front, angled, back and seated views (local-only artifact: `turnaround.png`)

The fit interpolates donor weights from nearby posed triangles, caps each vertex at four normalized influences, and inverts the standing pose to export on the stock bind frames. The cleanup separates thin generated connections between gloves and thighs, removes leftover islands, and caps small boundary loops. Four hand shapes are transferred for grip and fist previews. The atlas uses front and rear projection, with the cropped reference colors extended across uncovered edges.

The reloaded GLB is checked in standing, T-pose, seated and fist poses. The model still has softened finger separation, some side projection seams, and underarm distortion when the arms lift. In-game hand contact, suit customization, runtime asset baking, and field performance remain open. The generated asset is a local authoring deliverable. No model weights or vendor code are included in the game.

Rebuild from the repository root with the seed 42 output and crops present:

```sh
blender -b -t 1 --python-exit-code 1 --python tools/finish_hunyuan_rider.py
blender -b -t 8 --python-exit-code 1 --python tools/validate_approved_rider.py -- --hunyuan
```

The validated export has 8,914 triangles, one material, one embedded texture,
20 bind frames and no invalid skin weight totals. The bind matrix round trip
stayed below 0.000003 maximum error. Formatting, Clippy, the locked build,
Python compilation and the asset audit passed. The workspace app suite
reported 554 passed, three known failures and one ignored. The failures were
the menu flyover entity count, high-speed ragdoll anchor error and Metropolis
static collider trajectory parity. The separate core and content suites
reported 237 passed and one ignored. All model tests in the app suite passed.
Changes are uncommitted on `codex/menu-rider-reference-model`.


Original rider paint cleanup. Local chroma correction removes borrowed red from the gloves. A light edge filter reduces streaks around the existing trouser piping and atlas extensions. The original and updated GLBs have identical mesh, UV, skin, bind, and morph buffers. Updated paint review (local-only artifact: `original-paint-review.png`).


The stripe repair aligns the ivory torso trim at the front and rear seam, connects the knee piping and burgundy outer panels, and shifts the front knee pad UVs onto charcoal. The visor retains its original reflections. The helmet edge and lower rim receive local paint cleanup. The mesh and rig stay on the original rider.


The burgundy pass replaces the ivory piping on the sleeves and legs and uses matching chest-band height and colors on the front and rear projections. The helmet has a deeper red shell, a blue-gray visor and dark trim, painted onto the original shell geometry. Review renders (local-only artifact: `original-paint-review.png`).


The marked-detail pass paints charcoal knee straps over the burgundy panels,
uses clean tapered sleeve panels with an elbow break, and restores the dark
helmet underside using the original reference projection as a guide. The rim
and collar separation are texture details on the existing mesh.


The follow-up replaces the two stripe-crossing bands with a continuous black
paint zone covering the wrinkled knee section. The burgundy panels resume
below the knee. The black retains subtle fold shading.


The knee boundary now curves with the three-dimensional leg profile. The black
section widens over the front guard and narrows at the rear strap, with matching
front and rear UV offsets at the join.


The blue visor and dark gasket now trace the sculpted brow and chin edges
measured from a straight-on clay render. An angled view checks the alignment
around the shell. Matched clay and painted close-ups (local-only artifact: `visor-alignment.png`).


The glove pass replaces the fused finger geometry with separate low-poly
palms, thumbs and fingers fitted at the existing cuffs. The original 20 bind
frames and four named grip/fist targets carry the replacement hand shapes.
Open hand (local-only artifact: `hand-open.png`) · Grip (local-only artifact: `hand-grip.png`) · Fist (local-only artifact: `hand-fist.png`).

The glove revision exports 8,936 triangles. The upper cuff blends between the
hand and forearm joints. The close-up renders check separate digits and cuff
overlap in the standing pose. Handlebar contact remains an in-game review item.

The user selected the solid generated gloves for the in-game review and
discarded the separate finger pass. The local runtime preview bakes the
standing and seated meshes to the existing rider format. Launch from the
repository after `cargo build --locked`:

```sh
ROADDASH_RIDER_PREVIEW="$PWD/art/hunyuan-rider" ./target/debug/road-dash --hills
```

The preview shows the same suit colors on non-police character skins.
Customization and production asset promotion remain open.

## Native Hills preview

The locked debug build ran the Hills smoke fixture with the local bundle enabled.
It rendered the rider on the bike (local-only artifact: `native-hills-riding.png`),
on foot (local-only artifact: `native-hills-on-foot.png`), and
after remounting (local-only artifact: `native-hills-remounted.png`). Both remounts reported zero
pickup error. The fixture reached results with zero exceptional rescues.
The seated shoulders and arms still show some compression during animation.
The debug fixture's FPS overlay does not establish release performance.

Formatting, Clippy, the locked debug build, the asset audit and the native
Hills smoke fixture passed. All 13 model tests passed. The workspace app
suite reported 554 passed, three previously recorded failures and one ignored.
The failures cover the menu flyover, high-speed ragdoll anchor and Metropolis
static collider parity. Separate core/content suites recorded 237 passing
tests and one ignored. Work is uncommitted on `codex/menu-rider-reference-model`.

## Rounded visor and fitted helmet contact

The visor notch now has a round center, and the side paint ends on the
forward shell at the temples. Clay and painted views (local-only artifact: `visor-alignment.png`).
The local preview builds a convex helmet collider from the standing mesh's
head-weighted vertices. Bounds measured roughly 32 × 30 × 34 cm. Only the
anatomical crash head collider uses the hull during the local preview.

The native Hills smoke run with this hull passed both remounts and reached
results, with zero exceptional rescues. Updated native frame (local-only artifact: `native-hills-riding.png`).
The merged [PR #67](https://github.com/ImadMashhood/RoadDash/pull/67) contains the
preview loader, exporter and checklist updates. The generated art stays local
under the vendor's territorial terms.


The continuous helmet unwrap replaces the split projection at the temples and
chin. Its visor and rim use antialiased curves in azimuth and height. The suit
atlas and physical fit retain their existing mesh and skin. The rounded visor
is included in the rebaked local game bundle. Helmet review (local-only artifact: `visor-alignment.png`).


The underarm pass opens a tapered recess between each sleeve and flank and
keeps the upper shoulder attached. Revised weighting separates arm movement
from the sides of the chest. The recess has charcoal lining and the red sleeve
panel ends below the armpit. T-pose (local-only artifact: `t-pose.png`) · Riding pose (local-only artifact: `seated.png`).

The follow-up reshapes the dropped shoulder bulk directly in the bind mesh.
It tapers the lower shoulder into the upper arm while preserving the
underarm opening. The standing, raised-arm and seated renders use the
reimported export. The local preview was rebaked after those checks.


The arm-profile follow-up corrects the full upper-sleeve cross-section in
bind space rather than lifting only the underside. The cross-section tapers
from the shoulder cap to the elbow, and the local mesh relaxation preserves
arm length and the chest border.


The supplied T-pose reference sets the next proportion pass. The full sleeve
profile is now slimmer through the upper arm and forearm, with a compact pad
above the shoulder and a tapered connection to the original cuff.


The sleeve volume correction adds material toward the outside of the upper
arms and forearms and rounds out their depth. The change tapers away at the
shoulder and wrist to preserve the sleeve opening and glove fit.


The user selected the earlier rider pictured before the shoulder edits. The
underarm cuts, shoulder reshaping and sleeve volume experiments were reverted.
Restored T-pose and standing pose (local-only artifact: `restored-poses.png`).


Restored the actual saved original GLB (SHA-256 beginning `9dc5ec94c37d`)
from before the paint and shoulder revisions. The current Blender file imports
that saved mesh and texture. The local preview is baked from the restored file.
The later version is archived under `output/hunyuan-rider/pre-restore/`.

## Restored PR #67 review model

The local rider was rebuilt from the authoring settings used for the push.
The GLB matches the original validation SHA-256 beginning `8d3d6f76453b`
byte for byte. The standing and seated game bundle was rebaked from that
source. Later shoulder and helmet experiments are archived locally.

## Shoulder pivot review

The authoring candidate moves the two upper-arm heads to X ±0.17 m and
Z 1.47 m, at the original depth. Elbow positions, mesh, paint and skin weights
are preserved. T-pose pivot overlay (local-only artifact: `shoulder-pivot/t-pose-pivots.png`). The
local game bundle still uses the PR #67 rider pending posed contact review.

The arm alignment candidate keeps the marked shoulder pivots and centers the
elbow and wrist joints in cross-sections of the existing sleeve mesh. The
T-pose shoulder fold is part of the mesh and remains visible. Arm chain overlay (local-only artifact: `arm-alignment/arm-chain.png`).

The armhole mesh pass splits the long triangles spanning the underarms and
reshapes the closed surface to follow the fitted arm chain. The portable GLB
reloads with 11,134 triangles, 20 bones and normalized skin weights.
T-pose comparison (local-only artifact: `underarm-fit/underarm-comparison.png`) ·
Riding pose (local-only artifact: `underarm-fit/seated.png`). The local game bundle still uses the
PR #67 version.

The underside-only revision restarts from the arm-alignment mesh. It
subdivides and reshapes the lower web below the upper sleeve, with an exact
coordinate check on the protected upper vertices.

The user selected the original PR #67 arms-down silhouette. The active
local preview uses that model. The arm-chain and underarm revisions remain
comparison assets. Arms-down comparison (local-only artifact: `underarm-fit/arms-down-comparison.png`).

The arms-down fit candidate pairs the underside-only rest mesh with an
`Arms_Down_Corrective` morph fitted to the original standing silhouette.
The Blender file opens in standing pose with the morph applied. The GLB
exports the morph at zero for T-pose. The game bundle still uses PR #67,
and runtime blending of the corrective remains untested.
Standing comparison (local-only artifact: `standing-fit/standing-comparison.png`).

The shoulder transition pass lifts and smooths the surface between each
shoulder pad and upper sleeve in T-pose. The existing arms-down corrective
preserves the standing target. Updated pose comparison (local-only artifact: `standing-fit/standing-comparison.png`).

The inner sleeve now follows the upper-arm bone, with the clavicle blend
confined to the collar-side transition. Sampled inner-sleeve upper-arm
influence rose from 8–13% to 86–89%. The authoring review checks the GLB at
rest, with arms halfway raised, and in the original arms-down pose.
Pose comparison (local-only artifact: `standing-fit/shoulder-weight-poses.png`).

The T-pose shoulder profile now samples the upper mesh contour across the
arm, adds local edge cuts, and lifts the pad rim into the upper sleeve. The
original arms-down corrective is recalculated on the refined topology.
Before and after T-pose (local-only artifact: `standing-fit/shoulder-reprofile-comparison.png`).

The shoulder-pad pass rounds the upper rim in T-pose and tapers the edit
before the underarm. The original arms-down corrective remains the target.
Pad comparison (local-only artifact: `standing-fit/shoulder-pad-comparison.png`).

## T-pose-first generation

Two new local Hunyuan3D-2mv Turbo meshes were conditioned on the existing
front T-pose reference. Both Blender reloads show clear underarms. Seed
12345 has 127,564 triangles and one watertight connected component. Seed
42 has 128,472 triangles and five components. The outputs are raw
geometry, and the local game preview still uses the PR #67 rider.
Front comparison (local-only artifact: `../../../output/hunyuan-rider/tpose-first/front-comparison.png`) ·
Additional angles (local-only artifact: `../../../output/hunyuan-rider/tpose-first/angle-comparison.png`).

A local Pixal3D run reused the front T-pose reference for a matched
geometry comparison. The raw mesh reloaded in Blender and resolves the
visor, shoulder pads, and boots more distinctly. Rigging and retopology
remain open. [Comparison and settings](../../../output/pixal3d-rider/README.md).
