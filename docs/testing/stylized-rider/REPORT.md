# Lean stylized rider — early style preview

> Archived trial: rejected/deferred; the shipped rider is active. Model files and restricted review images remain local and are not published.

The user rejected the intricate 57,792-triangle rider and requested a character in the Synty Store / POLYGON direction, then clarified that the first fresh blockout was too thick. This preview prioritizes a **lean athletic racer**, simple angular forms and broad flat colors. It is an early style review, not finished production art or a live game replacement.

Actual lean mesh preview (local-only artifact: `lean-style-preview.png`)

## Reference study and original authorship

Inspected the official [POLYGON City Characters product gallery](https://syntystore.com/products/polygon-city-characters-pack) and [POLYGON collection](https://syntystore.com/collections/polygon). My visual observations were broad planar clothing, restrained small detail, readable hands/feet, and simple flat color regions. Those observations informed an original mesh; no Synty geometry, textures, animation, package or trademark graphics were copied. The reference image was inspected temporarily outside the repository, not shipped.

The user’s later lean-proportion request supersedes the initial chunky interpretation. Compared with that blockout, the model has a 17% narrower torso, 26% slimmer sleeves, 28% narrower legs, shorter/narrower gloves, narrower boots and a smaller helmet. Existing physical proportions and parameters are unchanged; these are authoring-mesh changes only.

## Artifacts

- `art/stylized-rider/stylized-rider-preview.blend`: editable mesh, original compatible presentation rig and review studio.
- `art/stylized-rider/stylized-rider-preview.glb`: neutral skinned preview.
- `art/stylized-rider/palette.png`: original flat color palette; no grain, normal map or copied texture.
- `tools/build_stylized_rider.py`: complete original geometry builder.
- `manifest.json` in the asset folder records the early mesh census and unchanged source-bind assertion.

The mesh is 1,352 triangles / 720 authoring vertices, with one material. All visible geometry is newly authored. The earlier rider’s tubes, armor details, stitching and texture grain are not reused. The original twenty authoring bones are retained exactly during construction.

## Scope and limits

This is a direction preview requested before further polish. The original broken glove morphs were not imported; the new gloves are simple rigid skinned forms. The earlier knee/hip trim geometry was removed entirely. This prevents importing those particular defects but does not establish production grasp or seated deformation quality. Grip articulation, fitted shoulder/pelvis construction, bent-pose review and native integration remain open.

Live rider assets, both physical rigs, velocity muscles, collision, recovery, saves, controls and gameplay code remain unchanged. No native tests, full-race performance or user art approval are claimed. `MENU-RIDER-01` remains open. The rejected detailed-model artifacts are retained as development history.

Rebuild with Blender 4.5.9 LTS:

```sh
blender -b -t 8 --python tools/build_stylized_rider.py
```
