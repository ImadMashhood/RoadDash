# Old-engine baseline feasibility — 2026-12-03

Read-only inspection of old migration control `3732f179c6885e848960d3a5424e08a34ad27650`
and issue40 control `e2a3191876d57f266b1e36c967a48c9e8e5667ae` against current committed
snapshot `b35f1f0153622458f0b072701f8c209758253ff4`. Later working-tree changes,
including ongoing physics compatibility work, are outside this classification.
No build, native process, GPU operation, runtime source change or performance
measurement was performed. This folder contains inspection evidence only.

## What the 122 changed records actually mean

[Exact per-path classification and Git blob IDs](classification.json) accounts
for all 122 rename-aware records for each control. They are not 122 geometry
changes. The migration control comparison is 88 additions, 29 modifications and
five shader renames. No record is an EOL-only change; none is a license file or
test fixture. Four records are provenance/hash metadata.

| Category | Records | Actual difference / runtime relevance |
| --- | ---: | --- |
| Audio media | 65 | Added WAV/PCM donor, impact, ambience, engine and traffic recordings. Current code includes/loads these families; not every alternate file is necessarily loaded in every default scene. Old procedural-audio consumers do not use them merely because they exist. |
| UI images | 15 | Changed Hills course image plus fourteen polished menu/result images. These are real media changes; scene-only rendering need not load every menu image. |
| Texture media | 3 | Two packed Hills asphalt variants and rider leather. Current road/material/model consumers make them effective. |
| BUSS4 GLBs | 6 | All six **BIN chunks are byte-identical**, including vertex/index/embedded image payload. Ten JSON material factors change per file: base colors and roughness. This is material appearance, not a mesh/topology rewrite. |
| Facade atlas pixels | 12 | Ten PNG mip images have changed decoded pixels with unchanged dimensions; two raw atlas buffers remain 3,535,488 bytes each but change 37,105/3,840 bytes. Not PNG-recompression-only. |
| Provenance/hash metadata | 4 | Three building manifests plus Metropolis atlas provenance change source/output hashes and byte sizes. Needed alongside assets for source/identity validation; not extra placed geometry. |
| Existing shader migrations | 5 | Crops, grass, clouds, facade and sun: WGSL imports/macros/group constants become WESL; compressed vertex access gains `decompress_vertex`. Authored formulas appear unchanged against 3732. This is an API/representation port, not a claim of verified rendered equivalence. |
| New shader effects | 2 | `menu_art` foliage motion and `road_polish` grading/wind/heat effects are new shader work, not syntax-only renames. |
| Hills route geometry data | 2 | Both route JSONs change exactly twenty control-point x coordinates, producing the western main-street bends. Schema, point count and other fields are unchanged. |
| Tree geometry data | 1 | `hills_tree_lods.json`: ten authored families with three vertex/color/triangle tiers. Old woodland generates different primitive geometry and does not consume this file. |
| Runtime display labels | 1 | `catalog.json` changes twelve rider display names only; stable IDs and physical tuning are unchanged. |
| Runtime actor paths | 1 | Baked Metropolis changes crossing endpoints: four added, one removed, giving 13 -> 16 crossing actors among the same 480 pedestrians versus 3732. |
| Runtime rule data | 2 | New extreme-crash threshold file and five weapon `condition_damage` members. These affect current gameplay; they are not rendering metadata. |
| Offline/comparison authoring | 3 | Asphalt `.ptex` experiment, `living_city.json` planning target 24 -> 40 crossings, and 33-record local vehicle-profile source/count metadata. The first/planning files are tool inputs; the profile manifest is comparison-authoring metadata, not a default collider change. |

The issue40 control is older in two consequential ways even though its changed
path count is also 122: its baked city has 384 pedestrians/10 crossings versus
current 480/16, and its cloud shader lacks the later early-exit step-budget guard.
Thus that one shader includes a budget-control change as well as the WESL port.
The two old controls differ in exactly three asset/content paths: that cloud
shader, living-city planning config and baked Metropolis data. Prefer 3732 as the
reconstruction starting point, not issue40's older population.

## Actual serialized and engine-API boundaries

- **Directly portable asset formats:** PNG, raw RGBA, ordinary WAV/PCM bytes and
  these GLB 2 material edits do not inherently require Bevy 0.20. The six changed
  GLB payloads and unchanged atlas dimensions make this a tractable material
  transplant. Copy each matching atlas/mip/provenance set together (MAT-03).
- **Real parser blocker:** old `rr_core::weapons::Ability` has
  `deny_unknown_fields` and no `condition_damage`. Rebuilding old source with
  current `weapons.json` therefore fails its existing loader. A compatibility
  field/parser can preserve the old consumer, but accepting and ignoring new
  damage does **not** reproduce current gameplay and must be labeled so.
- **Not a parser blocker:** current baked Metropolis has 16 crossings, below
  the old validator's 24 maximum. Its existing optional `crossing_end` fields
  support these records. The new planning target 40 is an offline tool input;
  do not conflate it with the baked count or invent a required loader change.
  Hills route JSON/schema and display-name edits are also load-compatible.
- **New files can be unused:** old source has no tree-tier, threshold or new
  material/audio/postprocess consumers. Copying those files alone leaves old
  geometry, outcomes, mixing and presentation in place. Some content is embedded
  with `include_str!`/`include_bytes!`; it must be staged before a fresh build,
  rather than placed beside an already compiled executable.
- **Shader interfaces:** Bevy 0.17 uses naga-oil WGSL (`#import`, `#ifdef`,
  `#{MATERIAL_BIND_GROUP}`), old PBR import paths and direct vertex attributes.
  Bevy 0.20 uses WESL and decompressed vertex interfaces. Keep authored formula
  math common, but supply engine-specific wrappers. New road postprocessing and
  UI foliage require old-engine render-graph/UI-material adapters, not just an
  extension rename. Visual equivalence still needs actual captures/review.
- **Scenes/morphs:** old `SceneRoot`/scene spawner differs from
  `WorldAssetRoot`/`WorldInstanceSpawner`. Old glove morphs use
  `MorphTargetImage`/`Handle<Image>`; current code uses mesh morph attributes and
  `MeshMorphWeights::Value`. Current helmet/cloth presentation is procedural
  source beyond the asset diff. Backport its presentation through the old API;
  do not alter the physical rig to accommodate the authoring skeleton.
- **Audio:** current decoding/mixing/operating-point consumers add work absent
  from the old source. Rodio/CPAL generations differ (old vendored CPAL backend
  versus current 0.17.3 patch). Disabling audio on both sides isolates a narrower
  benchmark; it cannot establish whole-game audio/load performance.
- **Preferences/wire:** 3732's actual online protocol is 2; current is 4.
  Old schema-1 preferences deny unknown fields and lack current gear/voice/mix,
  difficulty/window/menu options. Do not connect these peers or share real
  save/settings directories. Match effective benchmark settings using separate
  schema-compatible files, not silent parser fallback. Stable current metadata
  IDs do not magically migrate an old executable's behavior.
- **Loading gates:** old scene readiness and current scene-instance/material/
  eight-stable-mesh-frame gates differ. Compare explicit common milestones and
  first presented frame separately; reusing different `required_assets_ready`
  meanings would make a loading comparison unfair.

## Can a current-content 0.17 build keep old physics/AI untouched?

**Asset/schema-compatible in principle, but not by copying the 122 paths plus a
few JSON values.** Much current content is generated in Rust. Existing source
inspection finds substantial changes in Hills woodland/LOD placement, bridge and
river, city-slice pavement/furnishings, countryside/dressing, mounted/herd paths,
sky/clouds, rider cosmetics, postprocessing, audio and ready-scene culling. These
change generated vertices, placement/populations, materials, motion and workload.
They are outside the 122-file data/media count. Whether a reverse-port compiles
with only a bounded adapter layer is **unverified**; no build was attempted.

One feasible content-transplant experiment would start from 3732, stage current
compatible assets/data, add the non-behavior schema bridges above, and port the
current world-authoring/presentation dependency slice through 0.17 APIs. Keep
`vehicle` forces, rig numeric settings and old AI decisions unchanged. Measure
actual generated mesh/material/placement/LOD/collision inventories before saying
its scene matches current. This can provide a common-looking scene with the old
simulation, but old/current combat, traffic, recovery, health and AI policies
remain different. It is therefore not yet a fair whole-game engine comparison.
No removal of live obstacles, collision or domain checks is justified by this
benchmark plan.

## Lowest-scope reconstruction and build plan

1. Freeze one current source/content checkpoint and list the precise question:
   **same-scene renderer/load comparison**, **common-input physics replay**, or
   **production whole-game comparison**. These are different experiments.
2. Use clean detached 3732 and current checkouts with independent target
   directories; do not reuse `RoadDash-hills-menu/target`, which resolves to the
   current RoadRash target. Rebuild workspace packages from each staged source,
   pin the appropriate lockfile/toolchain, and freeze executables with source,
   asset and binary hashes. Historical binary filenames lack attestation.
3. For the smallest same-current-content renderer pair, add a neutral
   mesh/material/texture/instance export plus fixed camera and actor-pose replay
   from the current scene. This exporter/replay fixture is **new required work**,
   not an existing `--inspect-world` feature (that reports census/planning data).
   Both renderers should load the exact same export, draw the same ready LODs,
   use matched lights/shadows/MSAA and clock, and retain canonical IDs/bounds.
   Engine-specific shader/scene/morph wrappers are allowed; no old/new AI or
   force law must be copied into the other engine for this fixture.
4. Such an export changes asset packaging and removes live planning/simulation.
   Label results **renderer/scene-load replay only**, not production generation,
   full cold boot or whole-game RFU-ENGINE-03 acceptance. Flat exported geometry
   cannot prove ordinary glTF expansion/streaming readiness equivalence.
5. A separate common-intent/actor-input physics replay can compare adapter cost
   without copying AI policy. It still excludes production AI cost and needs
   paired collision/recovery correctness. It is another diagnostic, not the
   whole-game answer.
6. Whole-game acceptance ultimately needs a common actual content/workload and
   comparable current policy across adapters, or an explicitly justified matched
   production experiment. Keeping old AI while current AI generates materially
   different traffic/fights does not isolate an engine effect. Historical
   pre-migration paired-content measurements are useful but cannot certify the
   current integrated replacement on their own.

After a valid pair exists, run serially in the shared native window: same map,
seed, resolution, presentation/audio/logging and effective dispatch/loading
settings, isolated preferences/saves, unscored warm-up, alternating engine order
and at least three independent runs per engine/map/cache condition. Record raw
frame vectors, loading stage definitions, CPU attribution/memory and supported
GPU timestamps. Checkout file-page eviction is only **cold asset**, never cold
boot; absent full-frame GPU data remains absent. Preserve failed comparisons,
placed-geometry/collision parity and human visual review. No gain is predicted.

## Source and rights boundaries

The inspection reused repository-owned source/data and installed-format parsers;
no outside code/media was imported. The current asset ledger identifies the
inspected added audio/texture/polished-UI subset as 82 permitted MIT/CC0 records;
that declaration is not new legal clearance or blanket rights for other media.
Retain exact notices/provenance when staging a benchmark. Local replacement
rider/private soundtrack/raw draft hull inputs stay outside distributable exports;
profile count/hash metadata is not permission to export those inputs. A new
old-engine compatibility source slice must retain the pinned engine/vendor
licenses and must not relax asset hashes or validators to achieve a launch.

This document changes no checklist state. RFU-ENGINE-03 whole-game comparison,
RFU-PERF-01 current staged cold/warm loading reduction and RFU-PERF-04 measured
long-route optimization acceptance remain open until their actual measurements
and correctness/visual gates exist.
