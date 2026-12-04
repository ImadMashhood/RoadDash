# CPU-qualified passive Metro stop observation

**Frozen metadata-v2 source:** e22170d6b393944bcc9fdd7261a54b2df6825b3939301b400c3c836bc0954363 (1211 canonical files).

**Frozen binary:** e135a34ba5b6ddcbc12d6f839e048b03f59804f27264ec97301854d8b7059d9c, at qualification-candidate/road-dash and cpu/frozen-v2/road-dash. No native run occurred. New GPU authorization is required.

Source/binary attestation: final-binary-attestation.json. Exact compiler, command, source, signal and log receipts: final-build-receipt.json and numbered attempt folders. Actual dry original-helper preparation: diagnostic-preparation.json. Original route1 command: diagnostic-command.json; only append --execute after Root handoff and fresh-label check. The helper explicitly adds both observation flags inside its cleaned environment; existing36000 frames/1800s child/1850s outer limits and all original assertions remain.

## Executed results

- V1 strict whole-workspace/all-target Clippy and cargo fmt passed.
- Full rr_core library:238 passed,1 original ignored.
- Game suite:128 passed, including actual driving/admission fixtures,26 racer AI tests and2 new observation tests.
- AI work suite:11 passed, including enabled/disabled observation preserving actual memo/segment callback sequence, outputs and logical counters.
- Racer AI26 was also run separately; it overlaps the game suite and is not added as unique coverage.
- Models13, biomechanics25 and recovery62 passed, including actual body/joint/180-tick differential, crash/run/remount, bounded ragdoll and temporary-body standing/retirement tests. These are actual default-off physical fixtures, not just source regex checks. They do not establish old-binary/full-state bit parity or native outcomes.
- V1 locked release build passed and is preserved separately in frozen-v1 (a88e482e... binary/81515cfc... source).
- Root then requested four read-only Body fields: enabled, mass, actual world COM, actual local COM. The separate metadata-v2 overlay changes only JSON getters; no struct layout, decision, query, pose or force.
- V2 fresh strict Clippy,2 focused observation tests,13 actual model differential/recovery tests, fmt and locked release build all passed. Broader V1 suites are labeled V1, not falsely called rerun on V2.
- Three synthetic helper preparation/default-off/wrong-mode controls passed. A real fresh-source/binary-fenced preparation also passed without --execute.

The six authored controls are contained in the core/game/AI-work suites above. No new ignored tests, altered assertions or acceptance margins were introduced.

## Preserved failures and mechanical fixes

Initial preparation counted7757 alias-expanded paths with followlinks=True. It failed before copy/build. The corrected4487 backing-reference inventory separately preserves alias targets; no distinct media was dropped. Baseline1209 canonical and derived915 vendor/crates subset are distinct from the1223 archive/auxiliary inventory.

App compile002 failed because animation::Pose lacks Debug. Its existing public fields are now serialized explicitly; private planting/normals are labeled unexported. No animation source/layout was changed. App003 then passed its2 controls with a private-interface warning. A hidden public diagnostic type re-export fixes that API visibility without changing default resource installation.

Strict Clippy failures004/005/006 identified a collapsible observation-only guard, helper item after tests, and test-only tuple complexity. These were repaired without changing policy. Attempt007 repeated unchanged source because the first repair script's pattern assertion prevented its edit; this duplicate failure is retained. Attempt008 and later V2 strict Clippy pass. All receipts retain source fences and no received signals.

## Source/media/package provenance

Original c801/d49 and its copied baseline executable remain unchanged. Original1209 canonical files, derived915 vendor/crates files and4487 immutable art/assets entries hash identically before/after qualification; candidate media match. Proof is in frozen-v2/fences.json. The initial d701 proposal and fixed-stride predecessor remain immutable. The qualification copy contains only the reviewed nine files plus mechanical API/style and requested metadata-only deltas. Helper changes are separately hashed, outside the compiled canonical census.

Sources and targets are CoW copies. ROOT Cargo target was never used for execution/writes. Read-only copying of its completed d49 release subtree was separately authorized and fenced, with distinct inodes/no hardlinks. Debug custom SDK packages were forcibly rebuilt only in the owned target from the actual candidate paths; source vendor bytes were never touched. Actual Cargo logs and package-fingerprints-before-final-release.json distinguish rebuilt debug packages from qualified release-cache reuse. Reuse is not called a fresh rebuild or proof by package name alone.

Compiler is Rust1.97.1; default c801 features/flags, RUSTFLAGS unset, jobs1, incremental0. No dependency/lock upgrades. No main source/vendor/content/ASSETS/checklist edits. No performance, hardware, human feel/art, exact replay or checklist closure claim.

## Observation limits

Only exact actual actor/route/sites are watched. Retention max9/3 per actor merges first-state, actual-search and actual safe-misalignment/rejected-admission milestones; watching is bounded to1200 ticks/calls per actor. No ai_trace_next, extra decision casts, held/cache bypass, actor reset, clock manipulation or prewarm. Transient watch formatting has cost; this is not a performance-neutral or quiet workload. Postphysics recomputation is separately labeled and counted. Missing/expired/unobserved milestones, truncation and omitted events remain unknown. The source is qualified to collect evidence; it does not fix or explain an unobserved stop.
