# Ticket consolidation — 2026-12-02

ADR222 replaces 143 work-package tickets with 16 phase epics plus the two
blocking bugs (#68 and #83). The epics own 390 requirement IDs; the blockers
own one each. Counts remain 260 verified complete and 392 open. No gameplay,
physics, asset, acceptance criterion or dependency is changed by this audit.

README remains canonical. Each open row points to its owning epic/bug; generated
TODO/progress follow that mapping. The tracked mapping retains every retired
package, its original project item, successor issue numbers and closure reason.
The previous mapping is preserved in commit 2052a98a and in the dated December 1
integration audit.

Superseded issues retain their body and discussions with a prominent replacement
notice. Their closure uses `not_planned` for consolidation, not `completed`;
requirements remain unchecked in the replacement epic. Old project cards are
archived rather than deleted. The two blocking bugs stay separate and open.

## Verification

Read-back verified **18 open issues, 18 active Project 2 cards, 141 closed
consolidated issues and 141 archived historical cards**. All old issue bodies
match their originals plus the replacement notice; comments are retained.
The project description and Phase/Execution fields match the new organization.
GitHub collection indexing lagged behind individual issue records during the
update, then converged to all 18. [Receipt](github-receipt.json).

All 652 README requirement IDs, checkbox states and acceptance text are unchanged
from commit `2052a98a` after excluding the ticket-link substitutions. Counts remain
260 verified and 392 open. TASK_PLACEMENT is unchanged; no new task IDs or
requirements were introduced. ADR222 records the organizational decision.

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --locked --all-targets -- -D warnings`: passed.
- `cargo test --workspace --locked`: app library reported 560 passed, 2 failed,
  1 ignored; later workspace targets did not run after the failing library.
  The same two existing failures remain open as #68 and #83:
  `biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded` and
  `world_gen::metropolis::geometry::tests::standalone_static_chunks_keep_contact_ccd_and_support_trajectories`.
- `cargo build --locked`: passed.
- `PYTHONPATH=tools python3 -m unittest tools.test_roadmap tools.test_performance_profiles tools.test_performance_ui_prompts`:
  22 passed. An initial invocation without `PYTHONPATH=tools` could not import
  the two performance modules; the corrected invocation passed.
- `python3 tools/sync_progress.py --check`: passed.
- `python3 tools/audit.py`: passed declaration/hash audit: 576 dependencies,
  295 runtime asset records, 30 reference observations; not rights clearance.

[Clippy](clippy.log), [workspace tests](tests.log), [build](build.log),
[Python tests](python-tests.log), [audit](audit.json).
Native smoke/performance testing was not repeated for this documentation and
tracking change. No game, engine, assets or physical settings changed. No new
external research or media was imported. Hardware, full-course and performance
acceptance remain open. Next work is the prioritized bug/phase checklist; no new
implementation part is started automatically.

## Publication

The focused `codex/consolidate-roadmap-tickets` branch records this audit and
mapping. GitHub issue/project writes above were verified directly; commit/PR
publication is reported separately after Git confirms it.
