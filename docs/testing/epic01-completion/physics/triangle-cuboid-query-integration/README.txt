PRIVATE animal road nonlinear-query diagnosis; main runtime remains untouched.

Observation: original native shutdown-mount-diagnostic animal-native-pilot.json
blocked segment4 at RoadChunk955v0, nonlinear Converged TOI2^-20.
Exact source geometry reconstructed with already-built main Track::hills(),
production ribbon sampling/index order and middle-vertex rebasing:
route0 stations5980..6060,130vertices/128triangles. Origin f32 bits match native.
Both full TriMesh vs ONE original compound child and direct child reproduce native
TOI, winning triangle121, witnesses and normals exactly. Triangle120 also false
near-zero hit. Independent contact/intersection report separation.

Mechanism: DefaultQueryDispatcher chooses specialized Triangle/Cuboid closest
points; the reverse order uses generic support-map GJK. The specialization chooses
SAT box-face axis, then projects one arbitrary triangle support vertex onto the
box (source explicitly says 'For simplicity'). Returned pair need not be closest
across tied face support vertices. Its tilted pair direction is not a separating
axis. NLM uses that direction for support-plane bisection, whose min_t stays0 and
max_t shrinks to2^-20; compute_toi labels lack of min progress Converged.
This is not caused by compound flattening or the Bevy world/local conversion.
The private GJK trace confirmed this NLM branch bypasses GJK closest-points.

Private candidate: ONLY DefaultQueryDispatcher Triangle/Cuboid function call
changed from closest_points_triangle_cuboid to existing
closest_points_support_map_support_map. No parameters or convergence criteria
changed. No returning None from finite sampled clearance. Both argument orders
now use existing generic exact support-map implementation.

Identical microtests: OLD2pass/3fail; candidate5pass. Saved clear interval,
real downward contact, initial overlap, rotating-corner contact and
face/edge/vertex/touch/overlap margin/order checks retained.
Expanded winding/thin/angle/rebase suite and application gates PENDING;
read execution receipts for actual later outcomes. Cuboid-only84 guards cannot
prove native TriMesh-world equality or full-course performance.

Initial exporter link on tmpfs failed with linkerSIGBUS. Workspace-disk retry
with stripped debug succeeded. No main/registry source edits. Native/GPU notrun.
Current private app copies main b35f1f0153622458f0b072701f8c209758253ff4;
Cargo.lock identical to main. Added one private lab serialization test only.
