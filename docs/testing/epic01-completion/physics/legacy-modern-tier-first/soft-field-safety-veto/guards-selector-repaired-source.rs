use rapier3d::parry::query::contact;
use rapier3d::{math::Vector, prelude::*};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::Mutex,
};
#[derive(Default)]
struct Events(Mutex<Vec<CollisionEvent>>);
impl EventHandler for Events {
    fn handle_collision_event(
        &self,
        _: &RigidBodySet,
        _: &ColliderSet,
        e: CollisionEvent,
        _: Option<&ContactPair>,
    ) {
        self.0.lock().unwrap().push(e);
    }
    fn handle_contact_force_event(
        &self,
        _: f32,
        _: &RigidBodySet,
        _: &ColliderSet,
        _: &ContactPair,
        _: f32,
    ) {
    }
    fn handle_soft_body_tear_event(
        &self,
        _: &SoftBodySet,
        _: &rapier3d::dynamics::SoftBodyTearEvent,
    ) {
    }
}
fn joint(a: Vector, b: Vector, _selected: bool) -> GenericJoint {
    let j: GenericJoint = FixedJointBuilder::new()
        .local_anchor1(a)
        .local_anchor2(b)
        .contacts_enabled(false)
        .into();
    j
}
fn select_scene(bodies: &mut RigidBodySet, legacy: bool) {
    if legacy {
        let handle = bodies
            .iter()
            .find(|(_, body)| body.is_dynamic())
            .map(|(handle, _)| handle)
            .expect("actual dynamic scene member");
        bodies.get_mut(handle).unwrap().set_ccd_compatibility(CcdCompatibility::LegacyHeapModernTier);
    }
}
fn hash_body(h: &mut DefaultHasher, b: &RigidBody) {
    for v in b
        .translation()
        .to_array()
        .into_iter()
        .chain(b.rotation().to_array())
        .chain(b.linvel().to_array())
        .chain(b.angvel().to_array())
    {
        v.to_bits().hash(h);
    }
}
fn guard(
    kind: &str,
    spin: Vector,
    target: bool,
    single: bool,
    common: bool,
    bullet: bool,
) -> serde_json::Value {
    let mut bodies = RigidBodySet::new();
    let mut cols = ColliderSet::new();
    let mut statics = vec![];
    for (p, half) in [
        (Vector::new(0., -0.025, 0.), Vector::new(20., 0.025, 20.)),
        (Vector::new(0., 2., 2.), Vector::new(20., 2., 0.025)),
        (Vector::new(0., 2.225, 0.), Vector::new(20., 0.025, 20.)),
        (Vector::new(1.625, 1., 0.), Vector::new(0.025, 1., 20.)),
    ] {
        statics.push(
            cols.insert(
                ColliderBuilder::cuboid(half.x, half.y, half.z)
                    .translation(p)
                    .friction(0.)
                    .build(),
            ),
        );
    }
    let count = if single { 1 } else { 3 };
    let mut dynamic = vec![];
    for i in 0..count {
        let offset = Vector::new(if single { 0. } else { i as f32 - 1. }, 0., 0.);
        let h = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(0., 1., 0.) + offset)
                .linvel(Vector::new(0., -10., 75.) + spin.cross(offset))
                .angvel(spin)
                .ccd_enabled(bullet)
                .can_sleep(false),
        );
        let shape = if single {
            ColliderBuilder::cuboid(0.36, 0.28, 1.05)
        } else {
            ColliderBuilder::cuboid(0.45, 0.18, 0.18)
        };
        let c = cols.insert_with_parent(
            shape.mass(1.).friction(0.).restitution(0.).build(),
            h,
            &mut bodies,
        );
        dynamic.push((h, c));
    }
    let target_index = if target {
        let h = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(0., 1., 1.35))
                .linvel(if bullet {
                    Vector::ZERO
                } else {
                    Vector::new(0., 0., -75.)
                })
                .ccd_enabled(!bullet)
                .can_sleep(false),
        );
        let c = cols.insert_with_parent(
            ColliderBuilder::ball(0.25).mass(3.).friction(0.).build(),
            h,
            &mut bodies,
        );
        dynamic.push((h, c));
        Some(dynamic.len() - 1)
    } else {
        None
    };
    // This unrelated, collision-free body must never inherit a joint group's clamp.
    let sentinel = bodies.insert(
        RigidBodyBuilder::dynamic()
            .translation(Vector::new(9., 1., -5.))
            .linvel(Vector::X)
            .can_sleep(false),
    );
    cols.insert_with_parent(
        ColliderBuilder::ball(0.1).mass(1.).build(),
        sentinel,
        &mut bodies,
    );
    let mut joints = ImpulseJointSet::new();
    for i in 1..count {
        joints.insert(
            dynamic[i - 1].0,
            dynamic[i].0,
            joint(Vector::X * 0.5, -Vector::X * 0.5, common),
            true,
        );
    }
    select_scene(&mut bodies, common);
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseBvh::new();
    let mut narrow = NarrowPhase::new();
    let mut multi = MultibodyJointSet::new();
    let mut soft = SoftBodySet::new();
    let mut ccd = CCDSolver::new();
    let mut pipeline = PhysicsPipeline::new();
    let params = IntegrationParameters {
        dt: 1. / 240.,
        ..Default::default()
    };
    let mut initial_penetration = 0f32;
    let mut initial_clearance = f32::INFINITY;
    for (i, (_, a)) in dynamic.iter().enumerate() {
        for b in statics
            .iter()
            .copied()
            .chain(dynamic.iter().skip(i + 1).map(|(_, c)| *c))
        {
            let ca = &cols[*a];
            let cb = &cols[b];
            if let Some(hit) =
                contact(ca.position(), ca.shape(), cb.position(), cb.shape(), 0.).unwrap()
            {
                initial_penetration = initial_penetration.max(-hit.dist);
            }
            let d = rapier3d::parry::query::distance(
                ca.position(),
                ca.shape(),
                cb.position(),
                cb.shape(),
            )
            .unwrap();
            initial_clearance = initial_clearance.min(d.distance);
        }
    }
    let initial: f32 = dynamic
        .iter()
        .map(|(h, _)| bodies[*h].kinetic_energy())
        .sum();
    let mut peak = initial;
    let mut penetration = 0f32;
    let mut sampled = 0f32;
    let mut pair_penetration = 0f32;
    let mut finite = true;
    let mut digest = DefaultHasher::new();
    for _ in 0..300 {
        let before: Vec<_> = dynamic
            .iter()
            .map(|(h, _)| *bodies[*h].position())
            .collect();
        pipeline.step(
            Vector::ZERO,
            &params,
            &mut islands,
            &mut broad,
            &mut narrow,
            &mut bodies,
            &mut cols,
            &mut joints,
            &mut multi,
            &mut soft,
            &mut ccd,
            &(),
            &(),
        );
        hash_body(&mut digest, &bodies[sentinel]);
        peak = peak.max(
            dynamic
                .iter()
                .map(|(h, _)| bodies[*h].kinetic_energy())
                .sum(),
        );
        for (i, (h, c)) in dynamic.iter().enumerate() {
            let p = *bodies[*h].position();
            finite &= p.translation.is_finite()
                && p.rotation.is_finite()
                && bodies[*h].linvel().is_finite()
                && bodies[*h].angvel().is_finite();
            for s in &statics {
                let other = &cols[*s];
                if let Some(hit) =
                    contact(&p, cols[*c].shape(), other.position(), other.shape(), 0.).unwrap()
                {
                    penetration = penetration.max(-hit.dist);
                }
                for k in 1..=32 {
                    let pose = before[i].lerp(&p, k as f32 / 32.);
                    if let Some(hit) =
                        contact(&pose, cols[*c].shape(), other.position(), other.shape(), 0.)
                            .unwrap()
                    {
                        sampled = sampled.max(-hit.dist);
                    }
                }
            }
        }
        if let Some(t) = target_index {
            for i in 0..count {
                let a = dynamic[i].1;
                let b = dynamic[t].1;
                if let Some(hit) = contact(
                    cols[a].position(),
                    cols[a].shape(),
                    cols[b].position(),
                    cols[b].shape(),
                    0.,
                )
                .unwrap()
                {
                    pair_penetration = pair_penetration.max(-hit.dist);
                }
            }
        }
    }
    serde_json::json!({"case":kind,"coverage":coverage(&ccd),"ccd_compatibility":if common{"LegacyHeapModernTier"}else{"Modern"},"tier":if bullet{"bullet"}else{"automatic"},"finite":finite,"initial_penetration_m":initial_penetration,"initial_clearance_m":initial_clearance,"peak_penetration_m":penetration,"sampled_sweep_penetration_m":sampled,"dynamic_pair_penetration_m":pair_penetration,"energy_ratio":peak/initial,"sentinel_digest":digest.finish(),"pass_geometry":finite&&penetration<=0.02&&sampled<=0.02&&pair_penetration<=0.02,"pass_energy":peak<=initial*1.02})
}
fn sensor(common: bool, bullet: bool) -> serde_json::Value {
    let mut bodies = RigidBodySet::new();
    let mut cols = ColliderSet::new();
    let mut hs = vec![];
    cols.insert(
        ColliderBuilder::cuboid(0.2, 2., 0.02)
            .translation(Vector::new(-0.5, 1., 0.3))
            .build(),
    );
    let sensor = cols.insert(
        ColliderBuilder::cuboid(0.2, 2., 0.01)
            .translation(Vector::new(0.5, 1., 0.8))
            .sensor(true)
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .build(),
    );
    for x in [-0.5, 0.5] {
        let h = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(x, 1., 0.))
                .linvel(Vector::Z * 240.)
                .ccd_enabled(bullet)
                .can_sleep(false),
        );
        cols.insert_with_parent(
            ColliderBuilder::cuboid(0.18, 0.18, 0.18).mass(1.).build(),
            h,
            &mut bodies,
        );
        hs.push(h);
    }
    let mut joints = ImpulseJointSet::new();
    joints.insert(
        hs[0],
        hs[1],
        joint(Vector::X * 0.5, -Vector::X * 0.5, common),
        true,
    );
    select_scene(&mut bodies, common);
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseBvh::new();
    let mut narrow = NarrowPhase::new();
    let mut multi = MultibodyJointSet::new();
    let mut soft = SoftBodySet::new();
    let mut ccd = CCDSolver::new();
    let mut pipeline = PhysicsPipeline::new();
    let events = Events::default();
    pipeline.step(
        Vector::ZERO,
        &IntegrationParameters {
            dt: 1. / 240.,
            ..Default::default()
        },
        &mut islands,
        &mut broad,
        &mut narrow,
        &mut bodies,
        &mut cols,
        &mut joints,
        &mut multi,
        &mut soft,
        &mut ccd,
        &(),
        &events,
    );
    let count = events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|e| e.collider1() == sensor || e.collider2() == sensor)
        .count();
    serde_json::json!({"case":"sensor_cutoff","coverage":coverage(&ccd),"ccd_compatibility":if common{"LegacyHeapModernTier"}else{"Modern"},"tier":if bullet{"bullet"}else{"automatic"},"sensor_events":count,"end_z":[bodies[hs[0]].translation().z,bodies[hs[1]].translation().z],"pass":count==2})
}
fn boundary(kind: &str, common: bool, bullet: bool) -> serde_json::Value {
    let mut bodies = RigidBodySet::new();
    let mut cols = ColliderSet::new();
    cols.insert(
        ColliderBuilder::cuboid(2., 2., 0.02)
            .translation(Vector::new(0., 1., 1.5))
            .build(),
    );
    let mut hs = vec![];
    let count = if kind == "mixed_policy" { 3 } else { 2 };
    for i in 0..count {
        let r = if i == 0 { 0.5 } else { 0.02 };
        let z = if i == 0 {
            0.
        } else {
            1.39 + i as f32 * 0.1 - 0.1
        };
        let enabled = if kind == "mixed_tier" && i == 1 {
            !bullet
        } else {
            bullet
        };
        let h = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(0., 1., z))
                .linvel(Vector::Z * 30.)
                .ccd_enabled(enabled)
                .can_sleep(false),
        );
        cols.insert_with_parent(ColliderBuilder::ball(r).mass(1.).build(), h, &mut bodies);
        hs.push(h);
    }
    let mut joints = ImpulseJointSet::new();
    for i in 1..count {
        let delta = bodies[hs[i]].translation() - bodies[hs[i - 1]].translation();
        joints.insert(
            hs[i - 1],
            hs[i],
            joint(
                delta,
                Vector::ZERO,
                common && !(kind == "mixed_policy" && i == 2),
            ),
            true,
        );
    }
    let before = bodies[hs[0]].translation().z;
    select_scene(&mut bodies, common);
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseBvh::new();
    let mut narrow = NarrowPhase::new();
    let mut multi = MultibodyJointSet::new();
    let mut soft = SoftBodySet::new();
    let mut ccd = CCDSolver::new();
    let mut pipeline = PhysicsPipeline::new();
    let mut digest = DefaultHasher::new();
    pipeline.step(
        Vector::ZERO,
        &IntegrationParameters {
            dt: 1. / 240.,
            ..Default::default()
        },
        &mut islands,
        &mut broad,
        &mut narrow,
        &mut bodies,
        &mut cols,
        &mut joints,
        &mut multi,
        &mut soft,
        &mut ccd,
        &(),
        &(),
    );
    for &h in &hs {
        hash_body(&mut digest, &bodies[h]);
    }
    serde_json::json!({"case":kind,"coverage":coverage(&ccd),"ccd_compatibility":if common{"LegacyHeapModernTier"}else{"Modern"},"tier":if bullet{"bullet"}else{"automatic"},"digest":digest.finish(),"root_progress":bodies[hs[0]].translation().z-before,"root_ccd_active":bodies[hs[0]].is_ccd_active(),"child_ccd_active":bodies[hs[1]].is_ccd_active(),"end_z":hs.iter().map(|h|bodies[*h].translation().z).collect::<Vec<_>>()})
}
fn adversary(common: bool, group_bullet: bool, kinematic: bool) -> serde_json::Value {
    let mut bodies = RigidBodySet::new();
    let mut cols = ColliderSet::new();
    let wall = cols.insert(
        ColliderBuilder::cuboid(0.02, 2., 0.25)
            .translation(Vector::new(0.3, 1., 2.))
            .build(),
    );
    let mut group = vec![];
    for z in [0., 2.] {
        let h = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(Vector::new(0., 1., z))
                .linvel(Vector::X * 240.)
                .ccd_enabled(group_bullet)
                .can_sleep(false),
        );
        let c =
            cols.insert_with_parent(ColliderBuilder::ball(0.1).mass(1.).build(), h, &mut bodies);
        group.push((h, c));
    }
    let mover = bodies.insert(
        (if kinematic {
            RigidBodyBuilder::kinematic_velocity_based()
        } else {
            RigidBodyBuilder::dynamic()
                .ccd_enabled(true)
                .can_sleep(false)
        })
        .translation(Vector::new(0.18, 1., -1.))
        .linvel(Vector::Z * 240.),
    );
    let mover_col = cols.insert_with_parent(
        ColliderBuilder::ball(0.1).mass(1.).build(),
        mover,
        &mut bodies,
    );
    let before_group: Vec<_> = group.iter().map(|(h, _)| *bodies[*h].position()).collect();
    let before_mover = *bodies[mover].position();
    let mut joints = ImpulseJointSet::new();
    joints.insert(
        group[0].0,
        group[1].0,
        joint(Vector::Z, -Vector::Z, common),
        true,
    );
    select_scene(&mut bodies, common);
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseBvh::new();
    let mut narrow = NarrowPhase::new();
    let mut multi = MultibodyJointSet::new();
    let mut soft = SoftBodySet::new();
    let mut ccd = CCDSolver::new();
    let mut pipeline = PhysicsPipeline::new();
    let initial: f32 = group
        .iter()
        .map(|(h, _)| bodies[*h].kinetic_energy())
        .sum::<f32>()
        + bodies[mover].kinetic_energy();
    pipeline.step(
        Vector::ZERO,
        &IntegrationParameters {
            dt: 1. / 240.,
            ..Default::default()
        },
        &mut islands,
        &mut broad,
        &mut narrow,
        &mut bodies,
        &mut cols,
        &mut joints,
        &mut multi,
        &mut soft,
        &mut ccd,
        &(),
        &(),
    );
    let mut pen = 0f32;
    let mut swept = 0f32;
    for (i, (h, c)) in group.iter().enumerate() {
        let pose = *bodies[*h].position();
        for k in 1..=64 {
            let a = before_group[i].lerp(&pose, k as f32 / 64.);
            let b = before_mover.lerp(bodies[mover].position(), k as f32 / 64.);
            if let Some(hit) =
                contact(&a, cols[*c].shape(), &b, cols[mover_col].shape(), 0.).unwrap()
            {
                swept = swept.max(-hit.dist);
            }
        }
        for other in [wall, mover_col] {
            if let Some(hit) = contact(
                &pose,
                cols[*c].shape(),
                cols[other].position(),
                cols[other].shape(),
                0.,
            )
            .unwrap()
            {
                pen = pen.max(-hit.dist);
            }
        }
    }
    let final_e = group
        .iter()
        .map(|(h, _)| bodies[*h].kinetic_energy())
        .sum::<f32>()
        + bodies[mover].kinetic_energy();
    serde_json::json!({"case":if kinematic{"adversarial_moving_kinematic"}else{"adversarial_external_bullet"},"coverage":coverage(&ccd),"ccd_compatibility":if common{"LegacyHeapModernTier"}else{"Modern"},"tier":if group_bullet{"bullet"}else{"automatic"},"peak_penetration_m":pen,"sampled_sweep_penetration_m":swept,"energy_ratio":final_e/initial,"group_end":group.iter().map(|(h,_)|bodies[*h].translation().to_array()).collect::<Vec<_>>(),"mover_end":bodies[mover].translation().to_array(),"pass_geometry":pen<=0.02&&swept<=0.02})
}

struct RejectContacts;
impl PhysicsHooks for RejectContacts {
    fn filter_contact_pair(&self, _: &PairFilterContext) -> Option<SolverFlags> {
        None
    }
}
fn filter_guard(legacy: bool, groups: bool) -> serde_json::Value {
    let mut bodies = RigidBodySet::new();
    let mut cols = ColliderSet::new();
    let body = bodies.insert(
        RigidBodyBuilder::dynamic()
            .translation(Vector::new(0., 1., 0.))
            .linvel(Vector::Z * 240.)
            .ccd_enabled(true)
            .can_sleep(false),
    );
    let group = if groups {
        InteractionGroups::new(Group::GROUP_1, Group::GROUP_2, InteractionTestMode::And)
    } else {
        InteractionGroups::all()
    };
    cols.insert_with_parent(
        ColliderBuilder::ball(0.1)
            .mass(1.)
            .collision_groups(group)
            .active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS)
            .build(),
        body,
        &mut bodies,
    );
    let target_group = if groups {
        InteractionGroups::new(Group::GROUP_1, Group::GROUP_1, InteractionTestMode::And)
    } else {
        InteractionGroups::all()
    };
    cols.insert(
        ColliderBuilder::cuboid(1., 1., 0.02)
            .translation(Vector::new(0., 1., 0.3))
            .collision_groups(target_group)
            .build(),
    );
    let sensor = cols.insert(
        ColliderBuilder::cuboid(1., 1., 0.01)
            .translation(Vector::new(0., 1., 0.8))
            .collision_groups(target_group)
            .sensor(true)
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .build(),
    );
    select_scene(&mut bodies, legacy);
    let initial = bodies[body].kinetic_energy();
    let mut islands = IslandManager::new();
    let mut broad = BroadPhaseBvh::new();
    let mut narrow = NarrowPhase::new();
    let mut multi = MultibodyJointSet::new();
    let mut soft = SoftBodySet::new();
    let mut ccd = CCDSolver::new();
    let mut pipeline = PhysicsPipeline::new();
    let mut joints = ImpulseJointSet::new();
    let events = Events::default();
    let hooks: &dyn PhysicsHooks = if groups { &() } else { &RejectContacts };
    let params = IntegrationParameters {
        dt: 1. / 240.,
        ..Default::default()
    };
    pipeline.step(
        Vector::ZERO,
        &params,
        &mut islands,
        &mut broad,
        &mut narrow,
        &mut bodies,
        &mut cols,
        &mut joints,
        &mut multi,
        &mut soft,
        &mut ccd,
        hooks,
        &events,
    );
    let sensor_events = events
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|event| event.collider1() == sensor || event.collider2() == sensor)
        .count();
    let pose = bodies[body].position();
    let energy = bodies[body].kinetic_energy();
    serde_json::json!({"case":if groups {"collision_groups_reject_solid_and_sensor"}else{"pair_hook_rejects_solid_and_sensor"},"coverage":coverage(&ccd),"ccd_compatibility":if legacy {"LegacyHeapModernTier"}else{"Modern"},"end_z":pose.translation.z,"sensor_events":sensor_events,"energy_ratio":energy/initial,"pass":pose.is_finite()&&(pose.translation.z-240.*params.dt).abs()<=params.allowed_linear_error()&&sensor_events==0&&energy<=initial*1.02})
}
fn coverage(ccd: &CCDSolver) -> serde_json::Value {
    let [entered, committed, fallback, min_progress, nonfinite] =
        ccd.private_legacy_heap_coverage();
    serde_json::json!({"heap_entered":entered,"reference_return_including_no_impact":committed,
        "modern_fallback":fallback,"minimum_progress_fallback":min_progress,"nonfinite_fallback":nonfinite,
        "accounted":entered==committed+fallback})
}
fn main() {
    for common in [std::env::args().any(|arg| arg == "--legacy-scene")] {
        for groups in [false, true] {
            println!("FILTER_GUARD {}", filter_guard(common, groups));
        }
        for (bullet, kinematic) in [(true, false), (false, false), (false, true)] {
            println!("GUARD {}", adversary(common, bullet, kinematic));
        }
        for bullet in [false, true] {
            for (kind, spin, target, single) in [
                ("single_chassis", Vector::ZERO, false, true),
                ("jointed_translation", Vector::ZERO, false, false),
                (
                    "jointed_spin_corner",
                    Vector::new(40., 60., 0.),
                    false,
                    false,
                ),
                (
                    "jointed_dynamic_target",
                    Vector::new(40., 60., 0.),
                    true,
                    false,
                ),
            ] {
                println!(
                    "GUARD {}",
                    guard(kind, spin, target, single, common, bullet)
                );
            }
            println!("GUARD {}", sensor(common, bullet));
            for kind in ["slow_member", "mixed_tier", "mixed_policy"] {
                println!("GUARD {}", boundary(kind, common, bullet));
            }
        }
    }
}
