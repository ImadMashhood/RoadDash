# Private SoftCcd-field heap: safety veto

This preserves a private, unpromoted experiment. Main runtime was unchanged. The private base predates final cached-pavement/public-type fixes; these are not main acceptance results.

The first harness attempt panicked before heap execution because `RigidBodySet::iter_mut().find` cleared the modified-body list and lazily restored only visited bodies. `selector-api-repair.patch` changes only lookup to immutable iteration plus `get_mut`. The failed source and raw output are preserved.

The repaired executable produced all 42 rows: 19 original fixtures per mode plus two existing hook/group cases per mode. Every candidate row entered the heap, with no Modern fallback. Stock-clear chassis depth worsened from 0.011676m to 0.029233m and spinning-corner depth from 0.017810m to 0.033985m, exceeding the unchanged 0.02m guard in both automatic and bullet tiers. The preexisting bullet dynamic-target failure also worsened (0.044589m to 0.076157m fixed depth). This is a genuine veto despite the original application 21 controls passing. Sensors/hooks/groups and three moving-target adversaries passed; no measured added energy. All raw rows remain in `guards-selector-repair-rows.json`; see execution JSON for binary/source hashes and commands.

Paired18/all9 baseline comparison was NOT RUN after the hard guard failure. No threshold, geometry, rig, CCD flag, solver constant or production code was changed to excuse this result. No binaries are archived here. The separate-component factory failure remains in the parent archive.
