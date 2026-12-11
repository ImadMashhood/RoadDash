//! Contact-only experimental car profiles (ADR229).
//!
//! ROADDASH_VEHICLE_PROFILES=authored selects closed convex envelopes of original
//! authored chassis/body/glazing/tire components. Stock boxes remain default.
//! This module never changes velocity, forces, mass, joints, CCD, or recovery.
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

pub const FIT_SIZE: Vec3 = Vec3::new(1.85, 1.65, 3.8);
pub const FIT_BASE: Vec3 = Vec3::new(0., 0.05, 0.);

/// Renderer-independent identity from the existing authoring metadata only.
/// No GLB, scene, mesh readiness, or optional raw hull data is consulted.
pub fn traffic_model_id(seed: usize) -> &'static str {
    static CATALOG: OnceLock<rr_content::props::Catalog> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            rr_content::props::Catalog::from_json(include_str!("../content/props.json"))
                .expect("validated traffic authoring identities")
        })
        .traffic_vehicle(seed)
        .expect("all original traffic families exist")
        .id
        .as_str()
}

pub fn authored_enabled() -> bool {
    std::env::var("ROADDASH_VEHICLE_PROFILES").is_ok_and(|v| v == "authored")
}

/// Same model ID as the rendered prop. Collision belongs to the physical owner
/// and is independent of scene readiness, visibility, streaming, and visual LOD.
pub fn traffic_collider(prop_id: &str, stock: Collider) -> Collider {
    if !authored_enabled() {
        return stock;
    }
    static CACHE: OnceLock<Mutex<HashMap<String, Collider>>> = OnceLock::new();
    let mut cache = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .expect("vehicle profile cache lock");
    cache
        .entry(prop_id.to_owned())
        .or_insert_with(|| {
            info!(
                prop_id,
                "opt-in local authored vehicle collision profile selected (ADR229)"
            );
            collider(prop_id, FIT_SIZE, FIT_BASE).expect("known original traffic profile")
        })
        .clone()
}

pub(crate) fn collider(prop_id: &str, size: Vec3, base: Vec3) -> Option<Collider> {
    static CATALOG: OnceLock<rr_content::vehicle_profiles::Catalog> = OnceLock::new();
    if !size.is_finite() || size.min_element() <= 0. || !base.is_finite() {
        return None;
    }
    let profile = CATALOG
        .get_or_init(|| {
            let path = std::env::var("ROADDASH_VEHICLE_PROFILE_DATA")
                .expect("authored profiles require explicit ROADDASH_VEHICLE_PROFILE_DATA local bake path (ADR229)");
            let json = std::fs::read_to_string(&path).expect("read explicitly selected local vehicle profiles");
            rr_content::vehicle_profiles::Catalog::from_json(&json).expect("validate local vehicle profiles")
        })
        .records
        .iter()
        .find(|p| p.prop_id == prop_id)?;
    let mut parts = Vec::with_capacity(profile.hulls.len());
    for hull in &profile.hulls {
        let points: Vec<_> = hull
            .points
            .iter()
            .map(|p| Vec3::from_array(*p) * size)
            .collect();
        parts.push((base, Quat::IDENTITY, Collider::convex_hull(&points)?));
    }
    Some(Collider::compound(parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn local_catalog() -> rr_content::vehicle_profiles::Catalog {
        let path = std::env::var("ROADDASH_VEHICLE_PROFILE_DATA")
            .expect("explicit local profile data path");
        rr_content::vehicle_profiles::Catalog::from_json(&std::fs::read_to_string(path).unwrap())
            .unwrap()
    }
    #[test]
    #[ignore = "requires explicitly selected local draft geometry; ADR229 release/art gate"]
    fn every_authored_profile_is_solid_inside_the_original_forecast_envelope() {
        let catalog = local_catalog();
        assert_eq!(catalog.records.len(), 33);
        for p in catalog.records {
            let shape = collider(&p.prop_id, FIT_SIZE, FIT_BASE).unwrap();
            let bounds = shape.raw.compute_local_aabb();
            assert!(bounds.mins.x >= -0.95 && bounds.maxs.x <= 0.95);
            assert!(bounds.mins.z >= -1.95 && bounds.maxs.z <= 1.95);
            assert!(bounds.mins.y >= 0.0499 && bounds.maxs.y <= 1.85);
            // A hood surface below the windscreen and a closed cabin above it.
            assert!(shape.raw.mass_properties(1.).mass() > 0.0);
        }
    }
    #[test]
    #[ignore = "requires explicitly selected local draft geometry; ADR229 release/art gate"]
    fn glazing_slope_produces_an_upward_normal_without_a_force_system() {
        let catalog = local_catalog();
        let p = catalog
            .records
            .iter()
            .find(|p| p.prop_id == "PROP-F28FFDA2C4F5")
            .unwrap();
        let shape = collider(&p.prop_id, FIT_SIZE, FIT_BASE).unwrap();
        // The source car faces +Z. Cast backward onto the authored windscreen.
        let hit = shape
            .cast_ray_and_get_normal(
                Vec3::ZERO,
                Quat::IDENTITY,
                Vec3::new(0., 1.4, 3.),
                -Vec3::Z,
                6.,
                false,
            )
            .unwrap();
        assert!(hit.normal.y > 0.1 && hit.normal.z > 0.1, "{:?}", hit.normal);
    }
}

#[cfg(test)]
mod trajectory_tests {
    use super::*;
    use crate::{
        game::{self, Phase, Race, Rider, Traffic},
        recovery::{BodyKind, OwnedBody, Recovery, RecoveryStage},
        vehicle::VehiclePhysicsAdapter,
    };
    use std::collections::{HashMap, HashSet};

    #[derive(Resource)]
    struct Approach {
        owner: Entity,
        forward: Vec3,
        active: bool,
    }
    // Fixture cruise control establishes the requested100 km/h precondition
    // only while mounted. It never touches detached physical bodies.
    fn hold_approach(
        mut approach: ResMut<Approach>,
        mut riders: Query<(
            &Recovery,
            &mut Rider,
            &mut Velocity,
            &mut crate::vehicle::BikeState,
        )>,
    ) {
        let Ok((recovery, mut rider, mut velocity, mut state)) = riders.get_mut(approach.owner)
        else {
            return;
        };
        if recovery.stage != RecoveryStage::Riding {
            approach.active = false;
        }
        if !approach.active {
            return;
        }
        let speed = approach.forward * (100. / 3.6);
        rider.speed = 100. / 3.6;
        rider.motion_velocity = speed;
        velocity.linear = speed;
        state.impact_velocity = speed;
    }
    #[test]
    #[ignore = "requires explicitly selected local draft geometry; ADR229 release/art gate"]
    fn authored_and_box_full_body_contact_clearance_energy_and_recovery_matrix() {
        for model in ["box", "PROP-F28FFDA2C4F5", "PROP-96EE149660DB"] {
            for active in [false, true] {
                for height in [1.2, 2.5] {
                    for car_kmh in [0., 60., -60.] {
                        measure(model, active, height, car_kmh);
                    }
                }
            }
        }
    }
    fn measure(model: &str, active: bool, height: f32, car_kmh: f32) {
        let authored = model != "box";
        let mut app = game::tests::simulation();
        app.world_mut()
            .resource_mut::<crate::biomechanics::Settings>()
            .enabled = active;
        for _ in 0..3 {
            app.update();
        }
        app.insert_resource(VehiclePhysicsAdapter::Dynamic);
        app.update();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let owner = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        let t = *app.world().get::<Transform>(owner).unwrap();
        let forward = (t.rotation * Vec3::Z).with_y(0.).normalize();
        {
            let mut rider = app.world_mut().get_mut::<Rider>(owner).unwrap();
            rider.immunity = 0.;
            rider.speed = 100. / 3.6;
            rider.motion_velocity = forward * (100. / 3.6);
        }
        app.world_mut().get_mut::<Velocity>(owner).unwrap().linear = forward * (100. / 3.6);
        let rider = app.world().get::<Rider>(owner).unwrap();
        let (progress, lane) = (rider.progress + 5., rider.lane);
        let (p, q) = app
            .world()
            .resource::<crate::track::Track>()
            .sample(progress, lane);
        let shape = if authored {
            collider(model, Vec3::new(1.9, height, 3.9), Vec3::ZERO).unwrap()
        } else {
            Collider::compound(vec![(
                Vec3::Y * height * 0.5,
                Quat::IDENTITY,
                Collider::cuboid(0.95, height * 0.5, 1.95),
            )])
        };
        let object = app
            .world_mut()
            .spawn((
                Traffic {
                    route: 0,
                    progress,
                    lane,
                    speed: car_kmh / 3.6,
                },
                Transform::from_translation(p).with_rotation(q),
                RigidBody::KinematicPositionBased,
                shape.clone(),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
            ))
            .id();
        app.insert_resource(Approach {
            owner,
            forward,
            active: true,
        });
        app.add_systems(FixedPreUpdate, hold_approach);
        let mut seen = HashSet::new();
        let mut crossed = HashSet::new();
        let mut roof_crossed = HashSet::new();
        let mut previous = HashMap::<Entity, f32>::new();
        let mut min_roof_clearance = f32::INFINITY;
        let mut max_penetration = 0_f32;
        let mut max_speed = 0_f32;
        let mut max_angular = 0_f32;
        let mut max_pitch = 0_f32;
        let mut nose_down = 0_f32;
        let mut initial_energy = 0_f64;
        let mut peak_energy = 0_f64;
        let mut detached = false;
        let mut recovered_tick = None;
        let mut last_stage = RecoveryStage::Riding;
        let mut all_past_tick = None;
        for tick in 0..1800 {
            app.update();
            let rec = app.world().get::<Recovery>(owner).unwrap();
            last_stage = rec.stage;
            let torso = rec.torso;
            detached |= torso.is_some();
            if detached && rec.stage == RecoveryStage::Riding {
                recovered_tick = Some(tick);
                break;
            }
            let car = *app.world().get::<Transform>(object).unwrap();
            let inv = q.inverse();
            let mut energy = 0_f64;
            let mut all_past = true;
            let mut ragdoll_count = 0;
            let world = app.world_mut();
            let mut query = world.query::<(
                Entity,
                &OwnedBody,
                &Transform,
                &Velocity,
                &Collider,
                &ReadMassProperties,
            )>();
            for (entity, body, pose, velocity, body_shape, mass) in query.iter(world) {
                if body.owner != owner {
                    continue;
                }
                assert!(pose.translation.is_finite() && pose.rotation.is_finite());
                assert!(velocity.linear.is_finite() && velocity.angular.is_finite());
                let omega = (pose.rotation * mass.principal_inertia_local_frame).inverse()
                    * velocity.angular;
                energy += 0.5
                    * (mass.mass as f64 * velocity.linear.as_dvec3().length_squared()
                        + (mass.principal_inertia.as_dvec3()
                            * omega.as_dvec3()
                            * omega.as_dvec3())
                        .element_sum())
                    + mass.mass as f64
                        * 9.81
                        * pose.transform_point(mass.local_center_of_mass).y as f64;
                if body.kind != BodyKind::Ragdoll {
                    continue;
                }
                ragdoll_count += 1;
                seen.insert(entity);
                max_speed = max_speed.max(velocity.linear.length());
                max_angular = max_angular.max(velocity.angular.length());
                let local = inv * (pose.translation - car.translation);
                let bounds = body_shape.aabb(local, inv * pose.rotation);
                let lo = Vec3::from(bounds.min);
                let hi = Vec3::from(bounds.max);
                // Conservatively use every physical shape's complete AABB in
                // the car frame. Centers/torso peaks cannot certify a vault.
                all_past &= lo.z > 1.95;
                let prev = previous.insert(entity, lo.z).unwrap_or(f32::NEG_INFINITY);
                if prev <= 1.95 && lo.z > 1.95 {
                    crossed.insert(entity);
                    if lo.x <= 0.95 && hi.x >= -0.95 {
                        min_roof_clearance = min_roof_clearance.min(lo.y - height);
                        if lo.y > height {
                            roof_crossed.insert(entity);
                        }
                    }
                }
                if let Some(contact) = body_shape
                    .contact(
                        pose.translation,
                        pose.rotation,
                        &shape,
                        car.translation,
                        car.rotation,
                        0.,
                    )
                    .unwrap()
                {
                    max_penetration = max_penetration.max((-contact.distance).max(0.));
                }
                if Some(entity) == torso {
                    let pitch = (pose.rotation * Vec3::Y).dot(forward).clamp(-1., 1.).asin();
                    max_pitch = max_pitch.max(pitch.abs());
                    nose_down = nose_down.max(pitch);
                }
            }
            if energy > 0. && initial_energy == 0. {
                initial_energy = energy;
            }
            peak_energy = peak_energy.max(energy);
            if ragdoll_count > 0 && all_past && all_past_tick.is_none() {
                all_past_tick = Some(tick);
            }
        }
        assert!(
            detached,
            "no real contact authored={authored} active={active} height={height} car={car_kmh}"
        );
        let samples = &app
            .world()
            .resource::<crate::contact_telemetry::VehicleContacts>()
            .0;
        let contact = samples
            .iter()
            .find(|s| s.rider == owner && s.object == object && s.crash)
            .unwrap();
        let expected = (100. - car_kmh) / 3.6;
        // Check actual retained pre-solver measurements, including40/160km/h
        // closing. The rider's100km/h world velocity is a different quantity.
        assert!((contact.closing_mps - expected).abs() < 0.5, "{contact:?}");
        assert!(
            (contact.incoming.length() - 100. / 3.6).abs() < 0.5,
            "{contact:?}"
        );
        let energy_ratio = peak_energy / initial_energy.max(1.);
        let whole_body_vault =
            !seen.is_empty() && roof_crossed.len() == seen.len() && all_past_tick.is_some();
        println!(
            "VEHICLE_PROFILE authored={authored} active={active} model={model} rider_kmh=100 car_kmh={car_kmh} height_m={height} closing_kmh={:0.4} bodies={} crossed={} roof_crossed={} whole_body_vault={whole_body_vault} min_roof_clearance_m={min_roof_clearance:0.5} all_past_tick={all_past_tick:?} max_penetration_m={max_penetration:0.5} max_linear_mps={max_speed:0.4} max_angular_radps={max_angular:0.4} max_pitch_rad={max_pitch:0.5} nose_down_rad={nose_down:0.5} initial_energy_j={initial_energy:0.3} peak_energy_j={peak_energy:0.3} energy_ratio={energy_ratio:0.6} recovered_tick={recovered_tick:?} final_stage={last_stage:?}",
            contact.closing_mps * 3.6,
            seen.len(),
            crossed.len(),
            roof_crossed.len()
        );
    }
}
