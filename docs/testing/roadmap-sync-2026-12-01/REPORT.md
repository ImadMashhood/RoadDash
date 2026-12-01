# Roadmap and GitHub reconciliation — 2026-12-01

## Checklist audit

README is the single live checklist. Completed tasks remain collapsed under
Part 00; Part 01 is expanded and later phases are collapsed. Duplicate Part
00/01 summary rows and stale single-course/frontend/migration descriptions
were corrected. `TODO.md` and `docs/PROGRESS.md` are generated views.

- UI-MENU-MOTION-01 is verified by the existing 22-stage native walkthrough,
  viewport/motion captures, outcome-art regression, static/reduced-motion path
  and registered runtime media. Wider production-art approval stays UI-02/05.
- RIDER-STOCK-01 records the requested restoration: shipped model selected,
  generated preview disabled, stock-rider native capture and differential
  physical/recovery controls retained.
- ART-LOCAL-PREVIEW-01 remains historical completed review, not promotion of
  rejected output. MENU-RIDER-01 and the native-motor candidate are deferred.
- REG-RAGDOLL-01 and REG-STATIC-01 record the two remaining physical parity
  failures. No check is ignored and no assertion/accepted physics was weakened.
- Other partial/human/full-course/platform acceptance gates remain open.

Counts: 260 verified complete; 392 open; 652 stable requirements total.
All historical stable IDs remain present. Task placement and summary counts
are synchronized with README.

## Integration and publication

The local work was preserved in a named Git stash before reconciling the four
new origin/main commits. Latest user intent (stock rider and current gameplay)
was retained in overlapping files; unrelated upstream changes and history were
preserved. No branch history is rewritten. The recovery, combat, menu, sound,
start/finish and measured performance work is included in the integration.

Rejected/local-only generated model outputs, restricted review images and
unverified soundtrack media stay local. Reports describe the archive rather
than link to unpublished model artifacts. Shipped polished artwork is in the
registered runtime asset ledger. No new external code/media was researched or
imported during this audit.

## Verification

Strict formatting and workspace/all-target Clippy passed. The application test
suite now reports 560 passed, two failed and one ignored. The previous cinematic
failure was a stale fixture: it now explicitly enables the optional flyover
whose display bikes it tests. Default polished menu behavior is unchanged.

Remaining failures:

- `biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded`
- `world_gen::metropolis::geometry::tests::standalone_static_chunks_keep_contact_ccd_and_support_trajectories`

Further checks, GitHub mapping/project receipts and merge result are recorded
below when completed. Native current-source evidence from the earlier graphics,
crossing and all-map performance reports remains linked in README; no new
performance or hardware acceptance is inferred from this documentation pass.


## Final local checks

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --locked --all-targets -- -D warnings`: passed.
- `cargo test --workspace --locked`: 560 application tests passed, two tracked failures, one ignored. No checks were weakened or skipped.
- `cargo test --locked -p rr_core -p rr_content`: 178 core + 60 content passed; one existing core ignore.
- `cargo build --locked`: passed.
- `python3 tools/audit.py`: passed; 576 dependency declarations, 295 runtime records, 30 reference observations.
- Fresh integrated debug native Hills and Metropolis recovery smoke exited successfully.
- Fresh native frontend smoke exited successfully; the walkthrough report, main/rider screenshots and native recovery metrics are retained in `native/`. Full raw captures remain local; these are not performance benchmarks.

## GitHub tracking

Created a dedicated private RoadDash Project 2 (the pre-existing Project 1 belongs to a different app). Linked the RoadDash repository. Group related remaining IDs into work-package tickets rather than duplicate existing issues. Every open README row has one owning ticket, with the complete acceptance text and evidence retained. `docs/roadmap/GITHUB_TRACKING.json` preserves the mapping and project metadata; local tests prevent missing/duplicated ownership.

Project API behavior was checked against [GitHub's primary Projects reference](https://docs.github.com/en/graphql/reference/projects). The GitHub connector creates/updates issues; authenticated GitHub CLI handles Projects, which the connector does not expose. Project status and merge receipts are finalized after read-back verification.


## Verified project and publication handoff

All 392 open IDs have exactly one owning work-package issue: 129 new issues (#68–#196) and 14 reused issues. All 143 project items were read back with their expected Status/Phase/Execution values. Initial Status is Todo for all 143; execution priorities are Deferred: 106, Now: 7, Queued: 30. The dedicated [RoadDash Project 2](https://github.com/users/ImadMashhood/projects/2) is private and linked to the public RoadDash repository. Existing project 1 is unchanged.

All 14 reused issue bodies retain their original context in collapsed history and expose the current remaining requirements; verified historical checkboxes are collapsed. The two current regressions are labeled bugs. Local consistency checks pass (12 Python checks), and README/progress/TODO/placement/issue ownership agree. Check output and summary are in `checks/`.

Commit, push and merge are performed through the audit branch and its associated pull request. The two pre-existing physical regressions remain enabled; passing documentation/native checks do not imply a green complete CI suite or release sign-off.
