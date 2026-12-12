# V2-01-005 contact-only authored vehicle prototype

Status: implemented explicitly opt-in under ADR229; default boxes and both physical
rigs are retained. This is a measured prototype, not a completed vault/feel gate.

`ROADDASH_VEHICLE_PROFILES=authored ROADDASH_VEHICLE_PROFILE_DATA="$PWD/output/testing/epic01-completion/vehicle-profiles.json" ./play-bevy20.sh` selects the candidate for
normal authored traffic at the approved spawn sites. Omit the environment variable
for the stock control. Heavy traffic, fallback primitive visuals, and parked
Metropolis cars retain their existing collision. Parked cars have a narrower old
collision envelope, so silently assigning the wider authored profile is avoided.

## Geometry and provenance

`tools/bake_vehicle_profiles.py` reads the existing original LOD0 GLBs and emits
ignored `output/testing/epic01-completion/vehicle-profiles.json`. It copies position point clouds from semantic
chassis, shaped body panels, sloped glazing, tire, bumper, pickup cab/bed/tailgate
and taxi sign components. Triangle connectivity after position welding separates
individual tires, bumpers and bed sides. Each component becomes a closed convex
hull; closing the authored glazing sides supplies a solid cabin. There are no
invented ramps, impulses, poses, dependency changes or rig tuning.

The normalized frame is exactly `PropArt::fitted`: centered X/Z, bottom-zero Y.
Runtime uses the same shared fit constants as presentation (1.85 × 1.65 × 3.8 m,
base Y0.05 m). Model selection uses the same stable Prop ID as the visual. The
physical owner holds the compound independently of scene readiness, LOD,
visibility or streaming. Horizontal extents remain within the existing ±0.95 m
width/±1.95 m length forecast envelope; top is at most 1.70 m, below the old 1.85 m
base traffic top. Crossing cars previously began at Y0.10; the authored profile's
lowest Y0.05 instead matches the actual visual fit, while remaining above ground.

All 33 normal traffic models are baked. The tracked
`content/vehicle_profile_sources.json` contains hashes/semantic point counts only;
raw hull data is neither tracked nor embedded in the default executable. Runtime
loading requires an explicit local data path. The three geometry-dependent tests
are explicitly ignored with the ADR229 art/release reason and must be invoked
with `--ignored` plus `ROADDASH_VEHICLE_PROFILE_DATA`. Default builds and the
independently authored tetrahedron validator test need no optional data. The source GLB SHA256 and original
`tools/build_prop_meshes.py` hash are embedded in the generated contract.
`python3 tools/bake_vehicle_profiles.py --check` regenerates and verifies every
byte and source hash. The `rr_content::vehicle_profiles` validator rejects unsafe
paths, unknown dynamics fields, nonfinite/out-of-bounds points and flat hulls.
This is intentionally separate from the existing visual-only prop contract.

The source geometry is original RoadDash procedural authoring. Its existing
asset registry nevertheless marks these draft visuals
`UNVERIFIED-reference-derived-visual-design`, local development only, with
production art/release review pending. The derived collision data inherits that
release gate. This work does not establish legal clearance or copy third-party
reference geometry. Sedan `PROP-F28FFDA2C4F5` source SHA256:
`7002521468f01a9d70fd65d14961b56e796a132048193752cad27d0050aa8183`;
van `PROP-96EE149660DB`:
`423974493bfec96c49767cf7cae96d55298b236c11fc8afa9e3582790d680a5a`.

## Comparison protocol

The new fixture is
`vehicle_profiles::trajectory_tests::authored_and_box_full_body_contact_clearance_energy_and_recovery_matrix`.
It preserves the earlier stock solid-car fixture. It compares a box, the original
sedan slope and the original van slope; both accepted physical rigs;1.2/2.5 m
height fits; stationary/60 km/h same-direction/60 km/h oncoming cars; rider world
speed 100 km/h. Car progress and physical collision cause detachment naturally. Test-only mounted cruise control
establishes the specified 100 km/h approach until actual detachment; it never
writes detached ragdoll velocities. Without that precondition, normal coasting
reduced the same-direction impact to about 98 km/h, which would not test the
requested 40 km/h closing reference.
No synthetic contact or forced recovery is used. The fixture measures actual
pre-solver contact velocities and asserts 100 km/h world speed separately from
40/100/160 km/h normal closing speed.

Every tick for up to 1800 ticks, it measures all owned physical bodies, including
full world kinetic/angular/gravitational energy. Every ragdoll collider is also
checked for finite motion, maximum angular/linear speed, shape contact penetration,
and conservative full-shape AABB crossing in the moving car's frame. A whole-body
vault requires every ragdoll shape to cross the far face above the roof within the
lateral footprint and all bodies to be fully past together. Merely passing around
a car or achieving a high torso point cannot produce this certificate. Samples
cannot prove continuous clearance between ticks; broad angular/penetration bounds,
CCD correctness and whole-body support remain explicit review gates. Natural
remount time/final stage is recorded, including failure to remount within 30 s.

The geometry test checks all 33 convex compounds fit the conservative envelope and
have volume; a source sedan windscreen ray must produce both upward and forward
normal components. This demonstrates the physical contact slope without adding a
force system.

## Verification and results

- Bake determinism/source hashes: passed (`python3 tools/bake_vehicle_profiles.py --check`).
- Independent pure authoring contract: passed (`cargo test -p rr_content --locked vehicle_profiles`, 1 test).
- Explicit local geometry checks plus the 36-case matrix: 3 tests passed,
  54.24 s in the optimized debug test profile. All 36 cases detached from an
  actual car contact, retained finite poses/velocities, and passed separate
  pre-impact world/closing speed assertions. Geometry-dependent tests were
  executed with `--ignored` and the explicit local data path.
- Default artifact selection without local data: 0 passed, 3 explicitly ignored;
  this is intentional, not a claim that optional geometry was verified in CI.
- Focused Rust formatting and Python syntax compilation: passed.
- Initial development runs caught an incorrectly low windshield ray and
  uncontrolled coasting. The final run also corrects the crossing frame for
  oncoming cars (their actual physical heading rotates 180°) and permanently
  disarms fixture cruise control after first detachment.
- Native A/B, user feel approval, broad performance and release/art clearance: pending.
- Existing REG-RAGDOLL-01/#68 remains separately unresolved; these profiles do not
  repair or relax that test. See [PHYSICS.md](PHYSICS.md).

Local reproduction (requires the existing draft GLBs; raw output remains ignored):

```sh
python3 tools/bake_vehicle_profiles.py
python3 tools/bake_vehicle_profiles.py --check
cargo test -p rr_content --locked vehicle_profiles
ROADDASH_VEHICLE_PROFILE_DATA="$PWD/output/testing/epic01-completion/vehicle-profiles.json" \
  cargo test --locked --lib vehicle_profiles -- --ignored --nocapture
```

The optional loader fails explicitly when authored mode is requested without an
explicit readable, valid profile data path. A normal checkout/build/test uses the
stock boxes without that data. A per-model selection log identifies actual
candidate use during native A/B. A native smoke or visual pass by itself does not
certify whole-body vault, energy/performance coverage or user feel acceptance.


Measured aggregates (12 cases per shape, paired rigs/heights/directions):

| Shape | Sampled whole-body vaults | Natural remount within 30 s | Worst angular speed (rad/s) | Worst penetration (m) |
| --- | ---: | ---: | ---: | ---: |
| Stock box |1 |7 |171.9562 |0.17429 |
| Original sedan profile |2 |7 |229.7891 |0.14271 |
| Original van profile |0 |8 |157.0737 |0.18751 |

The positive new mechanism is the default 16-body rig hitting the stationary
1.2 m sedan: all 16 physical shapes crossed above the roof inside its lateral
footprint; minimum sampled lower-shape clearance was 2.21986 m; the whole body
was past at tick 39; nose-down torso pitch reached 1.53469 rad. The corresponding
stock box cleared only 13/16 shapes above the roof, with minimum clearance
−1.28338 m. The sedan case still ended in Running at 30 s, so clearance alone
cannot close recovery/feel acceptance. For default 1.2 m oncoming sedan, all 16
shapes cleared with 0.36777 m minimum sampled clearance and natural remount at
tick 377; the stock control also vaulted this case (0.30882 m clearance,
remount tick 480).

All 36 peak-to-entry total mechanical energy ratios printed 1.000000; small
sub-joule rounding differences remain visible in the raw joule readings. This
is evidence for the existing dissipative envelope, not a proof of continuous
energy/clearance correctness or a claim that moving kinematic cars are an
isolated system. No profile code supplies an impulse, energy budget or pose.
Nose-down rotation occurred naturally, but the sedan's worst angular speed is
higher than the stock control. No 2.5 m whole-body vault passed. The van profile
produced none at either height. Some cases remained Falling or Running after
30 s, and some had repeated physical fall cohorts (the total distinct-body
count is retained rather than hidden). These results veto default promotion and
leave V2-01-005's broad angular/clearance/recovery/user-approval gates open.

Raw receipts: [local optional tests](vehicle-profiles/local-optional-tests.txt),
[pure authoring test](vehicle-profiles/pure-authoring-tests.txt),
[all 36 scalar cases and aggregates](vehicle-profiles/measurements.json).
These files contain measurements and source identifiers, not restricted hull
vertices. The optional geometry output remains ignored and untracked.

Checkpoint scope: these receipts precede the subsequent recovery-agent change
requiring a 50 km/h *downward relative* component for a high-speed landing crash.
Detached physics and profile construction are unchanged; final whole-tree
verification and any repeated optional/native comparison belong to the parent
integration checkpoint. No Windows/GPU/user feel approval is claimed here.
