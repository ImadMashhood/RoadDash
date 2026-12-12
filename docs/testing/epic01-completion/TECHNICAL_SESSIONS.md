# Technical foundation session summaries

The current README rows RIGHTS-006/008/009 describe technical features. Their
literal criteria are met by the following evidence. Full exit gates retain their
separate criteria and remain open where unmet.

| ID | Existing requirement | Verified evidence |
|---|---|---|
| RIGHTS-006 | Workspace, CI, debug metrics, clean Fedora scene | Actual Linux/Windows builds, audits and eight feature jobs in ci-source3ff-final.json; completed exit0/no-ERROR City native recovery and1131 render/1130 fixed ticks with RTX3080/Vulkan in ai/handoff93-city-native/city-recovery-medium-summary.json and city-recovery-medium-smoke-metrics.json; Fedora renderer/audio initialization and completed native smoke in ../issue26-racer-ai/epic01-accepted-hills-recovery-high/native.txt. |
| RIGHTS-008 | Acceleration/brakes, two wheel rays, stable camera/turns | Current strict workspace passes dynamic_chassis_accelerates_and_brakes_with_two_supported_wheels, brake/reverse/solid-wall controls, either_full_lean_arrives_within_six_tenths_and_straightens_without_input, both-direction turn controls, fixed_simulation_matches_at_30_60_and_120_render_fps and interpolated_camera_is_finite_and_continuous_at_120_and_144_hz. |
| RIGHTS-009 | Lean, surface grip, three distinct presets | Current strict workspace passes lean/return, both-direction full-lean and real-adapter surface penalty tests. logs/simulated-soak-accepted.txt records all three actual numeric preset benchmarks and600 simulated seconds: zero-to100 times4.5833/4.15/3.9167s and distinct braking distances45.5197/44.5311/47.9238m. |

Current workspace receipt: [readiness-checks-retry/checks.json](readiness-checks-retry/checks.json)
and [workspace output](readiness-checks-retry/workspace.txt):645 pass, enabled#68
failure,4 ignored. The technical rows do not require a globally green CI matrix;
P01-011 explicitly does and remains open. Engine parity, matched performance,
external keyboard/feel/readability review, beginner completion and ten actual
rides remain separate open requirements. Simulated seconds are not human rides.
Windows hardware/controller scope remains excluded, not passed.

The referenced native/CI records are source-specific historical receipts;
current unchanged technical controls pass again. No new hardware, subjective
handling or release-performance certification is inferred.
