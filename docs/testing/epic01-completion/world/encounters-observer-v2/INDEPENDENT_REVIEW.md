# Independent observer-v2 stage and lifecycle review

The full plan remains failed: all 25 stages executed and 40 PNGs were acknowledged, but one capture lost readiness and one street-mount cycle was interrupted. Executed stage/shot counts are not acceptance passes. [independent-stage-cycle-review.json](independent-stage-cycle-review.json) retains compact per-stage/cycle counts and exact relevant observations from the bounded raw references. No source edits, build or native launch occurred during this review.

## Walker 160: no recorded actor-state transition

Every one of 148 one-Hz census samples records walker 160 active, with zero ragdoll parts and neither disable tag. Its request at tick 1633 is active with 20/20 target meshes loaded/visible, all scene flags true, 2824 scene roots and zero pending roots. Request-frame raw geometry additionally records 12933/12933 eligible visible scene meshes loaded. Acknowledgement at 1635 has 1440×900dimensions, matching neighbouring captures, but ready_through_ack=false.

The v2 record does not preserve which intermediate predicate changed. A transient global scene/material/stream readiness change, target visibility/culling change, or window/capture mismatch cannot be distinguished conclusively from this receipt. Neighbouring dimensions reduce suspicion of a sustained resize but do not prove the expected dimensions at every intervening moment. There is no evidence supporting a production knockdown/collision explanation for 160 in this run. A normal 18s disabled lifecycle could not disappear between all these one-Hz samples.

I opened `/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-encounters-observer-v2/captures/09-Hills-city-metro-walker-160-00.png`: it visibly contains the upright orange-clad pedestrian on a furnished sidewalk beside the street. This factual image observation does not erase the failed readiness chain or establish walking/contact/whole-city acceptance.

## Mounted 5: exact observed knockdown, genuine interrupted cycle

The fixed log records Mounted 5 active through tick 3185(elapsed 51.166058), inactive at 3186(elapsed 51.182724), and still inactive through the last of its 1500 measurement rows at 4124(elapsed 66.81646). Counts are 561 active and 939 inactive rows. While inactive, the hidden root follows physical ragdoll motion; its across-coordinate extrema cannot be treated as a standing patrol trajectory. The 1500 row cycle correctly fails uninterrupted_active and visible continuity, reports 1081 render visibility-gap frames, and lacks the −14m extreme(minimum −8.685m, maximum +14m).

The one-Hz census first observes down/15 parts/both disable tags at 3235(~51.999s), then restored/zero parts/tags clear at 4315(~70.000s). Capture source records already show active by 4267(~69.2s), consistent with ordinary 18s lifecycle recovery. No initiating collision pair, impulse witness or occupancy-blocker identity is recorded, so do not name a vehicle or infer false collision/stuck recovery.

The five capture request stage ages are 1,375,1643,1646,1649 ticks. The last three were delayed until naturally restored visibility; they are not the originally planned 750/1125/1500 quarter-cycle samples and cannot repair the interrupted measurement. I opened `/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-encounters-observer-v2/captures/17-mount-5-route0-6060-02.png`: it shows the restored upright mounted horse/cowboy beside the western street. It is neither an impact image nor proof of an uninterrupted full cycle.

## Remaining coverage and prospective observation-only change

Mounted 6 and 7 each independently retain 1500 consecutive active fixed rows, both ±14m extremes, motion both directions and zero visibility gaps: their full-cycle predicate passes. Mounted 5 does not. All other stage progression and screenshot counts remain in the compact summary; root owns broader image review and requirement closure. No human art/feel, animated-hoof, physical-impact or performance approval is inferred.

A minimal future diagnostic should store typed SceneStatus/GeometryStatus plus primary-window/camera identity/active/dimensions at request and only when they change before acknowledgement. Preserve the first lost-predicate bitmask and its tick even if readiness recovers; additionally record an explicit acknowledgement dimension mismatch when present. Bound transition records(e.g.16), retain an overflow count and first loss, and write compact records only. This is observation only: it must not change existing gate decisions, 8 ready frames, delays, physics, actor state, screenshots or watchdogs.

For independent coverage, a future opt-in exact stage-label selector may retain one existing factory/view case(e.g.mount-5-route0-6060), with the same single initial Race setup and all other production actors still present/active. Keep unchanged 1500 consecutive rows, ±14m extrema, active/visible continuity, shot offsets and existing watchdogs. No extra actors, resets after start, retries that hide failed intervals or watchdog extension. Label its report explicitly independent_single_stage with selected actor/route/station and new source provenance; always keep full_plan_completed=false in that report. A fresh global-clock context can differ from the failed full-plan timing and cannot be represented as a replay of the same collision or a repaired full-plan pass. Unknown labels should fail explicitly rather than silently selecting another case.

These are proposals only. The shared source is frozen for current checks; no diagnostic or stage-selection code was edited here. The original failed whole-plan receipts remain authoritative and retained.
