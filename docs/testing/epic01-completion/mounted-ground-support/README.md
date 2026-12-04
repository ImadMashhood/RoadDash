# Mounted ground support — ADR259

Status: source integration under verification; **no checklist closure**. Full workspace tests/build are not green and new-grounding native outcomes remain pending. Root reported strict Clippy passed after four style corrections. Its in-flight workspace run has reported a production verifier gait fixture failure: parent-affine assertions pass, but leaf_pose rejects scale roundoff from f32 affine decomposition. Root owns that correction and the final failure receipt. Prior native/query smokes do not verify this new placement behavior.

The actual original mounted factory at elapsed0 reproduces four hoof-box/asphalt penetrations of about2–8mm, while the corresponding rendered feet remain5–32mm above asphalt. Their rotated cuboids enclose ellipsoids, so initial box overlap is not initial visible sinking or proof of an intentional Ground exception. A later source replay demonstrates actual rendered penetration of about96mm at the raised road edge: nominal support points leave asphalt before the animated footprint does.

`mounted::leg_bind` now shares unchanged upper/lower attachments and gait evaluation between factory, animation, support and future verification. The pure `rr_core::foot_support` kernel clips the actual rendered foot triangle against the support triangle's XZ prism and maximizes floorY−footY over the overlap. This catches raised support inside a footprint, which corner or vertex samples can miss. Ground geometry is captured from the same final local collision buffers with the same origin subtraction/addition and f32 round trip; source entity, original triangle identity and hashes remain available.

Only support-derived root Y changes. Mesh/box dimensions, gait angles, attachment constants, XY/yaw, accepted rigs, masses, motors/joints and collision policies remain unchanged. The old authored height is a lower bound. Directed representable-height correction re-evaluates the final propagated triangles, with at most8 passes and an explicit error on failure; there is no clearance epsilon. No new per-frame mesh construction is used.

## Private evidence and its bounds

[comparison.json](comparison.json) is the original exact comparison, unchanged. All11 mounts were sampled1501times over0..25s:16,511 configurations. This spans a full street-crossing movement cycle for mounts5/6/7, **not** every scenic oval/gait recurrence and not continuous sinusoidal-gait clearance.

| Crossing | Exact rendered-support maximum lift | Conservative full-box maximum lift |
|---|---:|---:|
|5|95.985mm|113.449mm|
|6|103.432mm|113.388mm|
|7|97.878mm|114.609mm|

Every sampled full rendered triangle is clear after the rendered-support correction. All lower-shin boxes remain strictly clear, with minimum support gap22.549mm across the11 actors. Known lower-hoof boxes retain reported support overlaps; they are never relabeled empty. A global35mm padding allowance is invalid where support differs spatially. The conservative full-box control produces more floating: for example, crossing5's largest lowest-render gap is70.231mm versus34.210mm for rendered support. These are geometric observations, not art approval.

The603 retained support triangles are selected using **analytic complete path bounds**, not the25s sample envelope: crossing±14m or oval±6m/±14m, plus a foot/attachment norm bound covering every gait/yaw phase. The raw index contains source IDs and final world f32 triangles; a separate raw list pins each triangle's packed f32 SHA256. Both large JSONs remain in their original workspace locations, referenced and hashed in [EVIDENCE.json](EVIDENCE.json), rather than duplicated here.

The original private index reported1091 buckets from whole retained-triangle AABBs. That is a historical count, **not** the current domain-clipped index size. Main now inserts cells only within triangle-AABB∩analytic-domain, preserving closed boundary cells and deduplicating overlapping domains. A2048m floor regression retains exactly9 cells rather than513², verifies minimum/maximum-boundary support and a degenerate projected-foot line, and still rejects a point1ULP outside coverage.

[private-tests.txt](private-tests.txt) records13/13 bounded existing-rlib tests:7 clipping controls and6 support/index/error/projection tests, using the actual original factory foot mesh plus the proposed shared-binding shim. This is not the full production App/Cargo test run. Private all11 sampling recorded zero allocation/reallocation inside sample loops; work/allocation counts establish neither FPS nor hardware budget.

## Coverage, errors and lifecycle

PostStartup audits **all actual resident Ground colliders**. Captured sources must match their exact buffers/hash and policy. Other producers, including bridge and imported city, must prove actual transformed TriMesh/Compound/Cuboid projections disjoint from every support domain. Broad-AABB overlap alone is insufficient. An intersecting unknown or unsupported collider produces an explicit failed coverage outcome; disjoint vertical geometry is not treated as an invalid floor everywhere. Nonfoot and foreign collision gates remain strict.

Missing domain coverage, uncovered foot triangles, nonfinite/unsupported kernel inputs, nonconvergence remain errors. On Changed<Track>, a fingerprint mismatch logs an error and skips that placement tick; permanent in-process invalidation is not established by that one-tick check. Failed coverage blocks ordinary mounted updates; per-actor support failure retains prior root/horse-limb placement and logs an error. There is no guessed-ground fallback. The immutable index is Arc-owned by the scene's mounted entities, so teardown releases it without a global cache.

The current frontend course switch launches a new executable with `ROADDASH_TRACK`; `world::setup_world` runs in Startup and calls Hills generation. PostStartup therefore covers current normal course changes per process. This does not introduce or certify hypothetical in-process scene reloads.

## Outstanding verification

Actual integrated Cargo tests/build and native visual/contact/cleanup/recovery checks remain pending root receipts. Exact future per-phase bindings, native backend groups/active types and any known-hoof support classification belong to the separate verifier work. That method must retain raw overlaps and strict shin/nonfoot/foreign volumes. Discrete poses and rigid connecting casts do not establish an exact continuous-gait certificate. Human art/feel, performance and hardware gates remain open.

[EVIDENCE.json](EVIDENCE.json) pins recording-time main source hashes, original raw/source artifacts and the small curated copies. Main source may receive later root corrections; those require a fresh source attestation. Failed earlier transform/numeric/corner-only attempts remain preserved in the original scratch folder.

Track-fault follow-up (source, root retry pending): `mounted::update` now latches a real Track fingerprint mismatch in persistent `Local<bool>`, logs once, and skips subsequent root/horse-limb updates even after the change flag clears or input is restored. The new actual-schedule regression mutates Track, observes its change flag clearing, and checks two roots/limbs remain frozen. The earlier one-tick caveat describes the previous snapshot; the new regression is added but unrun at this update. No live-reload feature is introduced; a new app owns fresh system-local state.
