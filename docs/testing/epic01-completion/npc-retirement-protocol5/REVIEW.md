# Private bounded NPC retirement + protocol5 candidate

Status: SOURCE FROZEN FOR REVIEW, not applied to main. Eight files in integration/ and retirement-protocol5.patch; PINS.json records exact base/candidate hashes. Rustfmt parsed all eight (skip_children for private module overlays). NO Cargo/typecheck/native has run. Parent must record/amend ADR271 before main integration; no checklist closure.

## Final behavior

Npc::new records immutable authored_origin with a read-only accessor. Existing mutable spawn still captures actual impact pose and drives the exact existing standing-clearance query/teleport; none of that arithmetic changes. active() is empty physical parts AND not retired_awaiting_clear. New physical knockdown clears retired. Before first18s deadline parts retain the same physical factory/specs/forces; when existing elapsed>18 branch fires, real parts are drained/despawned and PhysicalRig metadata removed BEFORE testing standing space. retired=true keeps root hidden/disabled/inactive even though real parts are empty. Existing occupancy shape, offset, filter, callback order, predicate and17.5retry are unchanged. Missing-torso fastpath runs only while physical parts are expected, preventing retired state from querying every tick. Paused does not advance; Countdown/Garage clear retired through the original reset/standing path. Inactive budget remains unchanged32, including retired actors.

Mounted.sync retires actual cowboy11baseline/16default once at the horse's retired stage, clears PhysicalRig, and only spawns a new cowboy when the horse has an actual nonempty physical batch. It cannot recreate a cowboy on an empty retired actor. No sentinel entities/tombstones. New safe restoration resets retired/elapsed/fresh/hits through existing gate; second genuine impact reuses original factory and body counts.

A cow's existing ready-skin lease normally returns its original parent/local pose/binding when retired, while the original NPC remains hidden/inactive. This precedes downed-driver missing checks, so ordinary physical retirement does not emit ERROR. A retired return cannot use explicit Visible to bypass its hidden owner; the normal LOD visibility policy can later restore presentation on actual standing. Same WorldAssetRoot/WorldInstance remains; index removed. DEBUG return message distinguishes retired versus standing with the bool. No new root/readiness exemption or body writes.

## Protocol and identity

Protocol5 deliberately rejects4/other versions with the existing equality policy factored into compatible_protocol and actual Hello admission predicate; Probe/Offer checks also use it. Save schema stays1 (asserted). Actor.retired is REQUIRED, with retired+nonemptyparts invalid. New reader does not silently interpret missing legacy state. A malformed state cannot apply. Capture omits incomplete physical batches rather than encoding missing transforms as false empty standing data.

Latent v4 identity defect: snapshots keyed mutable npc.spawn, which changes at a real moving impact, whereas the guest key stays at factory origin. Protocol5 capture AND apply map immutable authored_origin. This does not move objects/change respawn poses/IDs/counts; it makes intended authored identity stable. No backward-reader compatibility or native mixed-version pass is claimed.

Guest retired apply removes all actual NPC and registered cowboy physical entities/rig metadata, sets explicit inactive empty state and keeps original collision/visual root disabled/hidden. Client authority stays unchanged; no body creation for retired snapshots. Interest omission/reentry preserves retired interpretation. Online leave clears retired plus real mounted metadata while existing owned-body cleanup/visibility/physics re-enable remains. No save serialization contains Npc itself.

## File list

- src/npc.rs: immutable origin, retired state/deadline/reset, actual backend regression controls.
- src/world_gen/hills/mounted.rs: one-time paired retirement/no recreation and test-only real mounted metadata helper; no physical specs/gait changes.
- src/props.rs: normal retired ready-skin return + real-instance regression.
- src/online/world_state.rs: required state/validation/capture/apply and real host/guest wire/moving-origin tests.
- src/online/replication.rs: leave reset of retired/paired registries/rig metadata.
- src/online/transport.rs: same Hello admission predicate, explicit compatibility guard test on serialized actual Hello.
- src/online/matchmaking.rs: Offer uses same version predicate.
- crates/rr_core/src/online.rs: protocol5/compatibility + legacy rejection/save1 controls.

## Meaningful tests added — ALL UNRUN

1. Original production Cow and pedestrian factories in ordinary simulation with real fixed backend blocker:900ticks still physical,1200ticks physically retired but root inactive/hidden/disabled and blocker unmoved;90more retry ticks create nothing and timer progresses; blocker removal allows same-gate restoration. No elapsed write.
2. Paused1200updates preserves elapsed/real parts; resumed actual1200ticks retire, Countdown clears waiting. No elapsed write.
3. Both-rig mounted real factory batches10+11/16, same900/1200tick blocked deadline, every body/joint entity retired,90retry ticks no cowboy recreation, safe clear and fresh second hit reconstruct exact original counts.
4. Real App ready WorldAsset/actual mapped skin: downed bodies retired while NPCinactive, ready skin returns to hidden original parent/vector/instance without lingering lease; later actual original-driver final GlobalTransforms checked after standing. No fake ready/instance ID.
5. Actor schema requires retired and rejects retired+parts. Both-rig host/actual Client NetState serialized capture/apply fixture retires existing actual cowboy/animal batch, no client reconstruction over updates, interest loss/reentry and leave reset, subsequent normal standing capture.
6. Moving origin: actual production Patrol8Appupdates changes host transform, then NpcHit captures different mutable spawn. Snapshot must still match original guest origin through physical state, retired, interest, leave/reset and standing. This does not rely on static initial pose.
7. Protocol4/6 actual serialized Hello variants reject through production Hello predicate while5 with valid secret passes; pure protocol/save-schema controls.

Wire transfer fixtures use elapsed19 only to reach the state for serialization; they are NOT deadline measurements. Separate actual backend900/1200tick tests establish natural lifetime. Test metadata helpers create Mounted state from the same source Ground-support builder and register physical cowboy ownership normally; no scene/world GPU required. Full native moving-actor/host-guest/mixed-peer behavior remains unrun.

## Review/compile risks and preserved limits

Eight overlays parsed but type/API/behavior checks are unrun; real backend multi-frame tests may expose existing fixture interactions. Dedicated paired-deadline tests use existing simulation/actual component factories, not a full Hills visual/native scene. Network tests must verify both16/11 registries and reject unknown protocol before slot assignment; pure serialized-predicate guard is not a live-process v4 peer test. Existing accepted physics/model/passive/default-baseline differentials remain required. No Collider/spec/mass/motor/tuning/force changes are proposed; retirement at18s is the explicitly authorized lifecycle correction. Actual new native contact/cleanup/recovery and human/art/performance gates remain separate; disappearance while blocked is not natural standing restoration or an existing matrix full-pass.
