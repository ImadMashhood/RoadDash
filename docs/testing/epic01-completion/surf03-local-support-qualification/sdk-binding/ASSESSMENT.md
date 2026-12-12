# Installed target binding qualification

One CPU-only no-gameplay adapter test passed (1/0/0 filtered). No Ground geometry, input, race, rider correction, contact query or native window was used. All previous qualification vetoes remain unchanged.

## Exact binding finding

For the retained call42 requested Transform (position and quaternion from candidate03), with no parent and unit scale, installed Bevy GlobalTransform::from(transform).compute_transform() produces quaternion bits:

[3175686587, 1046817408, 1010367330, 1064905818]

These equal all four retained actual from_q bits. Nominal requested bits are [3175686586, 1046817407, 1010367329, 1064905819].

The minimal actual KinematicPositionBased adapter body confirms:
- Initial body current and next q both equal that predicted value.
- The one subsequent requested target, at the retained candidate position, has current and next q both equal that value after ordinary SyncBackend, before StepSimulation.
- Actual fixed times advance from .016666667 to .033333334 seconds.
- Parent is absent; local and decomposed global scale are exactly [1,1,1].
- Actual factory-equivalent compound local centre of mass is [0,1,0].
- Target translation equals the requested candidate translation.
- After writeback, local rotation remains A, but decomposing another GlobalTransform built from A changes z by another two ULPs. Therefore do not decompose or snap the actual current physics pose again.

This qualifies the requested SDK target mapping, not the safety of its path. Candidate03's nonlinear guard modeled a nominal A→N rotation whereas the actual requested body target has A→A endpoint orientation. No Ground hit has been labeled false, ignored or reclassified.

## Installed source contract

Pinned hashes are in SOURCE_CONTRACT.json.
- Bevy global_transform.rs compute_transform uses affine to_scale_rotation_translation; From<Transform> uses Transform::compute_affine.
- Adapter rigid_body.rs init_rigid_bodies converts GlobalTransform::compute_transform through transform_to_iso. apply_rigid_body_user_changes does the same for set_next_kinematic_position. transform_to_iso directly forwards translation/rotation.
- Adapter fixed SyncBackend performs normal transform propagation before these changes. There is no test-owned manual physics step.
- Actual root source constructors actors::bike and spawn_racers create the root without ChildOf. The private gameplay fixture constructs Rider/Transform/bike_body likewise and assigns a full unit-scale Transform. Visual assets are absent there. The prior gameplay JSON did not export parent/scale, so this source argument is not a retroactive runtime observation.
- Collider apply_scale uses decomposed global scale, snapped to increments of 1e-4. No scale mismatch was observed in this specific qualification.

## Kinematic centre and interpolation

Rapier rigid_body_components.rs RigidBodyPosition::pose_errors forms the relative motion around current world COM. interpolate_velocity uses those errors. RigidBodyVelocity::integrate rotates around actual local COM. substep.rs interpolate_kinematic_velocities passes the body's actual local COM, not root zero.

The installed staged-island worker explicitly retains user next_position for KinematicPositionBased to avoid replacing it with integrated roundoff; end-step substep code commits next_position to position. The adapter executes three actual substeps for this test's dt; it does not demonstrate three evenly spaced root targets.

Consequences: a root-zero nonlinear sweep for genuinely rotating targets is not source-qualified merely by measuring root delta. Exact target projection and actual COM must be considered together. No corrective motion formula is implemented here. Bit-identical endpoint rotations alone do not prove every intermediate floating-point operation has zero angular error, nor do they prove Ground clearance.

## Evidence and scope

DEPENDENCIES.json pins actual compiler-artifact feature/profile records plus linked rlib hashes, verified again after the run. COMMAND.json records rustc1.97.1 and flags. binding.rs and report.json are the exact executed source/result. Initial compile-only syntax/derive-environment repairs are preserved; no test ran until compilation succeeded. One test execution was performed.

No ROOT Cargo target write, main source change, runtime policy change, GPU/native activity, performance claim, human acceptance or checklist closure occurred. ROOT target ownership is returned.
