# Failed-stage NPC lifecycle review

Read-only review of the frozen 7ef-r3 raw census and current production lifecycle. No production lifecycle change is justified. The four failed stages coincide with genuine recorded knockdown/disable intervals; they do not establish a stuck NPC or failed occupancy recovery.

| Source actor | First inactive census elapsed(s) | First restored-active census elapsed(s) | Parts while inactive → active |
|---|---:|---:|---:|
|Hills city metro-walker-160 |24.000 |42.000 |16 →0 |
|Hills city metro-walker-304 |33.000 |50.999 |16 →0 |
|Hills mounted cowboy 5 |51.999 |70.000 |15 →0 |
|Hills mounted cowboy 7 |78.002 |96.006 |15 →0 |

Walker 304 has another recorded inactive interval 126.012→144.009s. Every listed actor is active again by the final census. During inactivity both ColliderDisabled and RigidBodyDisabled are present; restoration clears both and the ragdoll-part list. Times are first observations from the one-Hz census, not exact contact/restore tick timestamps.

Production npc::knockdowns sets the root hidden and disables it when an accepted knockdown creates physical parts. Its ordinary inactive timer attempts restoration after 18 simulation seconds, checks occupancy at npc.spawn while excluding Ground/owned parts, then restores visibility, pose and collider/body state. Ordinary Patrol phase and offline mounted phase pause while down. Mounted sync separately creates/retires the cowboy body with its horse. CrossingWalker cancels its active crossing while disabled and postpones re-admission by the normal REST_SECONDS; restoration is not a licence to bypass its proximity/traffic-admission checks.

The observed approximately 18s intervals match normal lifecycle timing. Walker 160 changes from active to down during its stage; walker 304 and Mounted 5 are already down throughout their sampled failed stages. Mounted 7 begins down, restores around 96s, and has fewer than 25 active seconds remaining before its old stage ends. Consequently the complete uninterrupted street-crossing cycle remains unverified there.

The old observer advanced 144 simulation seconds over roughly 660 wall seconds. Its per-frame JSON work likely contributes, but wall/simulation ratio alone does not isolate instrumentation cost: manual virtual-time stepping, render cadence and Bevy virtual-time clamping must remain distinguished. A 45 wall-second readiness watchdog covers only about 9.8 simulation seconds at that observed average rate, shorter than the normal 18s inactive interval. These are observer timing facts, not measured game-performance results.

Supported first correction: reduce observer serialization/census overhead while preserving actual actors, clocks, collisions, recovery, readiness and all watchdog durations. The observational v2 optimization does this. No actor reset, forced restoration, collision suppression, visibility bypass or watchdog extension is proposed. A faster observer still cannot guarantee an uninterrupted 25s natural interval; genuine interruptions must remain visible. If additional coverage is needed after the rerun, a separately documented bounded observer-only revisit can measure a later naturally active interval, with failed intervals retained and without altering actors or relaxing cycle criteria.

The old census lacks the initiating collision pair, accepted contact witnesses, npc.spawn/elapsed fields and occupancy blocker identities. It therefore cannot identify the impacting vehicle, infer a false collision, prove an occupancy retry, or attribute causation to a particular prop. No unknown initiator claim is made.
