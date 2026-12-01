# Detailed menu rider — rejected authoring candidate

> Archived rejected candidate; the original shipped rider is selected. Review images and model files remain local.

**Superseded:** the user rejected this appearance. See the [fresh lean stylized preview](../stylized-rider/REPORT.md).

The user requested an actual detailed 3D character based on the polished menu driver. This pass develops the original project rider into an editable, skinned character candidate. The live game model and all simulation assets remain unchanged.

## Deliverables

- `art/detailed-rider/menu-rider-detailed.blend`: editable mesh, original rig, materials, contact morphs and repeatable studio scene.
- `art/detailed-rider/menu-rider-detailed.glb`: portable skinned character with embedded PBR maps and grip/fist morphs.
- `art/detailed-rider/textures/`: original source atlases and derived portable leather micrograin maps.
- `tools/build_detailed_menu_rider.py` and `tools/texture_detailed_menu_rider.py`: reproducible authoring sources.
- Front, back, side, hero, helmet/jacket, boot detail and seated deformation renders in this directory.

## Reference decisions

Inspected `docs/ui/generated/screens/{main,riders,splash,loading,won,lost,wrecked,busted}.png`. The main and riders screens supply the clearest full-body references. Their shared identity is a red full-face helmet, silver visor, fitted charcoal leather with an oxblood chest and outer limb panels, ivory piping, armored shoulders and knees, a dark belt with metal buckle, gauntlet gloves and substantial black boots. The model retains those features. The illustrated background reflections are lighting, not decals pasted onto the visor.

The existing independently authored `art/source/rider.glb` is the geometric/rig foundation. It already carries this visual vocabulary. The user rejected the first rounded/smoothed result and clarified that the detailed character must retain the low-poly feel. The final authoring pass preserves the original angular silhouette and flat facet normals, and authors dimensional seams, topstitching, zipper teeth/slider/pull, vent closures, armor channels and fasteners, glove knuckle caps/finger protection, boot closures, ankle bellows, sole tread and restrained rear quilting. Back details are an original continuation where the references provide little evidence. This is not a photogrammetric reconstruction or an exact likeness claim.

No outside model, proprietary media, downloaded texture or third-party mesh generator is used. The local Blender 4.5.9 executable is an authoring tool only. The existing source provenance is documented in `art/README.md`; generated geometry and texture derivatives follow the repository's MIT terms. This does not close broader release-rights review.

## Rebuild

```sh
python3 tools/texture_detailed_menu_rider.py
blender -b -t 8 --python tools/build_detailed_menu_rider.py
```

The texture step needs Pillow and NumPy. The model step needs Blender 4.5 LTS and uses the existing `tools/authoring_hands.py` contact-profile adapter. Runtime units/axis conversion remain the original contract: Blender metres, +Z up / -Y forward; the game adapter uses 1.2 scale and +0.03 m vertical offset. No transform or physical shape is generated for the game.

## Rejected draft and correction

The initial smooth/subdivided draft inflated the armor into rounded pads and lost the low-poly reference character. The user explicitly rejected that direction. `draft-front-rejected.png` retains the failed appearance as history. The final build uses the original faceted source topology, matte leather and crisp beveled hardware. Fitted weighted shoulder yokes replace the separate-looking shoulder armor islands. Added trim inherits interpolated weights from the closest source triangle instead of blending nearby vertices across unrelated pieces. Detail is concentrated in construction and panel edges rather than smooth high-poly realism.

## Integration and limits

The GLB is a renderer-ready candidate, not a promoted live-game replacement. The original twenty authoring bones and bind matrices are retained. Existing eleven-body baseline and biomechanical velocity-muscle paths, recovery, saves, controls, roster palettes, motorcycle and native model bundle are untouched. Production promotion must preserve the existing sixteen render drivers and distal hand morph behavior, officer variants, color zones, animation contacts and full-field LOD/budget policy.

User art acceptance, native runtime integration, production deformation review, LOD/performance and other hardware remain open. The shoulder/sleeve junction, cloth folds and hand silhouettes still show their stylized source construction and should not be represented as a close production-quality reconstruction of the illustrated person. The render gallery demonstrates the model; it is not evidence of gameplay or GPU frame-time acceptance. `MENU-RIDER-01`, `ART-02`, `ART-04`, `ART-05` and `MAT-02` are not closed by these authoring views.

## Verification

The actual exported GLB was re-imported into Blender 4.5.9 LTS. `validation.json` records 57,792 triangles, 124,456 exported split vertices, twenty materials, twenty bones, four embedded texture maps and four grip/fist morphs. All primitives are skinned, positions are finite and every vertex weight total passes. The maximum source-to-reloaded bind-matrix element difference is 0.000002573, below the 0.00001 float serialization tolerance. Bone matrices are checked exactly before export. The first overly tight 0.000002 round-trip threshold exposed normal float serialization error; no anatomy or physical parameters were changed to accommodate it.

`runtime-glb-reload.png` renders the actual re-imported GLB in the same studio. Front/back/side, helmet, boots, seated and menu-comparison views are separate actual render artifacts. The seated pose uses the existing source pose and an 80% grip morph. This view exposes an unresolved defect: strong grip folds collapse the inherited glove silhouette, and some knee/hip trim still lifts under deep bends. The structural skin/morph tests do not establish acceptable deformation. These are explicit blockers to native promotion; the neutral GLB remains usable for model review, not approved production animation.

Python compilation and README/progress synchronization checks pass. The asset registry includes source, GLB and texture hashes; `python3 tools/audit.py` passes (576 dependency declarations, 295 asset records, 30 reference observations; `audit.json`). No Rust/native tests are claimed for this isolated asset pass; no Rust or live runtime asset changed. The existing rider source, model bundle, bind JSON, model code and biomechanics code have no diff from the starting checkout.

The 57,792-triangle hero mesh is above the blueprint's original 25–45k rider proposal. Its twenty material primitives and split vertices need production batching/LOD work and measurement before deployment across the field. This pass makes no performance or production-readiness claim.

Authoring environment: Blender 4.5.9 LTS, NumPy 2.5.5 and Pillow 12.3.0; Python additions were isolated in a temporary authoring environment. No repository runtime dependency changed.
