# Epic 01 world and NPC workstream — 2026-12-02

Scope: `CROSS-IMPACT-01`, `RFU-NPC-02`, `RFU-MOUNT-01..03` and related
Part 01 world acceptance. No requirement is completed by this bounded pass.

## Integrated corrections

- NPC impacts now resolve a child collider to its Rapier rigid-body owner.
  A mounted horse's leg contact therefore reaches the same NPC knockdown
  lifecycle as its torso contact.
- Knockdown disables the NPC rigid body as well as its root collider. This
  disables the mounted actor's attached leg colliders while its visible horse
  and cowboy have fallen. The existing occupancy check still controls standing
  respawn; only after it passes are the body and collider restored. Kinematic
  state is reset to that approved spawn before reactivation.
- Offline mounted actors pause their path and gait phase while down. Standing
  resumes near the point of impact rather than jumping to the position the
  horse would have reached during its knockdown. Restart clears the delay.
- Online mounted actors retain their existing shared absolute clock; a local
  path delay is deliberately excluded from network sessions. This change does
  not claim to resolve online phase/respawn presentation. Replicating a paused
  phase and validating late-guest reconciliation remain separate work.

Files: `src/npc.rs`, `src/world_gen/hills/mounted.rs`.

The accepted player anatomy, masses, joints, motors, velocity muscles, eleven
body baseline, recovery controls and world collision quotas are unchanged.
No new external assets, dependencies or research code were introduced.

## Verification

`cargo test --locked --lib npc::tests -- --nocapture`: six passed.
`cargo test --locked --lib world_gen::hills::mounted::tests -- --nocapture`:
five passed. An earlier direct invocation of the same just-built test executable
also passed these five tests while the runtime workstream held Cargo's lock.
`git diff --check` passes for these files.
The parent report records final results and the full required verification suite.
New regressions cover child collider owner routing, actual Rapier child shape
disable/restore, paired horse/cowboy cleanup, offline phase continuity, online
absolute-clock preservation and retry reset. Existing occupancy, actor budget,
skin/physics comparison and mounted-path tests remain enabled.

## Remaining gates

`CROSS-IMPACT-01`, `RFU-NPC-02`, `RFU-MOUNT-01..03` and `RFU-WILD-06` retain
native full-course contacts, close animal motion/fall review and crowded-field
performance gates. The 32 simultaneous NPC ragdoll cap remains; extra impacted
actors can stay upright once that cap is reached.

Existing world requirements `RFU-SKY-05`, `RFU-HILLS-02..06`,
`RFU-RIVER-02`, `RFU-GROUND-01..03` and `RFU-TRAFFIC-03` retain their source
implementations and historical evidence. This pass changes no density,
geometry, river, cloud, grass, dust or traffic policy. Their human full-course,
temporal visual and matched performance acceptance is still open; passing
allocation/census checks alone cannot close it. In particular, retaining the
latest halved Hills-city population and both legacy maps is intentional.
