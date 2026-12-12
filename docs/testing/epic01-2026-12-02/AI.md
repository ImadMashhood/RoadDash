# Epic 01 rival AI and combat — 2026-12-02

Scope: AI-ENGAGE-01, RFU-COMBAT-02 and the related race-first opponent
retention rules in issue #198. Inspected the existing Hills escape fallback,
paved escape target, traffic adapter and earlier physical/native evidence.

## Correction

`Mind::choose_nearby` reacquired the nearest candidate on every fixed tick,
overwriting `opportunistic_target` before the existing retention policy could
run. A nonfighter switched opponents during alignment when a closer rider
appeared, and lost a selected opponent when an overtake exceeded the initial
3.5 m acquisition window. That could interrupt the real strike windup.

Keep the selected nearby opponent through alignment and a short overtake:
both must remain moving, speed difference is at most 6 m/s, longitudinal
separation at most 8 m and lateral separation at most 4.5 m. These are intent
retention limits; actual strike geometry, timing, line of sight, damage and
physical traffic planning remain authoritative. The existing four-second
exchange timeout, race cooldown, incident responses, launch grace and five
persistent fighters remain intact. No player handling or physical rig changes.

The new target-continuity regression failed on the previous implementation:
the selected ID changed to 9 instead of retained ID 6. It passes with the
correction and also verifies release at the existing timeout. A second test
checks immediate rejection of downed, stopped and departed opponents.

## Verification

- `cargo test -p rr_core --locked rival_ai::`: 17 passed.
- `cargo test -p rr_core --locked escape::`: 7 passed.
- `cargo test -p rr_core --locked`: 180 passed, one existing ignored isolated
  CPU benchmark; doc tests passed.
- `git diff --check`: passed.
- Formatted the changed Rust file using Rust 2024 rustfmt. Integrated workspace
  checks and physical/native verification are recorded by the parent report.

No new assets, dependencies, external repositories, licenses or task IDs.
Changed implementation: `crates/rr_core/src/rival_ai.rs` only.

## Remaining gates

AI-ENGAGE-01 and RFU-COMBAT-02 remain open until ordinary-map attack/contact
frequency and full-course human fight/queue balance are demonstrated. This
pure regression is evidence of a concrete defect and correction, not proof
of full-course balance or performance. The existing physical authored-strike
and 20 m catch-up fixtures should run against the integrated tree.

HILLS-ESCAPE-RETRY-01 already returns `None` after an unavailable route, with
an existing pure regression. HILLS-VERGE-ESCAPE-01 already targets the paved
centre for an off-carriageway Hills rider, with the authored 831.19 m fixture
in `src/game.rs`. Neither is closed here: their reported-stop native replay
gates still require evidence. The existing paired traffic, launch, difficulty
and full-course acceptance requirements are retained.
