# Real historical-pair CPU typechecking

**Both final profiles pass locked all-target typechecking, zero warnings.** Same Rust1.97.1 (`8bab26f4f`), Cargo1.97.1, `-C target-cpu=x86-64`, jobs1, incremental off and distinct isolated targets. ROOT target was neither used nor seeded. New target was copy-on-write seeded only from this worker's completed old target; Cargo chose matching artifact reuse normally.

| Attempt | Result | Source fence |
|---|---|---|
|001 old3732 initial diagnostic overlay | FAIL: two JSON macro array-expression syntax errors in new collector | unchanged |
|002 old3732 corrected collector and Metro parameter bundle | PASS with private-interface warning | unchanged |
|003 old3732 diagnostic type visibility corrected | PASS, zero warnings | unchanged |
|004 new9a same final diagnostic/palette overlay | PASS, zero warnings | unchanged |

The initial failure was this new collector, not an old-game defect. Metro's original system already had16 arguments; the optional probe now uses its existing StreetActors SystemParam instead of introducing a17th. JSON method expressions are parenthesized, and public survey signature uses a public diagnostic type with private fields. No authored positions, shapes/specs, joint/motor/force values, physics flags, AI policy, content or actual assets were changed by these fixes. All failed logs/source manifests remain intact.

Complete source profiles were extracted directly from exact3732f179c6885e848960d3a5424e08a34ad27650 and9a6618ebdd414f4471daf14fd938f9c892ab8e11 archives, including all art/assets/content/licenses/locks/original toolchain files. CLI explicitly uses1.97.1 even though original old toolchain file remains1.94.0. Archive streams are SHA256-pinned in ARCHIVES.json; retained Git objects/full refs reproduce them. All12509/12577 tracked paths exist,438 asset symlinks resolve inside the respective private tree, and the sole added path is the diagnostic module. No current mutable art shortcuts or original-control modifications occurred.

Final runtime-tree hashes:

* old3732:83713bbf72c64e6c46710d0430d5aa01145ef28a47b393b02a018f54d26e1554
* new9a:ae2f009d6ce2617cbda19f1b3c113cd1f8f1843c434de4bd7bd5881bbe2fff1c

FINAL_PROFILE_PINS.json, SUMMARY.json and each checks/*/execution.json preserve exact commands/compiler/target/runner/archive/source identities. Source-before/after files include actual runtime art bytes and symlink provenance; original refs/binaries/main remain untouched. These compiler durations are not game FPS/loading or engine speedup evidence.

**No tests, headless lab, native/GPU profile or new performance measurement was executed.** No Parry/adapter/chart/CCD compatibility patch has yet been applied to the new historical profile. QUALIFICATION_GAPS.md records separate minimal candidate boundaries: exact same-version two-file Parry repair, stable adapter initialization/dirty-tree propagation, anatomical coordinate compatibility with unchanged numeric values, and guarded CCD qualification only if actually needed. Original physics blockers, full native readiness, real timestamp/phase/visual/hardware gates remain. Typechecking does not qualify the firstport as no-regression or close ENGINE03.

## Subsequent granted release preparation

The statement above describes the completed typecheck-only checkpoint. In later attempts005/006, both actual pure-package suites pass: rr_content59, rr_core154 plus one ignored, zero failures and unchanged source fences. See PURE_TESTS.json and original logs. These do not execute the game physics adapter/lab or a native window. Source and SDK repair state remain unchanged.

Serial jobs1 release builds were then authorized, using the same compiler/flags and private targets. Old007 is initially running; new release follows at the case boundary. No runtime performance conclusion follows from compile durations or resource samples. The source-first failure/warning receipts remain preserved. Successful binaries will be copied read-only with exact source/binary attestations; no original control executable is replaced.

Old007 subsequently passed the locked single-job release build, zero warnings, in1443.775s compiler walltime. Its full source/assets before-after manifests match83713bbf72c64e6c46710d0430d5aa01145ef28a47b393b02a018f54d26e1554; frozen executable34d7490420a1e9d8d902de0608e30915af926aeab78223f49e3136ed12a46970 and original build receipt are retained under frozen/old3732 and checks/007-old3732-release. This duration is not an engine FPS/loading measurement. New008 is running serially with identical explicit compiler/flags in its separate target. No native/physical-backend/lab qualification has occurred.

New008 also passed release with zero warnings, source unchangedae2f009d6ce2617cbda19f1b3c113cd1f8f1843c434de4bd7bd5881bbe2fff1c; frozen binary18aa49f18ffa1594d6985c1bd18f26576b779e9b7758ee4749bad3ba5c369753. Both release attestations and RELEASE_BUILDS.json retain exact compiler/flags/source/binary metadata. Compile durations do not measure game performance.

Parent next granted original physical tests and headless lab. Before execution, parent approved adding --release to BOTH profiles’ original four test commands; PHYSICAL_PROTOCOL_AMENDMENT.json retains this optimized-profile amendment. Original prepared debug commands remain UNRUN. Old009 is initially running; new follows serially. No SDK/chart/adapter repair yet.

## Original physical qualification completed

Old009: all4original optimized assertions pass,18finite lab rows; source and frozen binary unchanged. New010:3pass/1FAIL (unchanged high-speed anatomical anchor<0.05m; actual0.1662408m),18finite rows; source and frozen binary unchanged. No SDK/chart/adapter/CCD repair has been applied. PHYSICAL_RESULTS.json and ORIGINAL_LAB_COMPARISON.json preserve exact non-timing differences. Finite lab rows do not override the failed assertion. No native window, GPU, engine performance or complete no-regression claim.

The tiny public-fixture original peak probes retain first observer API compile failure and actual V2/V3 execution/rlib/source pins. Their peak values match the original lab by exact typedf32bits; the initial f64 lexical-comparison premise is retained separately as ORIGINAL_PEAK_SUMMARY-v1-f64-premise.json, superseded by correct typed comparison. INITIAL_PROPERTIES compares only explicitly captured fields, not arbitrary complete future solver state. See sdk-proposals/REVIEW.md for a staged, not-applied minimal same-version query repair. Main, ROOTtarget, original refs and both frozen originals remain unchanged.
