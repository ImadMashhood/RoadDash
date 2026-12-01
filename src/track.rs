use bevy::prelude::*;
use rr_content::track::{Sector, Surface, TrackDef};
pub const ROAD_HALF: f32 = 6.5;
pub const LAPS: u32 = 1;
pub mod hills;
pub mod metropolis;
const PROJECTION_BLOCK_SEGMENTS: usize = 64;
#[derive(Clone, Copy)]
struct ProjectionBlock {
    min: Vec2,
    max: Vec2,
}
#[derive(Resource)]
pub struct Track {
    pub definition: TrackDef,
    pub points: Vec<Vec3>,
    projection_blocks: Vec<ProjectionBlock>,
    pub distances: Vec<f32>,
    widths: Vec<f32>,
    banks: Vec<f32>,
    sectors: Vec<Sector>,
    surfaces: Vec<Surface>,
    pub length: f32,
    start_apron: f32,
    pub bounds: (Vec3, Vec3),
    pub city_surface: Option<rr_content::city::CitySettings>,
    pub metropolis: Option<std::sync::Arc<rr_content::metropolis::Metropolis>>,
    pub hills_branch: Option<Box<Track>>,
    pub earthworks: Option<Box<crate::world_gen::ground::Earthworks>>,
}
impl Default for Track {
    fn default() -> Self {
        Self::from_json(include_str!("../content/tracks/handling.json"))
            .expect("built-in handling road")
    }
}
impl Track {
    pub fn race_interval(&self) -> rr_core::race::RaceInterval {
        if self.metropolis.is_some() {
            rr_core::race::RaceInterval::METROPOLIS
        } else {
            rr_core::race::RaceInterval {
                start: 0.,
                finish: self.length
                    - if matches!(
                        self.definition.id.as_str(),
                        "hills-01" | "valley-run-01" | "city-run-5300"
                    ) {
                        1000.
                    } else {
                        0.
                    },
            }
        }
    }
    pub fn uses_timing_lines(&self) -> bool {
        self.metropolis.is_some()
            || matches!(
                self.definition.id.as_str(),
                "hills-01" | "valley-run-01" | "city-run-5300"
            )
    }

    pub fn gate_station(&self, index: usize) -> Option<f32> {
        let gate = self.definition.checkpoints.get(index)?;
        let station = gate.fraction * self.length;
        let finish = self.race_interval().finish;
        if self.definition.closed {
            Some(station)
        } else if index + 1 == self.definition.checkpoints.len() {
            Some(finish)
        } else {
            (station < finish).then_some(station)
        }
    }

    pub fn grid_station(&self, offset: f32) -> f32 {
        self.race_interval().grid_station(offset)
    }
    pub fn selected() -> Self {
        if let Some(path) = std::env::var_os("ROADDASH_TRACK") {
            if path == "hills" {
                return Self::hills().expect("validated Hills course");
            }
            if path == "metro" {
                return Self::metropolis().expect("approved metropolis course");
            }
            let path = if path == "valley" || path == "city" {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(if path == "city" {
                    "content/tracks/city5300.json"
                } else {
                    "content/tracks/valley.json"
                })
            } else {
                path.into()
            };
            Self::from_json(&std::fs::read_to_string(path).expect("read ROADDASH_TRACK"))
                .expect("validate ROADDASH_TRACK")
        } else {
            Self::metropolis().expect("approved metropolis course")
        }
    }
    pub fn from_json(json: &str) -> Result<Self, String> {
        Self::from_definition(TrackDef::from_json(json)?)
    }
    pub fn from_definition(definition: TrackDef) -> Result<Self, String> {
        definition.validate()?;
        let cp = &definition.control_points;
        let n = cp.len();
        let mut points = Vec::new();
        let mut widths = Vec::new();
        let mut banks = Vec::new();
        let mut sectors = Vec::new();
        let mut surfaces = Vec::new();
        for i in 0..if definition.closed { n } else { n - 1 } {
            let p0 = if !definition.closed && i == 0 {
                2.0 * Vec3::from_array(cp[0].position) - Vec3::from_array(cp[1].position)
            } else {
                Vec3::from_array(cp[(i + n - 1) % n].position)
            };
            let p1 = Vec3::from_array(cp[i].position);
            let p2 = Vec3::from_array(cp[(i + 1) % n].position);
            let p3 = if !definition.closed && i + 2 == n {
                2.0 * p2 - p1
            } else {
                Vec3::from_array(cp[(i + 2) % n].position)
            };
            let count = (p1.distance(p2) / 1.25).ceil() as usize;
            for j in 0..count {
                let t = j as f32 / count as f32;
                let p = 0.5
                    * ((2.0 * p1)
                        + (-p0 + p2) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
                        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t);
                if !p.is_finite() {
                    return Err("nonfinite spline".into());
                }
                points.push(p);
                widths.push(cp[i].half_width.lerp(cp[(i + 1) % n].half_width, t));
                banks.push(
                    cp[i]
                        .bank_degrees
                        .lerp(cp[(i + 1) % n].bank_degrees, t)
                        .to_radians(),
                );
                sectors.push(cp[i].sector);
                surfaces.push(cp[i].surface);
            }
        }
        let end = if definition.closed {
            &cp[0]
        } else {
            &cp[n - 1]
        };
        points.push(Vec3::from_array(end.position));
        widths.push(end.half_width);
        banks.push(end.bank_degrees.to_radians());
        sectors.push(end.sector);
        surfaces.push(end.surface);
        let mut distances = vec![0.0];
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for pair in points.windows(2) {
            let span = pair[0].distance(pair[1]);
            if span < 0.001 {
                return Err("degenerate spline".into());
            }
            distances.push(distances.last().unwrap() + span);
            min = min.min(pair[0]);
            max = max.max(pair[0]);
        }
        let length = *distances.last().unwrap();
        if !(100.0..=20000.0).contains(&length) {
            return Err("route length outside 100 m to 20 km".into());
        }

        let city_surface = if definition.id.as_str() == rr_content::city::TRACK_ID {
            Some(
                serde_json::from_str(crate::world_gen::city::SETTINGS_JSON).expect("city settings"),
            )
        } else {
            None
        };
        let start_apron = definition
            .spawns
            .iter()
            .map(|s| -s.distance + 40.)
            .fold(250., f32::max);
        let mut track = Self {
            start_apron,
            city_surface,
            definition,
            points,
            projection_blocks: Vec::new(),
            distances,
            widths,
            banks,
            sectors,
            surfaces,
            length,
            bounds: (min, max),
            earthworks: None,
            hills_branch: None,
            metropolis: None,
        };
        if matches!(track.definition.id.as_str(), "hills-01" | "hills-east-01") {
            track.normalize_hills_stations();
            track.import_hills_city_samples();
        }
        track.rebuild_projection_blocks();
        if track.is_hills() {
            track.hills_branch = Some(Box::new(Self::from_json(hills::EAST_JSON)?));
        }
        for spawn in &track.definition.spawns {
            if spawn.lane.abs() + 0.6 > track.half_width(spawn.distance) {
                return Err("spawn outside safe road width".into());
            }
        }
        for prop in &track.definition.props {
            if matches!(
                prop.kind,
                rr_content::track::PropKind::Building | rr_content::track::PropKind::Farm
            ) && !track.scenery_fits(
                track.sample(prop.fraction * track.length, prop.lane).0,
                12.0,
                2.0,
            ) {
                return Err("authored building overlaps the road".into());
            }
        }
        // Coarse continuous-segment test rejects spline self-crossings; nearby
        // adjacent samples are excluded, grade-separated segments are permitted.
        let coarse: Vec<_> = (0..(length / 10.0) as usize)
            .map(|i| track.sample(i as f32 * 10.0, 0.0).0)
            .collect();
        for i in 0..coarse.len() - 1 {
            for j in i + 3..coarse.len() - 1 {
                let (a, b, c, d) = (coarse[i], coarse[i + 1], coarse[j], coarse[j + 1]);
                let cross = |u: Vec3, v: Vec3| u.x * v.z - u.z * v.x;
                if cross(b - a, c - a) * cross(b - a, d - a) < 0.0
                    && cross(d - c, a - c) * cross(d - c, b - c) < 0.0
                    && ((a.y + b.y) - (c.y + d.y)).abs() < 10.0
                {
                    return Err("self-crossing centerline/checkpoint corridor".into());
                }
            }
        }
        Ok(track)
    }
    fn segment(&self, d: f32) -> (usize, f32) {
        let d = if self.definition.closed {
            d.rem_euclid(self.length)
        } else {
            d.clamp(self.distances[0], self.length)
        };
        let i = self
            .distances
            .partition_point(|x| *x <= d)
            .saturating_sub(1)
            .min(self.points.len() - 2);
        (
            i,
            (d - self.distances[i]) / (self.distances[i + 1] - self.distances[i]),
        )
    }
    fn rebuild_projection_blocks(&mut self) {
        self.projection_blocks = (0..self.points.len() - 1)
            .step_by(PROJECTION_BLOCK_SEGMENTS)
            .map(|start| {
                let end = (start + PROJECTION_BLOCK_SEGMENTS).min(self.points.len() - 1);
                let mut bounds = self.points[start..=end].iter().fold(
                    ProjectionBlock {
                        min: Vec2::splat(f32::INFINITY),
                        max: Vec2::splat(f32::NEG_INFINITY),
                    },
                    |bounds, point| ProjectionBlock {
                        min: bounds.min.min(point.xz()),
                        max: bounds.max.max(point.xz()),
                    },
                );
                // The first segment extends behind an open course's grid.
                // Its conservative block must contain that whole apron too.
                if start == 0 && !self.definition.closed {
                    let apron = self.points[0]
                        - (self.points[1] - self.points[0]).with_y(0.).normalize()
                            * self.start_apron;
                    bounds.min = bounds.min.min(apron.xz());
                    bounds.max = bounds.max.max(apron.xz());
                }
                bounds
            })
            .collect();
    }
    pub fn half_width(&self, d: f32) -> f32 {
        let (i, t) = self.segment(d);
        let a = self.widths[i];
        let b = self.widths[i + 1];
        // Preserve an authored constant-width interval exactly. Newer glam
        // interpolation can round a == b by one ULP at interior samples.
        if a == b { a } else { a.lerp(b, t) }
    }
    pub fn sector(&self, d: f32) -> Sector {
        self.sectors[self.segment(d).0]
    }
    pub fn surface(&self, d: f32, lane: f32) -> Surface {
        self.surface_route(0, d, lane)
    }
    pub fn surface_route(&self, route: usize, d: f32, lane: f32) -> Surface {
        // Lane belongs to the race path; actual city streets can be offset from it.
        let lane = lane - self.street_offset(route, d);
        if let Some(c) = &self.city_surface {
            let cross = d
                .rem_euclid(c.block_pitch_m)
                .min(c.block_pitch_m - d.rem_euclid(c.block_pitch_m));
            if lane.abs() <= c.road_width_m / 2.0 + c.sidewalk_width_m
                || (lane.abs() - c.parallel_road_offset_m).abs()
                    <= c.parallel_road_width_m / 2.0 + c.sidewalk_width_m
                || (cross <= c.cross_street_width_m / 2.0
                    && lane.abs() <= c.parallel_road_offset_m + 20.0)
            {
                return Surface::Asphalt;
            }
            return Surface::Grass;
        }
        if self.is_hills() && lane.abs() > self.half_width(d) {
            // A rider off one town branch can already be on the other branch.
            let point = self.sample_route(route, d, lane).0;
            if (hills::SPLIT - 30.0..=hills::MERGE + 30.0).contains(&d) {
                let (s, l, _) = self.project_route(1 - route.min(1), point, d);
                if l.abs() <= self.half_width(s) {
                    return Surface::Asphalt;
                }
            }
            if rr_core::surface::hills_ground(d) == Surface::Sand {
                return Surface::Sand;
            }
        }
        if lane.abs() > self.half_width(d) + 1.5 {
            Surface::Grass
        } else if lane.abs() > self.half_width(d) {
            Surface::Gravel
        } else {
            self.surfaces[self.segment(d).0]
        }
    }
    pub fn sample(&self, d: f32, lane: f32) -> (Vec3, Quat) {
        let (i, t) = self.segment(d);
        let forward = (self.points[i + 1] - self.points[i]).normalize();
        let side = Vec3::Y.cross(forward).normalize();
        let up = forward.cross(side);
        let q = Quat::from_mat3(&Mat3::from_cols(side, up, forward))
            * Quat::from_rotation_z(self.banks[i].lerp(self.banks[i + 1], t));
        let mut p = self.points[i].lerp(self.points[i + 1], t) - q * Vec3::X * lane;
        if !self.definition.closed {
            p += forward
                * if d < self.distances[0] {
                    d - self.distances[0]
                } else if d > self.length {
                    d - self.length
                } else {
                    0.0
                };
        }
        if self.metropolis.is_some() {
            p.y = self.terrain_height(p.x, p.z) + 0.025;
        } else if lane.abs() > self.half_width(d) + self.definition.verge_width {
            p.y = self.terrain_height(p.x, p.z) + 0.1;
        }
        (p, q)
    }
    pub fn project(&self, point: Vec3, near: f32) -> (f32, f32, f32) {
        if self.projection_blocks.is_empty() {
            return self.project_full_scan(point, near);
        }
        let mut best = (0.0, 0.0, f32::INFINITY);
        // A known station supplies only a conservative upper bound. Every block
        // that could beat it is still scanned in original segment order, so
        // self-near hairpins and first-segment ties keep their exact result.
        let (hint, t) = self.segment(near);
        let hint_point = self.points[hint].lerp(self.points[hint + 1], t.clamp(0., 1.));
        let mut upper = point.xz().distance(hint_point.xz());
        if !upper.is_finite() {
            upper = f32::INFINITY;
        }
        // Patrol support often has no useful station hint. Seed a tighter
        // upper bound from an actual vertex in the nearest block, never from
        // the block's lower bound. Still visit candidate segments in original
        // order below, preserving hairpin and equidistant-segment tie results.
        if let Some((index, _)) =
            self.projection_blocks
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    let p = point.xz();
                    p.distance_squared(p.clamp(a.min, a.max))
                        .total_cmp(&p.distance_squared(p.clamp(b.min, b.max)))
                })
        {
            let start = index * PROJECTION_BLOCK_SEGMENTS;
            let end = (start + PROJECTION_BLOCK_SEGMENTS).min(self.points.len() - 1);
            for vertex in &self.points[start..=end] {
                upper = upper.min(point.xz().distance(vertex.xz()));
            }
        }
        for (block_index, block) in self.projection_blocks.iter().enumerate() {
            let lower_squared = point
                .xz()
                .clamp(block.min, block.max)
                .distance_squared(point.xz());
            // Two metres covers floating-point roundoff in the bounded 20 km
            // authoring domain while still rejecting distant route blocks.
            if lower_squared > (upper + 2.).powi(2) {
                continue;
            }
            let start = block_index * PROJECTION_BLOCK_SEGMENTS;
            let end = (start + PROJECTION_BLOCK_SEGMENTS).min(self.points.len() - 1);
            for i in start..end {
                let pair = &self.points[i..=i + 1];
                let edge = (pair[1] - pair[0]).with_y(0.0);
                let t = ((point - pair[0]).with_y(0.0).dot(edge) / edge.length_squared()).clamp(
                    if i == 0 && !self.definition.closed {
                        -self.start_apron / edge.length()
                    } else {
                        0.0
                    },
                    1.0,
                );
                let delta = (point - pair[0].lerp(pair[1], t)).with_y(0.0);
                let distance = delta.length();
                if distance < best.2 {
                    let d = self.distances[i] + t * (self.distances[i + 1] - self.distances[i]);
                    let progress = if self.definition.closed {
                        near + (d - near + self.length * 0.5).rem_euclid(self.length)
                            - self.length * 0.5
                    } else {
                        d
                    };
                    let right = Vec3::new(-edge.z, 0.0, edge.x).normalize();
                    best = (progress, delta.dot(right), distance);
                    upper = distance;
                }
            }
        }
        best
    }
    fn project_full_scan(&self, point: Vec3, near: f32) -> (f32, f32, f32) {
        let mut best = (0.0, 0.0, f32::INFINITY);
        for (i, pair) in self.points.windows(2).enumerate() {
            let edge = (pair[1] - pair[0]).with_y(0.0);
            let t = ((point - pair[0]).with_y(0.0).dot(edge) / edge.length_squared()).clamp(
                if i == 0 && !self.definition.closed {
                    -self.start_apron / edge.length()
                } else {
                    0.0
                },
                1.0,
            );
            let delta = (point - pair[0].lerp(pair[1], t)).with_y(0.0);
            let distance = delta.length();
            if distance < best.2 {
                let d = self.distances[i] + t * (self.distances[i + 1] - self.distances[i]);
                let progress = if self.definition.closed {
                    near + (d - near + self.length * 0.5).rem_euclid(self.length)
                        - self.length * 0.5
                } else {
                    d
                };
                let right = Vec3::new(-edge.z, 0.0, edge.x).normalize();
                best = (progress, delta.dot(right), distance);
            }
        }
        best
    }
    /// Single-valued terrain shared by mesh collision and off-road controller.
    /// A flat safe verge follows each road; distant hills blend smoothly away.
    pub fn terrain_height(&self, x: f32, z: f32) -> f32 {
        if let Some(m) = &self.metropolis {
            return m.elevation_profile.height(x, z);
        }
        if let Some(c) = &self.city_surface {
            return crate::world_gen::city::surface_height(c, x, z);
        }
        let base = self.base_terrain_height(x, z);
        self.earthworks
            .as_ref()
            .map_or(base, |e| e.height(x, z, base))
    }
    pub fn base_terrain_height(&self, x: f32, z: f32) -> f32 {
        if let Some(m) = &self.metropolis {
            return m.elevation_profile.height(x, z);
        }
        if let Some(c) = &self.city_surface {
            return crate::world_gen::city::surface_height(c, x, z);
        }
        let point = Vec3::new(x, 0.0, z);
        let mut best = (0, f32::INFINITY);
        for i in (0..self.points.len() - 1).step_by(12) {
            let dist = (self.points[i] - point).with_y(0.0).length_squared();
            if dist < best.1 {
                best = (i, dist);
            }
        }
        let mut closest = Vec3::ZERO;
        let mut lateral_height = 0.0;
        let mut distance = f32::INFINITY;
        let start = best.0.saturating_sub(12);
        let end = (best.0 + 13).min(self.points.len() - 1);
        for i in start..end {
            let edge = (self.points[i + 1] - self.points[i]).with_y(0.0);
            let t = ((point - self.points[i]).dot(edge) / edge.length_squared()).clamp(
                if i == 0 && !self.definition.closed {
                    -self.start_apron / edge.length()
                } else {
                    0.0
                },
                1.0,
            );
            let p = self.points[i].lerp(self.points[i + 1], t);
            let d = (point - p).with_y(0.0).length();
            if d < distance {
                distance = d;
                closest = p;
                let side = Vec3::Y.cross(edge).normalize();
                lateral_height =
                    (point - p).dot(side) * self.banks[i].lerp(self.banks[i + 1], t).tan();
            }
        }
        let blend = ((distance - 18.0) / 100.0).clamp(0.0, 1.0);
        let blend = blend * blend * (3.0 - 2.0 * blend);
        let hill = match self.sectors[best.0] {
            Sector::Farms => 0.08,
            Sector::City => 0.02,
            Sector::Hills => 1.0,
        };
        if matches!(self.definition.id.as_str(), "hills-01" | "hills-east-01") {
            // A nearest-road elevation is only a local road-bed constraint. Using
            // it as the distant mountain base creates vertical Voronoi cliffs
            // wherever two winding road sections have different elevations.
            let blend = ((distance - 18.) / 42.).clamp(0., 1.);
            let blend = blend * blend * (3. - 2. * blend);
            let base =
                (closest.y + lateral_height - 0.35).lerp(self.hills_remote_height(x, z), blend);
            let base = self.hills_city_terrain(x, z, self.distances[best.0], base);
            return self.hills_canyon_height(x, z, base);
        }
        let remote = if self.definition.id.as_str() == "valley-run-01" {
            closest.y
                + hill
                    * (12.0 * (z * 0.009).sin()
                        + 8.0 * (x * 0.012).cos()
                        + (distance * 0.08).min(18.0))
        } else {
            let legacy_hill = ((z - 440.0) / 260.0).clamp(0.0, 1.0);
            legacy_hill * (42.0 + 25.0 * (z * 0.009).sin() + 18.0 * (x * 0.012).cos())
        };
        (closest.y + lateral_height - 0.35).lerp(remote, blend)
    }
    /// Local projection for terrain classification, using a bounded coarse/refine search.
    pub fn nearby_station(&self, x: f32, z: f32) -> (f32, f32) {
        let p = Vec2::new(x, z);
        let i = (0..self.points.len())
            .step_by(24)
            .min_by(|a, b| {
                self.points[*a]
                    .xz()
                    .distance_squared(p)
                    .total_cmp(&self.points[*b].xz().distance_squared(p))
            })
            .unwrap_or(0);
        let mut best = (0.0, 0.0, f32::INFINITY);
        for k in i.saturating_sub(24)..(i + 25).min(self.points.len() - 1) {
            let a = self.points[k].xz();
            let edge = self.points[k + 1].xz() - a;
            let t = ((p - a).dot(edge) / edge.length_squared()).clamp(0.0, 1.0);
            let delta = p - a - edge * t;
            let distance = delta.length_squared();
            if distance < best.2 {
                best = (
                    self.distances[k].lerp(self.distances[k + 1], t),
                    delta.dot(Vec2::new(-edge.y, edge.x).normalize()),
                    distance,
                );
            }
        }
        (best.0, best.1)
    }
    pub fn scenery_fits(&self, center: Vec3, radius: f32, margin: f32) -> bool {
        let (d, _, distance) = self.project(center, 0.0);
        distance > self.half_width(d) + radius + margin
            && self
                .hills_branch
                .as_ref()
                .is_none_or(|branch| branch.scenery_fits(center, radius, margin))
    }
    pub fn curvature(&self, d: f32) -> f32 {
        let (_, a) = self.sample(d - 4.0, 0.0);
        let (_, b) = self.sample(d + 4.0, 0.0);
        let va = (a * Vec3::Z).with_y(0.0).normalize();
        let vb = (b * Vec3::Z).with_y(0.0).normalize();
        va.cross(vb).y.atan2(va.dot(vb)) / 8.0
    }
}
/// Ordered physical gates. Progress alone (teleport, reverse crossing, shortcut)
/// cannot complete a lap. Crossing tolerance includes the walkable verge.
#[derive(Clone, Debug)]
pub struct GateProgress {
    pub next: usize,
    pub completed_laps: u32,
}
impl Default for GateProgress {
    fn default() -> Self {
        Self {
            next: 1,
            completed_laps: 0,
        }
    }
}
impl GateProgress {
    pub fn observe(&mut self, track: &Track, from: Vec3, to: Vec3, before: f32, after: f32) {
        self.observe_route(track, 0, from, to, before, after);
    }
    pub fn timing_armed(&self, track: &Track) -> bool {
        self.next + 1 == track.definition.checkpoints.len()
    }

    pub fn observe_race(
        &mut self,
        track: &Track,
        route: usize,
        from: Vec3,
        to: Vec3,
        before: f32,
        after: f32,
    ) {
        if !track.uses_timing_lines() {
            self.observe_route(track, route, from, to, before, after);
            return;
        }
        if after <= before || after - before > 30. || from.distance_squared(to) > 900. {
            return;
        }
        let finish_index = track.definition.checkpoints.len() - 1;
        let interval = track.race_interval();
        let armed = self.timing_armed(track);
        let target = if armed {
            interval.finish
        } else {
            interval.start
        };
        if before <= target && after >= target && Self::crosses_line(track, route, from, to, target)
        {
            if armed {
                self.completed_laps = 1;
            } else {
                self.next = finish_index;
            }
        }
    }

    pub fn observe_route(
        &mut self,
        track: &Track,
        route: usize,
        from: Vec3,
        to: Vec3,
        before: f32,
        after: f32,
    ) {
        if after <= before || after - before > 30.0 {
            return;
        }
        while self.next + 1 < track.definition.checkpoints.len()
            && track.gate_station(self.next).is_none()
        {
            self.next += 1;
        }
        let Some(base) = track.gate_station(self.next) else {
            return;
        };
        let target = if track.definition.closed {
            base + ((before - base) / track.length).ceil() * track.length
        } else {
            base
        };
        if before > target || after < target {
            return;
        }
        if !Self::crosses_line(track, route, from, to, target) {
            return;
        }
        if !track.definition.closed && self.next + 1 == track.definition.checkpoints.len() {
            self.completed_laps = 1;
        } else if self.next == 0 {
            self.completed_laps += 1;
            self.next = 1;
        } else {
            self.next = (self.next + 1) % track.definition.checkpoints.len();
        }
    }

    fn crosses_line(track: &Track, route: usize, from: Vec3, to: Vec3, target: f32) -> bool {
        let (p, q) = track.sample_route(route, target, 0.0);
        let forward = q * Vec3::Z;
        let a = (from - p).dot(forward);
        let b = (to - p).dot(forward);
        if a > 0.1 || b < -0.1 || b - a < 0.0001 {
            return false;
        }
        let point = from.lerp(to, (-a / (b - a)).clamp(0.0, 1.0));
        if (point - p).dot(q * Vec3::X).abs()
            > track.half_width(target) + track.definition.verge_width
            || (point - p).dot(q * Vec3::Y).abs() > 4.0
        {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hills_finishes_on_either_route_without_intermediate_gates() {
        let track = Track::hills().unwrap();
        let interval = track.race_interval();
        for route in 0..=1 {
            let mut timing = GateProgress::default();
            let cross = |timing: &mut GateProgress, station, lane, direction: f32| {
                let before = station - direction;
                let after = station + direction;
                timing.observe_race(
                    &track,
                    route,
                    track.sample_route(route, before, lane).0,
                    track.sample_route(route, after, lane).0,
                    before,
                    after,
                );
            };
            cross(&mut timing, interval.finish, 5.5, 1.);
            assert_eq!(timing.completed_laps, 0);
            cross(&mut timing, interval.start, -2., 1.);
            cross(&mut timing, interval.finish, 5.5, -1.);
            assert_eq!(timing.completed_laps, 0);
            cross(&mut timing, interval.finish, 5.5, 1.);
            assert_eq!(timing.completed_laps, 1);
        }
    }

    // The pre-index algorithm is retained as a test oracle for progress, lane,
    // and distance bits across near hints and far/off-road points.
    fn full_scan(track: &Track, point: Vec3, near: f32) -> (f32, f32, f32) {
        let mut best = (0.0, 0.0, f32::INFINITY);
        for (i, pair) in track.points.windows(2).enumerate() {
            let edge = (pair[1] - pair[0]).with_y(0.0);
            let t = ((point - pair[0]).with_y(0.0).dot(edge) / edge.length_squared()).clamp(
                if i == 0 && !track.definition.closed {
                    -track.start_apron / edge.length()
                } else {
                    0.0
                },
                1.0,
            );
            let delta = (point - pair[0].lerp(pair[1], t)).with_y(0.0);
            let distance = delta.length();
            if distance < best.2 {
                let d = track.distances[i] + t * (track.distances[i + 1] - track.distances[i]);
                let progress = if track.definition.closed {
                    near + (d - near + track.length * 0.5).rem_euclid(track.length)
                        - track.length * 0.5
                } else {
                    d
                };
                let right = Vec3::new(-edge.z, 0.0, edge.x).normalize();
                best = (progress, delta.dot(right), distance);
            }
        }
        best
    }
    #[test]
    fn projection_index_matches_full_scan_bit_exactly_on_all_courses() {
        for track in [
            Track::default(),
            Track::from_json(include_str!("../content/tracks/valley.json")).unwrap(),
            Track::from_json(include_str!("../content/tracks/city5300.json")).unwrap(),
            Track::metropolis().unwrap(),
            Track::hills().unwrap(),
        ] {
            for route in 0..if track.hills_branch.is_some() { 2 } else { 1 } {
                let path = if route == 1 && track.hills_branch.is_some() {
                    track.hills_branch.as_deref().unwrap()
                } else {
                    &track
                };
                assert_eq!(
                    path.projection_blocks.len(),
                    (path.points.len() - 1).div_ceil(PROJECTION_BLOCK_SEGMENTS)
                );
                for index in 0..=24 {
                    let station = path.length * index as f32 / 24.;
                    for lane in [-260., -95., -19., 0., 19., 95., 260.] {
                        let (point, _) = path.sample(station, lane);
                        for near in [station, 0., path.length - station] {
                            let actual = path.project(point, near);
                            let expected = full_scan(path, point, near);
                            assert_eq!(
                                [actual.0.to_bits(), actual.1.to_bits(), actual.2.to_bits()],
                                [
                                    expected.0.to_bits(),
                                    expected.1.to_bits(),
                                    expected.2.to_bits()
                                ],
                                "{} route {route} station {station} lane {lane} near {near}",
                                path.definition.id.as_str()
                            );
                        }
                    }
                }
                // Exercise arbitrary points between and outside road folds, not
                // only points generated from a known station. The hint is often
                // intentionally on the wrong side of the course.
                let min = path
                    .points
                    .iter()
                    .fold(Vec2::splat(f32::INFINITY), |a, p| a.min(p.xz()))
                    - Vec2::splat(400.);
                let max = path
                    .points
                    .iter()
                    .fold(Vec2::splat(f32::NEG_INFINITY), |a, p| a.max(p.xz()))
                    + Vec2::splat(400.);
                let mut seed = 0x4d59_5df4_u32;
                for index in 0..128 {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let x = min.x + (max.x - min.x) * (seed as f32 / u32::MAX as f32);
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let z = min.y + (max.y - min.y) * (seed as f32 / u32::MAX as f32);
                    let point = Vec3::new(x, index as f32 * 0.17, z);
                    for near in [-2. * path.length, 0., path.length * 0.5, 3. * path.length] {
                        let actual = path.project(point, near);
                        let expected = full_scan(path, point, near);
                        assert_eq!(
                            [actual.0.to_bits(), actual.1.to_bits(), actual.2.to_bits()],
                            [
                                expected.0.to_bits(),
                                expected.1.to_bits(),
                                expected.2.to_bits()
                            ],
                            "{} route {route} random {index} near {near}",
                            path.definition.id.as_str()
                        );
                    }
                }
                for index in (0..path.points.len()).step_by((path.points.len() / 32).max(1)) {
                    let point = path.points[index];
                    for near in [0., path.length] {
                        let actual = path.project(point, near);
                        let expected = full_scan(path, point, near);
                        assert_eq!(
                            [actual.0.to_bits(), actual.1.to_bits(), actual.2.to_bits()],
                            [
                                expected.0.to_bits(),
                                expected.1.to_bits(),
                                expected.2.to_bits()
                            ],
                            "{} route {route} knot {index} near {near}",
                            path.definition.id.as_str()
                        );
                    }
                }
                if !path.definition.closed {
                    for station in [-300., -176., path.length + 50.] {
                        for lane in [-260., 0., 260.] {
                            let point = path.sample(station, lane).0;
                            for near in [station, 0., path.length] {
                                let actual = path.project(point, near);
                                let expected = full_scan(path, point, near);
                                assert_eq!(
                                    [actual.0.to_bits(), actual.1.to_bits(), actual.2.to_bits()],
                                    [
                                        expected.0.to_bits(),
                                        expected.1.to_bits(),
                                        expected.2.to_bits()
                                    ],
                                    "{} route {route} apron {station} lane {lane} near {near}",
                                    path.definition.id.as_str()
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn circuit_is_closed_and_wraps_negative_distance() {
        let track = Track::default();
        assert!(track.length > 1200.0);
        assert!(
            track
                .sample(0.0, 0.0)
                .0
                .distance(track.sample(track.length, 0.0).0)
                < 0.001
        );
        assert!(
            track
                .sample(-5.0, 0.0)
                .0
                .distance(track.sample(track.length - 5.0, 0.0).0)
                < 0.001
        );
    }
    #[test]
    fn arc_length_and_lanes_are_consistent() {
        let track = Track::default();
        for d in (0..1400).step_by(13) {
            let (p, q) = track.sample(d as f32, 0.0);
            assert!((p.distance(track.sample(d as f32 + 1.0, 0.0).0) - 1.0).abs() < 0.03);
            assert!((p.distance(track.sample(d as f32, 3.0).0) - 3.0).abs() < 0.001);
            assert!((q.length() - 1.0).abs() < 0.001);
            assert!(track.curvature(d as f32).is_finite());
        }
    }
    #[test]
    fn positive_lane_is_camera_right_and_projection_preserves_laps() {
        let track = Track::default();
        for d in (0..1600).step_by(17) {
            let d = d as f32;
            let (p, rotation) = track.sample(d, 0.0);
            let screen_right = (rotation * Vec3::Z).cross(Vec3::Y);
            assert!((track.sample(d, 2.0).0 - p).dot(screen_right) > 1.99);
            let target = d + track.length * 2.0;
            let (distance, lane, _) = track.project(track.sample(target, 2.0).0, target);
            assert!(
                (distance - target).abs() < 0.2,
                "projection changed lap/progress: {distance} vs {target}"
            );
            assert!((lane - 2.0).abs() < 0.05);
            assert!(
                track
                    .sample(distance, lane)
                    .0
                    .distance(track.sample(target, 2.0).0)
                    < 0.2
            );
        }
    }
    #[test]
    fn authored_roads_load_with_elevation_banking_and_canonical_distance() {
        for (json, min, max) in [
            (
                include_str!("../content/tracks/handling.json"),
                1900.0,
                2100.0,
            ),
            (
                include_str!("../content/tracks/valley.json"),
                6000.0,
                9000.0,
            ),
        ] {
            let t = Track::from_json(json).unwrap();
            assert!((min..max).contains(&t.length), "length {}", t.length);
            for i in 0..100 {
                let d = i as f32 * t.length / 100.0;
                let (p, q) = t.sample(d, 0.0);
                assert!(p.is_finite() && q.is_finite());
                assert!(q.dot(t.sample(d + 0.1, 0.0).1).abs() > 0.99);
                let (projected, _, _) = t.project(p, d);
                assert!((projected - d).abs() < 0.05);
            }
            if t.length > 6000.0 {
                assert!(t.bounds.1.y - t.bounds.0.y > 100.0);
                assert!(
                    t.definition
                        .control_points
                        .iter()
                        .any(|p| p.bank_degrees != 0.0)
                );
            }
        }
    }
    #[test]
    fn built_in_point_to_point_finishes_move_back_without_rebaking_roads() {
        for track in [
            Track::hills().unwrap(),
            Track::from_json(include_str!("../content/tracks/valley.json")).unwrap(),
            Track::from_json(include_str!("../content/tracks/city5300.json")).unwrap(),
        ] {
            let finish = track.race_interval().finish;
            assert_eq!(finish, track.length - 1000.);
            let mut gates = GateProgress::default();
            let mut start = 0.;
            while start < finish {
                let end = (start + 5.).min(finish);
                gates.observe(
                    &track,
                    track.sample(start, 0.).0,
                    track.sample(end, 0.).0,
                    start,
                    end,
                );
                assert_eq!(gates.completed_laps, u32::from(end == finish));
                start = end;
            }
        }
        let circuit = Track::default();
        assert_eq!(circuit.race_interval().finish, circuit.length);
    }

    #[test]
    fn ordered_physical_gates_allow_a_full_race_and_reject_shortcuts_reverse_and_verge_misses() {
        let track = Track::from_json(include_str!("../content/tracks/valley.json")).unwrap();
        let mut gates = GateProgress::default();
        let mut d = -1.0;
        while d < track.length + 1.0 {
            let next = (d + 5.0).min(track.length + 1.0);
            gates.observe(
                &track,
                track.sample(d, 0.0).0,
                track.sample(next, 0.0).0,
                d,
                next,
            );
            d = next;
        }
        assert_eq!(gates.completed_laps, 1);
        assert_eq!(gates.next, track.definition.checkpoints.len() - 1);
        let mut bad = GateProgress::default();
        let goal = track.length * track.definition.checkpoints[1].fraction;
        bad.observe(
            &track,
            track.sample(goal - 2.0, 25.0).0,
            track.sample(goal + 2.0, 25.0).0,
            goal - 2.0,
            goal + 2.0,
        );
        assert_eq!(bad.next, 1);
        bad.observe(
            &track,
            track.sample(goal + 2.0, 0.0).0,
            track.sample(goal - 2.0, 0.0).0,
            goal + 2.0,
            goal - 2.0,
        );
        assert_eq!(bad.next, 1);
        bad.observe(
            &track,
            track.sample(-1.0, 0.0).0,
            track.sample(track.length + 1.0, 0.0).0,
            -1.0,
            track.length + 1.0,
        );
        assert_eq!(bad.completed_laps, 0);
        bad.observe(
            &track,
            track.sample(goal - 2.0, 0.0).0,
            track.sample(goal + 2.0, 0.0).0,
            goal - 2.0,
            goal + 2.0,
        );
        assert_eq!(bad.next, 2);
    }
    #[test]
    fn spline_import_rejects_self_intersections() {
        let mut def = Track::default().definition;
        def.control_points.truncate(4);
        for (p, v) in def.control_points.iter_mut().zip([
            [0.0, 0.1, 0.0],
            [100.0, 0.1, 100.0],
            [0.0, 0.1, 100.0],
            [100.0, 0.1, 0.0],
        ]) {
            p.position = v;
        }
        assert!(Track::from_definition(def).is_err());
    }
    #[test]
    fn point_to_point_endpoints_never_wrap_and_grid_has_a_straight_approach() {
        let t = Track::from_json(include_str!("../content/tracks/valley.json")).unwrap();
        assert!(!t.definition.closed);
        let (start, q) = t.sample(0.0, 0.0);
        let (end, _) = t.sample(t.length, 0.0);
        assert!(start.distance(end) > 5000.0);
        assert!(t.sample(-20.0, 0.0).0.distance(start - q * Vec3::Z * 20.0) < 0.01);
        let progress = t.project(t.sample(t.length - 1.0, 0.0).0, 0.0).0;
        assert!((progress - (t.length - 1.0)).abs() < 0.05);
        assert!(t.sample(t.length + 5.0, 0.0).0.distance(end) < 5.01);
    }
}

#[cfg(test)]
mod sand_surfaces {
    use super::*;
    #[test]
    fn hills_sand_respects_both_authored_pavement_branches() {
        let track = Track::hills().unwrap();
        for route in 0..2 {
            for station in [5400., 5500., 6200., 7400., 8200., 9800., 11000.] {
                for lane in [-5.9, 0., 5.9] {
                    assert_eq!(
                        track.surface_route(route, station, lane),
                        Surface::Asphalt,
                        "{route} {station} {lane}"
                    );
                }
            }
        }
        for station in [8200., 9800., 11000.] {
            assert_eq!(track.surface_route(0, station, 10.), Surface::Sand);
        }
    }
    #[test]
    fn metropolis_soil_is_not_invented_sand_and_offset_pavement_stays_road() {
        let track = Track::metropolis().unwrap();
        for route in 0..2 {
            for station in (0..12000).step_by(25) {
                let offset = track.street_offset(route, station as f32);
                assert_eq!(
                    track.surface_route(route, station as f32, offset),
                    Surface::Asphalt
                );
                assert_ne!(
                    track.surface_route(route, station as f32, offset + 12.),
                    Surface::Sand
                );
            }
        }
    }
}
