//! Scene-owned support for unchanged rendered mounted feet. No collision exemption.
use super::{Track, mounted};
use bevy::{mesh::VertexAttributeValues, prelude::*};
use std::{collections::HashMap, sync::Arc};

#[derive(Debug)]
pub enum Error {
    InvalidMesh,
    InvalidGround,
    InvalidActor,
    OutsideCoverage,
    NoGroundCoverage,
    Kernel(rr_core::foot_support::Error),
    NonConvergent,
}
#[derive(Clone, Copy)]
struct Bounds {
    min: Vec2,
    max: Vec2,
}
impl Bounds {
    fn contains(self, min: Vec2, max: Vec2) -> bool {
        min.cmpge(self.min).all() && max.cmple(self.max).all()
    }
    fn overlaps(self, min: Vec2, max: Vec2) -> bool {
        min.cmple(self.max).all() && max.cmpge(self.min).all()
    }
}
fn bounds(v: [Vec3; 3]) -> (Vec2, Vec2) {
    v.into_iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(lo, hi), p| (lo.min(p.xz()), hi.max(p.xz())),
    )
}
fn hash_word(hash: &mut u64, value: u64) {
    for byte in value.to_le_bytes() {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
}
fn track_key(track: &Track) -> u64 {
    let mut hash = 14695981039346656037;
    // Cold generation/Changed<Track> validation only; never in the pose loop.
    if let Ok(bytes) = serde_json::to_vec(&track.definition) {
        for byte in bytes {
            hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
        }
    }
    for p in &track.points {
        for value in p.to_array() {
            hash_word(&mut hash, u64::from(value.to_bits()));
        }
    }
    for &d in &track.distances {
        hash_word(&mut hash, u64::from(d.to_bits()));
    }
    hash_word(&mut hash, u64::from(track.length.to_bits()));
    for point in [track.bounds.0, track.bounds.1] {
        for value in point.to_array() {
            hash_word(&mut hash, u64::from(value.to_bits()));
        }
    }
    if let Some(branch) = &track.hills_branch {
        hash_word(&mut hash, track_key(branch));
    }
    hash
}
#[derive(Clone, serde::Serialize)]
pub struct Source {
    pub id: String,
    pub entity: Option<Entity>,
    pub input_triangles: usize,
    pub retained_triangles: usize,
    /// FNV1a64 of original triangle indices and final world f32 vertex bits;
    /// identity/diagnostic guard only, not a cryptographic certificate.
    pub geometry_hash: u64,
}
#[derive(Clone)]
struct Triangle {
    points: [Vec3; 3],
    bounds: Bounds,
    prepared: rr_core::foot_support::PreparedGround,
    source: usize,
    original_index: usize,
}
/// Immutable geometry; all Arc owners are actual mounted entities. Dropping the
/// scene's mounted entities retires it, including all query buckets/mesh data.
pub struct MountedSupport {
    sources: Vec<Source>,
    triangles: Vec<Triangle>,
    cells: HashMap<(i32, i32), Vec<usize>>,
    coverage: Vec<Bounds>,
    foot: Vec<[Vec3; 3]>,
    track_key: u64,
    #[cfg(test)]
    reference_query: bool,
}
#[derive(Default, Clone, Copy, serde::Serialize)]
pub struct QueryStats {
    pub foot_triangle_requests: u64,
    pub cell_candidate_visits: u64,
    pub clipped_pairs: u64,
    pub correction_passes: u64,
    pub kernel_calls: u64,
    pub memoized_pair_results: u64,
}
/// Read-only witness for an ACTUAL observed triangle, not a gait forecast.
#[derive(Clone, Copy)]
pub(crate) struct ObservedSupport {
    pub signed_deficit: f64,
    pub ground_triangle_index: usize,
}
fn max_observed_support(old: ObservedSupport, value: f64, index: usize) -> ObservedSupport {
    let selected = old.signed_deficit.max(value);
    // f64::max may select a different signed-zero bit pattern even when `>`
    // reports equality. Attribute the witness to an input with the chosen bits.
    let ground_triangle_index = if selected.to_bits() == old.signed_deficit.to_bits() {
        old.ground_triangle_index
    } else {
        index
    };
    ObservedSupport {
        signed_deficit: selected,
        ground_triangle_index,
    }
}
// Results live for exactly one immutable foot/ground query. Capacity exhaustion
// recomputes the original kernel; it never drops a candidate or a max fold.
#[derive(Clone, Copy)]
struct PairResult {
    index: usize,
    value: Option<f64>,
}
struct PairMemo {
    pairs: [PairResult; 32],
    len: usize,
}
impl Default for PairMemo {
    fn default() -> Self {
        Self {
            pairs: [PairResult {
                index: usize::MAX,
                value: None,
            }; 32],
            len: 0,
        }
    }
}
impl PairMemo {
    fn get(&self, index: usize) -> Option<Option<f64>> {
        self.pairs[..self.len]
            .iter()
            .find(|pair| pair.index == index)
            .map(|pair| pair.value)
    }
    fn insert(&mut self, index: usize, value: Option<f64>) {
        if let Some(pair) = self.pairs.get_mut(self.len) {
            *pair = PairResult { index, value };
            self.len += 1;
        }
    }
}
pub struct Builder {
    support: MountedSupport,
}
impl Builder {
    pub fn new(track: &Track, mesh: &Mesh) -> Result<Self, Error> {
        let Some(VertexAttributeValues::Float32x3(vertices)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return Err(Error::InvalidMesh);
        };
        let Some(indices) = mesh.indices() else {
            return Err(Error::InvalidMesh);
        };
        let indices: Vec<_> = indices.iter().collect();
        if indices.is_empty()
            || !indices.len().is_multiple_of(3)
            || vertices.iter().flatten().any(|v| !v.is_finite())
        {
            return Err(Error::InvalidMesh);
        }
        let mut foot = Vec::with_capacity(indices.len() / 3);
        for triangle in indices.chunks_exact(3) {
            let mut points = [Vec3::ZERO; 3];
            for (point, &index) in points.iter_mut().zip(triangle) {
                *point = Vec3::from_array(*vertices.get(index).ok_or(Error::InvalidMesh)?);
            }
            foot.push(points);
        }
        let mut coverage = Vec::with_capacity(mounted::COUNT);
        // A norm bound includes ALL gait/yaw angles, not a sampled time envelope.
        let shape = mounted::lower_leg_collider();
        let Some(compound) = shape.raw.as_compound() else {
            return Err(Error::InvalidMesh);
        };
        let mut radius = foot
            .iter()
            .flatten()
            .map(|p| p.length())
            .fold(0f32, f32::max);
        for (pose, shape) in compound.shapes() {
            let Some(box_shape) = shape.as_cuboid() else {
                return Err(Error::InvalidMesh);
            };
            for i in 0..8 {
                let point = pose.translation
                    + pose.rotation
                        * (box_shape.half_extents
                            * Vec3::new(
                                if i & 4 == 0 { -1. } else { 1. },
                                if i & 2 == 0 { -1. } else { 1. },
                                if i & 1 == 0 { -1. } else { 1. },
                            ));
                radius = radius.max(point.length());
            }
        }
        for actor in 0..mounted::COUNT {
            let mut attachment = 0f32;
            for leg in 0..4 {
                let (upper, lower) = mounted::leg_bind(actor, leg, 0.);
                attachment =
                    attachment.max(upper.translation.length() + lower.translation.length());
            }
            let (min, max) =
                mounted::support_path_bounds(track, actor, (attachment + radius).next_up());
            coverage.push(Bounds { min, max });
        }
        Ok(Self {
            support: MountedSupport {
                sources: Vec::new(),
                triangles: Vec::new(),
                cells: HashMap::new(),
                coverage,
                foot,
                track_key: track_key(track),
                #[cfg(test)]
                reference_query: false,
            },
        })
    }
    /// Capture the SAME final local collision buffers, before they are moved into
    /// Collider::trimesh. World coordinates round-trip through the same origin.
    pub fn capture(
        &mut self,
        id: String,
        origin: Vec3,
        vertices: &[Vec3],
        indices: &[[u32; 3]],
    ) -> Result<usize, Error> {
        if !origin.is_finite() || vertices.iter().any(|p| !p.is_finite()) {
            return Err(Error::InvalidGround);
        }
        let source = self.support.sources.len();
        let mut hash = 14695981039346656037;
        let mut retained = 0;
        for (original_index, triangle) in indices.iter().enumerate() {
            let mut points = [Vec3::ZERO; 3];
            hash_word(&mut hash, original_index as u64);
            for (point, &index) in points.iter_mut().zip(triangle) {
                *point = origin + *vertices.get(index as usize).ok_or(Error::InvalidGround)?;
                for v in point.to_array() {
                    hash_word(&mut hash, u64::from(v.to_bits()));
                }
            }
            let (lo, hi) = bounds(points);
            if self.support.coverage.iter().any(|b| b.overlaps(lo, hi)) {
                self.support.triangles.push(Triangle {
                    points,
                    bounds: Bounds { min: lo, max: hi },
                    prepared: rr_core::foot_support::PreparedGround::new(
                        points.map(|p| p.to_array().map(f64::from)),
                    ),
                    source,
                    original_index,
                });
                retained += 1;
            }
        }
        self.support.sources.push(Source {
            id,
            entity: None,
            input_triangles: indices.len(),
            retained_triangles: retained,
            geometry_hash: hash,
        });
        Ok(source)
    }
    pub fn bind_entity(&mut self, source: usize, entity: Entity) -> Result<(), Error> {
        let source = self
            .support
            .sources
            .get_mut(source)
            .ok_or(Error::InvalidGround)?;
        if source.entity.replace(entity).is_some() {
            return Err(Error::InvalidGround);
        }
        Ok(())
    }
    pub fn finish(mut self) -> Result<Arc<MountedSupport>, Error> {
        if self.support.sources.iter().any(|s| s.entity.is_none())
            || self.support.triangles.is_empty()
        {
            return Err(Error::InvalidGround);
        }
        for (index, triangle) in self.support.triangles.iter().enumerate() {
            let Bounds { min, max } = triangle.bounds;
            // Clip insertion to each complete patrol domain. Inclusive floor
            // ranges retain cells containing a shared boundary point, even when
            // most of that cell lies outside the domain.
            for domain in &self.support.coverage {
                let min = min.max(domain.min);
                let max = max.min(domain.max);
                if min.cmpgt(max).any() {
                    continue;
                }
                let lo = (min / 4.).floor().as_ivec2();
                let hi = (max / 4.).floor().as_ivec2();
                for x in lo.x..=hi.x {
                    for z in lo.y..=hi.y {
                        let bucket = self.support.cells.entry((x, z)).or_default();
                        // Domains may overlap. The outer triangle order means
                        // this index, if already present, is still the last one.
                        if bucket.last() != Some(&index) {
                            bucket.push(index);
                        }
                    }
                }
            }
        }
        Ok(Arc::new(self.support))
    }
}
impl MountedSupport {
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }
    pub fn matches_track(&self, track: &Track) -> bool {
        self.track_key == track_key(track)
    }
    pub fn ground_triangle(&self, index: usize) -> Option<(Entity, &str, usize, [Vec3; 3])> {
        let t = self.triangles.get(index)?;
        let s = self.sources.get(t.source)?;
        Some((s.entity?, &s.id, t.original_index, t.points))
    }
    fn triangle_deficit(
        &self,
        actor: usize,
        foot: [Vec3; 3],
        stats: &mut QueryStats,
    ) -> Result<f64, Error> {
        self.observed_triangle_support(actor, foot, stats)
            .map(|v| v.signed_deficit)
    }
    pub(crate) fn observed_triangle_support(
        &self,
        actor: usize,
        foot: [Vec3; 3],
        stats: &mut QueryStats,
    ) -> Result<ObservedSupport, Error> {
        #[cfg(test)]
        if self.reference_query {
            return self.observed_triangle_support_reference(actor, foot, stats);
        }
        if foot.iter().any(|p| !p.is_finite()) {
            return Err(Error::InvalidMesh);
        }
        stats.foot_triangle_requests += 1;
        let (min, max) = bounds(foot);
        let domain = self.coverage.get(actor).ok_or(Error::InvalidActor)?;
        if !domain.contains(min, max) {
            return Err(Error::OutsideCoverage);
        }
        let lo = (min / 4.).floor().as_ivec2();
        let hi = (max / 4.).floor().as_ivec2();
        let foot = foot.map(|p| p.to_array().map(f64::from));
        let mut best: Option<ObservedSupport> = None;
        // A foot wholly inside one cell cannot revisit an index. Only a
        // multi-cell query creates a bounded stack-local kernel-result memo.
        // Every original visit still folds its value, preserving signed-zero
        // and equal-height witness selection in the exact original order.
        let mut memo = (lo != hi).then(PairMemo::default);
        for x in lo.x..=hi.x {
            for z in lo.y..=hi.y {
                if let Some(candidates) = self.cells.get(&(x, z)) {
                    for &index in candidates {
                        stats.cell_candidate_visits += 1;
                        let triangle = &self.triangles[index];
                        if !triangle.bounds.overlaps(min, max) {
                            continue;
                        }
                        stats.clipped_pairs += 1;
                        let value = if let Some(value) =
                            memo.as_ref().and_then(|memo| memo.get(index))
                        {
                            stats.memoized_pair_results += 1;
                            value
                        } else {
                            stats.kernel_calls += 1;
                            let value = triangle.prepared.support(foot).map_err(Error::Kernel)?;
                            if let Some(memo) = &mut memo {
                                memo.insert(index, value);
                            }
                            value
                        };
                        if let Some(value) = value {
                            best = Some(match best {
                                Some(old) => max_observed_support(old, value, index),
                                None => ObservedSupport {
                                    signed_deficit: value,
                                    ground_triangle_index: index,
                                },
                            });
                        }
                    }
                }
            }
        }
        best.ok_or(Error::NoGroundCoverage)
    }
    #[cfg(test)]
    fn observed_triangle_support_reference(
        &self,
        actor: usize,
        foot: [Vec3; 3],
        stats: &mut QueryStats,
    ) -> Result<ObservedSupport, Error> {
        if foot.iter().any(|p| !p.is_finite()) {
            return Err(Error::InvalidMesh);
        }
        stats.foot_triangle_requests += 1;
        let (min, max) = bounds(foot);
        let domain = self.coverage.get(actor).ok_or(Error::InvalidActor)?;
        if !domain.contains(min, max) {
            return Err(Error::OutsideCoverage);
        }
        let lo = (min / 4.).floor().as_ivec2();
        let hi = (max / 4.).floor().as_ivec2();
        let foot = foot.map(|p| p.to_array().map(f64::from));
        let mut best: Option<ObservedSupport> = None;
        // Repeated bucket entries are intentionally harmless: immutable index,
        // no per-query allocation/stamp state, identical max over actual pairs.
        for x in lo.x..=hi.x {
            for z in lo.y..=hi.y {
                if let Some(candidates) = self.cells.get(&(x, z)) {
                    for &index in candidates {
                        stats.cell_candidate_visits += 1;
                        let ground = self.triangles[index].points;
                        let (a, b) = bounds(ground);
                        if !(Bounds { min: a, max: b }).overlaps(min, max) {
                            continue;
                        }
                        stats.clipped_pairs += 1;
                        let ground = ground.map(|p| p.to_array().map(f64::from));
                        stats.kernel_calls += 1;
                        if let Some(value) =
                            rr_core::foot_support::support_lift_for_triangles(foot, ground)
                                .map_err(Error::Kernel)?
                        {
                            best = Some(match best {
                                Some(old) => max_observed_support(old, value, index),
                                None => ObservedSupport {
                                    signed_deficit: value,
                                    ground_triangle_index: index,
                                },
                            });
                        }
                    }
                }
            }
        }
        best.ok_or(Error::NoGroundCoverage)
    }
    pub fn foot_triangles(&self) -> &[[Vec3; 3]] {
        &self.foot
    }
    /// Maximum signed actual floorY-footY. Positive means render penetration;
    /// this reports geometry and never changes a pose or classifies a hitbox.
    pub fn rendered_foot_deficit(
        &self,
        actor: usize,
        elapsed: f32,
        pose: Transform,
    ) -> Result<f64, Error> {
        self.rendered_foot_deficit_recorded(actor, elapsed, pose, &mut QueryStats::default())
    }
    fn rendered_foot_deficit_recorded(
        &self,
        actor: usize,
        elapsed: f32,
        pose: Transform,
        stats: &mut QueryStats,
    ) -> Result<f64, Error> {
        if actor >= mounted::COUNT
            || !elapsed.is_finite()
            || !pose.translation.is_finite()
            || !pose.rotation.is_finite()
        {
            return Err(Error::InvalidActor);
        }
        let root = GlobalTransform::from(pose);
        let mut deficit = f64::NEG_INFINITY;
        for leg in 0..4 {
            let (upper, lower) = mounted::leg_bind(actor, leg, elapsed);
            let pose = root.mul_transform(upper).mul_transform(lower);
            for foot in &self.foot {
                deficit = deficit.max(self.triangle_deficit(
                    actor,
                    foot.map(|p| pose.transform_point(p)),
                    stats,
                )?);
            }
        }
        if !deficit.is_finite() {
            return Err(Error::NoGroundCoverage);
        }
        Ok(deficit)
    }
    pub fn height(&self, actor: usize, elapsed: f32, base: Transform) -> Result<f32, Error> {
        self.height_recorded(actor, elapsed, base, &mut QueryStats::default())
    }
    pub fn height_recorded(
        &self,
        actor: usize,
        elapsed: f32,
        base: Transform,
        stats: &mut QueryStats,
    ) -> Result<f32, Error> {
        if actor >= mounted::COUNT
            || !elapsed.is_finite()
            || !base.translation.is_finite()
            || !base.rotation.is_finite()
        {
            return Err(Error::InvalidActor);
        }
        // The installed Rapier adapter obtains its kinematic target from
        // GlobalTransform::compute_transform(), then writes that rotation back.
        // Its f32 affine decomposition can change a yaw quaternion by one ULP,
        // moving a far-coordinate foot vertex onto a different support sample.
        // Predict that existing conversion without changing the requested yaw.
        let backend_rotation = GlobalTransform::from(base).compute_transform().rotation;
        let mut height = base.translation.y;
        // Bound computation, NOT a contact tolerance. Each positive residual
        // requires a new directed root-Y correction; failure stays explicit.
        for _ in 0..8 {
            stats.correction_passes += 1;
            let evaluated = Transform {
                translation: base.translation.with_y(height),
                ..base
            };
            let mut deficit =
                self.rendered_foot_deficit_recorded(actor, elapsed, evaluated, stats)?;
            if backend_rotation != base.rotation {
                let backend_pose = Transform {
                    rotation: backend_rotation,
                    ..evaluated
                };
                deficit = deficit.max(self.rendered_foot_deficit_recorded(
                    actor,
                    elapsed,
                    backend_pose,
                    stats,
                )?);
            }
            if deficit <= 0. {
                return Ok(height);
            }
            let next = ((f64::from(height) + deficit) as f32).next_up();
            if !next.is_finite() || next <= height {
                return Err(Error::NonConvergent);
            }
            height = next;
        }
        Err(Error::NonConvergent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn crossing_plane() -> (Track, Arc<MountedSupport>) {
        let track = Track::hills().unwrap();
        let foot = mounted::support_foot_mesh();
        let mut builder = Builder::new(&track, &foot).unwrap();
        let center = mounted::pose(&track, 5, 0.).translation;
        let vertices = [
            Vec3::new(center.x - 24., 70.025, center.z - 24.),
            Vec3::new(center.x + 24., 70.025, center.z - 24.),
            Vec3::new(center.x - 24., 70.025, center.z + 24.),
            Vec3::new(center.x + 24., 70.025, center.z + 24.),
        ];
        let source = builder
            .capture(
                "test/flat-road".into(),
                Vec3::ZERO,
                &vertices,
                &[[0, 1, 2], [1, 3, 2]],
            )
            .unwrap();
        let mut world = World::new();
        builder
            .bind_entity(source, world.spawn_empty().id())
            .unwrap();
        (track, builder.finish().unwrap())
    }
    #[test]
    fn rendered_support_keeps_clear_initial_pose_and_corrects_real_edge_low_pose() {
        let (track, support) = crossing_plane();
        let initial = mounted::pose(&track, 5, 0.);
        assert_eq!(
            support.height(5, 0., initial).unwrap(),
            initial.translation.y
        );
        let old = mounted::pose(&track, 5, 23.05);
        let height = support.height(5, 23.05, old).unwrap();
        assert!(height - old.translation.y > 0.09);
        let corrected = Transform {
            translation: old.translation.with_y(height),
            ..old
        };
        assert_eq!(support.height(5, 23.05, corrected).unwrap(), height);
        assert_eq!(corrected.rotation, old.rotation);
        assert_eq!(corrected.translation.xz(), old.translation.xz());
    }
    #[test]
    fn unsupported_or_outside_scene_never_becomes_empty_ground() {
        let (track, support) = crossing_plane();
        let old = mounted::pose(&track, 5, 0.);
        assert!(matches!(
            support.height(mounted::COUNT, 0., old),
            Err(Error::InvalidActor)
        ));
        assert!(matches!(
            support.height(5, f32::NAN, old),
            Err(Error::InvalidActor)
        ));
        let outside = Transform::from_xyz(1e9, 0., 1e9);
        assert!(matches!(
            support.height(5, 0., outside),
            Err(Error::OutsideCoverage)
        ));
        assert!(
            Builder::new(&track, &mounted::support_foot_mesh())
                .unwrap()
                .finish()
                .is_err()
        );
    }
    #[test]
    fn captured_final_buffers_keep_source_identity_and_roundtrip_vertices() {
        let track = Track::hills().unwrap();
        let mut builder = Builder::new(&track, &mounted::support_foot_mesh()).unwrap();
        let origin = mounted::pose(&track, 5, 0.).translation;
        let local = [
            Vec3::new(-1., 0., -1.),
            Vec3::new(1., 0., -1.),
            Vec3::new(-1., 0., 1.),
        ];
        let original = local;
        let source = builder
            .capture("road/0/fixture".into(), origin, &local, &[[0, 1, 2]])
            .unwrap();
        let mut world = World::new();
        let entity = world.spawn_empty().id();
        builder.bind_entity(source, entity).unwrap();
        let support = builder.finish().unwrap();
        let (owner, id, triangle, points) = support.ground_triangle(0).unwrap();
        assert_eq!(owner, entity);
        assert_eq!(id, "road/0/fixture");
        assert_eq!(triangle, 0);
        assert_eq!(points, local.map(|p| origin + p));
        assert_eq!(local, original);
        assert_eq!(support.sources()[0].input_triangles, 1);
        assert_eq!(support.sources()[0].retained_triangles, 1);
        assert_ne!(support.sources()[0].geometry_hash, 0);
    }

    #[test]
    fn observed_max_witness_matches_selected_signed_zero_bits() {
        for (left, right) in [
            (-0., 0.),
            (0., -0.),
            (-0., -0.),
            (0., 0.),
            (-1., 0.),
            (0., -1.),
            (2., 3.),
            (3., 2.),
            (2., 2.),
        ] {
            let old = ObservedSupport {
                signed_deficit: left,
                ground_triangle_index: 11,
            };
            let selected = max_observed_support(old, right, 22);
            assert_eq!(selected.signed_deficit.to_bits(), left.max(right).to_bits());
            let witness = if selected.ground_triangle_index == 11 {
                left
            } else {
                assert_eq!(selected.ground_triangle_index, 22);
                right
            };
            assert_eq!(selected.signed_deficit.to_bits(), witness.to_bits());
        }
    }

    #[test]
    fn large_floor_indexes_only_scoped_cells_and_preserves_boundary_support() {
        let track = Track::hills().unwrap();
        let mut builder = Builder::new(&track, &mounted::support_foot_mesh()).unwrap();
        builder.support.coverage = vec![
            Bounds {
                min: Vec2::splat(-0.125),
                max: Vec2::splat(4.),
            },
            Bounds {
                min: Vec2::new(3.9, 0.2),
                max: Vec2::new(4., 3.9),
            },
        ];
        let vertices = [
            Vec3::new(-1024., 2., -1024.),
            Vec3::new(1024., 2., -1024.),
            Vec3::new(-1024., 2., 1024.),
            Vec3::new(1024., 2., 1024.),
        ];
        let source = builder
            .capture(
                "test/large-floor".into(),
                Vec3::ZERO,
                &vertices,
                &[[0, 1, 2], [1, 3, 2]],
            )
            .unwrap();
        let mut world = World::new();
        builder
            .bind_entity(source, world.spawn_empty().id())
            .unwrap();
        let support = builder.finish().unwrap();
        // The unscoped floor spans 513 squared cells. Only these nine closed
        // domain cells are indexed; overlapping domains do not duplicate IDs.
        assert_eq!(support.cells.len(), 9);
        for x in -1..=1 {
            for z in -1..=1 {
                assert_eq!(support.cells.get(&(x, z)).unwrap(), &[0, 1]);
            }
        }
        let mut stats = QueryStats::default();
        for triangle in [
            [
                Vec3::new(-0.125, 1., -0.125),
                Vec3::new(0., 1., -0.125),
                Vec3::new(-0.125, 1., 0.),
            ],
            [
                Vec3::new(3.9, 1., 4.),
                Vec3::new(4., 1., 3.9),
                Vec3::new(4., 1., 4.),
            ],
            [
                Vec3::new(4., 1., -0.125),
                Vec3::new(4., 1., 4.),
                Vec3::new(4., 2., 4.),
            ],
        ] {
            assert_eq!(
                support.triangle_deficit(0, triangle, &mut stats).unwrap(),
                1.
            );
        }
        let outside = [Vec3::new(4f32.next_up(), 1., 0.); 3];
        assert!(matches!(
            support.triangle_deficit(0, outside, &mut stats),
            Err(Error::OutsideCoverage)
        ));
    }

    #[test]
    fn unknown_ground_uses_actual_triangles_not_empty_broad_aabb() {
        let domain = Bounds {
            min: Vec2::ZERO,
            max: Vec2::ONE,
        };
        let points = [
            Vec3::new(-2., 0., 0.9),
            Vec3::new(0.9, 0., -2.),
            Vec3::new(-2., 0., -2.),
        ];
        let shape =
            bevy_rapier3d::parry::shape::SharedShape::trimesh(points.to_vec(), vec![[0, 1, 2]])
                .unwrap();
        assert!(
            !actual_ground_overlaps(shape.as_ref(), GlobalTransform::IDENTITY, &[domain], 0)
                .unwrap()
        );
        let raised = [
            Vec3::new(0.25, 4., 0.25),
            Vec3::new(0.75, 4., 0.25),
            Vec3::new(0.5, 4., 0.75),
        ];
        let shape =
            bevy_rapier3d::parry::shape::SharedShape::trimesh(raised.to_vec(), vec![[0, 1, 2]])
                .unwrap();
        assert!(
            actual_ground_overlaps(shape.as_ref(), GlobalTransform::IDENTITY, &[domain], 0)
                .unwrap()
        );
    }
    #[test]
    fn vertical_unknown_ground_is_scoped_collision_evidence_not_a_floor() {
        let domain = Bounds {
            min: Vec2::ZERO,
            max: Vec2::ONE,
        };
        let outside = [
            Vec3::new(2., 0., -1.),
            Vec3::new(2., 3., 0.5),
            Vec3::new(2., 0., 2.),
        ];
        let inside = [
            Vec3::new(0.5, 0., 0.25),
            Vec3::new(0.5, 3., 0.5),
            Vec3::new(0.5, 0., 0.75),
        ];
        assert!(!projected_triangle_overlaps(outside, domain));
        assert!(projected_triangle_overlaps(inside, domain));
        // The audit rejects the intersecting unknown collider. It never feeds
        // this vertical triangle to the floor kernel or ignores its collision.
    }
}

/// One cold audit of ALL actual resident Ground colliders. Geometry not captured
/// above must be provably disjoint from every full-patrol support domain. This
/// audits bridge/imported city/other producers, not an assumed station ordering.
#[derive(Resource, Default, serde::Serialize)]
pub struct Coverage {
    pub ground_entities: usize,
    pub captured_entities: usize,
    pub disjoint_other_entities: usize,
    pub errors: Vec<String>,
    pub passed: bool,
}

fn projected_triangle_overlaps(points: [Vec3; 3], domain: Bounds) -> bool {
    let p = points.map(|p| [f64::from(p.x), f64::from(p.z)]);
    let min = domain.min.to_array().map(f64::from);
    let max = domain.max.to_array().map(f64::from);
    let rect = [
        [min[0], min[1]],
        [max[0], min[1]],
        [max[0], max[1]],
        [min[0], max[1]],
    ];
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let inside = |p: [f64; 2]| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1];
    if p.into_iter().any(inside) {
        return true;
    }
    let on = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        orient(a, b, c) == 0.
            && c[0] >= a[0].min(b[0])
            && c[0] <= a[0].max(b[0])
            && c[1] >= a[1].min(b[1])
            && c[1] <= a[1].max(b[1])
    };
    if orient(p[0], p[1], p[2]) != 0. {
        for q in rect {
            let a = orient(p[0], p[1], q);
            let b = orient(p[1], p[2], q);
            let c = orient(p[2], p[0], q);
            if (a >= 0. && b >= 0. && c >= 0.) || (a <= 0. && b <= 0. && c <= 0.) {
                return true;
            }
        }
    }
    for i in 0..3 {
        let a = p[i];
        let b = p[(i + 1) % 3];
        for j in 0..4 {
            let c = rect[j];
            let d = rect[(j + 1) % 4];
            let x = orient(a, b, c);
            let y = orient(a, b, d);
            let z = orient(c, d, a);
            let w = orient(c, d, b);
            if ((x > 0. && y < 0.) || (x < 0. && y > 0.))
                && ((z > 0. && w < 0.) || (z < 0. && w > 0.))
                || on(a, b, c)
                || on(a, b, d)
                || on(c, d, a)
                || on(c, d, b)
            {
                return true;
            }
        }
    }
    false
}
fn actual_ground_overlaps(
    shape: &dyn bevy_rapier3d::parry::shape::Shape,
    pose: GlobalTransform,
    domains: &[Bounds],
    depth: usize,
) -> Result<bool, Error> {
    if depth > 64 {
        return Err(Error::InvalidGround);
    }
    let aabb = shape.compute_local_aabb();
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for i in 0..8 {
        let p = Vec3::new(
            if i & 4 == 0 { aabb.mins.x } else { aabb.maxs.x },
            if i & 2 == 0 { aabb.mins.y } else { aabb.maxs.y },
            if i & 1 == 0 { aabb.mins.z } else { aabb.maxs.z },
        );
        let p = pose.transform_point(p).xz();
        min = min.min(p);
        max = max.max(p);
    }
    if !min.is_finite() || !max.is_finite() {
        return Err(Error::InvalidGround);
    }
    if !domains.iter().any(|d| d.overlaps(min, max)) {
        return Ok(false);
    }
    if let Some(mesh) = shape.as_trimesh() {
        for triangle in mesh.indices() {
            let points = triangle.map(|i| pose.transform_point(mesh.vertices()[i as usize]));
            if domains
                .iter()
                .any(|d| projected_triangle_overlaps(points, *d))
            {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if let Some(compound) = shape.as_compound() {
        for (p, s) in compound.shapes() {
            let child = pose.mul_transform(
                Transform::from_translation(p.translation).with_rotation(p.rotation),
            );
            if actual_ground_overlaps(s.as_ref(), child, domains, depth + 1)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if let Some(cube) = shape.as_cuboid() {
        let v: [Vec3; 8] = std::array::from_fn(|i| {
            pose.transform_point(
                cube.half_extents
                    * Vec3::new(
                        if i & 4 == 0 { -1. } else { 1. },
                        if i & 2 == 0 { -1. } else { 1. },
                        if i & 1 == 0 { -1. } else { 1. },
                    ),
            )
        });
        for indices in [
            [0, 1, 2],
            [1, 3, 2],
            [4, 6, 5],
            [5, 6, 7],
            [0, 4, 1],
            [1, 4, 5],
            [2, 3, 6],
            [3, 7, 6],
            [0, 2, 4],
            [2, 6, 4],
            [1, 5, 3],
            [3, 5, 7],
        ] {
            let triangle = indices.map(|i| v[i]);
            if domains
                .iter()
                .any(|d| projected_triangle_overlaps(triangle, *d))
            {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    Err(Error::InvalidGround)
}
fn scene_transform(world: &World, entity: Entity, depth: usize) -> Option<GlobalTransform> {
    if depth > 64 {
        return None;
    }
    let transform = *world.get::<Transform>(entity)?;
    if let Some(parent) = world.get::<ChildOf>(entity) {
        Some(scene_transform(world, parent.parent(), depth + 1)?.mul_transform(transform))
    } else {
        Some(GlobalTransform::from(transform))
    }
}
pub(crate) fn validate_scene(world: &mut World) {
    use bevy_rapier3d::prelude::*;
    let Some(support) = world
        .query::<&mounted::Mounted>()
        .iter(world)
        .next()
        .map(|m| m.support.clone())
    else {
        return;
    };
    let mut result = Coverage::default();
    if world
        .query::<&mounted::Mounted>()
        .iter(world)
        .any(|m| !Arc::ptr_eq(&support, &m.support))
    {
        result
            .errors
            .push("mounted entities retain inconsistent scene support owners".into());
    }
    let mut observed = std::collections::HashSet::new();
    let grounds: Vec<_> = world
        .query_filtered::<(
            Entity,
            &Collider,
            &Transform,
            Option<&ChildOf>,
            Option<&RigidBody>,
            Has<ColliderDisabled>,
            Has<RigidBodyDisabled>,
            Has<Sensor>,
        ), With<crate::world::Ground>>()
        .iter(world)
        .map(|(e, c, t, p, b, disabled, body_disabled, sensor)| {
            (
                e,
                c.clone(),
                *t,
                p.is_some(),
                b.copied(),
                disabled || body_disabled || sensor,
            )
        })
        .collect();
    for (entity, collider, transform, parented, body, disabled) in grounds {
        result.ground_entities += 1;
        if let Some(source) = support.sources.iter().find(|s| s.entity == Some(entity)) {
            observed.insert(entity);
            result.captured_entities += 1;
            if parented
                || disabled
                || body.is_some_and(|b| b != RigidBody::Fixed)
                || transform.rotation != Quat::IDENTITY
                || transform.scale != Vec3::ONE
            {
                result.errors.push(format!(
                    "captured Ground policy/transform changed {entity:?}"
                ));
                continue;
            }
            let Some(mesh) = collider.raw.as_trimesh() else {
                result
                    .errors
                    .push(format!("captured Ground is not TriMesh {entity:?}"));
                continue;
            };
            let mut hash = 14695981039346656037;
            for (index, triangle) in mesh.indices().iter().enumerate() {
                hash_word(&mut hash, index as u64);
                for &vertex in triangle {
                    let world = transform.translation + mesh.vertices()[vertex as usize];
                    for value in world.to_array() {
                        hash_word(&mut hash, u64::from(value.to_bits()));
                    }
                }
            }
            if hash != source.geometry_hash || mesh.indices().len() != source.input_triangles {
                result.errors.push(format!(
                    "captured Ground final-buffer hash mismatch {} {entity:?}",
                    source.id
                ));
            }
        } else {
            let Some(pose) = scene_transform(world, entity, 0) else {
                result.errors.push(format!(
                    "uncaptured Ground transform unsupported {entity:?}"
                ));
                continue;
            };
            match actual_ground_overlaps(collider.raw.as_ref(), pose, &support.coverage, 0) {
                Ok(false) => result.disjoint_other_entities += 1,
                Ok(true) => result.errors.push(format!(
                    "uncaptured Ground triangles/shape overlap full-patrol domain {entity:?}"
                )),
                Err(error) => result.errors.push(format!(
                    "uncaptured Ground overlapping-domain proof unsupported {entity:?}: {error:?}"
                )),
            }
        }
    }
    for source in &support.sources {
        if source.entity.is_none_or(|e| !observed.contains(&e)) {
            result
                .errors
                .push(format!("captured Ground source missing {}", source.id));
        }
    }
    result.passed = result.errors.is_empty();
    for failure in &result.errors {
        error!("mounted support coverage: {failure}");
    }
    world.insert_resource(result);
}

#[cfg(test)]
#[path = "mounted_support_precompute_tests.rs"]
mod precompute_tests;
