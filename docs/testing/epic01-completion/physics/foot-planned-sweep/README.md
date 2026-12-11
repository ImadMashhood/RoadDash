# Sampled planned foot sweep, not a physics run

The exact cast2 collider start/end and accepted original box geometry permit an independent OBB/floor calculation. [sampled-clearance.json](sampled-clearance.json) and [script](sample_clearance.py) retain inputs/provenance and the full arithmetic method. No query result is used to manufacture clearance.

At10,001 equally spaced fractions, the modeled foot bottom starts7.094329mm above the floor, is4.185055mm above it at the reported Hit fraction0.39739984, and reaches its sampled minimum0.205580mm at the planned endpoint. No sampled point is below floorY0;7,193 are within the current5mm CCD clearance band. The returned averaged witnessY2.092481mm is consistent with the two surfaces near0 and4.185055mm.

This supports a distinction between entering the configured clearance band and physical box/plane intersection. It does not establish a false query result: Hit targets the configured separation. Historical zero-distance nonlinear casts can therefore differ without deleting automatic eligibility.

Finite sampling does NOT prove continuous clearance. Python binary64 interpolation of captured round-trip f32 Debug poses is not the native f32 computation; the small endpoint clearance is not a certified error margin. The symmetric box's local center is zero; other shapes/COMs cannot reuse that assumption. Floor/shape source and hashes are in [manifest.json](manifest.json). No accepted numeric value, flag or threshold was changed. No engine/native/build/performance evidence is claimed.
