# Guardrail01/02 technical acceptance audit — 2026-12-03

No checklist row is closed by this report. The literal technical criteria for
RFU-RAIL-01/02 have current measured and native evidence; root owns the required
integrated-source checks and final checklist review. RFU-RAIL-05 and broader
human/full-course/hardware/performance requirements remain open.

Original README commit262852dd requires rail height/grounded feet with all-post
rays, geometry measurements and native close views (01), and practical openings
with physical foot return, intended-bike-footprint bidirectional sweeps and
native traversal (02). Neither original row adds human full-course or broad
hardware/performance approval. Those explicitly occur in RFU-RAIL-05; generic
pending text was later appended35af5fbe and copied across all guardrail rows in
3ca0e4af. [Exact history and source comparison](guardrail-native/registered-e504-seven/literal-source-audit.json).

| Original criterion | Independent evidence |
|---|---|
| Raised rails, every foot on actual ground through slopes | Current source1f80 workspace passes `placed_rails_have_grounded_feet_solid_terminals_and_clear_full_size_gaps`: every placed foot is checked against resident collider rays, independent road/shoulder rail height, terminal contact and turn-side placement. Valley support/reservation test also passes. |
| Useful intended foot/bike openings | The same real-geometry test sweeps capsule and full intended chassis footprint both directions through three positions in every useful gap. This is actual clearance coverage, not native bike driving through every opening. |
| Physical return without exceptional rescue | Both-side gap and maximum96m midrun foot-return tests pass through the real production controller; broader model/rig tests remain independently recorded. |
| Native close views and actual traversal | Fresh frozen Hills and Valley gap surveys each complete two real foot-controller crossings with zero rescues, four screenshots and positive grounded ticks. All eight PNGs were actually opened with `view_image` and inspected. |

[Current integrated test log](mounted-contact-integrated-checks/workspace.txt)
records the named tests as passing. The guardrail generator, survey, recovery
tests and pure policy are byte-identical between current main and the frozen
source used below; the new verification/hoof working-tree changes still await
root's coordinated integrated checks.

The fresh native identity is source1f80ac00, 1188-file manifest247f6f32… and
release binarye5041030…. Full hashes, original commands, clean environment,
source/binary/driver/wrapper before/after fences, native logs, JSON and file
references are in the retained [matrix](guardrail-native/registered-e504-seven/matrix.json).

| Fresh case | Result |
|---|---|
| Hills gap | PASS: 2 crossings,312 grounded ticks,0 rescues,4 PNGs,29 runs |
| Valley gap | PASS: 2 crossings,315 grounded ticks,0 rescues,4 PNGs,9 runs |
| Valley recovery | PASS: original fixed stages and two remounts,0 exceptional rescues |
| Hills west/default recovery | PASS: original fixed stages and two remounts,0 exceptional rescues |
| Hills east/default recovery | INTERRUPTED by external SIGTERM after7.85s; no completion receipt; not a gameplay failure or pass |
| Hills west/east baseline recovery | NOT RUN after the interrupted case; no retry |

The seven-case plan therefore remains **passed=false**:4 passes,1 interruption,
2 unrun. Its unknown-origin SIGTERM and original partial output are preserved.
The owned native process group was cleaned and verified empty before releasing
the exclusive window. The two completed gap surveys independently provide the
literal native traversal/close-view evidence for01/02; completion of all seven
additional recovery controls is not silently invented as an intrinsic01/02
condition. Later incomplete controls remain visibly incomplete.

The [eight-image review](guardrail-native/registered-e504-seven/image-review.json)
records each actual PNG/hash and observations: visible practical openings,
walkers on either side of the road edge, readable rails and supported post feet
with capped/flared ends in sampled close views. Every-post geometric coverage
comes from the physical tests, not a claim to inspect every post in the images.
[Retained files](guardrail-native/registered-e504-seven/retained-files.json)
are byte-identical copies of the untouched raw frozen-run evidence.

These are functional Linux technical checks. They do not approve whole-world
art, riding-height/full-course human usability, broader hardware or measured
CPU/GPU/FPS performance. No physical setting, production geometry, source
assertion, asset or original predicate was changed for this sequence.
