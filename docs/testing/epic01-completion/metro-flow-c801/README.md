# Current c801 Metropolis original route pair — timing PASS, field limits retained

Exact source `c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557` (1209 files), release `d49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65`. Both independent original unteleported Metro race cases use the same binary, route-specific production geometry, original36000-render-frame bound, `--timing-lines --require-complete`, original1800s child/1850s outer timeout and unchanged assertions. No segment/authority-window override, retries, gameplay/force/input/physics/source changes occurred. Original survey controls are scripted; these are not human races.

| Original route | Start/finish frame | Official retained player result | Actual run-out | Rescue maximum | Native/group |
|---|---|---|---|---:|---|
|1|747 /19740|9th at325.931213s|complete, solid after finish|0|exit0;3388437 gone naturally|
|0|747 /15698|2nd at258.580994s|complete, solid after finish|0|exit0;3393807 gone naturally|

Both finish with `normal_survey_boundary`, no Wasted/required-proof-incomplete/runtime errors, unchanged source/binary hashes, no TERM/KILL cleanup. Route1 records19968frames, route015897. Original timing proof uses actual backend speed≤0.5m/s,120frames after finish, Riding/solid body and retained official result. The last periodic sample is earlier (route1 speed29.987m/s) and is **not** mislabeled as the final stopped pose. Root independently reviewed this original predicate.

## Actual recoveries and first-live captures

Route1 player samples observe at least three away-from-Riding/return episodes (Falling/Mounting and GettingUp), with no sampled Wasted and maximum rescues0. Exact CrashStarted/RecoveryCompleted journal counts are not exported by this original report, and180-render-frame samples can miss events; do not call this an exact3-crash count. Route0's88 player samples are all Riding; that does not prove zero unsampled incidents.

Two authentic route1 `first_live_failed_standing` captures have exact full Entity/Segment mappings, all16 body/joint/controller snapshots and original source lines:

- fixed6580, recovery1.8833s: supported, PilotYield,2attempts, guide blocked/guide impulses0,665local impulses,107.2516J spent/72.7484J remaining,3.10s lifetime remaining.
- fixed11513, recovery1.8167s: unsupported, PilotYield,0attempts, guide not blocked,435local impulses,40.9172J spent/139.0828J remaining,3.1667s lifetime remaining.

These separate episode keys later recover; transient admission refusal is distinct from terminal blockage. Original observation occurs before current muscles/velocity, against latest completed backend state, not an every-tick guide history. `route1/FIRST_LIVE_CAPTURES.json` preserves all40 exact source lines plus line numbers, authored settings, real Segment mapping, budget/private state and public backend joint data. No budget/state reset or continuation simulation occurred. No route0 first-live event emitted.

The old genuine [City17-body own-wreck failure](../city-diagnosis/README.md) remains a different failed native trajectory with its original frozen query negatives. Passing fresh City/current Metro and these recoveries neither replay it identically nor prove it fixed. The optional local-articulation proposal remains stopped and unimplemented.

## All-racer adverse observations — not queue-free/all15 completion

The reports retain all1650 route1 and1320 route0 sample rows. Route1 lists9 finished IDs, route0 only3, at the player proof boundary. This is not an added all15-finish gate, nor permission to claim it passed. `ALL_RACER_SAMPLED_FACTS.json` per route preserves every rider's final state, progress/lane ranges, observed recovery transitions, zero-plan sample runs, per-rider attack/incident maxima and sampled same-route Riding center gaps.

Actual route1 passive observer records rider7 near station7894/lane−33.1 with Riding/zero plan at fixed12643/12673/12703. The periodic frame12600 instead captures Falling there; both are retained, not merged. Rider7 later records a finish and final periodic Falling state. Full original `PASSIVE_STOP_OBSERVATIONS.json` includes all records, actual geometry/control/query metadata and observer scope; no observer verdict is silently substituted for the production decision.

Other material unfinished Riding/plan.speed exactly0 sample runs remain:

- route1 rider6:58 samples across170.958s sampled span, station5917.57→5917.67, lane8.75;
- route1 rider13:24 samples across68.983s, station9012.63→9012.67, lane−8.61;
- route0 rider12:40 samples across116.971s, station5916.64→5917.24, lane11.19.

Those are discrete observations, not exact continuous stopped durations, but contradict a blanket queue-free/no-stall claim and remain relevant to existing RFU-AI/queue/progress gates. Player timing PASS does not erase them. Sampled minimum same-route Riding *road station/lane center* distances are1.58279m (route1 IDs0/1 frame9900) and1.88928m (route0 IDs2/4 frame1080). They are not actual world Euclidean distance, full collider clearance, continuous contact minima or new acceptance thresholds. No collision-free field claim is inferred. Attack/incident maxima are per-rider counters, not deduplicated pair contacts.

## Nine actual captured views and technical scope

Five route1 and four route0 original PNGs decode at1440×900 and were independently viewed. Route1 includes farm traffic, dense-city sidewalk remount beside facade/fallen human, ordinary vehicle ahead and low-speed side-angle approach; route0 includes farm traffic, dense-city lines and close ordinary vehicle passing-side proximity. These stills preserve adverse scenes; they do not certify continuous overtakes, geometric clearance, every opponent, human difficulty, hardware refresh or performance. Exact image hashes and bounded observations are in per-route review files; request frame labels are not invented GPU timestamps.

This closes the obsolete driver-unavailable *observation blocker* and supplies current branch-aware native player timing/recovery evidence for AI-METRO-01. Shared production horizon/ordered search/real car bounds and physical two-oncoming-car city-entry/dense-city controls remain established by code/tests, not inferred solely from these images. Relevant current controls include `metropolis_and_hills_share_race_flow_while_legacy_valley_is_preserved`, opposite-line/clear-street/free-corridor cases and `metropolis_rival_physically_clears_two_solid_oncoming_cars`. Current [eight map/rig recovery cases](../recovery-native/current-eight-c801/README.md) and [check13](../standing-identity-main-c801/README.md) are separate evidence. Root must assess literal AI-METRO technical acceptance; no live tracking is edited here. Full human difficulty/combat/queue balance, all-field safety/progress,120carry and matched costs remain separate unresolved gates. No blanket AI/full-course-human approval is claimed.

## Provenance

Original wrappers/validator, before/after source/binary attestations, unique saves/settings/raw paths, clean inherited ROADDASH policy, exact case flags and process ownership are pinned. Route0 preserves its88e959 unrun proposal and the separately reviewed orchestration-only correction: signal shielding during owned cleanup and malformed-result JSON persistence; no game assertions/timeouts were changed. Both launches were explicitly authorized and polled, no auto-retry. World CPU build could overlap functional native; wall timings are not quiet game/FPS/GPU comparisons.

Huge original reports/native logs are lossless gzip with original-byte hashes; raw capture/performance folders remain intact. `MANIFEST.json` pins copied originals and generated assessments. No binary/vendor/art or bulk performance JSONL is duplicated. Earlier3ff full-route failures, D0 missing-horse captures, Cow whole-case failures and all unrun cases remain preserved elsewhere. No roadmap closure, new task or source/ASSETS change is made by this packet.
