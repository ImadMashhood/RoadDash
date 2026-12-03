//! Opt-in, once-at-terminal observation only. No admission or physical writes.
use super::*;
use bevy_rapier3d::parry::shape::{Shape, TypedShape};
use bevy_rapier3d::rapier::math::Pose;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const MAX_BODIES: usize = 32;
const MAX_PAIRS: usize = 128;
const MAX_MANIFOLDS: usize = 4;
const MAX_POINTS: usize = 4;
const MAX_CHILDREN: usize = 8;
const MAX_SHAPE_DEPTH: usize = 2;

pub(super) fn enabled() -> bool {
    std::env::var_os("ROADDASH_CAPTURE_RECOVERY_CONTACTS").is_some_and(|value| value == "1")
}
fn identity(entity: Entity) -> Value {
    json!({"entity": format!("{entity:?}"), "bits": entity.to_bits()})
}
fn pose(value: &Pose) -> Value {
    json!({"translation": value.translation.to_array(), "rotation_xyzw": value.rotation.to_array(),
        "finite": value.translation.is_finite() && value.rotation.is_finite()})
}
fn shape(value: &dyn Shape, depth: usize) -> Value {
    match value.as_typed_shape() {
        TypedShape::Ball(s) => json!({"kind":"ball", "radius":s.radius}),
        TypedShape::Cuboid(s) => json!({"kind":"cuboid", "half_extents":s.half_extents.to_array()}),
        TypedShape::Capsule(s) => {
            json!({"kind":"capsule", "a":s.segment.a.to_array(), "b":s.segment.b.to_array(), "radius":s.radius})
        }
        TypedShape::Cylinder(s) => {
            json!({"kind":"cylinder", "half_height":s.half_height, "radius":s.radius})
        }
        TypedShape::Cone(s) => {
            json!({"kind":"cone", "half_height":s.half_height, "radius":s.radius})
        }
        TypedShape::Compound(s) if depth < MAX_SHAPE_DEPTH => {
            let children: Vec<_> = s
                .shapes()
                .iter()
                .take(MAX_CHILDREN)
                .map(|(p, s)| json!({"local_pose":pose(p), "shape":shape(s.as_ref(), depth + 1)}))
                .collect();
            json!({"kind":"compound", "children_total":s.shapes().len(), "children_emitted":children.len(),
                "children_truncated":s.shapes().len().saturating_sub(children.len()), "children":children})
        }
        _ => json!({"kind":format!("{:?}",value.shape_type()), "reconstructable":false,
            "reason":"mesh/heightfield/other shape or compound depth limit: payload omitted; no source provenance was captured"}),
    }
}
fn classification(entity: Entity, owner: Entity, owned: &Query<&OwnedBody>) -> Value {
    if entity == owner {
        return json!({"class":"owner_root"});
    }
    if let Ok(body) = owned.get(entity) {
        let kind = match body.kind {
            BodyKind::Ragdoll => "ragdoll",
            BodyKind::Wreck => "wreck",
            BodyKind::Runner => "runner",
        };
        json!({"class":if body.owner == owner {"own"} else {"foreign_owned"}, "owner":identity(body.owner), "kind":kind})
    } else {
        json!({"class":"no_direct_owned_body_metadata"})
    }
}
fn collider(
    context: &RapierContext<'_>,
    entity: Entity,
    owner: Entity,
    owned: &Query<&OwnedBody>,
) -> Value {
    let Some(handle) = context.colliders.entity2collider().get(&entity) else {
        return json!({"id":identity(entity), "ownership":classification(entity,owner,owned), "backend_missing":true});
    };
    let Some(collider) = context.colliders.colliders.get(*handle) else {
        return json!({"id":identity(entity), "collider_handle":format!("{handle:?}"), "backend_missing":true});
    };
    let aabb = collider.compute_aabb();
    let parent = collider.parent().map(|h| {
        let body = context.rigidbody_set.bodies.get(h);
        json!({"handle":format!("{h:?}"), "entity":context.rigidbody_set.rigid_body_entity(h).map(identity),
            "ownership":context.rigidbody_set.rigid_body_entity(h).map(|e|classification(e,owner,owned)),
            "body":body.map(|b|json!({"type":format!("{:?}",b.body_type()), "pose":pose(b.position()),
                "next_pose":pose(b.next_position()), "linear_velocity":b.linvel().to_array(), "angular_velocity":b.angvel().to_array(),
                "velocity_finite":b.linvel().is_finite() && b.angvel().is_finite(), "sleeping":b.is_sleeping()}))})
    });
    json!({"id":identity(entity), "ownership":classification(entity,owner,owned), "collider_handle":format!("{handle:?}"),
        "sensor":collider.is_sensor(), "enabled":collider.is_enabled(), "parent":parent, "pose":pose(collider.position()),
        "world_aabb":{"min":aabb.mins.to_array(),"max":aabb.maxs.to_array()}, "shape":shape(collider.shape(),0)})
}

/// The caller gates this work and calls it only at RecoveryBlocked admission.
/// The pre-existing STANDUP buffer is deliberately neither changed nor retimed.
pub(super) fn emit(
    context: Option<&RapierContext<'_>>,
    owner: Entity,
    recovery: &Recovery,
    owned: &Query<&OwnedBody>,
    race_elapsed: f32,
    fixed_elapsed: f64,
) {
    // Recheck the explicit gate so a future direct caller cannot enable work by accident.
    if !enabled() {
        return;
    }
    let header = json!({"event":"recovery_terminal_contacts", "schema":1, "owner":identity(owner),
        "race_elapsed_s":race_elapsed, "fixed_elapsed_s":fixed_elapsed, "recovery_elapsed_s":recovery.elapsed,
        "decision_phase":"recover/RecoveryBlocked check, before setting wasted; backend is latest completed physics snapshot",
        "last_rejected_placement_trace":{"fixed_elapsed_s":null,"time_status":"existing last-rejected STANDUP buffer has no stored timestamp; it may predate this fresh terminal observation and is not retimed"},
        "limits":{"bodies":MAX_BODIES,"pairs":MAX_PAIRS,"manifolds_per_pair":MAX_MANIFOLDS,"solver_and_geometric_points_per_manifold":MAX_POINTS,
            "compound_children_per_node":MAX_CHILDREN,"compound_depth":MAX_SHAPE_DEPTH}});
    eprintln!("RECOVERY_CONTACT_SNAPSHOT {header}");
    let Some(context) = context else {
        eprintln!(
            "RECOVERY_CONTACT_SNAPSHOT {}",
            json!({"event":"missing_context","owner":identity(owner),"complete":false})
        );
        return;
    };
    let requested: BTreeSet<_> = recovery
        .parts
        .iter()
        .copied()
        .chain(recovery.torso)
        .chain(recovery.wreck)
        .collect();
    let relevant: BTreeSet<_> = requested
        .iter()
        .copied()
        .filter(|e| {
            owned.get(*e).is_ok_and(|b| {
                b.owner == owner
                    && (b.kind == BodyKind::Ragdoll
                        || (Some(*e) == recovery.wreck && b.kind == BodyKind::Wreck))
            })
        })
        .collect();
    let requested_invalid = requested.len().saturating_sub(relevant.len());
    for entity in relevant.iter().take(MAX_BODIES) {
        eprintln!(
            "RECOVERY_CONTACT_SNAPSHOT {}",
            json!({"event":"owned_collider", "owner":identity(owner), "collider":collider(context,*entity,owner,owned)})
        );
    }
    let mut pairs_total = 0usize;
    let mut pairs_emitted = 0usize;
    let mut manifolds_total = 0usize;
    let mut manifolds_emitted = 0usize;
    let mut solver_points_total = 0usize;
    let mut solver_points_emitted = 0usize;
    let mut geometric_points_total = 0usize;
    let mut geometric_points_emitted = 0usize;
    for entity in &relevant {
        for pair in context.contact_pairs_with(*entity) {
            let first = pair.collider1();
            let second = pair.collider2();
            let other = if first == Some(*entity) {
                second
            } else {
                first
            };
            // External pairs are visited once. Internal pairs are visited from
            // both sources; emit/count only their lower-entity endpoint visit.
            if other.is_some_and(|other| {
                relevant.contains(&other) && other.to_bits() < entity.to_bits()
            }) {
                continue;
            }
            pairs_total += 1;
            let emit_pair = pairs_emitted < MAX_PAIRS;
            let mut manifolds = Vec::new();
            for (index, m) in pair.manifolds().enumerate() {
                manifolds_total += 1;
                solver_points_total += m.num_solver_contacts();
                geometric_points_total += m.num_points();
                if !emit_pair || index >= MAX_MANIFOLDS {
                    continue;
                }
                manifolds_emitted += 1;
                let solver:Vec<_> = m.solver_contacts().take(MAX_POINTS).map(|c| {
                    let point = c.point();let a=c.world_point1();let b=c.world_point2();let distance=c.dist();
                    json!({"contact_id":c.contact_id(),"new":c.is_new(),"point":point.to_array(),
                        "geometric_witness":m.point(c.contact_id() as usize).map(|p|json!({
                            "local_p1":p.local_p1().to_array(),"local_p2":p.local_p2().to_array(),
                            "signed_distance":p.dist(),"feature1":p.fid1(),"feature2":p.fid2(),
                            "finite":p.local_p1().is_finite() && p.local_p2().is_finite() && p.dist().is_finite()})),
                        "world_point1":a.to_array(),"world_point2":b.to_array(),"signed_distance":distance,
                        "finite":point.is_finite() && a.is_finite() && b.is_finite() && distance.is_finite()})
                }).collect();
                let geometric:Vec<_> = m.points().take(MAX_POINTS).enumerate().map(|(i,c)|json!({"manifold_point_index":i,
                    "local_p1":c.local_p1().to_array(),"local_p2":c.local_p2().to_array(),"signed_distance":c.dist(),
                    "feature1":c.fid1(),"feature2":c.fid2()})).collect();
                solver_points_emitted += solver.len();
                geometric_points_emitted += geometric.len();
                manifolds.push(json!({"index":index,"normal_collider1_to_collider2":m.normal().to_array(),
                    "normal_toward_collider1":(-m.normal()).to_array(),"normal_toward_collider2":m.normal().to_array(),"normal_finite":m.normal().is_finite(),
                    "subshape1":m.subshape1(),"subshape2":m.subshape2(),"parent_entity1":m.rigid_body1().map(identity),"parent_entity2":m.rigid_body2().map(identity),
                    "solver_flags":format!("{:?}",m.solver_flags()),"solver_total":m.num_solver_contacts(),"solver_emitted":solver.len(),
                    "solver_truncated":m.num_solver_contacts().saturating_sub(solver.len()),"solver":solver,
                    "geometric_total":m.num_points(),"geometric_emitted":geometric.len(),"geometric_truncated":m.num_points().saturating_sub(geometric.len()),"geometric":geometric}));
            }
            if !emit_pair {
                continue;
            }
            pairs_emitted += 1;
            eprintln!(
                "RECOVERY_CONTACT_SNAPSHOT {}",
                json!({"event":"pair","index":pairs_total-1,"owner":identity(owner),
                "collider1_handle":format!("{:?}",pair.raw.collider1),"collider2_handle":format!("{:?}",pair.raw.collider2),
                "collider1":first.map(|e|collider(context,e,owner,owned)),"collider2":second.map(|e|collider(context,e,owner,owned)),
                "active":pair.has_any_active_contact(),"rigid":pair.is_rigid(),"soft":pair.is_soft(),
                "manifolds_total":pair.manifolds_len(),"manifolds_emitted":manifolds.len(),"manifolds_truncated":pair.manifolds_len().saturating_sub(manifolds.len()),"manifolds":manifolds})
            );
        }
    }
    eprintln!(
        "RECOVERY_CONTACT_SNAPSHOT {}",
        json!({"event":"end","owner":identity(owner),"requested_total":requested.len(),"requested_invalid":requested_invalid,
        "bodies_total":relevant.len(),"bodies_emitted":relevant.len().min(MAX_BODIES),"bodies_truncated":relevant.len().saturating_sub(MAX_BODIES),
        "pairs_total":pairs_total,"pairs_emitted":pairs_emitted,"pairs_truncated":pairs_total.saturating_sub(pairs_emitted),
        "manifolds_total":manifolds_total,"manifolds_emitted":manifolds_emitted,"manifolds_truncated":manifolds_total.saturating_sub(manifolds_emitted),
        "solver_points_total":solver_points_total,"solver_points_emitted":solver_points_emitted,"solver_points_truncated":solver_points_total.saturating_sub(solver_points_emitted),
        "geometric_points_total":geometric_points_total,"geometric_points_emitted":geometric_points_emitted,"geometric_points_truncated":geometric_points_total.saturating_sub(geometric_points_emitted),
        "absence_proof_requires_untruncated_complete_snapshot":true})
    );
}
