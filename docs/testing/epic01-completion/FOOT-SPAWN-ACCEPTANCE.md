# FOOT-SPAWN-01 acceptance audit — 2026-12-03

Decision: **met**, using its original production-placement and crash/run/remount
criteria. This does not promise universal recovery from physically trapped rigs.

| Original clause | Actual evidence |
| --- | --- |
| Reproduce actual invalid production placement | `real_closed_building_interior_is_rejected_while_its_roof_is_unchanged` uses the resident Metropolis envelope and production placement adapter. It demonstrates the old surface-only capsule test accepts the hollow interior; current placement rejects it. |
| Retain safe origins and roof/car support | Same test retains exact roof-origin bits; `car_roof_support_keeps_the_exact_original_standing_origin` retains car-support bits. |
| Bound nearby search, preserve solid walls | Production uses finite `rr_core::recovery::standup_offsets()`, existing candidate height limits and actual full-volume/prone route checks. Near-wall/shared-floor/low-ceiling/deep-penetration and own-wreck later-feature negatives remain enabled. |
| Explicit deep-invalid handling, no silent wreck teleport/indefinite recovery | `production_falling_inside_closed_building_ends_explicitly_without_wreck_teleport` executes actual recovery to RecoveryBlocked/Finished, preserves wreck and torso transforms, and tests reset cleanup. Captured16-part Valley interlock separately verifies actual terminal timing/no rescue. |
| Real-world closed-envelope/near-wall/roof/car and crash/run/remount verification |35 focused production placement/support controls pass, followed by eight fresh City/Valley/Hills/Metropolis native cases with both rigs and original assertions, natural exit0/noERROR/stable hashes. |

[35-control receipt](recovery-contact-candidate/targeted-pass.json) preserves
original17 and archived5 controls plus contact-qualified support, stale/wrong
owner/own-wreck/moving/airborne/unforced-gap negatives. The
[rejected simple support-order experiment](recovery-support-order/README.md)
remains rejected; its controlled pads are not misrepresented as a full native
Metro replay. The accepted correction instead qualifies actual current Dynamic
foot support and retains the unsupported airborne rejection.

[Eight-case native matrix](recovery-native/registered-matrix.json) binds source
commit1f80ac00, source manifest247f6f327838860290efd09d99aef1fa27055bd3297708587633944c37af7049
and binarye50410304784ca4e60079c6bb53e668ef54ef14430bc952f395931cdfe7daf40.
Each case retains its own execution/native receipt. These are independent
moving crash/run/remount controls; no newly invented native branch counter is
required by the original acceptance wording. They do not erase earlier City
failures or certify every possible unsupported/interlocked state.

Only FOOT-SPAWN-01 closes in this audit. Mounted contact, full world-plan,
animated-hoof, performance and human-feel acceptance are independent.
