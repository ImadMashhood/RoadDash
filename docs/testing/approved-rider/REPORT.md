# Rider reconstructed from the selected reference sheets

> Archived trial: rejected/deferred; the shipped rider is active. Model files and restricted review images remain local and are not published.

2026-11-16 · MENU-RIDER-01 · ADR220 follow-up · authoring asset, not live promotion.

The user selected a subtly stylized low-poly rider in front/T-pose and angled/back
reference sheets, stopped delegated modeling, and requested an actual 3D model.
Root authored this asset locally in Blender 4.5.9 LTS. Earlier detailed and lean
candidates are rejected history, not the delivered model.

## Deliverables

- Editable Blender source (local-only artifact: `../../../art/approved-rider/approved-rider.blend`)
- Portable skinned GLB (local-only artifact: `../../../art/approved-rider/approved-rider.glb`)
- Palette and surface properties (local-only artifact: `../../../art/approved-rider/palette.json`)
- Authoring manifest (local-only artifact: `../../../art/approved-rider/manifest.json`)
- GLB validation (local-only artifact: `validation.json`)
- Build script (local-only artifact: `../../../tools/build_approved_rider.py`) and
  round-trip validation/render script (local-only artifact: `../../../tools/validate_approved_rider.py`)

The full-face helmet has a shaped chin, faceted red shell, notched silver-blue
visor and side pivots. The charcoal suit has burgundy chest/back and limb panels,
ivory piping, fitted shoulder protection, knee guards, separate glove fingers,
a belt/buckle and shaped boots. Geometry is authored around the selected standing
silhouette, then inverse-skinned to the existing twenty authoring bind frames.
Four separate left/right grip/fist morphs are included.

The mesh has 4,744 triangles and 2,674 authoring vertices, one PBR material and
embedded base-color and roughness/metallic palettes. Flat face normals preserve the
low-poly appearance. Export vertices can be duplicated at normal/UV boundaries.
The 1.799 m standing figure reconstructs the authored target coordinates within
0.000000388 m before export. None of these counts establish runtime performance.

## Review images

Final images are rendered from a reloaded GLB, after removing the Blender source
skin. These are actual 3D renders, not image-generated pictures of a hypothetical
model. The source references are separately labelled in the comparison sheet.

- Front, angle and back (local-only artifact: `turnaround.png`)
- Reference comparison (local-only artifact: `comparison.png`)
- T-pose (local-only artifact: `t-pose.png`)
- Side (local-only artifact: `side.png`)
- Seated source pose (local-only artifact: `seated.png`)
- Fist morphs (local-only artifact: `fists.png`)

## Provenance and decisions

Only the project's original rig and two selected generated reference sheets were
used. No new external model, proprietary Synty asset, texture library or reference
code was imported. Reference images remain under `art/reference-rider/` and are
listed in the manifest. New geometry, palette textures and scripts are original
project authoring. Source/export/palettes/references are recorded in ASSETS.csv as
non-shipped authoring assets. This is provenance documentation, not legal advice
or a broad legal-clearance claim.

The existing MENU-RIDER-01 requirement covers this work; no new task ID is needed.
README and PROGRESS remain synchronized with that requirement open. All physical
bodies, muscles, joints, controls, recovery and live avatar selection are unchanged
by this authoring work. Native replacement is a separate integration step because
it also requires contact/retarget, suit variants, officer and LOD review.

## Verification and limitations

Final command outcomes are recorded below after completion. Native smoke checks
are not inferred from studio renders. User likeness acceptance, gameplay contact
and animation review, runtime LOD/performance and other hardware remain open.
The single-material palette makes broad color changes straightforward; the visor
includes deliberately stylized fixed reflection colors as well as PBR response.


## Repository checks

- `python3 -m py_compile tools/build_approved_rider.py tools/validate_approved_rider.py`: passed.
- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --locked --all-targets -- -D warnings`: passed.
- `cargo build --locked`: passed.
- `cargo test --workspace --locked`: application suite finished with **554 passed,
  3 failed, 1 ignored**. It stops before completing all workspace packages.
- Separate `cargo test -p rr_core -p rr_content --locked`: **237 passed, 1 ignored**,
  with both doc-test suites passing.
- All executed `models::tests` passed, including unchanged body/joint/180-tick
  trajectories and crash/run/remount recovery. Those validate the live asset path,
  not native integration of this isolated new candidate.
- `python3 tools/audit.py`: passed declaration/hash audit (576 dependency
  declarations, 295 runtime asset records, 30 reference observations).

Workspace failures in Rust files not modified by this character-authoring task:

1. `frontend::cinematic::tests::menu_tour_is_presentation_only_and_hides_on_race_entry`:
   expected three flyover entities, observed zero with the current menu setup.
2. `biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded`:
   high-speed anchor error exceeds 0.05 m (previously tracked Rapier gate).
3. `world_gen::metropolis::geometry::tests::standalone_static_chunks_keep_contact_ccd_and_support_trajectories`:
   static collider trajectory parity exceeds tolerances (previously tracked gate).

These failures remain open; no test expectations, physics constants or menu
behavior were changed to make the authoring delivery appear green.

Git: work is uncommitted on `codex/menu-rider-reference-model`. Existing unrelated
working-tree changes are preserved. No commit, push or merge was performed.


The pose fitting pass corrected the floating wrist by aligning the authoring
standing shoulder/wrist frames with the target hand cuff, conformed knee/instep
panels to their garment surfaces, replaced a stepped zipper with continuous
geometry, and matched weights across the crotch seam. Shoulder guards follow the
yoke/clavicle instead of rotating rigidly with the raised arm. Deep-bend cloth and
shoulder overlap still need native animation/contact review before promotion;
finite-pose checks do not establish production deformation quality.


## Final export receipt

Final full GLB round-trip completed successfully after the proportion and cuff/boot
coverage corrections. All seven renders (front, angle, back, side, T-pose, seated
and fists) were generated from that export and visually inspected. Validation
confirms 20 source-compatible authoring bones, one skinned primitive/material,
two embedded textures, four contact morphs, normalized weights and finite posed
geometry. The final export SHA-256 matches `validation.json`; all six newly
registered model/reference file hashes were checked against ASSETS.csv.

- Exported triangles: **4,744**; exported split vertices: **11,900**.
- Maximum source-bind matrix round-trip error: **0.000002573**, below **0.00001**.
- No new Rust or runtime code was edited for this model task.
- Next step is user art review and separately scoped native contact/animation
  integration. MENU-RIDER-01 remains open; no unrelated milestone is closed.
