# Whole-sweep certificate: private unbuilt proof draft

Status: source preparation ONLY. `helper.rs` has not been parsed, compiled, tested, benchmarked or integrated. No result is evidence of eligibility for the captured ankle, and no safety guard has been rerun. Historical heap veto is unchanged. The tests are proposed implementation checks, not mathematical proof.

## Actual installed operations

Pinned Parry0.31.1 `query/sweep_toi/sweep.rs`: sign-corrected shortest-arc quaternion nlerp; COM `c1*(1-t)+c2*t`; subtract rotated local COM; return pose. `final_transform()` instead uses the raw stored q2. Pinned glam0.33.12 x86 SSE2 `Vec4::normalize`: sqrt of grouped dot4 then component division. Quat::mul_vec3a: v*(w*w-dot3(b,b))+b*(2*dot3(v,b))+cross(b,v)*(2*w). No approximate reciprocal square root in this path.

Audit references: glam `src/f32/sse2/vec4.rs:654`, `src/f32/sse2/quat.rs:964`, `src/sse2.rs:75`; Parry Sweep `transform_at` and `final_transform`. The helper models this path ONLY; other architecture/feature paths need separate review. In particular scalar reciprocal-multiply normalization is NOT assumed equivalent.

## Narrow capability contract

Only a direct moving Cuboid with exact zero local COM (not compound child, not offset shape), and a genuinely Fixed direct axis-aligned Cuboid target. Half extents include the entire actual shape, no omitted border/radius. Current Sweep endpoint/COM values must be the actual queried values, not reconstructed velocity integration. Existing quaternion normalization contract must hold at both endpoints, finite data, incoming fraction in (0,1]. Input subnormals and nonfinite data fail closed. Shape eligibility/normalization/backend choice is currently a caller obligation expressed by `capability_verified`, NOT implemented validation: production must never expose this as a freely supplied truth flag.

Every other case retains the exact existing Modern hit. No dispatch, query, sensor, flag, solver or integration code is present here.

## Real-arithmetic cubic gate

Let q(t)=a+t(b-a), with a sign selected exactly as the native shortest-arc branch. D(t)=q(t)·q(t)>0. For a zero-COM corner v and static outside plane h, its signed distance is

    s(t)=side*(C_axis(t)-h + [q(t) v q(t)*]_axis / D(t)).

The quaternion-vector numerator is quadratic; C is linear. Thus P(t)=D(t)*s(t) is cubic. Substitute t=f*u over the WHOLE incoming interval, not the previously found buffer-hit fraction. Convert power coefficients a0..a3 to cubic Bernstein coefficients [a0, a0+a1/3, a0+2a1/3+a2/3, a0+a1+a2+a3]. Strict positive LOWER interval endpoints imply P>0, provided D>0. The subsequent native normalization interval proves D positive on every slab. All eight corners must use the SAME outside target plane. Convexity then encloses the complete cuboid. An uncertain coefficient never certifies.

`helper.rs` computes coefficients with outward intervals rather than trusting rounded f64 coefficients. This is deliberately conservative.

## Native-f32 outward enclosure (actual certificate)

Real polynomial positivity does not bound native evaluation error. The helper therefore independently encloses the actual operation graph on bounded dyadic time slabs, and requires strictly positive native interval distance on every slab, for all eight corners, on that same plane. The slab count256 is an efficiency/precision cap, not a collision tolerance: changing it can turn a proof into unknown, never make a negative lower bound pass. Slab endpoints are exact f64 products of one f32 and an integer<=256 divided by256.

Every arithmetic-node result is enclosed by casting each f64 endpoint to f32 and then moving one adjacent f32 OUTWARDS. The endpoint inputs are f32 values, so real additions/products have at most25/48 significant bits and are exactly representable in f64 (except subnormal concerns handled below). Rounded f64 division/sqrt error is far smaller than one adjacent f32 spacing; the extra outward neighbour contains both exact result and correctly rounded binary32 result. Overflow/nonfinite yields unknown. Divisor intervals containing zero and negative sqrt ranges yield unknown. Interval dependency inflation cannot create a false positive, only unknown.

FTZ/DAZ: intervals intersecting the subnormal region explicitly include zero, permitting flushed operands/results. Input subnormals are rejected. This proposal still assumes the Rust/LLVM non-fast-math IEEE operation contract and SSE2 graph (including fixed dot grouping). It does NOT assert a platform proof for alternate lowering/approximate math. FMA/reassociation must be disabled or separately enclosed before integration.

Zero local COM is still explicitly rotated/subtracted by the graph, and those operations are enclosed instead of algebraically deleted. `final_transform(q2)` is separately checked at a full interval endpoint; unnormalized raw-q2 effects are not silently replaced by normalized interpolation. Fixed target plane arithmetic is outward-enclosed center +/- half extent. Axis-aligned identity target orientation must be exact, not nearly aligned.

## What remains before even an isolated probe

- Root independent review of interval primitive enclosure and operation graph; verify actual Parry Pose transform path and compilation backend select precisely these operations.
- Replace the placeholder capability flag with checked internal geometry/backend facts in any future integration; no integration authorized here.
- Validate whether the half-extents/target pose path has additional scaling/composition rounding before the provided inputs. Those must be inputs to the enclosure or unsupported.
- Establish endpoint state equivalence: the certified Sweep must contain the exact unclamped final body/collider pose and any earlier clamp must be a prefix of that same motion. The standalone helper cannot prove caller/world invariants.
- Parse/compile/test only after explicit CPU handoff. Add captured ankle inputs verbatim with provenance and test both certificate/unknown outcomes honestly. The present rotating-bar test is independently authored controlled geometry, NOT the earlier exact archived rotating-box receipt.
- Full original controls/paired baseline/adversarial guards/native feel remain mandatory; no performance claim. Bounds may be too conservative to certify the observed0.205mm clearance.

Future-step motion is not certified. This is only geometric nonintersection of one known solved incoming sweep with one truly Fixed target, not a proof of later contact stability, friction, joint closure or all-world safety. Sensors/pseudo casts remain untouched. A successful optional certificate could at most reject that one solid buffer-only candidate; every other arbitration candidate remains current Modern.
