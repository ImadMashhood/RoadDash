# Triangle/cuboid closest-query correction — ADR257

Status: private software gates passed; the one-line correction and permanent
seven regressions are integrated for coordinated main checks. Main full checks,
Windows and actual-world native acceptance have not yet run on this source.
No requirement is closed by this archive.

The original animal pilot failed conservatively during setup, with no runtime
ERROR: a nonlinear cast of the accepted bike compound above original Hills road
returned Converged at2^-20. Recreating the unchanged production road chunk5980–6060
(130vertices/128triangles, original rebasing) exactly reproduces the native
triangle121 hit, witnesses and normals. Direct child casting also reproduces it.
This excludes the compound flattening/binding wrapper as a necessary cause.

The default Triangle/Cuboid closest-pair specialization projects one supporting
vertex onto the other shape. Its returned pair need not be globally closest when
a face has multiple equally supporting vertices. The resulting tilted direction
is not a separating axis. Nonlinear bisection keeps min_t0, reduces max_t to2^-20,
and reports no-progress as Converged. The separately rounded public SAT requery
cannot establish which exact native face branch won. No conclusion here relies
on finite sampled clearance as a reason to ignore a hit.

ADR257 redirects that single default-dispatch call to existing support-map GJK,
already used by reverse-order dispatch. The specialized upstream routine remains
unchanged. No shape, filter, Ground rule, tolerance, body value, CCD flag or solver
setting changes. `PROVENANCE.json` records the exact source, archive/license and
fixture hashes. The permanent fixture is independently authored RoadDash source
geometry and captured accepted collider poses, without imported art/media.

Private evidence:

- Identical original5 microcontrols: old2pass/3fail; corrected5pass.
- Expanded7 controls pass after a forced fresh dependency build: exact road and
  compound, reverse winding, zero/small yaw, origin/large-coordinate rebasing,
  thin triangles, true descending/rotating hits, initial overlap, touching,
  margins and argument symmetry.
- Actual application backend captured-query test runs1 and passes, then all7
  embedded controls pass. Frozen app SHA256
  `fb2b0cfcb47c89f2695a11a5c86df6acd796d4f6eb3260df4818937a44e74529`.
- All original21 biomechanics tests pass, each exact filter running1. WallHigh
  remains enabled: High anchor0.0012447992m, limit excess0.00742501rad, finite,
  all16sleep. No existing assertion was edited.
- Paired18 finite; all9 baseline rows exactly match the frozen reference in every
  non-timing JSON field, including signed-zero serialization.
- Fresh current-query control84 versus corrected-query84: zero row changes and
  no new/worse failures. Eight preexisting capability-negative geometry rows
  remain failed. These fixed obstacles are Cuboid, so this is not TriMesh-world
  native parity. Both Modern and the existing certificate modes are retained.

Failed harness attempts are preserved: tmpfs exporter link SIGBUS; four missing
read-only include fixtures; initial instrumentation macro import errors; and
an expanded run that reused an old-policy artifact after a copy preserved an
older mtime. The subsequent fresh build and actual app behavioral witness prevent
that stale result from being called candidate evidence. No criteria were changed.
`README.txt` is an earlier private staging note; execution/comparison receipts
and this status supersede its pending labels.

Compiler dependency transcripts and binaries remain in owned output/tmp paths,
with selected compiler artifacts, hashes, complete test output and geometry here.
`ARCHIVE.json` indexes this compact archive. No native, performance, hardware,
commercial asset-rights or whole-course recovery claim follows from these tests.
The separate City linear Cuboid/Cuboid true-intermediate-hit capture is not this
triangle specialization defect and is not claimed fixed.

Main combined-check continuation: fmt/Clippy passed and workspace685 tests
passed; one old diagnostic test still required the pre-fix false hit to recur.
The failed receipt remains in `query-integrated-checks/workspace.txt` and its old
source is retained in gitb35f1f0153. The same frozen-road test now requires EVERY
nonlinear and linear segment at60/120km/h to be clear, explicitly counts positive
expected/query counts, retains all Ground and the same full-body/filter, and
checks a real downward linear Ground crossing for each speed. Failure diagnostics
remain bounded but queries no longer stop after three hits. The adjacent real
Ground/wall safety test and all production code remain unchanged. This stronger
regression has not yet been run; coordinated recompilation is required.
