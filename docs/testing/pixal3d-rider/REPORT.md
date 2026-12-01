# Pixal3D rider preview

> Archived trial: rejected/deferred; the shipped rider is active. Model files and restricted review images remain local and are not published.

The local rider preview uses the T-pose-first Pixal3D mesh selected by the user.
The raw scan is reduced, voxel-remeshed to remove stray internal surfaces, and
decimated to 11,998 triangles. The artist rig supplies normalized skin weights
and four hand morphs. The front paint projects from the T-pose reference, with
the existing rider's atlas used for the side and rear. The standing pose
offsets the upper arms laterally to fit the new sleeve volume.

- Pose review (local-only artifact: `pose-review.png`)
- Export verification (local-only artifact: `validation.json`)
- [Raw generation and evidence](../../../output/pixal3d-rider/README.md)
- [Native launch instructions](../../RIDER_PREVIEW.md)

The preview is opt-in and uses the game's existing mesh format, pose binding,
and preview collider setup. Blender validates the exported standing,
T-pose, and seated meshes. Some side texture seams remain rough in the pose renders. This asset has no production promotion or full
field performance acceptance.

To rebuild from the existing raw GLB and local rig donor, run
`tools/reduce_pixal_rider.py` in the generation environment with
`fast-simplification==0.2.0`. Run `tools/fit_pixal_rider.py` in Blender 4.5,
then run `tools/export_hunyuan_preview.py` and `tools/validate_approved_rider.py`
with the Blender script arguments `-- --pixal`.

Built with DINOv3. See the Pixal3D license (local-only artifact: `PIXAL3D-LICENSE.txt`) and
Hunyuan donor terms (local-only artifact: `../hunyuan-rider/HUNYUAN-LICENSE.txt`).

The final native Hills smoke fixture reached results with zero exceptional
rescues. Both remounts reported zero pickup error. On the bike (local-only artifact: `native-hills-riding.png`)
· On foot (local-only artifact: `native-hills-on-foot.png`) · Smoke metrics (local-only artifact: `native-smoke-metrics.json`).

## Sketch alignment

The arm pivots follow the sketch landmarks and measured mesh depth. The
right-hand geometry is rebuilt from the cleaner opposite glove. The seated
retarget preserves the source wrist targets and keeps the fitted arm lengths.
Sketch and arm-joint comparison (local-only artifact: `sketch-rig-comparison.png`).

The refitted native preview reached results and completed both remounts
with zero pickup error and zero exceptional rescues. The model differential
tests passed. Full-field art and performance acceptance remain open.

## Arm orientation

The upper-arm pivots and raised pad ridges are lowered by roughly 2 cm.
Standing arms use an explicit swing from the Pixal3D bind frame. The seated
limbs carry that frame into the reach solve, and glove rotation uses the forward grip direction and an explicit palm-up frame.
The current grip morph still leaves the fingers partly open.

The final orientation bundle passed the Hills recovery smoke with zero
exceptional rescues and zero measured pickup error on both remounts.
All 13 model differential tests passed. The local bundle and pose renders
contain the updated arm and palm rotations.

## Direct forward arms

The latest user direction replaces the seated reach solve with a 90-degree
forward rotation at each T-pose shoulder. Clavicle, elbow and wrist local
poses are neutral. No seated shoulder correction or grip morph is applied.
The local bundle is rebaked. Earlier reach-target and native smoke receipts
belong to the previous posing setup. Native contact review remains open.

## Rider trial ended

The user rejected the generated rider and selected the original shipped game
model. The generated preview loader is disabled in source, and the launcher
clears its environment override for existing release binaries. Generated art
is retained as local history.

A source rebuild currently stops on missing AI symbols in game.rs and
vehicle.rs (HARD_RIVAL_TOP_MPS, bike_ceiling, choose_hard). Formatting and
roadmap consistency checks pass.

The existing release executable ran with the generated override cleared and
passed the Hills smoke fixture, including both remounts and race results.
