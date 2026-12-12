# Hills city source identity audit

**Partial source audit; RFU-HILLS-05 remains open.** No Rust factory execution or native observation is claimed here. The translated calculation gives 54 corridor candidates, 27 historical retained and 14 current retained, contrary to the historical prose's 28. Only four calculated retained IDs overlap; matching a rounded half-count does not establish literal prior-ID retention.

- [Report and limits](REPORT.md): ordered candidate/retained lists, literal alternating comparison, manifest/policy separation and next proof.
- [Exact source pins](pins.json): historical baseline, density commit and current worktree file hashes.
- [Exact manifest facts](exact-manifest-facts.json): all 480 ordered IDs/positions unchanged; only five crossing endpoint fields changed.
- [Exact manifest ID lists](exact-manifest-id-lists.json): original ordered manifest IDs, without copying full world source blobs.
- [Candidate pipeline equivalence](candidate-pipeline-equivalence.json): identical relevant source methods, corridor/near prefix and source positions/traffic paths. Historical projection-cache/test changes do not change the inspected sampling methods.
- [Translated comparison](comparison.json) and [identity table](calculated-identity-table.csv): calculated selections, intersections and differences. These are explicitly not a native/Rust receipt.
- [Reproduction script](audit.py): Python/git/JSON only, executed for this audit. Its output is deliberately rooted under `/tmp/epic01-city-identity-audit`, where it materializes the large pinned inputs. It never edits runtime sources or compiles/launches the game. Constants identify the original workspace and source refs; repin the candidate if either source changes.

The next step is a direct same-thread current Rust factory trace, followed by the historical integer selector over its real candidates after reviewing the exact source equivalence. The proposed cfg(test)-only hook is under `/tmp/epic01-city-identity-rust-hook`, not applied to the repository. No historical engine compilation is needed. The hook must report the unmet comparison rather than assert that RFU-HILLS-05 passed. Native actor identity/loaded-image evidence remains independent.
