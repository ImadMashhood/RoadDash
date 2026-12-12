# Support-relative standing admission candidate

ADR265 records the targeted correction and unchanged physics/control scope.
Root's frozen3354/c7 first-failure diagnostic remains failed: tick262 original
support is valid,14 candidates intersect original cow volumes, and19 fail the
first actual foot sweep against road (10horizontal/9downward). The synchronous
trace is `output/testing/epic01-native-3354d6e3/output/testing/epic01-animal-observed-cow-default-live-search/native.txt`,
SHA256 `7fe3a9fd87ccab33b82013f64a244ff7a5b776b5f6139fb3ebc46f37283714ab`.
All20 first-state objects match the separate earlier diagnostic's recorded
state, not an exact unrecorded solver continuation. Original failures remain.

Implementation: `rr_core::recovery::support_relative_standup_route` finite-checks
original/destination support heights and both route legs. `actual_prone_escape`
uses the terrain-following support chord followed by positive remaining raise;
all original collision queries and final standing-volume checks remain.

Prepared validation, not yet executed:

- Pure `recovery::standup_tests::support_relative_*` tests.
- Physical `recovery::standup::tests::actual_support_relative_*` tests plus all
  existing placement, recovery and `models::tests` differential controls.
- Required workspace format, strict Clippy, tests/build and source/asset audit.
- Fresh actual original cow-hit60-default whole-world native with unchanged
  one-state setup, forces, controller budgets and original verifier criteria.
  Confirm actual search/recovery, cleanup/remount/captures; a passing query alone
  does not certify that native case. Preserve failure if another obstacle remains.
- Paired accepted16/11body map recovery controls before regression claims.

Only targeted rustfmt and diff whitespace checks have run. No Cargo/native or
hardware/performance claim; no requirement closure/count change/newID. Frozen
checkout/assets untouched. The private query preparation is incomplete and is
not an exact26body replay.
