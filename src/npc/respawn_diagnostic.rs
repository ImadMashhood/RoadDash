//! Opt-in evidence at the unchanged NPC standing-occupancy gate.
//! No default resource is installed; observations cannot decide admission.
use crate::{environment::RoadChunk, npc::Npc, recovery::OwnedBody, world::Ground};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use serde_json::{Value, json};

#[derive(Resource)]
pub(crate) struct RespawnProbe {
    selected: Entity,
    rows: Vec<Value>,
}
impl RespawnProbe {
    pub(crate) fn new(selected: Entity) -> Self {
        Self {
            selected,
            rows: Vec::new(),
        }
    }
    pub(crate) fn rows(&self) -> &[Value] {
        &self.rows
    }
    fn accepts(&self, entity: Entity) -> bool {
        self.selected == entity && self.rows.len() < 32
    }
    fn push(&mut self, row: Value) {
        if self.rows.len() < 32 {
            self.rows.push(row);
        }
    }
}
pub(crate) type Metadata<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Name>,
        Option<&'static Ground>,
        Option<&'static RoadChunk>,
        Option<&'static OwnedBody>,
        Option<&'static Collider>,
        Option<&'static RigidBody>,
    ),
>;
#[derive(bevy::ecs::system::SystemParam)]
pub struct Diagnostics<'w, 's> {
    pub(super) probe: Option<ResMut<'w, RespawnProbe>>,
    pub(super) metadata: Metadata<'w, 's>,
    pub(super) clock: Option<Res<'w, crate::runtime::SimulationClock>>,
}
fn shape_metadata(shape: &dyn bevy_rapier3d::parry::shape::Shape) -> Value {
    let children = shape.as_compound().map(|compound| {
        let items: Vec<_> = compound.shapes().iter().take(16).enumerate().map(|(index,(pose,child))|
            json!({"index":index,"position":pose.translation.to_array(),"rotation":pose.rotation.to_array(),
                "shape":format!("{:?}",child.shape_type()),
                "cuboid_half_extents":child.as_cuboid().map(|c|c.half_extents.to_array())})).collect();
        json!({"total":compound.shapes().len(),"first16":items,"omitted":compound.shapes().len().saturating_sub(16),
            "scope":"immediate children only; contact queries retain complete actual shape"})
    });
    json!({"shape":format!("{:?}",shape.shape_type()),"cuboid_half_extents":shape.as_cuboid().map(|c|c.half_extents.to_array()),"compound":children})
}
fn metadata(ctx: &RapierContext<'_>, meta: &Metadata<'_, '_>, entity: Entity) -> Value {
    let row = meta.get(entity).ok();
    let handle = ctx.colliders.entity2collider().get(&entity);
    let backend = handle.and_then(|h| ctx.colliders.colliders.get(*h));
    let root = ctx
        .colliders
        .collider_parent(ctx.rigidbody_set, entity)
        .unwrap_or(entity);
    let root_meta = meta.get(root).ok();
    json!({"entity":entity.to_bits(),"owner_root":root.to_bits(),
        "name":row.and_then(|r|r.0).map(Name::as_str),"root_name":root_meta.and_then(|r|r.0).map(Name::as_str),
        "ground":row.is_some_and(|r|r.1.is_some()),"road_chunk":row.is_some_and(|r|r.2.is_some()),
        "owned_body_owner":row.and_then(|r|r.3).map(|b|b.owner.to_bits()),
        "ecs_shape":row.and_then(|r|r.4).map(|c|shape_metadata(c.raw.as_ref())),
        "backend_handle":handle.map(|h|format!("{h:?}")),
        "backend":backend.map(|c|json!({"shape":shape_metadata(c.shape()),
            "cuboid_half_extents":c.shape().as_cuboid().map(|s|s.half_extents.to_array()),"position":c.translation().to_array(),"rotation":c.rotation().to_array(),
            "sensor":c.is_sensor(),"enabled":c.is_enabled(),"groups":format!("{:?}",c.collision_groups()),
            "active_collision_types":format!("{:?}",c.active_collision_types()),
            "body_type":c.parent().and_then(|h|ctx.rigidbody_set.bodies.get(h)).map(|b|format!("{:?}",b.body_type()))}))})
}
#[allow(
    clippy::too_many_arguments,
    reason = "Read-only snapshot of the exact existing occupancy callback and query pose"
)]
pub(crate) fn record(
    probe: &mut RespawnProbe,
    ctx: &RapierContext<'_>,
    meta: &Metadata<'_, '_>,
    entity: Entity,
    npc: &Npc,
    elapsed: f32,
    tick: Option<u64>,
    proxy: &Collider,
    proxy_center: Vec3,
    first_blocker: Option<Entity>,
) {
    if !probe.accepts(entity) {
        return;
    }
    if !npc.spawn.translation.is_finite()
        || !npc.spawn.rotation.is_finite()
        || !proxy_center.is_finite()
    {
        probe.push(
            json!({"tick":tick,"race_elapsed":elapsed,"owner":entity.to_bits(),
            "original_gate_occupied":first_blocker.is_some(),
            "original_first_blocker_entity":first_blocker.map(Entity::to_bits),
            "capture_status":"unknown: nonfinite query pose","admission_effect":"none"}),
        );
        return;
    }
    let pose = |p, q| bevy_rapier3d::rapier::math::Pose::from_parts(p, q);
    let blocker = first_blocker
        .and_then(|e| ctx.colliders.entity2collider().get(&e))
        .and_then(|h| ctx.colliders.colliders.get(*h));
    let root_shape = meta.get(entity).ok().and_then(|r| r.4);
    let signed = |shape: &Collider, position| {
        let Some(c) = blocker else {
            return json!({"status":"no original first blocker"});
        };
        compare_shapes(
            &pose(position, npc.spawn.rotation),
            shape.raw.as_ref(),
            c.position(),
            c.shape(),
        )
    };
    // Support witnesses are separate diagnostics, not a Ground waiver or gate change.
    let support = root_shape.map(|shape| {
        let aabb=shape.raw.compute_aabb(&pose(npc.spawn.translation,npc.spawn.rotation));
        let mut rays=Vec::new();
        let ground = |e, _: &bevy_rapier3d::rapier::geometry::Collider| meta.get(e).is_ok_and(|r|r.1.is_some());
        for (x,z) in [(aabb.mins.x,aabb.mins.z),(aabb.mins.x,aabb.maxs.z),(aabb.maxs.x,aabb.mins.z),(aabb.maxs.x,aabb.maxs.z)] {
            let start=Vec3::new(x,aabb.maxs.y+1.,z);
            let hit=ctx.cast_ray_and_get_normal(start,Vec3::NEG_Y,5.,true,QueryFilter::default().exclude_sensors().predicate(&ground));
            rays.push(json!({"origin":start.to_array(),"hit":hit.map(|(e,h)|json!({"entity":e.to_bits(),"point":h.point.to_array(),"normal":h.normal.to_array(),"time_of_impact":h.time_of_impact}))}));
        }
        json!({"scope":"four actual standing-shape world-AABB corner Ground rays only; not full-footprint proof","rays":rays})
    });
    probe.push(json!({"tick":tick,"race_elapsed":elapsed,"owner":entity.to_bits(),"npc_elapsed_before_reset":npc.elapsed,
        "parts":npc.parts.iter().map(|e|e.to_bits()).collect::<Vec<_>>(),"spawn_position":npc.spawn.translation.to_array(),"spawn_rotation":npc.spawn.rotation.to_array(),
        "proxy_center":proxy_center.to_array(),"proxy_shape":format!("{:?}",proxy.raw),
        "original_gate_occupied":first_blocker.is_some(),"original_first_blocker":first_blocker.map(|e|metadata(ctx,meta,e)),
        "proxy_vs_original_first_blocker":signed(proxy,proxy_center),
        "actual_root_vs_original_first_blocker":root_shape.map(|s|signed(s,npc.spawn.translation)),
        "actual_standing_root":metadata(ctx,meta,entity),"support_witnesses":support,
        "scope":"exact original first occupancy hit only; no all-blocker clearance or correction claim; original18s/retry predicate unchanged"}));
}

fn compare_shapes(
    query_pose: &bevy_rapier3d::rapier::math::Pose,
    query: &dyn bevy_rapier3d::parry::shape::Shape,
    blocker_pose: &bevy_rapier3d::rapier::math::Pose,
    blocker: &dyn bevy_rapier3d::parry::shape::Shape,
) -> Value {
    if !query_pose.translation.is_finite()
        || !query_pose.rotation.is_finite()
        || !blocker_pose.translation.is_finite()
        || !blocker_pose.rotation.is_finite()
    {
        return json!({"status":"unknown: nonfinite pose"});
    }
    let intersection = match bevy_rapier3d::parry::query::intersection_test(
        query_pose,
        query,
        blocker_pose,
        blocker,
    ) {
        Ok(hit) => {
            json!({"intersecting":hit.intersecting,"query_subshape":hit.subshape1,"blocker_subshape":hit.subshape2})
        }
        Err(e) => json!({"status":"unsupported","error":format!("{e:?}")}),
    };
    let contact = match bevy_rapier3d::parry::query::contact(
        query_pose,
        query,
        blocker_pose,
        blocker,
        1.35,
    ) {
        Ok(Some(c)) if c.dist.is_finite() && c.point1.is_finite() && c.point2.is_finite() => {
            json!({"status":"supported","signed_distance":c.dist,"query_world_witness":c.point1.to_array(),"blocker_world_witness":c.point2.to_array()})
        }
        Ok(Some(_)) => json!({"status":"unknown: nonfinite contact"}),
        Ok(None) => json!({"status":"no contact within1.35m diagnostic prediction"}),
        Err(e) => json!({"status":"unsupported","error":format!("{e:?}")}),
    };
    json!({"intersection":intersection,"contact":contact,"prediction_m":1.35,"admission_effect":"none"})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_probe_stops_at_32_real_attempt_rows() {
        let mut world = World::new();
        let selected = world.spawn_empty().id();
        let foreign = world.spawn_empty().id();
        let mut probe = RespawnProbe::new(selected);
        assert!(probe.accepts(selected));
        assert!(!probe.accepts(foreign));
        for i in 0..40 {
            probe.push(json!({"attempt":i}));
        }
        assert_eq!(probe.rows().len(), 32);
        assert_eq!(probe.rows()[31]["attempt"], 31);
        assert!(!probe.accepts(selected));
    }
    #[test]
    fn actual_cow_body_distinguishes_transformed_proxy_padding_from_real_blocker() {
        let actual = Collider::compound(vec![(
            Vec3::Y * 0.9,
            Quat::IDENTITY,
            Collider::cuboid(1.1, 0.7, 0.5),
        )]);
        let proxy = Collider::cuboid(1.2, 0.9, 0.6);
        let blocker = Collider::cuboid(0.025, 0.05, 0.05);
        let root = Vec3::new(10., 5., -7.);
        let q = Quat::from_rotation_y(0.53);
        let pose = |p| bevy_rapier3d::rapier::math::Pose::from_parts(p, q);
        for (x, actual_overlap) in [(1.17, false), (1.0, true)] {
            let block_pose = pose(root + q * Vec3::new(x, 0.95, 0.));
            let p = compare_shapes(
                &pose(root + Vec3::Y * 0.95),
                proxy.raw.as_ref(),
                &block_pose,
                blocker.raw.as_ref(),
            );
            let a = compare_shapes(
                &pose(root),
                actual.raw.as_ref(),
                &block_pose,
                blocker.raw.as_ref(),
            );
            assert_eq!(p["intersection"]["intersecting"], true);
            assert!(p["contact"]["signed_distance"].as_f64().unwrap() < 0.);
            assert_eq!(a["intersection"]["intersecting"], actual_overlap);
            assert_eq!(
                a["contact"]["signed_distance"].as_f64().unwrap() < 0.,
                actual_overlap
            );
        }
    }
    #[test]
    fn nonfinite_geometry_is_unknown_instead_of_a_clearance_claim() {
        let c = Collider::cuboid(1., 1., 1.);
        let bad =
            bevy_rapier3d::rapier::math::Pose::from_parts(Vec3::splat(f32::NAN), Quat::IDENTITY);
        let good = bevy_rapier3d::rapier::math::Pose::IDENTITY;
        assert_eq!(
            compare_shapes(&bad, c.raw.as_ref(), &good, c.raw.as_ref())["status"],
            "unknown: nonfinite pose"
        );
    }
}
