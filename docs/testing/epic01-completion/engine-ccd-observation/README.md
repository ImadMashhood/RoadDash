# Actual CCD observation: valid buffered hits retained

**No bad cast was demonstrated, and no SDK repair was made.** Stage F is an observation-only copy of failed Stage E. It retains E's original failure and has no certificate, solver, numeric, ordering, shape, rig or controller changes. Source is `01e78182f2a22731089183b3ba7eed2a47ba45af26d06704103464841d2730fd`; frozen binary is `98884c5cd855c28ebdaae3155835de3da243da6a79a38486d2eadd0844f37e7b`.

The four original optimized application tests run **unchanged, tracing disabled only**: three pass, the original anatomical high-speed anchor assertion fails. Its 18-row lab is bit-exact to E on every non-timing field. Separate external probes activate the actual recorder around the unchanged public 18-row suite; both disabled and enabled results match E exactly, including all nine baseline rows. This does not claim an enabled run of the four original assertions.

Separate baseline and anatomy public High fixtures run 900 ordinary updates. Enabled/disabled owned-body pose, scale and velocity bit arrays match at every indexed update, with matching original E anchor maxima. Raw arrays and their per-update SHA256 lists are retained. The recorder captures updates 1..90 only; later casts are outside scope. Both windows are finite and complete with no dropped records: baseline has 5,996 events and 8 actual proxy queries; anatomy has 11,614 events and 33 proxy queries. There are no composite/nonlinear queries or Failed-status casts in these windows. Recorder invalid-capacity, nested-start, bounded-overflow, disabled and fresh-session controls pass. Actual SDK features omit `unsync-callbacks`.

Four accepted anatomy calls are from the continuous pass, and their recorded body fractions match the accepted pair fractions. Replaying the exact original proxy order, f32 points/radii, sweeps, bounds and slop reproduces **all four fraction/status/point/normal outputs bit-exactly**. Full-shape checks retain initial, returned, cast-bound and full-endpoint poses, with explicit world/local frame conventions and actual selected target pose matching.

| Update / moving shape | Accepted fraction | Full primitive gap at returned fraction | Interpretation |
|---|---:|---:|---|
| 57 / Capsule | 0.25501543 | −0.00500059 m | Actual contact; consistent with source target |
| 45 / Cuboid | 0.5 | +0.00492918 m | Within the upstream Cuboid buffer |
| 45 / Cuboid | 0.5 | +0.00589216 m | Within the upstream Cuboid buffer |
| 68 / Cuboid | 0.39739984 | +0.00418502 m | Within the upstream Cuboid buffer |

The installed source uses `target = max(slop, total_radius - slop)` and `tolerance = 0.25 * slop`. For these zero-radius Cuboid proxies, the distance-success comparison permits a full-shape gap up to approximately **0.00625 m**. A positive gap is therefore not evidence of a bad Hit. Dedicated full-shape distance agrees with full-corner analytic support; every measured footprint is inside the actual floor. The Capsule returned contact and analytic gap agree. Generic large-range contact queries return some different positive Cuboid witness distances; those are retained and are **not used alone as closest-distance or contradiction proof**. Near-margin results, valid hits and the failed rig assertion stay visible.

The first replay compile (026) failed because the installed `distance` API returns a non-serializable `ShapeDistance` wrapper. Attempt 027 only serializes its actual fields explicitly; the query and inputs are unchanged. The failed source, compiler log and both source/rlib fences are preserved. The SDK itself required no API correction.

This establishes passive, complete observation of the selected window and accurate reproduction of these results. It does not establish a continuous-path certificate, causal explanation of the anchor failure, native gameplay parity, hardware/performance improvement, user feel/art approval or ENGINE03 completion. Alignment with main's existing anatomy compatibility policy requires a separate source/input review.

`SUMMARY.json` contains the exact samples. `MANIFEST.json` maps 99 original artifacts to raw/stored hashes and lossless compressed copies, including activation/contract/source pins, controls, all metrics, trajectories, raw branch records and failures. Full source trees, binaries and assets remain under `output/testing/epic01-engine03-cpu-qualification/`; they are not copied into Git. Main source, ROOT target and original old/new/A/B/C/D/E artifacts remain untouched.
