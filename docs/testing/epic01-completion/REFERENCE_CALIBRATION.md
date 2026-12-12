# Bounded reference calibration and caller arithmetic

Scope: CRASHREF-004 / V2-01-007 / P03-020. These additions are comparison-only
pure rules and optional authoring/oracle tools. The accepted live handling,
crash routing, initial conditions, traffic controller, passive rigs and recovery
remain unchanged. This does not complete original handling or trajectory parity.

## Data access and provenance

The exact previously verified user-supplied disc is available locally at
`~/.local/share/roaddash-reference/1997-disc/extracted/ROADRASH`.
The existing verification inventory records 341/341 matching files. This session
independently rehashed:

- `ROADRASH.EXE`: `73d7f9744b5b1a9482b3909950cdf3fe34119fe13d023b031e9c6739a60f18a2`.
- `DATA/BIKESPEC.RSC`: `8a1fca1e55929ad4bbb59efc4938e5acfc0757440f68995302313cf7531e25e7`.

The resource contains 15 SPEC records, IDs 1–15, each 356 bytes / 89 little-endian
signed words. No binary, raw word table, sprite, audio, disassembly bytes or
reference implementation is copied into the repository. The local derived
report belongs under ignored `output/testing/`; the committed oracle receipt
contains pass counts/hashes/method only. Missing original data is therefore not
the current blocker. Redistribution/source-reuse rights and full verified
behavior remain separate questions; no license grant is inferred from access.

Pinned source research remains R01, reference-only:
[handling header metadata at 4e052aca](https://github.com/arkits/road-rash/blob/4e052aca9552a5690c2b145b0f53856d5c31e980/src/bike.hpp),
[handling address/field research](https://github.com/arkits/road-rash/blob/4e052aca9552a5690c2b145b0f53856d5c31e980/src/bike.cpp),
[crash/caller research at aa9cb6d3](https://github.com/arkits/road-rash/blob/aa9cb6d3181e20736af71022cd4d6aac0e2788d1/src/race.cpp).
The public port's project-wide source reuse permission remains unverified. New
Rust/Python was independently written around numerical/layout facts and checked
against bounded retail machine-code execution; no C++ implementation is imported.

## Implemented bounded comparison

`rr_content::reference_calibration::decode_specs` decodes only the supported
numbered SPEC schema: bounded ranges, exact 89-word records, unique IDs, expected
resource kind and nonoverlapping payloads. Ordinary tests construct independent
synthetic records; they need no proprietary data.

`rr_core::reference_calibration::calibrate` produces 14 integer channels for an
explicit bike spec and rider value: native mass, effective weight, scaled drive/
brake forces and targets, their rise/return rates, steering rise/return rates
and nominal limit/rate quotients. It preserves signed 32-bit wraparound and
truncating division, including lighter-rider negative adjustment rounding and
native rate-parameter clipping. Invalid division returns None instead of claiming
that a fabricated zero matches x86. All channels remain native units; none are
silently labeled kilograms, newtons, metres, or current RoadDash presets.

The local oracle executes 0x405ea0–0x406069 from the supported retail EXE. It
prepopulates only the normal SPEC resource-cache pointer, then executes the
original calibration arithmetic without replacing instructions or arithmetic
calls. Hooks observe mass/effective-weight registers and compare 12 stored
channels. The Rust example covers all 15 numbered specs at four explicit
synthetic rider values 50/75/145/200. They are test inputs, not claimed original
rider-personality statistics.

Additional pure coverage:

- Native low-object/class-1/class-2/glance routing boundaries at 8192/10240 and
  strict containment edges. Low routing is distinguished; no invented low-object
  impulse or copied native geometry solver is supplied.
- Explicit condition-knockout/unarmed/speed-gap/wall/traction entry callers.
  This exercises verified entry selection without replacing live combat/walls.
- Ordered three-axis separation emits exactly reciprocal stored deltas. Static
  ratio quantization and unequal-mass pair-order differences remain observable.
  This is the pre-elasticity separation stage, not a claim that modern traffic
  already receives the complete original contact tail.

## Verification

Verified on this checkpoint:

- New pure rules/decoder:4 tests passed; traffic identity:1 test passed.
- Strict pure-core/content Clippy, all targets: passed.
- Rust local SPEC example decoded all15 records and generated60 cases.
- Native oracle: **840/840 integer comparisons passed**, covering60 cases ×14
  channels, using pinned Unicorn2.1.4 and the exact hashed local files.
- Optional verifier Python syntax compilation and focused Rust formatting: passed.

The [aggregate oracle receipt](reference-calibration-oracle.json) contains no
retail payloads or complete tuning tables. Normal CI runs independent synthetic
fixtures without requiring local files. The optional tool fails explicitly on
wrong hashes/missing data; an attempted retail check is never silently skipped.

Reproduce locally, keeping derived table-dependent output private:

```sh
cargo test -p rr_core -p rr_content --locked reference_calibration
cargo test -p rr_content --locked traffic_identity
mkdir -p output/testing/reference-calibration
cargo run -p rr_content --locked --example reference_calibration -- \
  "$HOME/.local/share/roaddash-reference/1997-disc/extracted/ROADRASH/DATA/BIKESPEC.RSC" \
  > output/testing/reference-calibration/derived.json
python3 -m venv /tmp/roaddash-reference-oracle
/tmp/roaddash-reference-oracle/bin/pip install unicorn==2.1.4
/tmp/roaddash-reference-oracle/bin/python tools/verify_reference_calibration.py \
  "$HOME/.local/share/roaddash-reference/1997-disc/extracted/ROADRASH/ROADRASH.EXE" \
  "$HOME/.local/share/roaddash-reference/1997-disc/extracted/ROADRASH/DATA/BIKESPEC.RSC" \
  output/testing/reference-calibration/derived.json \
  --receipt docs/testing/epic01-completion/reference-calibration-oracle.json
```

## Exact remaining gates

The existing independent crash module already covers condition damage, selected
entry laws and scalar drag. These additions do not establish the full native
condition/regeneration/personality tables, scheduled regeneration call counts,
complete throttle/brake/gear/nitro/surface stepping, fixed-point trigonometric
replay, downed-body/traction/wall/low-object runtime routing or original-vs-Rapier
bounce/drag trajectories. Reconstruction comments suggest regeneration differs
by caller/crash phase, but those new facts are not yet independently verified
against retail execution and are not invented here.

Full reciprocal traffic response also remains unapplied in the modern controller;
native separation's two-sided delta is only one stage. Native collision boxes,
previous-frame axis selection and original condition initialization still differ
from the upright 3D comparison adapter. Native multi-rider contact/energy/recovery
scenes and user comparison remain required before any default change or full
CRASHREF-004/V2-01-007/P03-020 completion claim. This bounded work adds no new task
IDs and leaves those existing acceptance gates open.
