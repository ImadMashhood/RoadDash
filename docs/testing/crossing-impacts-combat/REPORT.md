# Crossing impacts and nearby rival combat

The latest request makes live crossing actors solid crash hazards and allows
herd cattle to ragdoll on impact. The previous herd exclusion in NPC knockdowns
is removed. Live NPCs now participate in mounted collision response. Detached
bodies and wrecks retain their existing ride-over policy. Patrol phase pauses while an actor is down, avoiding an artificial kinematic
sweep when it stands up. Mounted horses allow
kinematic contact pairs, and the existing horse/cowboy knockdown lifecycle is
retained.

The NPC ragdoll budget is 32 concurrent actors, increased from eight to cover a
20-animal crossing and nearby encounters. Crowded full-course performance and
contacts beyond this budget require native field review.

Moving vehicle crash carry retains longitudinal speed loss and transfers
signed sideways world velocity. An incoming
120 km/h and opposing 60 km/h yield 60 km/h in the incoming direction. Sideways
vehicle movement contributes sideways carry, and downward speed is preserved.
This is an arcade rule. The separate opt-in original crash rules remain their
own comparison path.

Nearby-strike selection now runs for offline rivals on each difficulty.
Nonfighters can initiate a close moving exchange as they previously could on
Hard, and AI cooldowns are 20% shorter with a 0.65-second floor. Launch grace,
slow-target rejection, exchange timeout, stamina, contact geometry, retaliation,
and the five long-range aggressors remain part of the decision path.

## Verification

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --locked --all-targets -- -D warnings`: passed.
- `cargo build --locked`: passed.
- `cargo test --locked -p rr_core -p rr_content`: 178 core and 60 content tests passed; one existing core test ignored.
- `cargo test --workspace --locked`: application suite 555 passed, three failed, one ignored. The failures are the previously tracked `biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded`, `frontend::cinematic::tests::menu_tour_is_presentation_only_and_hides_on_race_entry` and `world_gen::metropolis::geometry::tests::standalone_static_chunks_keep_contact_ccd_and_support_trajectories`. No assertions or physical rig controls were relaxed.
- After that broad run, the downed-patrol pause and simplified downed-body fixture were verified separately: all five NPC lifecycle tests and the downed-body/wreck ride-over regression passed.
- Relevant passing integrated regressions cover both-adapter herd knockdowns, live pedestrian crashes, detached-body ride-over, mounted cowboy/horse separation, 120/60 crash carry, existing 120/40 carry, combat and model/recovery controls.
- `python3 tools/audit.py`: passed (576 dependency declarations, 295 runtime records, 30 reference observations). No external media or reference code was introduced.
- `python3 -m unittest tools/test_roadmap.py`: five tests passed; `python3 tools/sync_progress.py --check`: passed.

Native Hills smoke passed with the default velocity-muscle rig and with `--ragdoll-baseline`. Both runs completed both remounts with 0.0000 m pickup error and zero exceptional rescues; metrics and console receipts are in `native/` and `baseline/`. Default Metropolis smoke also passed with both recoveries; receipts are in `metropolis/`. Human balance and full-course herd review remain open. These are functional checks, not a matched performance benchmark or hardware certification.

## Scope and checklist

`CROSS-IMPACT-01` and `AI-NEARBY-FIGHT-01` stay open in README until field review. The 32-NPC ragdoll cap can leave further actors upright during an unusually crowded pileup. The original eleven-body control, anatomy, masses, joints, motors and recovery tuning were not changed by this follow-up. Earlier unrelated local artwork and presentation edits remain in the working tree.

Work is local on `codex/crossing-impacts-combat`; no commit, push or merge is claimed.
