# Private bounded straight-departure candidate

Ready for coordinator review, not applied to main. CPU/Cargo window released after attempt10. No native/GPU, performance, roadmap closure, GitHub, asset, physics or recovery changes.

`production.patch` touches exactly five files: `src/game.rs`, `src/game/driving.rs`, new `src/game/oriented_escape.rs`, `crates/rr_core/src/escape.rs`, and new `crates/rr_core/src/escape/oriented.rs`. `git apply --check` against main and private rustfmt syntax/format checks pass. Main base files match frozen1194-file8f12 source pins. Arc profiles/radii/odometry, forced-radius APIs, private test-driver hooks and controller study installation are absent from this patch. They remain in the private evidence archive.

## Actual qualification and retained failures

All executed receipts preserve before/after main and private source fences. Main stayed `8f12e67c05d670e6ecabc62bb6486225e4a809c0203f8e7728624a5568cd884b`. Raw runs, changed-source archives, complete per-fixed-tick physical rows and exact source hashes are retained in `private-qualification-evidence.tar.gz`, with `run-index.json` for navigation.

- attempt01: three original pure profile tests passed. These are historical arc tests, not the new cleaned State tests.
- attempt02/03: compile failures retained (missing read-only art inputs/two Result predicates, then private test-resource visibility). No physical conclusions.
- attempt04: initial prediction-band fixture failed its positive-gap contact premise before the guarded-admission assertion. No guard success claim.
- attempt05: direct named role0 contact at7rows/.04632m. Candidate trajectories reached22m safely, but normal AI cleared profile state every tick: all96profile rows had zero stored travel. Explicitly not retained-arc proof.
- attempt06: broad arc adapter failed stopped-semitrailer queue;25/26original racer controls passed. Failure remains and broad adapter is rejected.
- attempt07: corrected private test ownership only; retained32m/default and16m profiles actually advanced11.688m/5.844m and handed to the live point goal, reaching22m at393/386rows with all support/health/finite/norescue/contact/overlap/bounds/driver checks satisfied. Broad queue failure still disqualifies that implementation.
- attempt08: deliberately scoped straight departure, predeclared before execution. Direct control reproduced named role0 contact at7rows. Candidate reached22m at387rows (93departure rows); both wheels supported every row, healthy100/finite/norescue, zero actual nonGround contacts and zero full-shape overlaps, original bounds and driver contract satisfied. Actual production vehicle/controller and Hills+city factory geometry; this is not a whole-world native replay.
- attempt09: corrected band fixture derives wall placement from actual post-Countdown backend AABB. Raw geometric cast is None; actual positive-gap contact exists inside current prediction distance; guarded admission rejects. PASS.
- attempt10: all26original racer AI controls PASS, including stopped semitrailer, wall/trap, resident-wall insertion, reverse handoff, traffic, combat and pace cases. No assertions weakened.

Compile/native concurrency was explicitly authorized by root during the later private compile; `scheduling.json` retains that scope. Wall time is not performance evidence. No private native execution occurred.

## Policy and packaging delta

Only positively queried turn obstruction can introduce a straight departure. An initially clear original turn returns original `go` unchanged. The new departure uses the original <=3m forward chord, actual full backend shape against all solids/Ground, raw zero-distance continuous casts plus an additional query-only guard derived from actual integration prediction distance and contact skins, existing wheel support rays, and the existing goal/65m/+22m bounds. It holds actual heading while using unchanged escape throttle/braking/controller response. Each fixed tick rechecks; handoff requires the full live point-goal rotation plus blended chord and support to qualify. No strafe, waypoint injection, yaw/force tuning, body pose/velocity writes, Ground exclusion or broadened chassis dimensions.

Pure State now stores just full owner identity, goal and departure flag; owner/goal/reverse/no-goal/lifecycle transitions clear it. Existing final-goal observers retain their original meaning; the adapter uses the next waypoint.

The final packaged source is intentionally NOT claimed compiled or physically tested. It removes unused arc APIs/test hooks and adds explicit active-query-loss failure handling: missing backend/invalid contact parameters/invalid direction/unsupported or unqualified turn query brakes and holds an existing departure, rather than silently resuming an unchecked handoff. An original inactive action retains original behavior. New focused pure reset/query-loss/math negatives and runtime missing-body/unsupported-guard negatives are included but UNRUN pending coordinator checks.

`scope.json` proves byte-identical tested `guard_shape`, `motion_clear`, `positive_obstruction`, `supports`, turn-angle helper, and entire admission tail from original chord through handoff. The only admission behavior delta from tested simple source is the explicitly described unavailable-query handling. The tested band test is retained in the production module unchanged.

## Remaining gates and risks

Coordinator must compile/check the exact cleaned source, run its new negatives and all original controls, then run the original whole-world native verge observer with loaded captures/roster/traffic/content and unchanged criteria. No claim of exact historical replay: capture first sampled active731, prior716inactive; activation tick itself was not stored. The authored physical obstruction and historical fields retain their existing distinction.

Static query certification does not predict future actor motion or every actual controller trajectory. A current brake command preserves inertia and cannot promise immediate stopping. Wheel support samples retain existing3m spacing; no new support tolerance was introduced. Contact parameter scanning is once per admission call over current colliders and has no performance qualification. Existing full-world, combat/recovery, human balance, hardware and performance gates remain where originally required; no new IDs or closures.
