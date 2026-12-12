# Remaining original-animal native matrix

Design/evidence review, 2026-12-03. This document adds no measured acceptance and changes no fixture or production code. CROSS-IMPACT-01, RFU-MOUNT-02 and RFU-WILD-06 remain subject to their live checklist gates.

## Actual scope and blocker

The requested matrix is **16 independent cases**: original mount/cow × hit/near × nominal 60/120 km/h × default/baseline rig. `src/verification/animal_contacts.rs` currently admits only `animal-mount-hit60` and `animal-cow-hit60`; `--ragdoll-baseline` supplies the other two pilot variants. Exact hit120/near60/near120 labels parse but are explicitly rejected as unimplemented. The native fixture selects the existing Dynamic adapter; both rigs do not constitute both-adapter coverage.

No successful native animal impact is established by the receipts reviewed here. Keep previous panic, rejection and incomplete-run receipts. In particular, [shutdown-mount-diagnostic/animal-native-pilot.json](shutdown-mount-diagnostic/animal-native-pilot.json) rejects the single authored setup before it writes player setup: segment 4 is blocked by collider `955v0`, a fixed Ground/RoadChunk TriMesh. The nonlinear query reports `Converged`, TOI `9.5367431640625e-7`, while separate signed samples at start/mid/end report positive gaps `0.4449984431`, `0.4449985027`, `0.4449984729` m. Its backend translation is `[-558.7316284,70.0250015,4892.5400391]`, identity rotation; sampled road witness Y is `70.0250015` and query bottom Y is `70.4700012`. These discrete positive samples are diagnostic evidence, not a continuous-sweep proof. The report remains failed, with no PNG or native contact/cleanup/recovery acceptance.

The physics investigation owns this apparent nonlinear false hit. Resolve it against exact original geometry before proposing a different encounter phase. Do not remove Ground/foreign bodies, replace shapes, raise offsets, teleport targets, relax clearance, retry-search positions or extend watchdogs to obtain admission.

## Smallest execution sequence

1. Establish correct full-body sweep behavior on the actual blocking road triangles, including positive and negative controls. Preserve old receipts and all clearance gates.
2. Run the four original hit60 pilot variants independently. Record nominal launch speed and measured encounter speed separately; a coasting 60 km/h launch is not automatically a 60 km/h impact.
3. Implement and run exact hit120 variants only after measured-speed and causal-contact assertions exist. A valid physical encounter outside its required speed band remains outside that speed case.
4. Implement the distinct near predicate below, then run near60/near120 on both species and rigs. Parsing a label or passing a hit case proves none of these near cases.

Use a fresh process/output directory per case, pinned source/binary hashes, rig/adapter, unchanged actor roster and source identities. Preserve global asset/query warmup, real geometry readiness, actual game-window screenshot acknowledgements, the existing 40 simulation-second/180 wall-second bounds and bounded 15-second capture drain. No actor resets, injected contact/hit events, target state writes, per-tick input/speed correction or foreign retirement. One initial player pose/motion setup is permitted only after the whole path has passed real full-body static/live-foreign preflight. A failed case stays failed; a subset never becomes full-matrix completion.

## Assertions still needed

| Evidence | Required observation |
| --- | --- |
| Measured speed/support | Last pre-impact player velocity and signed forward speed; target world derivative and production-selected object velocity; signed normal closing speed and policy branch. Record preceding fixed-tick genuine wheel support and supporting collider/normal. Preflight rays and post-impact flags do not prove prior grounded travel. Fix any required speed tolerance before execution; do not choose it from a failed run. |
| Causal hit | Real production CollisionEvent/SweptContact tick and selected collider → rigid root → logical owner, with manifold/contact witnesses when available. Independent full-shape interval probes supplement actual contact, never replace it. Report foreign collisions and their ordering rather than hiding them. |
| Genuine near | One authored supported lane offset, selected before execution. Retain interval clearance lower/upper bounds even for non-hit probes. Require a strictly positive conservative lower bound through the actual close-passage window, along-road coincidence and completed passing, live actor motion, supported travel, zero selected production contacts/probe hits, zero target knockdown batches and rider remaining Riding without crash. A far-away or missed intercept is incomplete. Include actual animated articulation in bounds or leave animated-hoof clearance explicitly unresolved. |
| Separate physical bodies | Existing pilot expectations are ten quadruped parts and cowboy default16/baseline11, with disjoint IDs. Retain actual accepted-factory counts, unique owner/part identities, stable batch membership and joint connectivity, separate cowboy/animal motion and relevant knockdown count; no substitute rig or repeated hidden batch. |
| Natural cleanup | Observe ordinary 18-second timeout plus actual occupancy eligibility, original part entities/backend handles retired, restored root/child collision and original backend collider-entity count. Leaf count is not backend count. Report blockers/delay without forcing timer, deleting bodies or teleporting root. Verify path continuity on restoration. |
| Player recovery | Link actual contact to fall, natural recovery stages, finite state, zero rescue and real remount/pickup result; retain orphan/wreck checks and placement error. One bounded ordinary KeyboardInput E press/release may occur only in authoritative ManualRunning inside actual owned-bike mount bounds, recording tick/distance. If walking or further control is needed, report incomplete rather than forcing state. Contact, cleanup and recovery are independent outcomes, alongside overall case failure. |

The current pilot records several underlying vectors, bodies and events; the table specifies what must be asserted before expanding its claim. In particular, record actual target derivative separately from the velocity selected by production recovery policy. A moving mounted root must not be assumed to expose the same velocity source as Traffic or Patrol, and the fixture must not add a velocity component to conceal a policy mismatch.

## Separate signed moving-vehicle carry gate

Animal impacts cannot certify incoming 120 km/h against a moving vehicle at signed +60/-60 km/h. `rr_core::crash::moving_impact_velocity` has pure controls; `src/vehicle_tests.rs::oncoming_120_against_60_transfers_60_into_the_wreck` exercises Assisted/Dynamic using an injected SweptContact. That is useful policy regression coverage, not native event proof.

The separate minimum native design is four receipts: same/opposing vehicle direction × default/baseline, with actual incoming120 and target+60/-60. Use an existing original moving vehicle/controller and real production contact. Record pre-contact vectors, signed normal closing speed, production-selected object velocity, response command and first authoritative wreck velocity before later gravity/solver/friction; compare signed forward/lateral/downward components with the existing rule evaluated on observed inputs. Do not assign vehicle speed to a cow/horse, inject events, reverse a route-bound vehicle whose controller overwrites it or hold speed each tick. If unchanged production controllers cannot realize the specified signed encounter, report the unavailable gate and seek a scoped production decision rather than manufacture nominal proof.

## Exact road authoring access for query diagnosis

`src/world_gen/hills/geometry.rs::ribbon` (line 38 at review) emits samples no farther than 1.25 m apart. Each station calls `track.sample_route(route,s,side*half)` for sides -1/+1 and adds rotated Y × offset. Each quad uses triangles `[k,k+1,k+2]` and `[k+1,k+3,k+2]`. `spawn` constructs 80 m chunks with route/boundary splits and passes `track.half_width(a),0.025`; imported city spans are supplied separately.

`surface` (line 5) rebases vertices around `vertices[len/2]`, constructs the actual `Collider::trimesh(local,indices)` and uses that origin as its fixed Transform, tagged Ground/HillsSolid and RoadChunk for road. Optional `road_shell` changes rendered mesh only; it is not the backing collision mesh. The geometry module is private to Hills and `ribbon` is `pub(super)`. Existing `bridge::fleet_collision_test_scene()` (line 420) is `pub(crate)` and supplies production resident/imported geometry plus query warmup; tests inside Hills can access the same ribbon authoring directly. Outside Hills, inspect actual backend TriMesh and pose rather than reconstructing collision from the rendered shell. These source pointers were sent to the physics investigator; no geometry changes were made.

## Limits

This is an unrun design, not legal/art/human-feel approval or performance/hardware evidence. Full-course herd/contact behavior, animated hoof/gait acceptance, moving-vehicle carry and any explicit human/performance gates remain open. Independent successful cases would not retroactively pass an earlier failed whole-plan observer. This review ran no Cargo, native process or GPU job and modified only this document.
