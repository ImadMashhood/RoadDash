# Support-order experiment: rejected

This archive preserves a private, controlled old-policy/candidate differential. No candidate production code was applied. Both builds succeeded and each executable ran exactly five matching tests:

| Requirement | Old policy | Reordered support cache |
|---|---|---|
| Supported captured upright geometry can reach a collision-clear neighbor | FAIL | PASS |
| Unsupported airborne start with an eligible nearby platform stays rejected | PASS | **FAIL** |
| Missing original support ray stays rejected | PASS | PASS |
| Shared floor/wall stays solid | PASS | PASS |
| Existing captured Valley interlock remains blocked, with no rescue/pose writes | PASS | PASS |

Both suites exit101; neither is an all-green acceptance receipt. The candidate is **vetoed** by the airborne control. Its only production-code difference saves the original upward-normal ray before the unchanged1.6m candidate height guard. No offsets, candidate limits, origin arithmetic, collision policy, physical specs or forces changed.

The exact16 owned collider shapes/poses and own-wreck compound come from the source3ff Metro1 terminal log, whose path and SHA256 are preserved in [metro-upright-snapshot.json](metro-upright-snapshot.json). Floor, small sole-support pads and raised sidewalk are explicitly CONTROLLED geometry. Complete native terrain, foreign collider10922 shape and actual native contact observations are missing. Fixed snapshot parts test admission geometry, not natural settling or completed physical recovery. Therefore the controlled positive is not an exact native-replay success or proof of a safe production correction.

[RESULTS.md](RESULTS.md) and [PLAN.md](PLAN.md) retain the original private report/plan. [execution.json](execution.json) records exact commands, exit codes and binary hashes. Raw old/candidate test and build logs retain both failures. [candidate.patch](candidate.patch) and [controlled-tests.patch](controlled-tests.patch) are research artifacts, **not recommended changes**. Standalone source is stored as `.rs.txt`; no binary is committed. [ARCHIVE.json](ARCHIVE.json) hashes the copied evidence; original `/tmp` paths remain verbatim provenance and need not remain available.

Read-only next-evidence design is in [CONTACT_OBSERVATIONS.md](CONTACT_OBSERVATIONS.md). No additional policy implementation or tests are authorized or claimed by this archive.
