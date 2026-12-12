# Current structural survey pair — c801 / d49

These are the two original native structural surveys, run once serially with unchanged production assertions and 600-second per-case ownership watchdogs. All inherited ROADDASH variables were removed before the recorded explicit overrides. No source, renderer, capture timing, benchmark threshold or physics setting was changed.

| Original case | Native exit | Geometry/report coverage | Original p95 wall frame / target | Whole-case interpretation |
|---|---:|---|---|---|
| Metropolis `--metro-survey` | 0 | Complete; 14 captures | 32.278297 ms / 16.7 ms, false | Native success with cost target missed |
| Valley `--world-survey` | 1 | Complete; 29 captures | 19.569181 ms / 16.7 ms, false | Original benchmark **FAIL**, retained unchanged |

Both owned groups disappeared naturally, without TERM/KILL, runtime errors or watchdog expiry; before/after source, binary, helper and coordinator fences match. The adapter log identifies an NVIDIA RTX3080/Vulkan session. Other CPU qualification could overlap: these are functional runs, not quiet measurements, engine gains, a 60FPS claim or hardware-wide verification. The older b48 Valley failure is retained under `history/`; the different current number is not a demonstrated performance improvement.

The frozen 1209-file source manifest is `c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557`; binary SHA256 is `d49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65`. The exact coordinator SHA256 is `e721c38b5803db3a03ba8fbf66b862b655ce875e1782142ca04c34a69cf07624`. Its source, preparation, launch, raw execution, original survey sources and frozen receipt are copied here. Original JSON and logs are losslessly gzip-compressed; MANIFEST.json records compressed and decompressed SHA256s. All31 copied artifacts were independently verified against those hashes after packaging.

## Geometry and image scope

Metropolis retains the original census of19108 buildings,3074 chunks, two physical routes,58 crossing cars,122 parked cars and480 walking pedestrians. Valley retains15 sections,657 logical buildings,42 fields and9 junctions. These are original report facts, not inferred from screenshot appearance or sufficient evidence of performance.

All43 fresh PNGs decoded: Metropolis14 at1440×900 and Valley29 at1920×1080. PNG_INDEX.json records every raw image path, measured dimensions and SHA256. Only the ten actually reviewed originals are copied under `reviewed-images/`: Metro00/03/07/13, ValleyS01/S08/S15, city-benchmark, city-road-height and roadside-city_transit. VISUAL_REVIEW.json records the exact observations;33 images are decode-only. This subset shows farm/city/roadside rendering, opaque facades, vehicles and vegetation; it does not establish every face, continuous motion, identities, visual approval or GPU cost.

The Valley city-benchmark still is filled by a wall texture. Source requests it at frame2120, before the street-camera interval2200–2280; cost is read at2290. Request timing is source evidence, not an exported GPU ACK frame. The still therefore cannot explain away the benchmark failure or establish a shader defect. The later road-height image shows the street scene.

The original Valley benchmark label says no production preset while actual recorded overrides select High; both are preserved without normalization. No original exit or flag was rewritten. The pair coordinator exits1, preserving the Valley whole-case failure. This packet changes no checklist or runtime source.

See [literal engine-port assessment](ENGINE02_ASSESSMENT.md) for the distinction between functional migration coverage and the separate engine performance requirement.
