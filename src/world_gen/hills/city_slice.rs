//! The final kilometre of the existing Metropolis race, translated without
//! changing its authored buildings, facade families or street surface triangles.
use super::*;
use crate::world_gen::metropolis::{
    self, geometry::grass_material::GrassMaterial, material::FacadeMaterial,
};
use rr_content::metropolis::{Metropolis, Shape};

#[derive(Resource, Default, serde::Serialize)]
pub struct CitySlice {
    pub source_start: f32,
    pub source_finish: f32,
    pub buildings: usize,
    pub surfaces: usize,
    pub street_props: usize,
    pub pedestrians: usize,
    pub source_building_ids: Vec<String>,
}

// All declarations and calls in this proposal are cfg(test); normal builds and
// the production density selector are unchanged. A direct same-thread content()
// call supplies the trace. No App/world worker-thread-local assumption is used.
#[cfg(test)]
#[derive(Default)]
struct CitySelectionTrace {
    candidates: Vec<rr_content::metropolis::Pedestrian>,
    supported_candidates: Vec<rr_content::metropolis::Pedestrian>,
}
#[cfg(test)]
std::thread_local! {
    static CITY_SELECTION_TRACE: std::cell::RefCell<Option<CitySelectionTrace>> =
        const { std::cell::RefCell::new(None) };
}

fn shift(p: [f32; 2]) -> [f32; 2] {
    let origin = Track::hills_city_source_origin();
    [p[0] - origin.x, p[1] - origin.z]
}
fn translated(shape: &mut Shape) {
    for p in shape.rings.iter_mut().flatten() {
        *p = shift(*p);
    }
}
fn clip_polygon(mut polygon: Vec<Vec2>, lo: Vec2, hi: Vec2) -> Vec<Vec2> {
    for (axis, edge, sign) in [(0, lo.x, 1.), (0, hi.x, -1.), (1, lo.y, 1.), (1, hi.y, -1.)] {
        let input = std::mem::take(&mut polygon);
        if input.is_empty() {
            break;
        }
        let mut previous = *input.last().unwrap();
        for current in input {
            let a = (previous[axis] - edge) * sign;
            let b = (current[axis] - edge) * sign;
            if (a >= 0.) != (b >= 0.) {
                polygon.push(previous.lerp(current, a / (a - b)));
            }
            if b >= 0. {
                polygon.push(current);
            }
            previous = current;
        }
    }
    polygon
}
// Clip surface triangles, never building footprints. Their winding and authored
// interior holes survive because we retain each original triangulated piece.
fn clipped(shape: &Shape, lo: Vec2, hi: Vec2) -> Option<Shape> {
    let vertices: Vec<_> = shape
        .vertices()
        .map(|p| Vec2::from_array(shift(p)))
        .collect();
    let mut result = Shape {
        rings: vec![],
        triangles: vec![],
    };
    let mut offset = 0;
    for triangle in &shape.triangles {
        let polygon = clip_polygon(
            triangle.iter().map(|i| vertices[*i as usize]).collect(),
            lo,
            hi,
        );
        if polygon.len() < 3 {
            continue;
        }
        for i in 1..polygon.len() - 1 {
            if (polygon[i] - polygon[0])
                .perp_dot(polygon[i + 1] - polygon[0])
                .abs()
                > 0.0001
            {
                result
                    .triangles
                    .push([offset, offset + i as u32, offset + i as u32 + 1]);
            }
        }
        offset += polygon.len() as u32;
        result
            .rings
            .push(polygon.into_iter().map(|p| p.to_array()).collect());
    }
    (!result.triangles.is_empty()).then_some(result)
}

fn triangle_contains([a, b, c]: [Vec2; 3], point: Vec2) -> bool {
    let signs = [
        (b - a).perp_dot(point - a),
        (c - b).perp_dot(point - b),
        (a - c).perp_dot(point - c),
    ];
    signs.iter().all(|s| *s >= -0.001) || signs.iter().all(|s| *s <= 0.001)
}

fn content() -> Metropolis {
    let _load_span = crate::diagnostics::loading::Span::new("hills_city_source");
    let source = Track::metropolis().expect("approved Metropolis source");
    let mut m = (**source.metropolis.as_ref().unwrap()).clone();
    let spine: Vec<_> = (10200..=11600)
        .step_by(20)
        .map(|s| Track::hills_city_to_local(source.street_sample(0, s as f32, 0.).0).xz())
        .collect();
    let lo = spine
        .iter()
        .copied()
        .fold(Vec2::splat(f32::INFINITY), Vec2::min)
        - Vec2::new(190., 0.);
    let hi = spine
        .iter()
        .copied()
        .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max)
        + Vec2::new(190., 0.);
    let near = |p: [f32; 2], radius: f32| {
        let p = Vec2::from_array(shift(p));
        p.cmpge(lo).all()
            && p.cmple(hi).all()
            && spine.windows(2).any(|edge| {
                let d = edge[1] - edge[0];
                let t = ((p - edge[0]).dot(d) / d.length_squared()).clamp(0., 1.);
                p.distance(edge[0] + d * t) < radius
            })
    };
    m.buildings.retain(|b| {
        let v: Vec<_> = b.shape.vertices().collect();
        let p = v.iter().fold(Vec2::ZERO, |a, p| a + Vec2::from_array(*p)) / v.len() as f32;
        near(p.to_array(), 180.)
    });
    for b in &mut m.buildings {
        translated(&mut b.shape);
    }
    m.surfaces = m
        .surfaces
        .into_iter()
        .filter_map(|mut s| {
            s.shape = clipped(&s.shape, lo, hi)?;
            Some(s)
        })
        .collect();
    m.street_props.retain(|p| near(p.position, 150.));
    for p in &mut m.street_props {
        p.position = shift(p.position);
    }
    let sidewalks: Vec<[Vec2; 3]> = m
        .surfaces
        .iter()
        .filter(|surface| surface.kind == 1)
        .flat_map(|surface| {
            let vertices: Vec<_> = surface.shape.vertices().map(Vec2::from_array).collect();
            surface
                .shape
                .triangles
                .iter()
                .map(move |triangle| triangle.map(|i| vertices[i as usize]))
                .collect::<Vec<_>>()
        })
        .collect();
    // Reuse the source curb furnishing sites, then add small original catalog
    // props only where the translated sidewalk polygon still supports them.
    let anchors = m.street_props.clone();
    for (index, anchor) in anchors.iter().enumerate().step_by(5) {
        if !matches!(anchor.kind.as_str(), "street_lamp" | "broadleaf" | "bench") {
            continue;
        }
        let forward = Vec2::new(anchor.heading.sin(), anchor.heading.cos());
        let candidate = Vec2::from_array(anchor.position) + forward * 3.6;
        if !sidewalks
            .iter()
            .any(|triangle| triangle_contains(*triangle, candidate))
            || m.street_props
                .iter()
                .any(|prop| Vec2::from_array(prop.position).distance(candidate) < 2.6)
            || m.pedestrians
                .iter()
                .any(|walker| Vec2::from_array(shift(walker.position)).distance(candidate) < 1.5)
        {
            continue;
        }
        let (kind, size) = if index.is_multiple_of(2) {
            ("flower_planter", [1.15, 0.7, 0.65])
        } else {
            ("street_bin", [0.5, 1.0, 0.5])
        };
        m.street_props.push(rr_content::metropolis::StreetProp {
            id: format!("hills-city-curb-{index}"),
            kind: kind.into(),
            position: candidate.to_array(),
            heading: anchor.heading,
            size,
        });
    }
    m.parked_cars.retain(|p| near(p.position, 150.));
    for p in &mut m.parked_cars {
        p.position = shift(p.position);
    }
    m.junctions.retain(|p| near(p.point, 40.));
    for p in &mut m.junctions {
        p.point = shift(p.point);
    }
    m.fields.clear();
    m.civic_sites.clear();
    m.pedestrians
        .retain(|p| near(p.position, 125.) && (10500. ..=11750.).contains(&p.station));
    #[cfg(test)]
    CITY_SELECTION_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.candidates = m.pedestrians.clone();
        }
    });
    for walker in &mut m.pedestrians {
        walker.position = shift(walker.position);
        walker.station -= 10500.;
        walker.crossing_end = walker
            .crossing_end
            .filter(|end| near(*end, 125.))
            .map(shift);
    }
    #[cfg(test)]
    CITY_SELECTION_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.supported_candidates = m.pedestrians.clone();
        }
    });
    // Keep every supported crossing, then halve the previous Hills population with
    // evenly distributed ordinary patrols in authored order.
    let target = m.pedestrians.len().div_ceil(4);
    let crossings = m
        .pedestrians
        .iter()
        .filter(|p| p.crossing_end.is_some())
        .count();
    let ordinary = m.pedestrians.len() - crossings;
    let keep = target.saturating_sub(crossings);
    let mut crossing_index = 0;
    let mut index = 0;
    m.pedestrians.retain(|walker| {
        if walker.crossing_end.is_some() {
            crossing_index += 1;
            return crossing_index <= target;
        }
        index += 1;
        index * keep / ordinary > (index - 1) * keep / ordinary
    });
    // Actual-factory footprint corrections affect only five added curb sites.
    rr_content::furnishing_audit::repair_imported_hills_curbs(&mut m.street_props);
    m.streets.clear();
    for section in &mut m.street_life.lane_sections {
        section.start -= 10500.;
        section.end -= 10500.;
    }
    m.bounds = [lo.x, lo.y, hi.x, hi.y];
    m
}

#[allow(clippy::too_many_arguments)]
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: Option<&mut Assets<Image>>,
    facades: Option<&mut Assets<FacadeMaterial>>,
    grass: Option<&mut Assets<GrassMaterial>>,
    server: Option<&AssetServer>,
    art: &Art,
    track: &Track,
) {
    let m = content();
    let mut local_images = Assets::default();
    let mut local_facades = Assets::default();
    let mut local_grass = Assets::default();
    let (_, walking_support) = metropolis::geometry::spawn_with_support(
        commands,
        meshes,
        materials,
        images.unwrap_or(&mut local_images),
        facades.unwrap_or(&mut local_facades),
        grass.unwrap_or(&mut local_grass),
        &m,
        track,
    );
    if let Some(server) = server {
        commands.insert_resource(metropolis::facades::Kit::load_buildings(
            server,
            &m.buildings,
            track,
        ));
    }
    let props = metropolis::streetscape::spawn_props(commands, art, track, &m.street_props);
    if art.props.is_some() {
        for (index, walker) in m.pedestrians.iter().enumerate() {
            let p = Vec3::new(
                walker.position[0],
                track.terrain_height(walker.position[0], walker.position[1]) + 0.15,
                walker.position[1],
            );
            let entity = if walker.crossing_end.is_some() {
                // Authored crossings retain their exact initial point and
                // separate resident-support/lifecycle controller.
                crate::environment::spawn_pedestrian_patrol(
                    commands,
                    art,
                    p,
                    Quat::from_rotation_y(walker.heading),
                    walker.station,
                    walker.extent,
                )
            } else {
                crate::environment::spawn_grounded_pedestrian_patrol_with_support(
                    commands,
                    art,
                    track,
                    p,
                    Quat::from_rotation_y(walker.heading),
                    walker.station,
                    walker.extent,
                    Some(&walking_support),
                )
            };
            commands
                .entity(entity)
                .insert(Name::new(format!("Hills city {}", walker.id)));
            if let Some(end) = walker.crossing_end {
                commands.entity(entity).insert((
                    metropolis::pedestrians::CrossingWalker::new(
                        p,
                        Vec3::new(end[0], 0., end[1]),
                        index,
                    ),
                    bevy_rapier3d::prelude::Velocity::zero(),
                ));
            }
        }
    }
    if let Some(catalog) = &art.props {
        use bevy_rapier3d::prelude::*;
        for (index, car) in m.parked_cars.iter().enumerate() {
            let p = Vec3::new(
                car.position[0],
                track.terrain_height(car.position[0], car.position[1]),
                car.position[1],
            );
            let root = commands
                .spawn((
                    Name::new(format!("Hills imported {}", car.id)),
                    Transform::from_translation(p)
                        .with_rotation(Quat::from_rotation_y(car.heading)),
                    Visibility::default(),
                    Collider::compound(vec![(
                        Vec3::Y * 0.95,
                        Quat::IDENTITY,
                        Collider::cuboid(0.95, 0.9, 1.95),
                    )]),
                    crate::world::Obstacle,
                    HillsSolid,
                ))
                .id();
            let visual = catalog.vehicle(commands, index);
            crate::runtime::attach_visuals(commands, root, &[visual]);
        }
    }
    commands.insert_resource(CitySlice {
        source_start: 10500.,
        source_finish: 11500.,
        buildings: m.buildings.len(),
        surfaces: m.surfaces.len(),
        street_props: props,
        pedestrians: if art.props.is_some() {
            m.pedestrians.len()
        } else {
            0
        },
        source_building_ids: m.buildings.into_iter().map(|b| b.id).collect(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Failure-only diagnostics. Prediction distance is the existing support
    /// ray range, for reporting positive/negative distances, never acceptance.
    fn walking_contact_witnesses(
        world: &mut World,
        target: Entity,
        poses: &[Transform],
        failure_rows: &[serde_json::Value],
    ) -> serde_json::Value {
        use bevy_rapier3d::prelude::*;
        let index = failure_rows
            .iter()
            .rev()
            .find_map(|row| {
                row.get("walking_volume_segment")
                    .or_else(|| row.get("walking_volume_sample"))
                    .and_then(serde_json::Value::as_u64)
            })
            .unwrap_or(0) as usize;
        let mut blockers = std::collections::BTreeSet::new();
        for row in failure_rows {
            if let Some(hits) = row
                .get("static_intersections_max8")
                .and_then(|v| v.as_array())
            {
                for hit in hits {
                    if let Some(bits) = hit.get("entity").and_then(|v| v.as_u64()) {
                        blockers.insert(Entity::from_bits(bits));
                    }
                }
            }
            if let Some(bits) = row
                .get("blocker")
                .and_then(|v| v.get("entity"))
                .and_then(|v| v.as_u64())
            {
                blockers.insert(Entity::from_bits(bits));
            }
        }
        let a = poses[index];
        let b = poses.get(index + 1).copied().unwrap_or(a);
        let middle = Transform::from_translation(a.translation.lerp(b.translation, 0.5))
            .with_rotation(a.rotation.slerp(b.rotation, 0.5));
        let shape = world.get::<Collider>(target).unwrap().clone();
        let mut parameters = bevy::ecs::system::SystemState::<ReadRapierContext>::new(world);
        let read = parameters.get(world).unwrap();
        let context = read.single().unwrap();
        let track = world.resource::<Track>();
        let ground = |entity, _: &bevy_rapier3d::rapier::geometry::Collider| {
            world.get::<crate::world::Ground>(entity).is_some()
        };
        let mut rows = Vec::new();
        for (label, pose) in [
            ("failure-start", a),
            ("segment-midpoint", middle),
            ("failure-next", b),
        ] {
            let mut contacts = Vec::new();
            for entity in &blockers {
                let Some(collider) = context
                    .colliders
                    .entity2collider()
                    .get(entity)
                    .and_then(|h| context.colliders.colliders.get(*h))
                else {
                    continue;
                };
                let query = bevy_rapier3d::parry::query::contact(
                    &bevy_rapier3d::rapier::math::Pose::from_parts(pose.translation, pose.rotation),
                    shape.raw.as_ref(),
                    collider.position(),
                    collider.shape(),
                    1.35,
                );
                let contact = match query {
                    Ok(Some(c)) => serde_json::json!({"signed_distance":c.dist,
                        "actor_world_witness":c.point1.to_array(),"blocker_world_witness":c.point2.to_array(),
                        "actor_normal":c.normal1.to_array(),"blocker_normal":c.normal2.to_array()}),
                    Ok(None) => serde_json::json!({"contact_within_prediction":false}),
                    Err(error) => {
                        serde_json::json!({"unsupported_contact_query":format!("{error:?}")})
                    }
                };
                contacts.push(serde_json::json!({"entity":entity.to_bits(),
                    "name":world.get::<Name>(*entity).map(Name::as_str),
                    "bodyless_ground":collider.parent().is_none() && world.get::<crate::world::Ground>(*entity).is_some(),
                    "shape_type":format!("{:?}",collider.shape().shape_type()),"contact":contact}));
            }
            let mut support = Vec::new();
            for offset in [
                Vec3::ZERO,
                Vec3::X * 0.4,
                Vec3::NEG_X * 0.4,
                Vec3::Z * 0.4,
                Vec3::NEG_Z * 0.4,
            ] {
                let origin = pose.translation + pose.rotation * offset + Vec3::Y * 0.9;
                let hit = context.cast_ray_and_get_normal(
                    origin,
                    Vec3::NEG_Y,
                    1.35,
                    true,
                    QueryFilter::default().exclude_sensors().predicate(&ground),
                );
                support.push(serde_json::json!({"origin":origin.to_array(),"hit":hit.map(|(e,h)|
                    serde_json::json!({"entity":e.to_bits(),"name":world.get::<Name>(e).map(Name::as_str),
                        "surface_point":h.point.to_array(),"normal":h.normal.to_array(),"toi":h.time_of_impact}))}));
            }
            rows.push(serde_json::json!({"label":label,"position":pose.translation.to_array(),
                "rotation":pose.rotation.to_array(),"analytic_terrain_y":track.terrain_height(pose.translation.x,pose.translation.z),
                "current_floor_y":crate::environment::pedestrian_floor_with_support(track,pose.translation,
                    world.get_resource::<metropolis::geometry::PavementSupport>()),
                "actual_backend_signed_contacts":contacts,"actual_ground_height_rays":support}));
        }
        serde_json::json!({"failure_index":index,"diagnostic_prediction_only_m":1.35,
            "acceptance_changed":false,"poses":rows})
    }

    /// Inspection receipt, not an assertion that RFU-HILLS-05 is satisfied.
    /// Source equivalence with the pinned historical candidate pipeline is
    /// documented separately; no historical engine is compiled by this test.
    #[test]
    fn city_selection_identity_inspection_reports_actual_factory_ids() {
        fn ids(rows: &[rr_content::metropolis::Pedestrian]) -> Vec<&str> {
            rows.iter().map(|p| p.id.as_str()).collect()
        }
        fn records(rows: &[rr_content::metropolis::Pedestrian]) -> Vec<serde_json::Value> {
            rows.iter()
                .map(|p| {
                    serde_json::json!({
                        "id":p.id,"position":p.position,"station":p.station,
                        "heading":p.heading,"extent":p.extent,"route":p.route,
                        "crossing_end":p.crossing_end,
                        "position_f32_bits":p.position.map(f32::to_bits),
                        "station_f32_bits":p.station.to_bits(),
                        "crossing_end_f32_bits":p.crossing_end.map(|v|v.map(f32::to_bits))
                    })
                })
                .collect()
        }
        CITY_SELECTION_TRACE.with(|slot| {
            assert!(slot.replace(Some(CitySelectionTrace::default())).is_none());
        });
        // Direct call: the production content function and both inspection
        // points execute on this very test thread, before this trace is taken.
        let actual = content();
        let trace = CITY_SELECTION_TRACE.with(|slot| slot.take().expect("direct content trace"));
        let candidate_ids = ids(&trace.candidates);
        let current_ids = ids(&actual.pedestrians);
        // This is the exact historical integer-only selector, applied to the
        // genuine Rust candidates, not a copied list from the Python model.
        let historical_ids: Vec<_> = candidate_ids.iter().copied().step_by(2).collect();
        let literal_half: Vec<_> = historical_ids.iter().copied().step_by(2).collect();
        let other_parity: Vec<_> = historical_ids.iter().copied().skip(1).step_by(2).collect();
        let prior_set: std::collections::BTreeSet<_> = historical_ids.iter().copied().collect();
        let current_set: std::collections::BTreeSet<_> = current_ids.iter().copied().collect();
        let half_set: std::collections::BTreeSet<_> = literal_half.iter().copied().collect();
        let report = serde_json::json!({
            "inspection":"actual current city_slice::content direct same-thread trace/v1",
            "current_factory_executed":true,
            "historical_factory_executed":false,
            "historical_inference_condition":"pinned historical/current candidate-pipeline equivalence must be reviewed alongside this receipt",
            "historical_ref":"c8d9d688f857689cca7fc4477cd79c47a4087d44",
            "historical_reported_count":28,
            "actual_source_candidate_count":candidate_ids.len(),
            "actual_current_retained_count":current_ids.len(),
            "historical_integer_selector_inferred_count":historical_ids.len(),
            "source_candidates_before_translation_and_density":records(&trace.candidates),
            "supported_candidates_after_endpoint_filter_before_density":records(&trace.supported_candidates),
            "actual_current_retained":records(&actual.pedestrians),
            "historical_integer_selector_inferred_ids":historical_ids,
            "literal_historical_retained_even_half":literal_half,
            "literal_historical_retained_other_parity":other_parity,
            "current_is_historical_subset":current_set.is_subset(&prior_set),
            "current_equals_literal_even_half_ordered":current_ids==literal_half,
            "current_equals_literal_even_half_set":current_set==half_set,
            "retained_intersection":prior_set.intersection(&current_set).copied().collect::<Vec<_>>(),
            "current_ids_not_historical_retained":current_set.difference(&prior_set).copied().collect::<Vec<_>>(),
            "historical_retained_removed":prior_set.difference(&current_set).copied().collect::<Vec<_>>(),
            "missing_from_literal_even_half":half_set.difference(&current_set).copied().collect::<Vec<_>>(),
            "added_against_literal_even_half":current_set.difference(&half_set).copied().collect::<Vec<_>>(),
            "requirement_closures":[],
            "native_or_visual_proof":false,
            "notes":["inspection reports the comparison without asserting the unmet old-half clause passed",
                "no density, ordering, crossing policy, content or runtime change",
                "historical raw candidate IDs are inferred only after confirming exact source/manifest equivalence",
                "historical supported crossing-end fields differ and are not claimed identical"]
        });
        let bytes = serde_json::to_vec_pretty(&report).expect("serialize inspection report");
        if let Some(path) = std::env::var_os("ROADDASH_CITY_IDENTITY_OUT") {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .expect("create fresh identity receipt; preserve earlier results");
            file.write_all(&bytes).expect("write identity receipt");
            file.write_all(b"\n").expect("finish identity receipt");
        }
        eprintln!(
            "CITY_SELECTION_IDENTITY_INSPECTION={}",
            String::from_utf8(bytes).expect("JSON UTF-8")
        );
    }

    /// Exercise the real city producer/catalog colliders and the actual Patrol
    /// system; full-body fixed geometry includes pavement, not only named props.
    #[test]
    fn every_retained_ordinary_city_walker_has_supported_clear_full_patrol() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = super::super::bridge::tests::scene();
        app.world_mut()
            .run_system_once(
                |mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>,
                 track: Res<Track>| {
                    let art = Art {
                        props: Some(crate::props::PropArt {
                            catalog: rr_content::props::Catalog::from_json(crate::props::JSON)
                                .unwrap(),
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
                    super::spawn(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        None,
                        None,
                        None,
                        None,
                        &art,
                        &track,
                    );
                },
            )
            .unwrap();
        // Genuine fixed updates sync the new imported roads/buildings/catalog
        // furniture to the resident backend. No alternate support plane.
        for _ in 0..3 {
            app.update();
        }
        let mut ordinary = Vec::new();
        let mut crossing_count = 0;
        let mut actors = app.world_mut().query::<(
            Entity,
            &Name,
            &Transform,
            &crate::environment::Patrol,
            Option<&metropolis::pedestrians::CrossingWalker>,
        )>();
        for (entity, name, pose, path, crossing) in actors.iter(app.world()) {
            if !name.as_str().starts_with("Hills city metro-walker-") {
                continue;
            }
            let track = app.world().resource::<Track>();
            if crossing.is_some() {
                crossing_count += 1;
                let authored = track.terrain_height(pose.translation.x, pose.translation.z) + 0.15;
                assert_eq!(pose.translation.y.to_bits(), authored.to_bits(), "{name}");
            } else {
                assert_eq!(
                    pose.translation.y.to_bits(),
                    crate::environment::pedestrian_floor_with_support(
                        track,
                        pose.translation,
                        app.world()
                            .get_resource::<metropolis::geometry::PavementSupport>(),
                    )
                    .to_bits(),
                    "{name} initial production factory floor"
                );
                ordinary.push((
                    entity,
                    name.as_str().to_owned(),
                    *pose,
                    path.extent,
                    path.speed,
                ));
            }
        }
        ordinary.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(ordinary.len(), 11, "inspect every retained ordinary actor");
        assert_eq!(
            crossing_count, 3,
            "authored crossing placement stays separate"
        );
        app.insert_resource(crate::game::Race {
            phase: crate::game::Phase::Racing,
            ..default()
        });
        let mut failures = Vec::new();
        for (entity, name, initial, extent, speed) in ordinary {
            let period = 4. * extent / speed;
            // The actual triangle patrol travels4*extent per period. Samples
            // are <=0.25m apart; the helper also sweeps every intervening segment.
            let steps = (4. * extent / 0.25).ceil() as usize;
            let mut poses = vec![initial];
            for step in 0..=steps {
                app.world_mut().resource_mut::<crate::game::Race>().elapsed =
                    period * step as f32 / steps as f32;
                app.world_mut()
                    .run_system_once(crate::environment::patrol)
                    .unwrap();
                poses.push(*app.world().get::<Transform>(entity).unwrap());
            }
            match crate::verification::actor_contacts::walking_static_preflight(
                app.world_mut(),
                entity,
                &poses,
            ) {
                Ok(rows) => eprintln!("CITY_WALKER_PATH_CLEAR {name}: {} probes", rows.len()),
                Err((reason, rows)) => {
                    eprintln!("CITY_WALKER_PATH_BLOCKED {name}: {reason}; {rows:?}");
                    let witnesses =
                        walking_contact_witnesses(app.world_mut(), entity, &poses, &rows);
                    eprintln!("CITY_WALKER_SIGNED_CONTACTS {name}: {witnesses}");
                    failures.push(format!("{name}: {reason}"));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "actual city path defects: {failures:?}"
        );
    }

    #[test]
    fn city_is_an_actual_source_slice_with_unchanged_building_shapes_and_styles() {
        let source = Track::metropolis().unwrap();
        let m = content();
        assert!(m.buildings.len() > 100 && m.buildings.len() < 2000);
        assert!(m.surfaces.len() > 100 && !m.street_props.is_empty());
        assert!(
            m.pedestrians.len() >= 8,
            "imported Hills city remains populated"
        );
        assert!(
            m.pedestrians
                .iter()
                .all(|p| (0. ..=1250.).contains(&p.station))
        );
        let origin = Track::hills_city_source_origin();
        for b in &m.buildings {
            let original = source
                .metropolis
                .as_ref()
                .unwrap()
                .buildings
                .iter()
                .find(|v| v.id == b.id)
                .unwrap();
            assert_eq!(b.style, original.style);
            assert_eq!(b.height, original.height);
            assert_eq!(b.shape.triangles, original.shape.triangles);
            for (p, q) in b.shape.vertices().zip(original.shape.vertices()) {
                assert!(
                    Vec2::new(p[0] + origin.x, p[1] + origin.z).distance(Vec2::from_array(q))
                        < 0.002
                );
            }
        }
        assert!(m.fields.is_empty());
    }
    #[test]
    fn clipping_preserves_surface_area_and_open_holes() {
        let p = clip_polygon(
            vec![
                Vec2::new(-2., -2.),
                Vec2::new(2., -2.),
                Vec2::new(2., 2.),
                Vec2::new(-2., 2.),
            ],
            Vec2::splat(-1.),
            Vec2::ONE,
        );
        assert_eq!(p.len(), 4);
        assert!(p.iter().all(|p| p.abs().cmple(Vec2::ONE).all()));
        let area: f32 = (0..p.len())
            .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
            .sum::<f32>()
            * 0.5;
        assert!((area - 4.).abs() < 0.0001);
    }
    fn contains_triangle(p: Vec2, [a, b, c]: [Vec2; 3]) -> bool {
        let cross = |x: Vec2, y: Vec2, z: Vec2| (y - x).perp_dot(z - x);
        let sides = [cross(a, b, p), cross(b, c, p), cross(c, a, p)];
        sides.iter().all(|v| *v >= -0.002) || sides.iter().all(|v| *v <= 0.002)
    }
    #[test]
    fn clipped_source_road_covers_both_lane_edges_for_the_entire_imported_kilometre() {
        let hills = Track::hills().unwrap();
        let m = content();
        let triangles: Vec<_> = m
            .surfaces
            .iter()
            .filter(|s| s.kind == 0)
            .flat_map(|s| {
                let v: Vec<_> = s.shape.vertices().map(Vec2::from_array).collect();
                s.shape
                    .triangles
                    .iter()
                    .map(move |t| t.map(|i| v[i as usize]))
            })
            .collect();
        assert!(triangles.len() > 100);
        for station in (0..=1000).step_by(10) {
            for lane in [-5.5, 0., 5.5] {
                let p = hills.street_sample(0, station as f32, lane).0.xz();
                assert!(
                    triangles.iter().any(|t| contains_triangle(p, *t)),
                    "imported road hole at {station}/{lane}: {p:?}"
                );
            }
        }
    }
    #[test]
    fn starting_grid_and_launch_corridor_follow_clear_source_street() {
        let hills = Track::hills().unwrap();
        let m = content();
        let roads: Vec<_> = m
            .surfaces
            .iter()
            .filter(|s| s.kind == 0)
            .flat_map(|s| {
                let v: Vec<_> = s.shape.vertices().map(Vec2::from_array).collect();
                s.shape
                    .triangles
                    .iter()
                    .map(move |t| t.map(|i| v[i as usize]))
            })
            .collect();
        for spawn in &hills.definition.spawns {
            for route in 0..2 {
                for ahead in (0..=180).step_by(3) {
                    let d = hills.grid_station(spawn.distance) + ahead as f32;
                    let (p, _) = hills.sample_route(route, d, spawn.lane);
                    let (projected, lane, _) = hills.project_route(route, p, d);
                    assert!(
                        (projected - d).abs() < 0.5 && (lane - spawn.lane).abs() < 0.1,
                        "projection route{route} station{d} got{projected} lane{} got{lane}",
                        spawn.lane
                    );
                    for dx in [-0.9, 0., 0.9] {
                        for dz in [-1.4, 0., 1.4] {
                            let point = p.xz() + Vec2::new(dx, dz);
                            assert!(
                                roads.iter().any(|t| contains_triangle(point, *t)),
                                "off street: {}/{d}: {point:?}",
                                spawn.id.as_str()
                            );
                            for b in &m.buildings {
                                let v: Vec<_> = b.shape.vertices().map(Vec2::from_array).collect();
                                assert!(
                                    !b.shape.triangles.iter().any(|t| contains_triangle(
                                        point,
                                        t.map(|i| v[i as usize])
                                    )),
                                    "building overlap: {}/{d}/{}",
                                    spawn.id.as_str(),
                                    b.id
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn clipping_original_triangulated_holes_does_not_fill_them() {
        let origin = Track::hills_city_source_origin().xz();
        let local = [
            [-2., -2.],
            [2., -2.],
            [2., 2.],
            [-2., 2.],
            [-1., -1.],
            [1., -1.],
            [1., 1.],
            [-1., 1.],
        ];
        let points: Vec<_> = local
            .map(|p| (Vec2::from_array(p) + origin).to_array())
            .to_vec();
        let shape = Shape {
            rings: vec![points[..4].to_vec(), points[4..].to_vec()],
            triangles: vec![
                [0, 1, 5],
                [0, 5, 4],
                [1, 2, 6],
                [1, 6, 5],
                [2, 3, 7],
                [2, 7, 6],
                [3, 0, 4],
                [3, 4, 7],
            ],
        };
        let result = clipped(&shape, Vec2::splat(-1.5), Vec2::splat(1.5)).unwrap();
        result.validate().unwrap();
        let vertices: Vec<_> = result.vertices().map(Vec2::from_array).collect();
        let mut area = 0.;
        for t in result.triangles {
            let [a, b, c] = t.map(|i| vertices[i as usize]);
            assert!(
                !contains_triangle(Vec2::ZERO, [a, b, c]),
                "clipping filled source courtyard"
            );
            area += (b - a).perp_dot(c - a).abs() * 0.5;
        }
        assert!(
            (area - 5.).abs() < 0.005,
            "source hole area changed: {area}"
        );
    }
    /// Actual-factory regression: preserve source201 placements and all206 shapes/
    /// models, and validate all10 additions against final sidewalk/static solids.
    #[test]
    fn inspection_exports_actual_city_furnishing_and_final_pavement() {
        use bevy::ecs::system::{RunSystemOnce, SystemState};
        use bevy_rapier3d::prelude::*;
        let mut app = super::super::bridge::tests::scene();
        app.world_mut()
            .run_system_once(
                |mut commands: Commands,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>,
                 track: Res<Track>| {
                    let art = Art {
                        props: Some(crate::props::PropArt {
                            catalog: rr_content::props::Catalog::from_json(crate::props::JSON)
                                .unwrap(),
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
                    super::spawn(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        None,
                        None,
                        None,
                        None,
                        &art,
                        &track,
                    );
                },
            )
            .unwrap();
        for _ in 0..3 {
            app.update();
        }
        let content = content();
        assert_eq!(content.street_props.len(), 206);
        let mut names = app.world_mut().query::<(Entity, &Name)>();
        let entities: std::collections::BTreeMap<_, _> = names
            .iter(app.world())
            .map(|(e, n)| (n.as_str().to_owned(), e))
            .collect();
        let catalog = rr_content::props::Catalog::from_json(crate::props::JSON).unwrap();
        let mut state = SystemState::<ReadRapierContext>::new(app.world_mut());
        let read = state.get(app.world()).unwrap();
        let ctx = read.single().unwrap();
        let mut records = Vec::new();
        for (seed, spec) in content.street_props.iter().enumerate() {
            let entity = entities[&spec.id];
            let handle = ctx.colliders.entity2collider()[&entity];
            let body = ctx.colliders.colliders.get(handle).unwrap();
            let compound = body
                .shape()
                .as_compound()
                .expect("production furnishing compound");
            assert_eq!(compound.shapes().len(), 1);
            let (local, leaf) = &compound.shapes()[0];
            let position = body.translation() + body.rotation() * local.translation;
            let rotation = body.rotation() * local.rotation;
            let foot = if let Some(c) = leaf.as_cuboid() {
                let corners = [[-1., -1.], [-1., 1.], [1., 1.], [1., -1.]].map(|[x, z]| {
                    position
                        + rotation
                            * Vec3::new(
                                x * c.half_extents.x,
                                -c.half_extents.y,
                                z * c.half_extents.z,
                            )
                });
                serde_json::json!({"kind":"actual_box_bottom","vertices":corners.map(|point|point.to_array()),"half_extents":c.half_extents.to_array()})
            } else if let Some(c) = leaf.as_cylinder() {
                serde_json::json!({"kind":"actual_circle_bottom","center":(position-rotation*Vec3::Y*c.half_height).to_array(),"radius":c.radius,"rotation":rotation.to_array(),"half_height":c.half_height})
            } else {
                panic!("unexpected actual furnishing leaf {:?}", leaf.shape_type())
            };
            let choices: Vec<_> = catalog
                .records
                .iter()
                .filter(|p| p.builder == spec.kind)
                .collect();
            let model = choices[seed % choices.len()];
            let part = app
                .world()
                .get::<crate::destruction::Breakable>(entity)
                .unwrap();
            let visual = app.world().get::<Transform>(part.visual).unwrap();
            let ground = |e, _: &bevy_rapier3d::rapier::geometry::Collider| {
                app.world().get::<crate::world::Ground>(e).is_some()
            };
            let not_ground = |e, c: &bevy_rapier3d::rapier::geometry::Collider| !ground(e, c);
            let mut overlaps = Vec::new();
            ctx.intersect_shape(body.translation(),body.rotation(),body.shape(),QueryFilter::only_fixed().exclude_rigid_body(entity).exclude_collider(entity).exclude_sensors().predicate(&not_ground),|other,_| {
                overlaps.push(serde_json::json!({"entity":other.to_bits(),"name":app.world().get::<Name>(other).map(Name::as_str)}));true
            });
            records.push(serde_json::json!({"id":spec.id,"kind":spec.kind,"source_seed":seed,"entity":entity.to_bits(),
                "backend_pose":{"position":body.translation().to_array(),"rotation":body.rotation().to_array()},"actual_bottom":foot,
                "model":{"id":model.id,"name":model.name,"files":model.files,"authoring_size":model.size,"authoring_center":model.center},
                "fitted_local_pose":{"position":visual.translation.to_array(),"rotation":visual.rotation.to_array(),"scale":visual.scale.to_array()},
                "fixed_non_ground_full_shape_overlap":overlaps,"scope":"actual factory/backend physical shape; source-model identity/fitting, CPU GLB vertices not loaded in this headless fixture"}));
        }
        let mut pavement = Vec::new();
        let mut building = Vec::new();
        for (entity, handle) in ctx.colliders.entity2collider() {
            let Some(name) = app.world().get::<Name>(*entity) else {
                continue;
            };
            let sidewalk =
                name.as_str().starts_with("Metro solid ") && name.as_str().ends_with("/ role 26");
            let solid =
                name.as_str().starts_with("Metro solid ") && name.as_str().ends_with("/ role 0");
            if !sidewalk && !solid {
                continue;
            }
            let c = ctx.colliders.colliders.get(*handle).unwrap();
            let mesh = c.shape().as_trimesh().unwrap();
            let triangles: Vec<_> = mesh
                .indices()
                .iter()
                .map(|ix| {
                    ix.map(|i| {
                        (c.translation() + c.rotation() * mesh.vertices()[i as usize]).to_array()
                    })
                })
                .collect();
            let row = serde_json::json!({"entity":entity.to_bits(),"name":name.as_str(),"triangles":triangles});
            if sidewalk {
                pavement.push(row)
            } else {
                building.push(row)
            }
        }
        assert!(!pavement.is_empty() && !building.is_empty());
        let retained: serde_json::Value = serde_json::from_str(include_str!(
            "../../../crates/rr_content/src/hills_furnishing_actual_fixture.json"
        ))
        .unwrap();
        let baseline = retained["actual_baseline206"].as_array().unwrap();
        assert_eq!(records.len(), baseline.len());
        let floor_xz: Vec<[[f64; 2]; 3]> = pavement
            .iter()
            .flat_map(|source| source["triangles"].as_array().unwrap())
            .map(|t| {
                let points: [[f64; 3]; 3] = serde_json::from_value(t.clone()).unwrap();
                points.map(|p| [p[0], p[2]])
            })
            .collect();
        // JSON decimal parsing may choose an adjacent f64 representation; the
        // physical values are f32. Compare exact f32 bits, never an epsilon.
        let bits3 = |value: &serde_json::Value| {
            let v: [f32; 3] = serde_json::from_value(value.clone()).unwrap();
            v.map(f32::to_bits)
        };
        let bits4 = |value: &serde_json::Value| {
            let v: [f32; 4] = serde_json::from_value(value.clone()).unwrap();
            v.map(f32::to_bits)
        };
        let scalar_bits = |value: &serde_json::Value| {
            let v: f32 = serde_json::from_value(value.clone()).unwrap();
            v.to_bits()
        };
        // Frozen Linux backend quaternions remain measurement evidence; affine
        // decomposition is not bit-identical across targets. Check exact source
        // headings and the actual same-platform conversion, without an epsilon.
        let authored = Track::metropolis().unwrap();
        let authored = &authored.metropolis.as_ref().unwrap().street_props;
        let backend_rotation = |heading| {
            GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(heading)))
                .compute_transform()
                .rotation
                .to_array()
                .map(f32::to_bits)
        };
        let mut added = 0;
        let mut retained_source = 0;
        let mut repaired = 0;
        for (actual, old) in records.iter().zip(baseline) {
            assert_eq!(actual["id"], old[0], "all206 original identities/order");
            assert_eq!(actual["model"]["id"], old[1], "unchanged model choice");
            let id = actual["id"].as_str().unwrap();
            let source_id = id.strip_prefix("hills-city-curb-").map_or(id, |index| {
                // Additions inherit their original source anchor's heading.
                baseline[index.parse::<usize>().unwrap()][0]
                    .as_str()
                    .unwrap()
            });
            let heading = authored.iter().find(|p| p.id == source_id).unwrap().heading;
            let spec = content.street_props.iter().find(|p| p.id == id).unwrap();
            assert_eq!(
                spec.heading.to_bits(),
                heading.to_bits(),
                "exact original authored heading"
            );
            let original = &app
                .world()
                .get::<crate::destruction::Breakable>(entities[id])
                .unwrap()
                .original;
            assert_eq!(
                original.rotation.to_array().map(f32::to_bits),
                Quat::from_rotation_y(heading).to_array().map(f32::to_bits),
                "factory preserves authored rotation before affine decomposition"
            );
            assert_eq!(
                bits4(&actual["backend_pose"]["rotation"]),
                backend_rotation(heading),
                "exact same-platform physical rotation"
            );
            assert_eq!(
                bits3(&actual["fitted_local_pose"]["position"]),
                bits3(&old[5]),
                "unchanged visual bind"
            );
            assert_eq!(
                bits3(&actual["fitted_local_pose"]["scale"]),
                bits3(&old[6]),
                "unchanged model fitting"
            );
            let bottom = &actual["actual_bottom"];
            if bottom["kind"] == "actual_box_bottom" {
                assert_eq!(old[4][0], "box");
                assert_eq!(
                    bits3(&bottom["half_extents"]),
                    bits3(&old[4][1]),
                    "unchanged physical box specification"
                );
            } else {
                assert_eq!(bottom["kind"], "actual_circle_bottom");
                assert_eq!(old[4][0], "cylinder");
                assert_eq!(
                    scalar_bits(&bottom["radius"]),
                    scalar_bits(&old[4][1]),
                    "unchanged physical radius"
                );
                assert_eq!(
                    scalar_bits(&bottom["half_height"]),
                    scalar_bits(&old[4][2]),
                    "unchanged physical height"
                );
            }
            let id = actual["id"].as_str().unwrap();
            let target = rr_content::furnishing_audit::HILLS_CITY_CURB_REPAIRS
                .iter()
                .find(|(name, _)| *name == id);
            if let Some((_, position)) = target {
                let pose: [f32; 3] =
                    serde_json::from_value(actual["backend_pose"]["position"].clone()).unwrap();
                assert_eq!(
                    [pose[0], pose[2]].map(f32::to_bits),
                    position.map(f32::to_bits),
                    "exact measured authored replacement"
                );
                repaired += 1;
            } else {
                assert_eq!(
                    bits3(&actual["backend_pose"]["position"]),
                    bits3(&old[2]),
                    "unchanged original/valid added placement"
                );
            }
            if !id.starts_with("hills-city-curb-") {
                retained_source += 1;
                continue;
            }
            added += 1;
            assert_eq!(bottom["kind"], "actual_box_bottom");
            let base: Vec<[f64; 3]> = serde_json::from_value(bottom["vertices"].clone()).unwrap();
            let projected: Vec<_> = base.iter().map(|p| [p[0], p[2]]).collect();
            let uncovered =
                rr_content::furnishing_audit::uncovered_area(&projected, &floor_xz).unwrap();
            assert_eq!(
                uncovered, 0.,
                "{id}: complete actual base must lie on final sidewalk union"
            );
            assert!(
                actual["fixed_non_ground_full_shape_overlap"]
                    .as_array()
                    .unwrap()
                    .is_empty(),
                "{id}: actual full shape still overlaps fixed resident solid"
            );
        }
        assert_eq!((retained_source, added, repaired), (196, 10, 5));

        let report = serde_json::json!({"status":"measured Rust factory/backend geometry; added10 footprint/static-volume assertions passed","furnishing":records,
            "final_sidewalk_collision_triangles":pavement,"final_building_collision_triangles":building,
            "limits":["no GPU/native/loaded GLB-mesh proof","all206IDs/models/shapes and196source placements retained; five measured additions moved","signed millimetre heights remain baseline policy; native/render/access scopes stay explicit"]});
        if let Some(path) = std::env::var_os("ROADDASH_CITY_FURNISHING_EXPORT") {
            std::fs::write(path, serde_json::to_vec(&report).unwrap()).unwrap();
        }
        eprintln!(
            "ACTUAL_CITY_FURNISHING_EXPORT:206identities/models/shapes preserved;196source placements exact; all10added full bases/actual static volumes clear"
        );
    }
}
