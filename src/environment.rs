//! Authored road/terrain graybox and deterministic gameplay scenery.
use crate::{
    game::{Phase, Race},
    track::Track,
    world::{self, Art, Ground, Obstacle, SceneryFootprint},
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use bevy_rapier3d::prelude::*;
use rr_content::track::{PropKind, Sector, Surface};
/// Tags only the existing building mass, excluding roof/windows/trees/props.
#[derive(Component)]
pub struct LegacyBuilding {
    pub id: String,
    pub station_m: f32,
}
#[derive(Component)]
pub struct RoadChunk;
#[derive(Component)]
pub struct Terrain;
#[derive(Component)]
pub struct TerrainLod(pub bool);
#[derive(Component)]
pub struct Cow;
#[derive(Component)]
pub struct CowLeg {
    leg: usize,
    lower: bool,
    rest: Vec3,
}
impl CowLeg {
    /// Read-only semantic role for actual animation-driver evidence.
    pub(crate) fn gait_role(&self) -> (usize, bool) {
        (self.leg, self.lower)
    }
}
#[derive(Component)]
pub struct HazardZone {
    pub kind: PropKind,
    pub radius: f32,
}
#[derive(Component)]
pub struct Pedestrian;
#[derive(Component)]
pub struct PedestrianLimb {
    pub side: f32,
    pub rest: Transform,
    pub pivot: Vec3,
}
#[derive(Component)]
pub struct CrossTraffic;
#[derive(Component)]
pub struct ZoneProp(pub Sector);
#[derive(Component)]
pub struct Patrol {
    pub center: Vec3,
    pub axis: Vec3,
    pub extent: f32,
    pub speed: f32,
    pub phase: f32,
    pub one_way: bool,
}
#[derive(Resource, Default)]
pub struct TrackInspector {
    pub visible: bool,
    pub render_triangles: usize,
    pub collision_triangles: usize,
}
pub(crate) fn mesh(vertices: &[Vec3], indices: &[[u32; 3]]) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vertices.iter().map(|p| p.to_array()).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vertices
            .iter()
            .map(|p| [p.x * 0.1, p.z * 0.1])
            .collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U32(indices.iter().flatten().copied().collect()))
    .with_computed_normals()
}
pub fn ribbon(
    track: &Track,
    start: f32,
    end: f32,
    step: f32,
    extra: f32,
    offset: f32,
) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let count = ((end - start) / step).ceil() as usize;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..=count {
        let d = start + (end - start) * i as f32 / count as f32;
        let (p, q) = track.sample(d, 0.0);
        let city =
            track.definition.id.as_str() == "valley-run-01" && (2700.0..=4950.0).contains(&d);
        let half = track.half_width(d) + if city { 0.0 } else { extra };
        vertices.push(p + q * Vec3::new(-half, offset, 0.0));
        vertices.push(p + q * Vec3::new(half, offset, 0.0));
        if i < count {
            let n = i as u32 * 2;
            indices.extend([[n, n + 2, n + 1], [n + 1, n + 2, n + 3]]);
        }
    }
    (vertices, indices)
}
fn block(
    commands: &mut Commands,
    art: &Art,
    material: Handle<StandardMaterial>,
    p: Vec3,
    size: Vec3,
    q: Quat,
    solid: bool,
) -> Entity {
    let e = world::part(commands, art.cube.clone(), material, p, size, q);
    if solid {
        commands.entity(e).insert((
            RigidBody::Fixed,
            Collider::cuboid(0.5, 0.5, 0.5),
            Obstacle,
            Friction::coefficient(0.7),
        ));
    }
    e
}
pub fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &Track,
    art: &Art,
    layout: Option<&crate::world_gen::layout::WorldLayout>,
) {
    let asphalt = materials.add(Color::srgb(0.10, 0.115, 0.13));
    let gravel = materials.add(Color::srgb(0.42, 0.39, 0.28));
    let grass = materials.add(if layout.is_some() {
        Color::WHITE
    } else {
        Color::srgb(0.23, 0.39, 0.14)
    });
    let yellow = materials.add(Color::srgb(0.95, 0.72, 0.22));
    let bark = materials.add(Color::srgb(0.3, 0.19, 0.10));
    let leaf = materials.add(Color::srgb(0.12, 0.28, 0.12));
    let brick = materials.add(Color::srgb(0.48, 0.25, 0.17));
    let concrete = materials.add(Color::srgb(0.45, 0.48, 0.48));
    let window = materials.add(Color::srgb(0.19, 0.36, 0.43));
    let meadow_blades = layout.map(|_| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.31, 0.42, 0.16),
            perceptual_roughness: 1.,
            cull_mode: None,
            ..default()
        })
    });
    let mut rail_ground = crate::world_gen::hills::guardrails::GroundSamples::default();
    let mut render_triangles = 0;
    let mut collision_triangles = 0;
    let chunks = (track.length / 80.0).ceil() as usize;
    for i in 0..chunks {
        let start = if i == 0 && !track.definition.closed {
            track
                .definition
                .spawns
                .iter()
                .map(|s| s.distance - 12.0)
                .fold(-45.0, f32::min)
        } else {
            i as f32 * track.length / chunks as f32
        };
        let end = (i + 1) as f32 * track.length / chunks as f32;
        let (v, ix) = ribbon(track, start, end, 1.25, 0.0, 0.025);
        render_triangles += ix.len();
        let (c, ci) = ribbon(track, start, end, 2.5, 0.0, 0.02);
        collision_triangles += ci.len();
        rail_ground.add(&c, &ci);
        commands.spawn((
            Mesh3d(meshes.add(mesh(&v, &ix))),
            MeshMaterial3d(asphalt.clone()),
            Transform::default(),
            RigidBody::Fixed,
            Collider::trimesh(c, ci).expect("road collision"),
            Friction::coefficient(track.surface(start, 0.0).friction()),
            Ground,
            RoadChunk,
        ));
        let (v, ix) = ribbon(track, start, end, 2.5, track.definition.verge_width, -0.04);
        render_triangles += ix.len();
        rail_ground.add(&v, &ix);
        commands.spawn((
            Mesh3d(meshes.add(mesh(&v, &ix))),
            MeshMaterial3d(gravel.clone()),
            Transform::default(),
            RigidBody::Fixed,
            Collider::trimesh(v, ix).expect("verge collision"),
            Ground,
            Friction::coefficient(Surface::Gravel.friction()),
        ));
    }
    // A single-valued height field surrounds the road. Render and simplified
    // collision grids sample the same height function; chunking bounds mesh size.
    let (min, max) = track.bounds;
    let spacing = layout.map_or(10.0, |l| l.settings.terrain_step_m);
    let tile = 200.0;
    let margin = if layout.is_some() { 400.0 } else { 200.0 };
    let nx = ((max.x - min.x + margin * 2.0) / tile).ceil() as usize;
    let nz = ((max.z - min.z + margin * 2.0) / tile).ceil() as usize;
    let terrain_plan = layout.map(|layout| {
        let plan = crate::world_gen::WorldPlan::from_json(
            crate::world_gen::WORLD_JSON,
            crate::world_gen::ARCHETYPES_JSON,
            track,
        )
        .expect("terrain plan");
        (plan, layout)
    });
    for tx in 0..nx {
        for tz in 0..nz {
            let origin = Vec2::new(
                min.x - margin + tx as f32 * tile,
                min.z - margin + tz as f32 * tile,
            );
            let (mut vertices, mut indices) =
                crate::world_gen::ground::terrain_grid(track, origin, tile, spacing);
            if let Some(earthworks) = &track.earthworks {
                earthworks.cut_pads(track, &mut vertices, &mut indices);
            }
            rail_ground.add(&vertices, &indices);
            render_triangles += indices.len();
            collision_triangles += indices.len();
            let center = Vec3::new(origin.x + tile * 0.5, 0.0, origin.y + tile * 0.5);
            let local_vertices: Vec<_> = vertices.iter().map(|p| *p - center).collect();
            let mut terrain_mesh = mesh(&local_vertices, &indices);
            if let Some((plan, layout)) = &terrain_plan {
                terrain_mesh.insert_attribute(
                    Mesh::ATTRIBUTE_COLOR,
                    vertices
                        .iter()
                        .map(|p| crate::world_gen::surfaces::terrain_color(plan, layout, track, *p))
                        .collect::<Vec<_>>(),
                );
            }
            if let (Some(material), Some(layout)) = (&meadow_blades, layout) {
                valley_grass(
                    commands, meshes, track, layout, center, &vertices, &indices, material,
                );
            }
            let terrain = commands
                .spawn((
                    Mesh3d(meshes.add(terrain_mesh)),
                    MeshMaterial3d(grass.clone()),
                    Transform::from_translation(center),
                    RigidBody::Fixed,
                    Collider::trimesh(local_vertices, indices).expect("terrain collision"),
                    Ground,
                    Terrain,
                    Friction::coefficient(Surface::Grass.friction()),
                ))
                .id();
            if let Some(layout) = layout {
                use bevy::camera::visibility::VisibilityRange;
                let near = VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: layout.settings.terrain_near_m
                        ..layout.settings.terrain_near_m + 40.0,
                    use_aabb: false,
                };
                commands
                    .entity(terrain)
                    .insert((near.clone(), TerrainLod(true)));
                let (v, ix) = crate::world_gen::ground::terrain_grid(
                    track,
                    origin,
                    tile,
                    layout.settings.terrain_far_step_m,
                );
                render_triangles += ix.len();
                let local_v: Vec<_> = v.iter().map(|p| *p - center).collect();
                let mut proxy = mesh(&local_v, &ix);
                let plan = crate::world_gen::WorldPlan::from_json(
                    crate::world_gen::WORLD_JSON,
                    crate::world_gen::ARCHETYPES_JSON,
                    track,
                )
                .expect("terrain LOD plan");
                proxy.insert_attribute(
                    Mesh::ATTRIBUTE_COLOR,
                    v.iter()
                        .map(|p| {
                            crate::world_gen::surfaces::terrain_color(&plan, layout, track, *p)
                        })
                        .collect::<Vec<_>>(),
                );
                commands.spawn((
                    Mesh3d(meshes.add(proxy)),
                    MeshMaterial3d(grass.clone()),
                    Transform::from_translation(center),
                    TerrainLod(false),
                    VisibilityRange {
                        start_margin: near.end_margin,
                        end_margin: 10000.0..10500.0,
                        use_aabb: false,
                    },
                ));
            }
        }
    }
    if let Some(layout) = layout {
        crate::world_gen::surfaces::spawn(commands, meshes, materials, track, layout);
        for (index, station) in (2850..4850).step_by(240).enumerate() {
            let station = station as f32;
            if !layout.settings.junction_at(station, 6.) {
                crate::world_gen::metropolis::pedestrians::spawn_road_crossing(
                    commands,
                    art,
                    track,
                    station,
                    track.half_width(station) + layout.settings.sidewalk_width_m * 0.5,
                    index,
                );
            }
        }
    }
    crate::world_gen::hills::guardrails::spawn_legacy(commands, art, track, &rail_ground, layout);
    let cone = meshes.add(Cone::new(1.0, 1.0).mesh().resolution(7));
    let count = (track.length / 14.0) as usize;
    for i in 0..count {
        let d = i as f32 * track.length / count as f32;
        let (p, q) = track.sample(d, 0.0);
        let width = track.half_width(d);
        for lane in [-width + 0.15, width - 0.15] {
            block(
                commands,
                art,
                art.white.clone(),
                p - q * Vec3::X * lane + q * Vec3::Y * 0.055,
                Vec3::new(0.10, 0.015, 14.0),
                q,
                false,
            );
        }
        if i % 2 == 0 {
            block(
                commands,
                art,
                yellow.clone(),
                p + q * Vec3::Y * 0.06,
                Vec3::new(0.13, 0.02, 6.0),
                q,
                false,
            );
        }
        let mut random = (i as u32)
            .wrapping_mul(747796405)
            .wrapping_add(track.definition.scenery_seed)
            .wrapping_add(2891336453);
        random = ((random >> ((random >> 28) + 4)) ^ random).wrapping_mul(277803737);
        random = (random >> 22) ^ random;
        let sector = track.sector(d);
        let near_crossing = track.definition.props.iter().any(|prop| {
            prop.kind == PropKind::Crossing
                && crate::game::wrapped_gap(d - prop.fraction * track.length, track.length).abs()
                    < 24.0
        });

        if i % 3 == 0 {
            for side in [-1.0, 1.0] {
                let noise = (random % 1000) as f32 / 1000.0;
                match sector {
                    Sector::Farms => {
                        if random.is_multiple_of(5)
                            && layout.is_none_or(|l| {
                                l.scenery_allowed(track.sample(d, side * 19.0).0, 8.0)
                            })
                        {
                            // Intermittent fences leave open fields and access gaps.
                            for k in 0..4 {
                                let (v, r) = track.sample(d + k as f32 * 3.0, side * 19.0);
                                let v = v.with_y(track.terrain_height(v.x, v.z));
                                block(
                                    commands,
                                    art,
                                    bark.clone(),
                                    v + Vec3::Y * 0.65,
                                    Vec3::new(0.16, 1.3, 0.16),
                                    r,
                                    true,
                                );
                                if k < 3 {
                                    block(
                                        commands,
                                        art,
                                        bark.clone(),
                                        v + r * Vec3::new(0.0, 0.8, 1.5),
                                        Vec3::new(0.12, 0.13, 3.1),
                                        r,
                                        true,
                                    );
                                }
                            }
                        }
                        if layout.is_none() && random.is_multiple_of(7) {
                            let (v, r) = track.sample(d, side * (38.0 + noise * 24.0));
                            if track.scenery_fits(v, 12.0, 4.0) {
                                let e = block(
                                    commands,
                                    art,
                                    brick.clone(),
                                    v.with_y(track.terrain_height(v.x, v.z) + 3.0),
                                    Vec3::new(14.0, 6.0, 18.0),
                                    r,
                                    true,
                                );
                                commands.entity(e).insert((
                                    ZoneProp(sector),
                                    SceneryFootprint { radius: 12.0 },
                                    LegacyBuilding {
                                        id: format!("legacy-farm-{i}-{side}"),
                                        station_m: d,
                                    },
                                ));
                                block(
                                    commands,
                                    art,
                                    art.dark.clone(),
                                    v.with_y(track.terrain_height(v.x, v.z) + 6.2),
                                    Vec3::new(16.0, 0.6, 20.0),
                                    r,
                                    false,
                                );
                            }
                        }
                    }
                    Sector::City => {
                        if layout.is_none() {
                            for offset in [0.0, 18.0] {
                                if near_crossing {
                                    continue;
                                }
                                let (v, r) = track.sample(d + offset, side * (23.0 + noise * 8.0));
                                let height = 9.0 + noise * 25.0;
                                if !track.scenery_fits(v, 10.0, 3.0) {
                                    continue;
                                }
                                let floor = track.terrain_height(v.x, v.z);
                                let e = block(
                                    commands,
                                    art,
                                    if i % 2 == 0 {
                                        concrete.clone()
                                    } else {
                                        brick.clone()
                                    },
                                    v.with_y(floor + height * 0.5),
                                    Vec3::new(13.0, height, 15.0),
                                    r,
                                    true,
                                );
                                commands.entity(e).insert((
                                    ZoneProp(sector),
                                    SceneryFootprint { radius: 10.0 },
                                    LegacyBuilding {
                                        id: format!("legacy-city-{i}-{side}-{offset}"),
                                        station_m: d + offset,
                                    },
                                ));
                                for level in 0..(height / 3.0) as usize {
                                    for pane in [-4.0, 0.0, 4.0] {
                                        block(
                                            commands,
                                            art,
                                            window.clone(),
                                            v.with_y(floor + 2.0 + level as f32 * 3.0)
                                                + r * Vec3::X * side * 6.56
                                                + r * Vec3::Z * pane,
                                            Vec3::new(0.04, 1.3, 2.8),
                                            r,
                                            false,
                                        );
                                    }
                                }
                                block(
                                    commands,
                                    art,
                                    art.dark.clone(),
                                    v.with_y(floor + 1.4) + r * Vec3::X * side * 6.58,
                                    Vec3::new(0.1, 2.8, 2.0),
                                    r,
                                    false,
                                );
                                block(
                                    commands,
                                    art,
                                    art.metal.clone(),
                                    v.with_y(floor + height + 0.2),
                                    Vec3::new(13.5, 0.4, 15.5),
                                    r,
                                    false,
                                );
                            }
                        }
                    }
                    Sector::Hills => {}
                }
                if i % 3 == 0 {
                    let (v, _) = track.sample(
                        d,
                        side * (if sector == Sector::City {
                            13.4
                        } else {
                            23.0 + noise * 40.0
                        }),
                    );
                    let h = if sector == Sector::City {
                        4.0 + noise * 2.0
                    } else {
                        5.0 + noise * 5.0
                    };
                    if layout.is_none_or(|l| l.scenery_allowed(v, h * 0.4))
                        && track.scenery_fits(
                            v,
                            h * 0.4,
                            if sector == Sector::City { 1.5 } else { 5.0 },
                        )
                    {
                        let v = v.with_y(track.terrain_height(v.x, v.z));
                        let e = block(
                            commands,
                            art,
                            bark.clone(),
                            v + Vec3::Y * h * 0.4,
                            Vec3::new(0.5, h * 0.8, 0.5),
                            Quat::IDENTITY,
                            true,
                        );
                        commands.entity(e).insert(SceneryFootprint { radius: 0.5 });
                        if let Some(props) = &art.props {
                            commands.entity(e).remove::<Mesh3d>();
                            let prop =
                                props.choose(if noise > 0.65 { "broadleaf" } else { "conifer" }, i);
                            props.fitted(
                                commands,
                                prop,
                                v,
                                Quat::IDENTITY,
                                Vec3::new(h * 0.8, h * 1.3, h * 0.8),
                                "tree",
                            );
                        }
                        let broad = noise > 0.65;
                        let e = world::part(
                            commands,
                            if broad {
                                art.sphere.clone()
                            } else {
                                cone.clone()
                            },
                            leaf.clone(),
                            v + Vec3::Y * h * 0.8,
                            if broad {
                                Vec3::splat(h * 0.4)
                            } else {
                                Vec3::new(h * 0.4, h, h * 0.4)
                            },
                            Quat::IDENTITY,
                        );
                        commands.entity(e).insert((
                            RigidBody::Fixed,
                            if broad {
                                Collider::ball(1.0)
                            } else {
                                Collider::cone(0.5, 1.0)
                            },
                            Obstacle,
                            SceneryFootprint { radius: h * 0.4 },
                        ));
                        if art.props.is_some() {
                            commands.entity(e).remove::<Mesh3d>();
                        }
                    }
                }
            }
        }
        if sector == Sector::City && !near_crossing {
            for side in [-1.0, 1.0] {
                let (v, r) = track.sample(
                    d,
                    side * if layout.is_some() {
                        track.half_width(d) + 1.5
                    } else {
                        9.0
                    },
                );
                if layout.is_none() {
                    let sidewalk = block(
                        commands,
                        art,
                        concrete.clone(),
                        v + Vec3::Y * 0.08,
                        Vec3::new(3.0, 0.16, 14.2),
                        r,
                        true,
                    );
                    commands
                        .entity(sidewalk)
                        .insert((Ground, crate::vehicle::RideableStep));
                }
                if i % 9 == 0 {
                    spawn_grounded_pedestrian_patrol(
                        commands,
                        art,
                        track,
                        v + Vec3::Y * 0.2,
                        r,
                        d,
                        12.,
                    );
                }
            }
        }
        if sector == Sector::Farms && i % 37 == 0 {
            let (v, r) = track.sample(d, if i % 2 == 0 { 14.0 } else { -14.0 });
            spawn_cow(commands, art, v.with_y(track.terrain_height(v.x, v.z)), r);
        }
    }
    for prop in &track.definition.props {
        let d = prop.fraction * track.length;
        let (p, q) = track.sample(d, prop.lane);
        match prop.kind {
            PropKind::Farm | PropKind::Building => {
                if layout.is_none() && track.scenery_fits(p, 12.0, 2.0) {
                    let h = if prop.kind == PropKind::Farm {
                        6.0
                    } else {
                        18.0
                    };
                    let e = block(
                        commands,
                        art,
                        brick.clone(),
                        p.with_y(track.terrain_height(p.x, p.z) + h * 0.5),
                        Vec3::new(14.0, h, 18.0),
                        q,
                        true,
                    );
                    commands.entity(e).insert((
                        ZoneProp(track.sector(d)),
                        SceneryFootprint { radius: 12.0 },
                        LegacyBuilding {
                            id: format!("legacy-authored-{}", prop.id.as_str()),
                            station_m: d,
                        },
                    ));
                }
            }
            PropKind::Fence | PropKind::Guardrail => {
                block(
                    commands,
                    art,
                    bark.clone(),
                    p + Vec3::Y * 0.7,
                    Vec3::new(0.2, 1.4, 8.0),
                    q,
                    true,
                );
            }
            PropKind::Pedestrian => {
                spawn_grounded_pedestrian_patrol(commands, art, track, p, q, d, 12.);
            }
            PropKind::Cow => {
                spawn_cow(commands, art, p.with_y(track.terrain_height(p.x, p.z)), q);
            }
            PropKind::Crossing => {
                if layout.is_none() {
                    block(
                        commands,
                        art,
                        asphalt.clone(),
                        p - Vec3::Y * 0.01,
                        Vec3::new(100.0, 0.08, 10.0),
                        q,
                        false,
                    );
                }
                spawn_crossing(commands, art, &window, p, q);
            }
            PropKind::Cliff | PropKind::AnimalCrossing => {
                commands.spawn((
                    HazardZone {
                        kind: prop.kind,
                        radius: 25.0,
                    },
                    Transform::from_translation(p),
                ));
            }
        }
    }
    commands.insert_resource(TrackInspector {
        visible: false,
        render_triangles,
        collision_triangles,
    });
}
#[allow(clippy::too_many_arguments)]
fn valley_grass(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    track: &Track,
    layout: &crate::world_gen::layout::WorldLayout,
    center: Vec3,
    terrain: &[Vec3],
    triangles: &[[u32; 3]],
    material: &Handle<StandardMaterial>,
) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (index, tri) in triangles.iter().enumerate() {
        let [a, b, c] = tri.map(|i| terrain[i as usize]);
        let p = a * 0.46 + b * 0.33 + c * 0.21;
        let (station, lane) = track.nearby_station(p.x, p.z);
        if !matches!(track.sector(station), Sector::Farms | Sector::Hills)
            || lane.abs() < track.half_width(station) + track.definition.verge_width + 3.
            || lane.abs() > 72.
            || (index % 2 == 1 && lane.abs() > 32.)
            || layout
                .road_reservations
                .iter()
                .chain(&layout.access_reservations)
                .any(|r| r.contains(p.xz(), 0.5))
            || layout.blockers().any(|r| r.contains(p.xz(), 0.5))
            || (b - a).cross(c - a).normalize_or_zero().y < 0.75
        {
            continue;
        }
        let p = p - center;
        let seed = (p.x * 1.7 + p.z * 3.1).sin();
        let base = vertices.len() as u32;
        let tip = p + Vec3::new(seed * 0.14, 0.36 + seed.abs() * 0.20, 0.06);
        for side in [Vec3::X * 0.16, Vec3::Z * 0.16] {
            vertices.extend([p - side, p + side, tip]);
        }
        indices.extend([[base, base + 1, base + 2], [base + 3, base + 4, base + 5]]);
    }
    if !indices.is_empty() {
        commands.spawn((
            Name::new("Valley meadow grass"),
            Mesh3d(meshes.add(mesh(&vertices, &indices))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(center),
            bevy::light::NotShadowCaster,
            bevy::camera::visibility::VisibilityRange {
                start_margin: 0. ..0.,
                end_margin: 160. ..230.,
                use_aabb: false,
            },
        ));
    }
}

pub(crate) fn spawn_cow(commands: &mut Commands, art: &Art, p: Vec3, q: Quat) -> Entity {
    let root = commands
        .spawn((
            Transform::from_translation(p).with_rotation(q),
            Visibility::default(),
            RigidBody::Fixed,
            Collider::compound(vec![(
                Vec3::Y * 0.9,
                Quat::IDENTITY,
                Collider::cuboid(1.1, 0.7, 0.5),
            )]),
            Cow,
            ActiveEvents::COLLISION_EVENTS,
        ))
        .id();
    if let Some(props) = &art.props {
        let prop = props.choose("cow", (p.z.abs() as usize / 80) % 3);
        let mut frames = vec![Vec3::Y, Vec3::new(1.25, 1.25, 0.0)];
        for x in [-0.7, 0.7] {
            for z in [-0.32, 0.32] {
                for y in [0.55, 0.15] {
                    frames.push(Vec3::new(x, y, z));
                }
            }
        }
        let drivers: Vec<_> = frames
            .into_iter()
            .enumerate()
            .map(|(index, p)| {
                let mut driver =
                    commands.spawn((Transform::from_translation(p), Visibility::default()));
                if index >= 2 {
                    driver.insert(CowLeg {
                        leg: (index - 2) / 2,
                        lower: (index - 2) % 2 == 1,
                        rest: p,
                    });
                }
                driver.id()
            })
            .collect();
        commands
            .entity(root)
            .add_children(&drivers)
            .insert(crate::props::ActorAppearance(prop.name.clone()));
        let skin = props.skin(commands, prop, &drivers);
        crate::runtime::attach_visuals(commands, root, &[skin]);
        commands.entity(root).insert(crate::npc::Npc::new(
            crate::npc::NpcKind::Cow,
            Transform::from_translation(p).with_rotation(q),
        ));
        return root;
    }
    let mut parts = vec![
        world::part(
            commands,
            art.cube.clone(),
            art.white.clone(),
            Vec3::Y,
            Vec3::new(2.2, 1.1, 0.95),
            Quat::IDENTITY,
        ),
        world::part(
            commands,
            art.cube.clone(),
            art.dark.clone(),
            Vec3::new(1.05, 1.2, 0.0),
            Vec3::new(0.65, 0.75, 0.65),
            Quat::IDENTITY,
        ),
    ];
    for x in [-0.7, 0.7] {
        for z in [-0.32, 0.32] {
            parts.push(world::part(
                commands,
                art.cube.clone(),
                art.dark.clone(),
                Vec3::new(x, 0.35, z),
                Vec3::new(0.18, 0.7, 0.18),
                Quat::IDENTITY,
            ));
        }
    }
    commands.entity(root).insert(crate::npc::Npc::new(
        crate::npc::NpcKind::Cow,
        Transform::from_translation(p).with_rotation(q),
    ));
    crate::runtime::attach_visuals(commands, root, &parts);
    root
}
/// Generic walking support uses the resident Hills road/shoulder/terrain
/// surface. Other maps retain their existing patrol height and skin offset.
pub(crate) fn pedestrian_floor(track: &Track, p: Vec3) -> f32 {
    let floor = if track.is_hills() {
        crate::world_gen::hills::crossing_support(track, p)
    } else {
        track.terrain_height(p.x, p.z)
    };
    floor
        + if track.earthworks.is_some() {
            0.04
        } else {
            0.2
        }
}
pub(crate) fn pedestrian_floor_with_support(
    track: &Track,
    p: Vec3,
    pavement: Option<&crate::world_gen::metropolis::geometry::PavementSupport>,
) -> f32 {
    let resident = pedestrian_floor(track, p);
    if track.is_hills() {
        pavement
            .and_then(|support| support.height(p.xz()))
            .map_or(resident, |height| {
                resident.max(
                    height
                        + if track.earthworks.is_some() {
                            0.04
                        } else {
                            0.2
                        },
                )
            })
    } else {
        resident
    }
}
/// Track-aware generic spawn only. Authored crossings/cowboys retain the raw
/// factory contract and their dedicated support paths.
pub(crate) fn spawn_grounded_pedestrian_patrol(
    commands: &mut Commands,
    art: &Art,
    track: &Track,
    p: Vec3,
    q: Quat,
    seed: f32,
    extent: f32,
) -> Entity {
    spawn_grounded_pedestrian_patrol_with_support(commands, art, track, p, q, seed, extent, None)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_grounded_pedestrian_patrol_with_support(
    commands: &mut Commands,
    art: &Art,
    track: &Track,
    mut p: Vec3,
    q: Quat,
    seed: f32,
    extent: f32,
    pavement: Option<&crate::world_gen::metropolis::geometry::PavementSupport>,
) -> Entity {
    if track.is_hills() {
        p.y = pedestrian_floor_with_support(track, p, pavement);
    }
    spawn_pedestrian_patrol(commands, art, p, q, seed, extent)
}

pub(crate) fn spawn_pedestrian(commands: &mut Commands, art: &Art, p: Vec3, q: Quat, seed: f32) {
    spawn_pedestrian_patrol(commands, art, p, q, seed, 12.);
}

pub(crate) fn spawn_pedestrian_patrol(
    commands: &mut Commands,
    art: &Art,
    p: Vec3,
    q: Quat,
    seed: f32,
    extent: f32,
) -> Entity {
    let root = commands
        .spawn((
            Transform::from_translation(p),
            Visibility::default(),
            RigidBody::KinematicPositionBased,
            Collider::compound(vec![(
                Vec3::Y * 1.15,
                Quat::IDENTITY,
                Collider::capsule_y(0.82, 0.40),
            )]),
            Ccd::enabled(),
            ActiveCollisionTypes::all(),
            Pedestrian,
            Obstacle,
            Patrol {
                center: p,
                axis: q * Vec3::Z,
                extent,
                speed: 1.2,
                phase: seed.sin(),
                one_way: false,
            },
            ActiveEvents::COLLISION_EVENTS,
        ))
        .id();
    commands.entity(root).insert(crate::npc::Npc::new(
        crate::npc::NpcKind::Pedestrian,
        Transform::from_translation(p).with_rotation(q),
    ));
    let mut parts = Vec::new();
    for (i, (position, _, _)) in crate::human::SPECS.iter().enumerate() {
        let e = if art.props.is_some() {
            commands
                .spawn((
                    crate::human::HumanSegment(i),
                    Transform::from_translation(*position),
                    Visibility::default(),
                ))
                .id()
        } else {
            crate::human::segment(commands, art, 4, i, *position, Quat::IDENTITY)
        };
        if let Some((side, leg, pivot)) = crate::human::limb(i) {
            commands.entity(e).insert(PedestrianLimb {
                side: side * if leg { 1.0 } else { -1.0 },
                rest: Transform::from_translation(*position),
                pivot,
            });
        }
        parts.push(e);
    }
    if let Some(props) = &art.props {
        let prop = props.choose("human", seed.abs() as usize / 7);
        commands
            .entity(root)
            .insert(crate::props::ActorAppearance(prop.name.clone()));
        parts.push(props.skin(commands, prop, &parts));
    } else if let Some(models) = &art.models {
        parts.extend(models.human(commands, 4, &parts, false));
    }
    crate::runtime::attach_visuals(commands, root, &parts);
    root
}
mod crossing_motion;
pub use crossing_motion::Queries as CrossingMotionQueries;

#[allow(clippy::type_complexity)]
pub fn patrol(
    race: Res<Race>,
    track: Res<Track>,
    pavement: Option<Res<crate::world_gen::metropolis::geometry::PavementSupport>>,
    time: Option<Res<Time<Fixed>>>,
    crossing_motion: CrossingMotionQueries,
    mut actors: Query<
        (
            Entity,
            &mut Patrol,
            &mut Transform,
            Option<&CrossTraffic>,
            Has<crate::world_gen::hills::HillsCowboy>,
            Has<crate::world_gen::hills::wildlife::CrossingCow>,
            Option<&crate::world_gen::hills::wildlife::CrossingGround>,
            Has<Pedestrian>,
        ),
        (
            Without<ColliderDisabled>,
            Without<crate::world_gen::metropolis::Crossing>,
            Without<crate::world_gen::metropolis::pedestrians::CrossingWalker>,
        ),
    >,
) {
    if race.phase != Phase::Racing {
        return;
    }
    // Both possible peer actions (hold / original authored move) are queried;
    // no zero end-substep velocity is interpreted as a stationary kinematic.
    let cow_targets = actors
        .iter()
        .filter(|(_, _, _, _, _, cow, _, _)| *cow)
        .map(|(entity, path, _, _, _, _, ground, _)| {
            (
                entity,
                crossing_motion::cow_target(path, &track, ground, race.elapsed),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let (context, candidates) = if cow_targets.is_empty() {
        (None, None)
    } else {
        (
            crossing_motion.context.single().ok(),
            Some(crossing_motion.candidates()),
        )
    };
    for (entity, mut path, mut t, car, cowboy, crossing_cow, crossing_ground, pedestrian) in
        &mut actors
    {
        let mut desired = *t;
        let phase = (race.elapsed * path.speed / path.extent + path.phase).rem_euclid(4.0);
        let f = if path.one_way {
            phase.rem_euclid(2.0) - 1.0
        } else if phase < 2.0 {
            phase - 1.0
        } else {
            3.0 - phase
        };
        let p = path.center + path.axis * f * path.extent;
        desired.translation = p;
        if let Some(ground) = crossing_ground {
            desired.translation.y = ground.at(f) + 0.015;
        } else if cowboy || crossing_cow {
            desired.translation.y = crate::world_gen::hills::crossing_support(&track, p) + 0.015;
        } else if pedestrian && track.is_hills() {
            desired.translation.y = pedestrian_floor_with_support(&track, p, pavement.as_deref());
        } else if car.is_none() {
            desired.translation.y = track.terrain_height(p.x, p.z)
                + if track.earthworks.is_some() {
                    0.04
                } else {
                    0.2
                };
        }
        let direction = if path.one_way || phase < 2.0 {
            1.0
        } else {
            -1.0
        };
        let heading = path.axis * direction;
        desired.rotation = if crossing_cow {
            crate::world_gen::hills::wildlife::cattle_heading(heading)
        } else {
            Quat::from_rotation_y(heading.x.atan2(heading.z))
        };
        if crossing_cow {
            if let Some(target) = cow_targets.get(&entity) {
                desired.translation = target.translation;
                desired.rotation = target.rotation;
            }
            let clear = context
                .as_ref()
                .zip(candidates.as_ref().and_then(|c| c.as_ref().ok()))
                .zip(time.as_ref())
                .is_some_and(|((context, candidates), time)| {
                    crossing_motion
                        .allowed(
                            context,
                            entity,
                            &desired,
                            &cow_targets,
                            candidates,
                            time.delta_secs(),
                        )
                        .unwrap_or(false)
                });
            if !clear {
                // Exactly the skipped authored time; no backlog/catch-up motion.
                if let Some(phase) = time
                    .as_ref()
                    .and_then(|time| crossing_motion::held_phase(&path, time.delta_secs()))
                {
                    path.phase = phase;
                }
                continue;
            }
        }
        *t = desired;
    }
}
pub fn inspector(
    keys: Res<ButtonInput<KeyCode>>,
    track: Res<Track>,
    mut state: ResMut<TrackInspector>,
    mut gizmos: Gizmos,
) {
    if keys.just_pressed(KeyCode::F4) {
        state.visible = !state.visible;
        info!(
            "Track {}: {:0.0}m, {} render triangles, {} collision triangles, {} gates",
            track.definition.id.as_str(),
            track.length,
            state.render_triangles,
            state.collision_triangles,
            track.definition.checkpoints.len()
        );
    }
    if !state.visible {
        return;
    }
    for i in (0..track.points.len() - 1).step_by(16) {
        let p = track.points[i];
        let d = track.distances[i];
        let (_, q) = track.sample(d, 0.0);
        gizmos.line(
            p + Vec3::Y * 0.1,
            track.points[(i + 16).min(track.points.len() - 1)] + Vec3::Y * 0.1,
            Color::srgb(1.0, 0.6, 0.1),
        );
        gizmos.line(p, p + q * Vec3::Y * 4.0, Color::srgb(0.2, 1.0, 0.2));
        gizmos.line(
            p - q * Vec3::X * track.half_width(d),
            p + q * Vec3::X * track.half_width(d),
            Color::srgb(0.3, 0.6, 1.0),
        );
    }
    let (min, max) = track.bounds;
    gizmos.primitive_3d(
        &Cuboid::from_size((max - min).max(Vec3::ONE)),
        Isometry3d::from_translation((min + max) * 0.5),
        Color::srgb(0.6, 0.4, 1.0),
    );
    for spawn in &track.definition.spawns {
        gizmos.sphere(
            Isometry3d::from_translation(
                track
                    .sample(track.grid_station(spawn.distance), spawn.lane)
                    .0
                    + Vec3::Y,
            ),
            0.5,
            Color::srgb(0.2, 1.0, 0.8),
        );
    }
}

pub(crate) fn animate_civilians(
    time: Res<Time>,
    race: Res<Race>,
    visuals: Query<&crate::runtime::VisualRoot>,
    npcs: Query<&crate::npc::Npc, Without<crate::world_gen::hills::encounters::Participant>>,
    mut limbs: Query<(&PedestrianLimb, &ChildOf, &mut Transform)>,
) {
    for (limb, parent, mut t) in &mut limbs {
        if let Ok(visual) = visuals.get(parent.parent())
            && let Ok(npc) = npcs.get(visual.owner)
        {
            let turn = Quat::from_rotation_x(if race.phase == Phase::Racing && npc.active() {
                (time.elapsed_secs() * 9.0).sin() * limb.side * 0.45
            } else {
                0.0
            });
            t.translation = limb.pivot + turn * (limb.rest.translation - limb.pivot);
            t.rotation = turn * limb.rest.rotation;
        }
    }
}
/// Presentation-only four-beat walk for the existing skinned crossing cattle.
pub fn animate_cow_legs(
    race: Res<Race>,
    parents: Query<&Patrol>,
    npcs: Query<&crate::npc::Npc>,
    mut legs: Query<(&CowLeg, &ChildOf, &mut Transform)>,
) {
    for (leg, parent, mut t) in &mut legs {
        let moving = parents.get(parent.parent()).ok().filter(|_| {
            npcs.get(parent.parent()).is_ok_and(|npc| npc.active()) && race.phase == Phase::Racing
        });
        let angle = moving.map_or(0., |path| {
            let phase = race.elapsed * path.speed * 2.2
                + [
                    0.,
                    std::f32::consts::PI,
                    1.5 * std::f32::consts::PI,
                    0.5 * std::f32::consts::PI,
                ][leg.leg];
            let swing = phase.sin();
            if leg.lower {
                -0.42 * swing.max(0.)
            } else {
                0.25 * swing
            }
        });
        let pivot = Vec3::new(leg.rest.x, 0.85, leg.rest.z);
        let turn = Quat::from_rotation_z(angle);
        t.translation = pivot + turn * (leg.rest - pivot);
        t.rotation = turn;
    }
}

/// Existing solid crossing-traffic actor, shared with the generated city.
pub(crate) fn spawn_crossing(
    commands: &mut Commands,
    art: &Art,
    window: &Handle<StandardMaterial>,
    p: Vec3,
    q: Quat,
) {
    for offset in [-18.0, 18.0] {
        let sign = if offset < 0.0 { 1.0 } else { -1.0 };
        let center = p + q * Vec3::Z * sign * 2.4;
        let axis = q * Vec3::X * sign;
        let root = commands
            .spawn((
                Transform::from_translation(center + axis * offset),
                Visibility::default(),
                RigidBody::KinematicPositionBased,
                Collider::compound(vec![(
                    Vec3::Y,
                    Quat::IDENTITY,
                    Collider::cuboid(0.95, 0.9, 1.95),
                )]),
                Obstacle,
                CrossTraffic,
                ActiveCollisionTypes::all(),
                Ccd::enabled(),
                ActiveEvents::COLLISION_EVENTS,
                Patrol {
                    center,
                    axis,
                    extent: 47.0,
                    speed: 9.0,
                    phase: offset / 47.0,
                    one_way: true,
                },
            ))
            .id();
        if let Some(props) = &art.props {
            let seed = if offset < 0.0 { 2 } else { 9 };
            let stock = Collider::compound(vec![(
                Vec3::Y,
                Quat::IDENTITY,
                Collider::cuboid(0.95, 0.9, 1.95),
            )]);
            commands
                .entity(root)
                .insert(crate::vehicle_profiles::traffic_collider(
                    &props.vehicle_model(seed).id,
                    stock,
                ));
            let visual = props.vehicle(commands, seed);
            crate::runtime::attach_visuals(commands, root, &[visual]);
            continue;
        }
        let child = world::part(
            commands,
            art.cube.clone(),
            art.colors[2].clone(),
            Vec3::Y * 0.8,
            Vec3::new(1.9, 1.3, 3.9),
            Quat::IDENTITY,
        );
        let mut parts = vec![
            child,
            world::part(
                commands,
                art.cube.clone(),
                window.clone(),
                Vec3::new(0.0, 1.5, -0.1),
                Vec3::new(1.6, 0.65, 1.8),
                Quat::IDENTITY,
            ),
        ];
        for x in [-0.9, 0.9] {
            for z in [-1.2, 1.2] {
                parts.push(world::part(
                    commands,
                    art.wheel.clone(),
                    art.dark.clone(),
                    Vec3::new(x, 0.42, z),
                    Vec3::ONE,
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                ));
            }
        }
        for x in [-0.6, 0.6] {
            parts.push(world::part(
                commands,
                art.cube.clone(),
                art.white.clone(),
                Vec3::new(x, 0.8, 1.97),
                Vec3::new(0.4, 0.2, 0.04),
                Quat::IDENTITY,
            ));
        }
        crate::runtime::attach_visuals(commands, root, &parts);
    }
}

/// Recycle a kinematic actor without turning the reset displacement into contact velocity.
pub(crate) fn teleport_kinematic(commands: &mut Commands, entity: Entity, pose: Transform) {
    commands.queue(move |world: &mut World| {
        for mut set in world.query::<&mut RapierRigidBodySet>().iter_mut(world) {
            if let Some(handle) = set.entity2body().get(&entity).copied()
                && let Some(body) = set.bodies.get_mut(handle)
            {
                let p = bevy_rapier3d::rapier::math::Pose3::from_parts(
                    pose.translation.to_array().into(),
                    bevy_rapier3d::rapier::math::Rot3::from_xyzw(
                        pose.rotation.x,
                        pose.rotation.y,
                        pose.rotation.z,
                        pose.rotation.w,
                    ),
                );
                body.set_position(p, true);
                body.set_next_kinematic_position(p);
                body.set_linvel(Vec3::ZERO, true);
                body.set_angvel(Vec3::ZERO, true);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn actual_factory_cow_drivers_move_four_beat_and_rest_when_not_racing_or_inactive() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Race::default())
            .add_systems(Update, animate_cow_legs);
        app.world_mut()
            .run_system_once(|mut commands: Commands| {
                let art = Art {
                    props: Some(crate::props::PropArt {
                        catalog: rr_content::props::Catalog::from_json(crate::props::JSON).unwrap(),
                        server: None,
                    }),
                    models: None,
                    cube: Handle::default(),
                    sphere: Handle::default(),
                    wheel: Handle::default(),
                    dark: Handle::default(),
                    metal: Handle::default(),
                    white: Handle::default(),
                    colors: vec![],
                    helmets: vec![],
                    bike_colors: vec![],
                };
                let root = spawn_cow(&mut commands, &art, Vec3::new(1., 2., 3.), Quat::IDENTITY);
                commands.entity(root).insert(Patrol {
                    center: Vec3::new(1., 2., 3.),
                    axis: Vec3::X,
                    extent: 24.,
                    speed: 0.88,
                    phase: 0.,
                    one_way: false,
                });
            })
            .unwrap();
        let owner = app
            .world_mut()
            .query_filtered::<Entity, With<Cow>>()
            .single(app.world())
            .unwrap();
        let root_before = *app.world().get::<Transform>(owner).unwrap();
        let shape_before = format!("{:?}", app.world().get::<Collider>(owner).unwrap().raw);
        let drivers: Vec<_> = app
            .world_mut()
            .query::<(Entity, &CowLeg)>()
            .iter(app.world())
            .map(|(e, l)| (e, l.leg, l.lower, l.rest))
            .collect();
        assert_eq!(drivers.len(), 8);
        let mut maxima = [(f32::NEG_INFINITY, 0usize); 4];
        for step in 0..64 {
            let mut race = app.world_mut().resource_mut::<Race>();
            race.phase = Phase::Racing;
            race.elapsed = step as f32 * std::f32::consts::TAU / (64. * 0.88 * 2.2);
            app.update();
            for &(e, leg, lower, _) in &drivers {
                if !lower {
                    let angle = app
                        .world()
                        .get::<Transform>(e)
                        .unwrap()
                        .rotation
                        .to_euler(EulerRot::XYZ)
                        .2;
                    if angle > maxima[leg].0 {
                        maxima[leg] = (angle, step);
                    }
                }
            }
        }
        assert_eq!(
            maxima.map(|(_, step)| step),
            [16, 48, 32, 0],
            "actual produced four-beat upper maxima, not a fresh pose forecast"
        );
        for inactive in [false, true] {
            app.world_mut().resource_mut::<Race>().phase = if inactive {
                Phase::Racing
            } else {
                Phase::Countdown
            };
            app.world_mut()
                .get_mut::<crate::npc::Npc>(owner)
                .unwrap()
                .retired_awaiting_clear = inactive;
            app.update();
            for &(e, _, _, rest) in &drivers {
                let t = app.world().get::<Transform>(e).unwrap();
                // The zero-angle authored pivot round-trip has f32 cancellation;
                // compare its exact zero-angle transform rather than an epsilon.
                let pivot = Vec3::new(rest.x, 0.85, rest.z);
                assert_eq!(t.translation, pivot + Quat::IDENTITY * (rest - pivot));
                assert_eq!(t.rotation, Quat::IDENTITY);
            }
        }
        assert_eq!(*app.world().get::<Transform>(owner).unwrap(), root_before);
        assert_eq!(
            *app.world().get::<RigidBody>(owner).unwrap(),
            RigidBody::Fixed
        );
        assert_eq!(
            format!("{:?}", app.world().get::<Collider>(owner).unwrap().raw),
            shape_before
        );
        assert!(
            drivers
                .iter()
                .all(|(e, _, _, _)| app.world().get::<RigidBody>(*e).is_none())
        );
    }

    #[test]
    fn road_meshes_have_upward_winding_and_collision_uses_fewer_triangles() {
        let t = Track::from_json(include_str!("../content/tracks/valley.json")).unwrap();
        for fraction in [0.0, 0.27, 0.45, 0.60, 0.97] {
            let d = fraction * t.length;
            let (v, ix) = ribbon(&t, d, d + 40.0, 1.25, 0.0, 0.025);
            let (_, ci) = ribbon(&t, d, d + 40.0, 2.5, 0.0, 0.02);
            assert!(ci.len() < ix.len());
            for tri in ix {
                let normal = (v[tri[1] as usize] - v[tri[0] as usize])
                    .cross(v[tri[2] as usize] - v[tri[0] as usize]);
                assert!(normal.y > 0.0);
            }
        }
    }
    #[test]
    fn scenic_collision_supports_the_route_and_populates_each_gameplay_zone() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
        ))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(TimestepMode::Fixed {
            dt: 1.0 / 60.0,
            substeps: 3,
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(Track::from_json(include_str!("../content/tracks/valley.json")).unwrap())
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(
            Startup,
            (world::setup_world, world::validate_scenery).chain(),
        );
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let mut contexts = world.query::<(
            &RapierContextSimulation,
            &RapierContextColliders,
            &RapierContextJoints,
            &RapierRigidBodySet,
        )>();
        let (sim, colliders, joints, bodies) = contexts.single(world).unwrap();
        let context = RapierContext {
            simulation: sim,
            colliders,
            rigidbody_set: bodies,
            joints,
        };
        let track = world.resource::<Track>();
        for i in 0..80 {
            let station = i as f32 * track.length / 80.0;
            for fraction in [-0.8, 0.0, 0.8] {
                let p = track
                    .sample(station, fraction * track.half_width(station))
                    .0;
                let hit = context.cast_ray(
                    p + Vec3::Y * 3.0,
                    -Vec3::Y,
                    6.0,
                    true,
                    QueryFilter::default(),
                );
                assert!(hit.is_some(), "road hole at {p:?}");
                let (entity, toi) = hit.unwrap();
                assert!(
                    world.get::<RoadChunk>(entity).is_some(),
                    "terrain occludes authored road at {p:?}"
                );
                assert!(
                    (3.0 - toi).abs() < 0.4,
                    "road/terrain mismatch at {p:?}: {toi}"
                );
            }
        }
        assert!(world.query::<&Cow>().iter(world).count() >= 2);
        assert!(world.query::<&Pedestrian>().iter(world).count() > 4);
        assert!(world.query::<&CrossTraffic>().iter(world).count() >= 2);
        let zones: Vec<_> = world
            .query::<&ZoneProp>()
            .iter(world)
            .map(|p| p.0)
            .collect();
        assert!(zones.contains(&Sector::City) && zones.contains(&Sector::Farms));
    }
}
