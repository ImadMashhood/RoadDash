# Parry 0.31.1 local repair

Source is the published parry3d 0.31.1 crate, archive SHA256
`7b626edc0b497dba4bdf6e1e0797895294ed9f61dac2bd28cb5d34d37ad2ca7e`. Its declared license is Apache-2.0.
The packaged crate omits a license file; LICENSE contains the unchanged standard
Apache 2.0 text already shipped with Rapier. Cargo authors/source metadata remain.
The published VCS metadata has dirty=true; this is not asserted to be a pristine
checkout of the recorded commit.

Three tetrahedron-face assignments in query/gjk/voronoi_simplex3.rs use the
existing preserving swap operation so previous-simplex witnesses remain valid.
ADR257 additionally redirects the default Triangle/Cuboid closest-point query
to the existing support-map GJK routine, already used in the reverse order. The
specialized one-vertex projection can return a nonclosest witness pair whose
direction is not a separating axis; the nonlinear consumer may report a spurious
Converged hit. The specialized upstream implementation is retained unchanged.
Exactly two library source files differ from the published crate: this
dispatcher and the three-face previous-simplex repair. No query tolerances,
geometry, solver values, CCD flags or dependency versions change.
Unused example/test/bench target tables
are pruned from the normalized manifest; library, features and dependency tables
are unchanged. Examples, external test payloads and benches are not distributed.

See ADR255/ADR257 and docs/testing/epic01-completion/physics for the original query,
three-face regressions, same-version source comparison and acceptance receipts.
