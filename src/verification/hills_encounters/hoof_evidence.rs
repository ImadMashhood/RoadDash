//! Actual fixed-pose mesh evidence. Never predicts/replaces a transform.
use super::*;
use crate::world_gen::hills::{
    mounted::MountedLimb,
    mounted_support::{Coverage, QueryStats},
};
use bevy::{asset::AssetEvent, ecs::message::MessageCursor, mesh::VertexAttributeValues};
use std::collections::BTreeMap;
// Safe population-sized ceiling; current views select5..10:5940 rows.
const MAX_ROWS: usize = 3 * 1500 + 8 * 480;
struct Foot {
    leg: usize,
    upper: Entity,
    lower: Entity,
    mesh: AssetId<Mesh>,
    triangles: Vec<[Vec3; 3]>,
}
struct Cache {
    index: usize,
    support_address: usize,
    feet: Vec<Foot>,
    provenance: Value,
    invalid: bool,
}
#[derive(Default)]
struct Stage {
    root: Option<Entity>,
    closed: bool,
    expected: u64,
    rows: u64,
    valid: u64,
    last: Option<u64>,
    consecutive: bool,
    max_deficit: Option<f64>,
    first_error: Option<String>,
    triangle_requests: u64,
    clipped_pairs: u64,
}
#[derive(Default)]
pub(super) struct Observer {
    caches: BTreeMap<Entity, Cache>,
    stages: BTreeMap<String, Stage>,
    rows: Vec<Value>,
    events: MessageCursor<AssetEvent<Mesh>>,
}
fn local(world: &World, e: Entity) -> Result<Transform, String> {
    let t = *world
        .get::<Transform>(e)
        .ok_or("current Transform missing")?;
    if !t.translation.is_finite()
        || !t.rotation.is_finite()
        || !t.rotation.is_normalized()
        || t.scale != Vec3::ONE
    {
        return Err(format!("unsupported current unscaled Transform {e:?}"));
    }
    Ok(t)
}
fn actual_graph(
    world: &World,
    root: Entity,
    upper: Entity,
    lower: Entity,
) -> Result<GlobalTransform, String> {
    if world.get::<ChildOf>(root).is_some()
        || world
            .get::<ChildOf>(upper)
            .is_none_or(|p| p.parent() != root)
        || world
            .get::<ChildOf>(lower)
            .is_none_or(|p| p.parent() != upper)
    {
        return Err("current lower/upper/root hierarchy changed".into());
    }
    // Original Transform scales are tested directly. Decomposing this propagated
    // affine and testing its rounded scale would reject valid quaternion graphs.
    Ok(GlobalTransform::from(local(world, root)?)
        .mul_transform(local(world, upper)?)
        .mul_transform(local(world, lower)?))
}
fn mesh_triangles(mesh: &Mesh) -> Result<Vec<[Vec3; 3]>, String> {
    if mesh.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList {
        return Err("actual lower mesh is not TriangleList".into());
    }
    let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return Err("CPU mesh positions missing".into());
    };
    let Some(ix) = mesh.indices() else {
        return Err("CPU mesh indices missing".into());
    };
    let ix: Vec<_> = ix.iter().collect();
    if ix.is_empty() || !ix.len().is_multiple_of(3) {
        return Err("CPU triangle topology unsupported".into());
    }
    let mut tris = Vec::with_capacity(ix.len() / 3);
    for t in ix.chunks_exact(3) {
        let mut p = [Vec3::ZERO; 3];
        for (p, &i) in p.iter_mut().zip(t) {
            *p = Vec3::from_array(*v.get(i).ok_or("mesh index outside positions")?);
            if !p.is_finite() {
                return Err("nonfinite mesh position".into());
            }
        }
        tris.push(p);
    }
    Ok(tris)
}
fn same_geometry(a: &[[Vec3; 3]], b: &[[Vec3; 3]]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            a.iter()
                .zip(b)
                .all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits))
        })
}
fn geometry_hash(tris: &[[Vec3; 3]]) -> String {
    let mut h = 14695981039346656037u64;
    for t in tris {
        for p in t {
            for v in p.to_array() {
                for byte in v.to_bits().to_le_bytes() {
                    h = (h ^ u64::from(byte)).wrapping_mul(1099511628211);
                }
            }
        }
    }
    format!("{h:016x}")
}
impl Cache {
    fn new(world: &mut World, root: Entity, index: usize) -> Result<Self, String> {
        let lower: Vec<_> = world
            .query::<(Entity, &MountedLimb)>()
            .iter(world)
            .filter_map(|(e, l)| {
                let (i, leg, low) = l.binding();
                (i == index && low).then_some((leg, e))
            })
            .collect();
        if lower.len() != 4 {
            return Err(format!("expected4 actual lower meshes, got{}", lower.len()));
        }
        let mount = world.get::<Mounted>(root).ok_or("Mounted lost")?;
        if mount.index != index {
            return Err("mounted source index changed".into());
        }
        let canonical = mount.support().foot_triangles();
        let assets = world
            .get_resource::<Assets<Mesh>>()
            .ok_or("CPU Mesh assets unavailable")?;
        let mut feet = Vec::new();
        let mut meta = Vec::new();
        let mut seen = [false; 4];
        for (leg, e) in lower {
            if leg >= 4 || seen[leg] {
                return Err("duplicate/invalid lower leg source identity".into());
            }
            seen[leg] = true;
            let upper = world
                .get::<ChildOf>(e)
                .ok_or("lower parent missing")?
                .parent();
            let role = world
                .get::<MountedLimb>(upper)
                .ok_or("upper MountedLimb missing")?
                .binding();
            if role != (index, leg, false) {
                return Err("upper role does not match lower".into());
            }
            let _ = actual_graph(world, root, upper, e)?;
            if world.get::<bevy::mesh::skinning::SkinnedMesh>(e).is_some()
                || world.get::<MeshMaterial3d<StandardMaterial>>(e).is_none()
            {
                return Err(
                    "actual lower is not the supported unskinned procedural StandardMaterial mesh"
                        .into(),
                );
            }
            let mesh = world
                .get::<Mesh3d>(e)
                .ok_or("actual lower Mesh3d missing")?
                .0
                .id();
            let triangles =
                mesh_triangles(assets.get(mesh).ok_or("actual lower CPU Mesh not ready")?)?;
            if !same_geometry(&triangles, canonical) {
                return Err(
                    "actual lower render triangles differ from scene support identity".into(),
                );
            }
            meta.push(json!({"leg":leg,"upper":upper.to_bits(),"lower":e.to_bits(),"mesh_asset_id":format!("{mesh:?}"),"triangle_count":triangles.len(),"geometry_fnv1a64":geometry_hash(&triangles)}));
            feet.push(Foot {
                leg,
                upper,
                lower: e,
                mesh,
                triangles,
            });
        }
        feet.sort_by_key(|f| f.leg);
        Ok(Self {
            index,
            support_address: std::ptr::from_ref(mount.support()) as usize,
            feet,
            provenance: json!({"root":root.to_bits(),"mounted_index":index,"mesh_bindings":meta,"canonical_geometry_fnv1a64":geometry_hash(canonical)}),
            invalid: false,
        })
    }
    fn sample(&self, world: &World, root: Entity) -> Result<Value, String> {
        if self.invalid {
            return Err("cached mesh identity modified/removed after validation".into());
        }
        if !world.get_resource::<Coverage>().is_some_and(|c| c.passed) {
            return Err("actual scene Ground coverage audit incomplete".into());
        }
        let mount = world.get::<Mounted>(root).ok_or("Mounted lost")?;
        if mount.index != self.index
            || std::ptr::from_ref(mount.support()) as usize != self.support_address
        {
            return Err("mounted scene support identity changed".into());
        }
        if !world.get::<Npc>(root).is_some_and(Npc::active)
            || world.get::<ColliderDisabled>(root).is_some()
            || world.get::<RigidBodyDisabled>(root).is_some()
        {
            return Err("selected original mount inactive/disabled".into());
        }
        let assets = world
            .get_resource::<Assets<Mesh>>()
            .ok_or("CPU Mesh assets lost")?;
        let support = mount.support();
        let mut stats = QueryStats::default();
        let mut worst = None;
        let mut graphs = Vec::with_capacity(4);
        for f in &self.feet {
            if world
                .get::<bevy::mesh::skinning::SkinnedMesh>(f.lower)
                .is_some()
                || world
                    .get::<MeshMaterial3d<StandardMaterial>>(f.lower)
                    .is_none()
            {
                return Err("current lower renderer changed to unsupported skin/material".into());
            }
            if world
                .get::<Mesh3d>(f.lower)
                .is_none_or(|m| m.0.id() != f.mesh)
                || !assets.contains(f.mesh)
            {
                return Err("live lower Mesh3d identity/readiness changed".into());
            }
            if world
                .get::<MountedLimb>(f.lower)
                .is_none_or(|l| l.binding() != (self.index, f.leg, true))
                || world
                    .get::<MountedLimb>(f.upper)
                    .is_none_or(|l| l.binding() != (self.index, f.leg, false))
            {
                return Err("live role identity changed".into());
            }
            let pose = actual_graph(world, root, f.upper, f.lower)?;
            for (foot_triangle, tri) in f.triangles.iter().enumerate() {
                let current = tri.map(|p| pose.transform_point(p));
                let hit = support
                    .observed_triangle_support(self.index, current, &mut stats)
                    .map_err(|e| format!("actual native triangle support: {e:?}"))?;
                if worst
                    .as_ref()
                    .is_none_or(|(old, _, _)| hit.signed_deficit > *old)
                {
                    worst = Some((
                        hit.signed_deficit,
                        hit.ground_triangle_index,
                        (f.lower, foot_triangle),
                    ));
                }
            }
            graphs.push(json!({"leg":f.leg,"upper":[local(world,f.upper)?.translation.to_array(),local(world,f.upper)?.rotation.to_array()],"lower":[local(world,f.lower)?.translation.to_array(),local(world,f.lower)?.rotation.to_array()],"composition":"root*upper*lower; original local scale exactly1"}));
        }
        let (deficit, ground, (foot, triangle)) =
            worst.ok_or("no actual lower triangles observed")?;
        let (entity, id, original_index, _) = support
            .ground_triangle(ground)
            .ok_or("support witness source missing")?;
        if world.get::<crate::world::Ground>(entity).is_none()
            || world.get::<Collider>(entity).is_none()
            || world.get::<ColliderDisabled>(entity).is_some()
            || world.get::<RigidBodyDisabled>(entity).is_some()
        {
            return Err("actual Ground witness entity unavailable/disabled".into());
        }
        Ok(
            json!({"max_signed_render_deficit_m":deficit,"all_current_triangles_clear":deficit<=0.,"ground_source":{"entity":entity.to_bits(),"id":id,"original_triangle":original_index,"buffer_geometry_fnv1a64":support.sources().iter().find(|s|s.entity==Some(entity)).map(|s|s.geometry_hash)},"worst_foot":{"entity":foot.to_bits(),"triangle":triangle},"root":pose_local_json(local(world,root)?),"actual_leg_graphs":graphs,"triangle_requests":stats.foot_triangle_requests,"clipped_pairs":stats.clipped_pairs}),
        )
    }
}
fn pose_local_json(t: Transform) -> Value {
    json!({"position":t.translation.to_array(),"rotation_xyzw":t.rotation.to_array(),"scale":t.scale.to_array()})
}
impl Observer {
    pub(super) fn poll_mesh_events(&mut self, world: &World) -> Vec<String> {
        // Also called every Last/render frame: zero-fixed-tick frames must not
        // discard a mesh mutation before the next fixed observation.
        if let Some(events) = world.get_resource::<Messages<AssetEvent<Mesh>>>() {
            for event in self.events.read(events) {
                if let AssetEvent::Modified { id } | AssetEvent::Removed { id } = event {
                    for cache in self.caches.values_mut() {
                        if cache.feet.iter().any(|f| f.mesh == *id) {
                            cache.invalid = true;
                        }
                    }
                }
            }
        } else {
            for cache in self.caches.values_mut() {
                cache.invalid = true;
            }
        }
        let mut errors = Vec::new();
        for (label, stage) in &mut self.stages {
            if !stage.closed
                && stage.first_error.is_none()
                && stage
                    .root
                    .is_some_and(|e| self.caches.get(&e).is_some_and(|c| c.invalid))
            {
                let error = format!(
                    "{label} current foot Mesh asset modified/removed during observation/capture"
                );
                stage.first_error = Some(error.clone());
                errors.push(error);
            }
        }
        errors
    }
    pub(super) fn close_stage(&mut self, label: &str) {
        if let Some(stage) = self.stages.get_mut(label) {
            stage.closed = true;
        }
    }
    pub(super) fn observe(
        &mut self,
        world: &mut World,
        label: &str,
        root: Entity,
        index: usize,
        tick: u64,
        expected: u64,
    ) -> Option<String> {
        let stage = self
            .stages
            .entry(label.to_owned())
            .or_insert_with(|| Stage {
                expected,
                root: Some(root),
                consecutive: true,
                ..default()
            });
        if stage.rows >= expected {
            return None;
        }
        stage.rows += 1;
        stage.consecutive &= stage.last.is_none_or(|last| tick == last + 1);
        stage.last = Some(tick);
        let result = (|| {
            if !world.contains_resource::<Messages<AssetEvent<Mesh>>>() {
                return Err("mesh mutation/lifetime event evidence unavailable".to_owned());
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = self.caches.entry(root) {
                entry.insert(Cache::new(world, root, index)?);
            }
            self.caches
                .get(&root)
                .ok_or("cache insertion failed")?
                .sample(world, root)
        })();
        let mut row = json!({"stage":label,"tick":tick,"race_elapsed":world.resource::<Race>().elapsed,"effective_phase":world.get::<Mounted>(root).map(|m|m.phase_time(world.resource::<Race>().elapsed)),"pose_scope":"current local Transform graph at FixedPostUpdate, after production fixed simulation; not previous render GlobalTransform or a fresh leg_bind forecast"});
        let mut new_error = None;
        match result {
            Ok(v) => {
                let deficit = v["max_signed_render_deficit_m"]
                    .as_f64()
                    .unwrap_or(f64::INFINITY);
                stage.max_deficit = Some(stage.max_deficit.map_or(deficit, |old| old.max(deficit)));
                stage.triangle_requests += v["triangle_requests"].as_u64().unwrap_or(0);
                stage.clipped_pairs += v["clipped_pairs"].as_u64().unwrap_or(0);
                if deficit.is_finite() && deficit <= 0. {
                    stage.valid += 1;
                } else if stage.first_error.is_none() {
                    let e = "actual current rendered foot intersects audited support".to_owned();
                    stage.first_error = Some(e.clone());
                    new_error = Some(e);
                }
                row["actual_native_hoof_geometry"] = v;
            }
            Err(error) => {
                if stage.first_error.is_none() {
                    stage.first_error = Some(error.clone());
                    new_error = Some(error.clone());
                }
                row["error"] = json!(error);
            }
        }
        if self.rows.len() < MAX_ROWS {
            self.rows.push(row);
        } else if stage.first_error.is_none() {
            let e = "bounded native hoof row storage exhausted".to_owned();
            stage.first_error = Some(e.clone());
            new_error = Some(e);
        }
        new_error
    }
    pub(super) fn stage(&self, label: &str) -> Value {
        self.stages.get(label).map_or(Value::Null,|s|json!({"samples":s.rows,"expected_samples":s.expected,"current_mesh_graph_samples_clear":s.valid,"consecutive_fixed_ticks":s.consecutive,"max_signed_render_deficit_m":s.max_deficit,"first_error":s.first_error,"discrete_current_geometry_complete":s.rows==s.expected&&s.valid==s.expected&&s.consecutive&&s.first_error.is_none(),"triangle_requests":s.triangle_requests,"clipped_pairs":s.clipped_pairs,"continuous_gait_proof":false,"art_or_performance_approval":false}))
    }
    pub(super) fn summary(&self, views: &[View]) -> Value {
        let expected: Vec<_> = views
            .iter()
            .filter(|v| matches!(v.focus, Focus::Mounted { .. }))
            .collect();
        let complete = !expected.is_empty()
            && expected.iter().all(|v| {
                self.stages.get(&v.label).is_some_and(|s| {
                    s.rows == v.ticks
                        && s.valid == v.ticks
                        && s.consecutive
                        && s.first_error.is_none()
                })
            });
        json!({"selected_mounted_stages":expected.len(),"expected_samples":expected.iter().map(|v|v.ticks).sum::<u64>(),"raw_row_count":self.rows.len(),"row_storage_bound":MAX_ROWS,"sampled_current_geometry_complete":complete,"stages":expected.iter().map(|v|json!({"label":v.label,"evidence":self.stage(&v.label)})).collect::<Vec<_>>(),"full_crossing_samples":1500,"scenic_samples":480,"continuous_gait_proof":false,"whole_oval_recurrence_proof":false,"human_art_or_contact_approval":false})
    }
    pub(super) fn rows(&self) -> &[Value] {
        &self.rows
    }
    pub(super) fn identities(&self) -> Value {
        json!({"bindings":self.caches.values().map(|c|&c.provenance).collect::<Vec<_>>(),"actual_mesh_local_triangles":self.caches.values().next().and_then(|c|c.feet.first()).map(|f|f.triangles.iter().map(|t|t.map(|p|p.to_array())).collect::<Vec<_>>()),"geometry_identity":"every actual mesh compared bitwise to support triangle identity once; subsequent handle/asset lifetime checked, Modified/Removed events invalidate cached proof","digest":"labelled FNV1a64; archive raw file SHA256 separately"})
    }
}

pub(super) fn sampled_acceptance(scope_finished: bool, summary: &Value) -> bool {
    scope_finished && summary.get("sampled_current_geometry_complete") == Some(&Value::Bool(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_graph_reads_live_nodes_without_affine_scale_decomposition() {
        let mut world = World::new();
        let root = world
            .spawn(Transform::from_xyz(5., 70., 9.).with_rotation(Quat::from_rotation_y(1.37)))
            .id();
        let upper = world
            .spawn((
                Transform::from_xyz(0.29, 1.02, 0.64).with_rotation(Quat::from_rotation_x(0.23)),
                ChildOf(root),
            ))
            .id();
        let lower = world
            .spawn((
                Transform::from_xyz(0., -0.48, 0.).with_rotation(Quat::from_rotation_x(-0.17)),
                ChildOf(upper),
            ))
            .id();
        let point = Vec3::new(0., -0.43, 0.04);
        let first = actual_graph(&world, root, upper, lower)
            .unwrap()
            .transform_point(point);
        world.get_mut::<Transform>(upper).unwrap().rotation = Quat::from_rotation_x(-0.2);
        let changed = actual_graph(&world, root, upper, lower)
            .unwrap()
            .transform_point(point);
        assert_ne!(first, changed); // Actual graph, not reconstructed leg_bind(t).
        world.get_mut::<Transform>(lower).unwrap().scale.x = 1.01;
        assert!(actual_graph(&world, root, upper, lower).is_err());
    }
    #[test]
    fn geometry_identity_is_bitwise_and_retains_triangle_topology() {
        let a = [[Vec3::ZERO, Vec3::X, Vec3::Z]];
        assert!(same_geometry(&a, &a));
        let mut b = a;
        b[0].swap(1, 2);
        assert!(!same_geometry(&a, &b));
        let mut b = a;
        b[0][0].x = -0.;
        assert!(!same_geometry(&a, &b));
        let mut b = a;
        b[0][1].x = 1f32.next_up();
        assert!(!same_geometry(&a, &b));
    }
    #[test]
    fn sampled_acceptance_needs_original_scope_gates_and_explicit_evidence() {
        let complete =
            json!({"sampled_current_geometry_complete":true,"continuous_gait_proof":false});
        assert!(sampled_acceptance(true, &complete));
        assert!(!sampled_acceptance(false, &complete));
        assert!(!sampled_acceptance(true, &Value::Null));
        assert!(!sampled_acceptance(
            true,
            &json!({"sampled_current_geometry_complete":false})
        ));
        assert_eq!(complete["continuous_gait_proof"], false);
    }
    #[test]
    fn mutation_on_zero_fixed_render_frame_invalidates_open_stage_only() {
        let mut world = World::new();
        world.init_resource::<Messages<AssetEvent<Mesh>>>();
        let root = world.spawn_empty().id();
        let mut assets = Assets::<Mesh>::default();
        let mesh = assets.add(Cuboid::default()).id();
        let mut observer = Observer::default();
        observer.caches.insert(
            root,
            Cache {
                index: 5,
                support_address: 0,
                feet: vec![Foot {
                    leg: 0,
                    upper: root,
                    lower: root,
                    mesh,
                    triangles: vec![],
                }],
                provenance: Value::Null,
                invalid: false,
            },
        );
        observer.stages.insert(
            "open".into(),
            Stage {
                root: Some(root),
                expected: 1500,
                rows: 1500,
                valid: 1500,
                consecutive: true,
                ..default()
            },
        );
        observer.stages.insert(
            "previously-closed".into(),
            Stage {
                root: Some(root),
                closed: true,
                expected: 1500,
                rows: 1500,
                valid: 1500,
                consecutive: true,
                ..default()
            },
        );
        world.write_message(AssetEvent::<Mesh>::Modified { id: mesh });
        // Calls the render/Last hook directly, with no FixedUpdate execution.
        assert_eq!(observer.poll_mesh_events(&world).len(), 1);
        assert!(observer.stage("open")["first_error"].is_string());
        assert_eq!(
            observer.stage("open")["discrete_current_geometry_complete"],
            false
        );
        assert!(observer.stage("previously-closed")["first_error"].is_null());
        assert_eq!(
            observer.stage("previously-closed")["continuous_gait_proof"],
            false
        );
    }
}
