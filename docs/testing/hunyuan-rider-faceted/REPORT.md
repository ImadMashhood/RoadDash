# Faceted Hunyuan rider

> Archived trial: rejected/deferred; the shipped rider is active. Model files and restricted review images remain local and are not published.

MENU-RIDER-01 / ADR220. The seed 42 rider was rebuilt with fewer, larger
faces. In the standing pose, planar dissolve merges shallow angles before
silhouette-preserving triangle reduction. Flat face normals let the resulting
geometry catch light. The base-color atlas uses solid colors for suit panels,
piping, and visor areas, reducing the illustrated shading in the earlier atlas.

- Editable Blender model (local-only artifact: `../../../art/hunyuan-rider-faceted/rider.blend`)
- Rigged, textured GLB (local-only artifact: `../../../art/hunyuan-rider-faceted/rider.glb`)
- Textured and plain-material comparison (local-only artifact: `comparison.png`)
- Export validation (local-only artifact: `validation.json`)

The 2,567-triangle export uses the same 20 authoring bones and four grip/fist
shapes. The review renders use the reloaded GLB. For the plain-material renders
the atlas is removed from the material slot, exposing where geometry itself
creates the planes. The cleanup repaints the visor aperture and gasket as smooth curves and
aligns the burgundy chest stripe across the front and rear atlas tiles. Glove
faces sample charcoal directly to avoid picking up neighboring leg colors.
The sleeve panels use shared, mirrored paint masks on both sides of the atlas. The trouser paint stops at the knee armor, and the visor ends before the helmet side seam. The buckle keeps its metallic color. In-game integration and contact tests remain open.

Run the existing Blender scripts with `-- --faceted` to regenerate this variant.
The previous Hunyuan version remains available for comparison.

The wrap pass uses one burgundy base color for the chest, sleeve and leg
stripes. The torso UVs carry that band around the flanks at matching heights.
The same shell boundary on both atlas tiles carries red beneath the chin. The knee protection samples charcoal, with the
leg stripe resuming below the guard. Paint review (local-only artifact: `paint-review.png`).

The follow-up joins the sleeve paint through the elbow and bridges the outer
leg paint across knee height. Forward knee-pad faces sample charcoal
independently. The front shell paint extends farther down at the center of the chin and
tapers at the sides to meet the rear shell. Low-angle chin detail (local-only artifact: `chin-detail.png`).


The texture cleanup replaces fold-dependent leg color sampling with a smooth
shared stripe mask and trims the rear helmet color above the charcoal collar.
Updated front, angle and back renders (local-only artifact: `paint-review.png`).
