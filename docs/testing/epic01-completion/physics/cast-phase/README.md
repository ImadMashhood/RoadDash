# Observed winning cast — unchanged #68 remains failed

This is a separate curated summary of [the full cast trace](../../readiness-focused-checks/cast-trace.txt). The earlier [serial-phase trace](../serial-phase/anchor-trace.txt) is preserved unchanged. No physics correction or threshold change is claimed.

The source/binary/command receipt remains [execution.json](../../readiness-focused-checks/execution.json). This cast run used binary SHA256 `8c631527305cc69f8fc4f0db1ffc27c120e7b89e8fe8aff378a6d071fa5eb37c`. It executed exactly one original strict Wall/High test and retained exit101 at the unchanged high-ejection0.05m assertion. Other focused cases in that execution receipt have their own actual outcomes; this summary does not relabel the combined run as green.

## Correlated observation

The parser found two following-peak-delimited scenario segments,223 phase records, no parse errors, no missing four-phase records and no observed truncation. This exact sixteen-body fixture follows the installed CCD mapper's serial-under64 path; parallel sweep workers are outside this diagnostic's scope.

| High, fixed67 / adapter substep3 / inner pass1 | Anchor error |
|---|---:|
| Incoming current pose |0.00003597959m|
| Solved next pose, before CCD |0.000026912756m|
| Next pose, after CCD |0.16175804m|
| Committed current pose |0.16175804m|

The sole accepted/winning query is **cast2**: body16/right-foot collider16 against collider0, a Fixed Cuboid with identity rotation at `(0,-0.5,0)` and user_data4294967268, matching the lab's fixed ground box. The actual existing proxy query reports:

- `status=Hit`, `pseudo=false`, initial maximum fraction1.0, allowed linear slop0.005m.
- fraction0.39739984 (f32 bits1053521918).
- averaged world hit point `(0.08545154,0.0020924807,75.74793)` and separating normal `(0,1,0)`.
- witness defined by the query status and finite. This is **not** a Failed/root-finder-last-safe result.

Raw lines216–221 separately identify the queried pair/actual target pose, returned output, accepted solid bound update1.0→0.39739984, final per-body winning pair and changed-pose clamp. The parser matches output/update/winner/clamp fractions by identical f32 bits, not a numerical tolerance. Foot Z changes75.96262→75.796875 along with its rotation. The selected parent body11 has no accepted solid candidate and stays at fraction1.0.

The prior query **cast1**, at adapter substep2, uses the same foot/floor pair but reports `Separated` at fraction1.0. Its point/normal are undefined by that status and must not be interpreted as a real zero-position witness; it causes no accepted update or clamp. Wall's selected ankle has no cast or clamp records at this window and stays within approximately1.6e-6–2.4e-6m.

This serial phase difference directly identifies the executed per-foot clamp as the source of this recorded peak-position jump. It does not independently validate the proxy's Hit geometry, establish an engine repair, or justify a compatibility promotion. The joint was nearly closed after the complete solver/contact pass. Nonzero normal contact impulses exist there; zero recorded tangent components and separately nonzero warmstart tangent values are not an independent reconstruction of friction work.

## Evidence and parser limits

[cast-summary.json](cast-summary.json) retains every raw phase row, original line number, peak snapshot, stage table, cast query/output/update/winner and matched clamp. [parse_cast_trace.py](parse_cast_trace.py) uses [parse_joint_phases.py](parse_joint_phases.py) without altering the older archive's parser/log/summary. Its semantic checks verify the actual unique matching output/update/changed clamp and Hit label; they execute no physics.

Reproduce the text-only summary from the repository root:

`python3 docs/testing/epic01-completion/physics/cast-phase/parse_cast_trace.py docs/testing/epic01-completion/readiness-focused-checks/cast-trace.txt -o /tmp/cast-summary.json`

No test, native or compiler job was launched by this parsing task. Baseline11/full18-row gated comparison and all38 safety guards are not newly verified here. The original failure and prior rejected compatibility/safety findings remain binding. Mesh/general-world geometry, parallel worker casts and causal events outside this selected tick/endpoints are not captured. [manifest.json](manifest.json) hashes the curated files and source receipts.
