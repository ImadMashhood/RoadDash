//! Optional anatomical physical articulation. The previous rig remains a selectable control.
use crate::recovery::{BodyKind, OwnedBody, Recovery};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rr_core::biomechanics::CrashControl;
mod debug;
pub mod lab;
mod muscles;
pub mod reactions;
mod support;
#[cfg(test)]
mod tests;
pub mod velocity;
pub mod view;

/// Read the backend body owning a contact collider. Immutable world chunks
/// intentionally have no body, and child colliders inherit their parent's type.
/// An ECS query for `RigidBody` on the collider misses both representations.
fn fixed_support(context: &RapierContext<'_>, entity: Entity) -> bool {
    let Some(handle) = context.colliders.entity2collider().get(&entity) else {
        return false;
    };
    let Some(collider) = context.colliders.colliders.get(*handle) else {
        return false;
    };
    !collider.is_sensor()
        && collider.parent().is_none_or(|parent| {
            context
                .rigidbody_set
                .bodies
                .get(parent)
                .is_some_and(|body| body.is_fixed())
        })
}

#[derive(Resource, Clone)]
pub struct Settings {
    pub enabled: bool,
    pub debug: bool,
    pub config: rr_content::biomechanics::Config,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            debug: false,
            config: rr_content::biomechanics::Config::from_json(include_str!(
                "../../content/biomechanics.json"
            ))
            .expect("validated muscle configuration"),
        }
    }
}
impl Settings {
    fn launch_mode(args: &[String], environment: Option<&str>) -> Result<bool, String> {
        let baseline = args.iter().any(|a| a == "--ragdoll-baseline");
        let biomechanical = args.iter().any(|a| a == "--ragdoll-biomechanical");
        if baseline && biomechanical {
            return Err("choose either --ragdoll-baseline or --ragdoll-biomechanical".into());
        }
        // This comparison branch defaults to the new rig. Explicit CLI choices
        // override environment configuration; baseline fixtures remain unchanged.
        Ok(!baseline && (biomechanical || environment != Some("baseline")))
    }
    pub fn selected() -> Result<Self, String> {
        let args: Vec<_> = std::env::args().collect();
        let mut s = Self {
            enabled: Self::launch_mode(&args, std::env::var("ROADDASH_RAGDOLL").ok().as_deref())?,
            debug: args.iter().any(|a| a == "--ragdoll-debug"),
            ..default()
        };
        if let Some(i) = args.iter().position(|a| a == "--ragdoll-config") {
            let p = args
                .get(i + 1)
                .ok_or("--ragdoll-config requires JSON path")?;
            s.config = rr_content::biomechanics::Config::from_json(
                &std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
            )?;
        }
        Ok(s)
    }
}
#[derive(Component, Clone, Copy)]
pub(crate) struct Candidate(pub usize);
#[derive(Component, Clone, Copy)]
pub struct Segment {
    pub part: usize,
}
#[derive(Component)]
pub struct PhysicalRig(pub [Entity; 16]);
#[derive(Component)]
#[require(velocity::Pilot)]
pub struct Brain {
    pub control: CrashControl,
    pub targets: [Quat; 16],
    pub supported: bool,
    pub roll_assisted: bool,
    pub frontal_release: bool,
}
#[derive(Component)]
pub struct Muscle {
    pub activation: f32,
    pub target: Quat,
}
#[derive(Component, Clone, Copy)]
pub struct ImpactSeverity(pub f32);
#[derive(Component, Clone, Copy)]
pub(crate) struct EjectionAngular(pub Vec3, pub bool);
#[derive(Clone, Copy)]
pub struct Spec {
    pub position: Vec3,
    pub size: Vec3,
    pub parent: Option<usize>,
    pub anchor: Vec3,
}
pub fn specs() -> [Spec; 16] {
    let mut s = [Spec {
        position: Vec3::ZERO,
        size: Vec3::ONE,
        parent: None,
        anchor: Vec3::ZERO,
    }; 16];
    for (i, (p, size, parent)) in crate::human::SPECS.iter().enumerate() {
        s[i] = Spec {
            position: *p,
            size: *size,
            parent: parent.map(|v| v.0),
            anchor: parent.map_or(Vec3::ZERO, |v| v.1),
        };
    }
    s[2].parent = Some(11);
    s[2].anchor = Vec3::new(0.0, 1.22, 0.0);
    s[11] = Spec {
        position: Vec3::new(0.0, 1.30, 0.0),
        size: Vec3::new(0.36, 0.18, 0.25),
        parent: Some(0),
        anchor: Vec3::new(0.0, 1.40, 0.0),
    };
    for (i, parent, side) in [(12, 4, -1.0), (13, 6, 1.0)] {
        s[i] = Spec {
            position: Vec3::new(side * 0.49, 0.88, 0.0),
            size: Vec3::new(0.16, 0.16, 0.12),
            parent: Some(parent),
            anchor: Vec3::new(side * 0.49, 0.97, 0.0),
        };
        s[parent].size.y = 0.30;
    }
    for (i, parent, side) in [(14, 8, -1.0), (15, 10, 1.0)] {
        s[i] = Spec {
            position: Vec3::new(side * 0.17, 0.065, 0.08),
            size: Vec3::new(0.20, 0.12, 0.32),
            parent: Some(parent),
            anchor: Vec3::new(side * 0.17, 0.11, 0.0),
        };
        s[parent].size.y = 0.34;
    }
    s
}
pub fn shape(s: Spec) -> Collider {
    // Core segments/feet keep their full-width boxes; head/limbs use capsules.
    if s.parent.is_none() || s.size.y < s.size.z {
        Collider::cuboid(s.size.x * 0.5, s.size.y * 0.5, s.size.z * 0.5)
    } else {
        let r = s.size.x.min(s.size.z) * 0.45;
        Collider::capsule_y((s.size.y * 0.5 - r).max(0.005), r)
    }
}
const AXES: [JointAxis; 3] = [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ];
/// The authored anatomical LegacySineHalf chart is 2*asin(relative quaternion imaginary part),
/// not Euler angles. Match that solver chart with the quaternion hemisphere w>=0.
pub fn coordinates(q: Quat) -> Vec3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.xyz()
        .clamp(Vec3::splat(-1.0), Vec3::ONE)
        .map(|v| 2.0 * v.asin())
}
fn rotation(v: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::XYZ, v[0], v[1], v[2])
}
pub fn joint(config: &rr_content::biomechanics::Config, part: usize) -> GenericJoint {
    let s = specs();
    let c = &config.joints[part];
    let parent = s[part].parent.expect("non-root articulation");
    let mut j = GenericJointBuilder::new(if c.hinge {
        JointAxesMask::LOCKED_REVOLUTE_AXES
    } else {
        JointAxesMask::LIN_AXES
    })
    .local_anchor1(s[part].anchor - s[parent].position)
    .local_anchor2(s[part].anchor - s[part].position)
    .build();
    j.raw.angular_coordinate_chart =
        bevy_rapier3d::rapier::dynamics::AngularCoordinateChart::LegacySineHalf;
    for (i, axis) in AXES.into_iter().enumerate() {
        if c.hinge && i > 0 {
            continue;
        }
        j.set_limits(axis, c.limits[i]);
    }
    j.set_contacts_enabled(false);
    set_drive(&mut j, c, 0.0, rotation(c.brace));
    j
}
fn set_drive(
    j: &mut GenericJoint,
    c: &rr_content::biomechanics::Joint,
    activation: f32,
    target: Quat,
) {
    let a = activation.clamp(0.0, 1.0);
    let rest = coordinates(rotation(c.rest));
    let active = coordinates(target);
    let k = c.passive_k + a * c.active_k;
    let d = c.passive_d + a * c.active_d;
    let target = (rest * c.passive_k + active * (a * c.active_k)) / k;
    for (i, axis) in AXES.into_iter().enumerate() {
        if c.hinge && i > 0 {
            continue;
        }
        j.set_motor_model(axis, MotorModel::ForceBased);
        j.set_motor_position(axis, target[i].clamp(c.limits[i][0], c.limits[i][1]), k, d);
        j.set_motor_max_force(axis, c.passive_torque + a * c.active_torque);
    }
}
/// Remove authoring bind axes before using skin orientations as physical targets.
/// Physical segments start in the common identity frame; skin bones do not.
fn bind_frames() -> &'static [Transform; 11] {
    static BIND: std::sync::OnceLock<[Transform; 11]> = std::sync::OnceLock::new();
    BIND.get_or_init(|| {
        rr_content::riding_model::Bindings::from_json(include_str!(
            "../../assets/models/rider-bindings.json"
        ))
        .expect("validated bind frames")
        .standing
        .map(|m| Transform::from_matrix(Mat4::from_cols_array_2d(&m)))
    })
}
fn animation_targets(frames: [Transform; 11]) -> [Quat; 11] {
    let bind = bind_frames();
    let physical: [Quat; 11] =
        std::array::from_fn(|i| (frames[i].rotation * bind[i].rotation.inverse()).normalize());
    std::array::from_fn(|i| {
        crate::human::SPECS[i].2.map_or(physical[i], |(p, _)| {
            (physical[p].inverse() * physical[i]).normalize()
        })
    })
}
fn limited_rotation(q: Quat, c: &rr_content::biomechanics::Joint) -> Quat {
    let v = coordinates(q);
    let v = Vec3::new(
        v.x.clamp(c.limits[0][0], c.limits[0][1]),
        v.y.clamp(c.limits[1][0], c.limits[1][1]),
        v.z.clamp(c.limits[2][0], c.limits[2][1]),
    )
    .map(|v| (v * 0.5).sin());
    Quat::from_xyzw(v.x, v.y, v.z, (1.0 - v.length_squared()).max(0.0).sqrt()).normalize()
}
/// Construct the initial articulated pose with coincident anchors, never by
/// teleporting a body which has already entered the physics simulation.
fn release_pose(
    config: &rr_content::biomechanics::Config,
    targets: &[Quat],
    captured: Option<[Transform; 11]>,
    origin: Vec3,
    yaw: Quat,
) -> [Transform; 16] {
    let s = specs();
    let mut pose =
        s.map(|s| Transform::from_translation(origin + yaw * s.position).with_rotation(yaw));
    if let Some(frames) = captured {
        let root_offset = bind_frames()[0]
            .to_matrix()
            .inverse()
            .transform_point3(s[0].position);
        pose[0] =
            Transform::from_translation(origin + yaw * frames[0].transform_point(root_offset))
                .with_rotation((yaw * targets[0]).normalize());
        for i in [1, 11, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15] {
            let p = s[i].parent.unwrap();
            let rotation =
                (pose[p].rotation * limited_rotation(targets[i], &config.joints[i])).normalize();
            pose[i] = Transform::from_translation(
                pose[p].transform_point(s[i].anchor - s[p].position)
                    - rotation * (s[i].anchor - s[i].position),
            )
            .with_rotation(rotation);
        }
    }
    pose
}
/// Upgrade immediately after existing spawn/ejection; never change the baseline path.
#[derive(Clone, Copy)]
enum PartRegistry {
    Recovery,
    MountedCowboy,
    Npc,
    Untracked,
}
fn part_registry(world: &World, owner: Entity, baseline: &[Entity]) -> Option<PartRegistry> {
    let recovery = world.get::<Recovery>(owner);
    let mounted = world.get::<crate::world_gen::hills::mounted::Mounted>(owner);
    let npc = world.get::<crate::npc::Npc>(owner);
    let matches = [
        recovery.is_some_and(|r| r.parts.as_slice() == baseline),
        mounted.is_some_and(|m| m.cowboy_baseline_matches(baseline)),
        npc.is_some_and(|n| n.parts.as_slice() == baseline),
    ];
    match matches {
        [true, false, false] => Some(PartRegistry::Recovery),
        [false, true, false] => Some(PartRegistry::MountedCowboy),
        [false, false, true] => Some(PartRegistry::Npc),
        [false, false, false] if recovery.is_none() && mounted.is_none() && npc.is_none() => {
            Some(PartRegistry::Untracked)
        }
        _ => None,
    }
}

pub(crate) fn initialize(world: &mut World) {
    if !world.resource::<Settings>().enabled {
        return;
    }
    let mut groups = std::collections::BTreeMap::<Entity, Vec<(usize, Entity)>>::new();
    let mut query = world.query_filtered::<(Entity, &Candidate, &OwnedBody), Without<Segment>>();
    for (e, c, o) in query.iter(world) {
        groups.entry(o.owner).or_default().push((c.0, e));
    }
    if groups.is_empty() {
        return;
    }
    let settings = world.resource::<Settings>().clone();
    for (owner, mut entries) in groups {
        entries.sort_by_key(|v| v.0);
        if entries.len() != 11 {
            continue;
        }
        let mut entities: Vec<_> = entries.iter().map(|e| e.1).collect();
        if entries.iter().enumerate().any(|(i, (part, entity))| {
            *part != i
                || world
                    .get::<OwnedBody>(*entity)
                    .is_none_or(|body| body.owner != owner || body.kind != BodyKind::Ragdoll)
        }) {
            error!("invalid humanoid baseline ownership/indices for {owner:?}");
            continue;
        }
        let Some(registry) = part_registry(world, owner, &entities) else {
            error!("humanoid baseline has no unique matching lifecycle registry for {owner:?}");
            continue;
        };
        let root = entities[0];
        let inherited_envelope = world.get::<crate::recovery::CrashEnvelope>(root).copied();
        let transform = *world.get::<Transform>(root).unwrap();
        let q = transform.rotation;
        let s = specs();
        let origin = transform.translation - q * s[0].position;
        let velocity = world
            .get::<Velocity>(root)
            .copied()
            .unwrap_or_default()
            .linear;
        let omega = world
            .get::<EjectionAngular>(owner)
            .map(|w| w.0)
            .filter(|w| w.is_finite())
            .unwrap_or_else(|| {
                world.get::<Velocity>(owner).map_or(Vec3::ZERO, |v| {
                    if v.angular.is_finite() {
                        v.angular
                    } else {
                        Vec3::ZERO
                    }
                })
            });
        let mut targets = settings
            .config
            .joints
            .iter()
            .map(|j| rotation(j.brace))
            .collect::<Vec<_>>();
        let mut captured = None;
        if let (Some(a), Some(lib)) = (
            world.get::<crate::animation::Animator>(owner),
            world.get_resource::<crate::animation::Library>(),
        ) && a.ready
            && world.get::<EjectionAngular>(owner).is_none_or(|s| s.1)
        {
            let frames = lib.frames(a.current);
            captured = Some(frames);
            let rotations = animation_targets(frames);
            targets[..11].copy_from_slice(&rotations);
            let spine = targets[2];
            targets[2] = Quat::IDENTITY.slerp(spine, 0.5);
            targets[11] = targets[2];
        }
        let poses = release_pose(&settings.config, &targets, captured, origin, q);
        let com = poses
            .iter()
            .zip(settings.config.masses)
            .map(|(t, m)| t.translation * m)
            .sum::<Vec3>()
            / 70.0;
        for _ in 11..16 {
            entities.push(world.spawn_empty().id());
        }
        for (i, &e) in entities.iter().enumerate() {
            let t = poses[i];
            let v = Velocity {
                linear: velocity + omega.cross(t.translation - com),
                angular: omega,
            };
            world.entity_mut(e).insert((
                Segment { part: i },
                OwnedBody {
                    owner,
                    kind: BodyKind::Ragdoll,
                },
                t,
                RigidBody::Dynamic,
                shape(s[i]),
                ColliderMassProperties::Mass(settings.config.masses[i]),
                v,
                Damping {
                    linear_damping: settings.config.linear_damping,
                    angular_damping: settings.config.angular_damping,
                },
                Sleeping::default(),
                Ccd::enabled(),
                Friction::coefficient(0.8),
                Restitution::coefficient(0.02),
                ReadMassProperties::default(),
                crate::game::Debris(f32::INFINITY),
                ActiveEvents::COLLISION_EVENTS | ActiveEvents::CONTACT_FORCE_EVENTS,
            ));
            world.entity_mut(e).insert((
                SoftCcd {
                    prediction: 0.35,
                    compatibility: CcdCompatibility::CertifiedBufferSeparation,
                },
                ContactForceEventThreshold(100.0),
            ));
            world.entity_mut(e).remove::<Ccd>();
            if i > 0 {
                world.entity_mut(e).insert((
                    ImpulseJoint::new(
                        entities[s[i].parent.unwrap()],
                        TypedJoint::GenericJoint(joint(&settings.config, i)),
                    ),
                    Muscle {
                        activation: -1.0,
                        target: targets[i],
                    },
                ));
            }
            if let Some(envelope) = inherited_envelope {
                world.entity_mut(e).insert(
                    crate::recovery::CrashEnvelope::new(
                        v.linear,
                        t.translation,
                        t.rotation,
                        q * Vec3::Z,
                    )
                    .with_angular_velocity(omega)
                    .with_original_direction(envelope.allows_reverse()),
                );
            }
        }
        world
            .entity_mut(owner)
            .insert(PhysicalRig(entities.clone().try_into().unwrap()));
        let severity = world
            .entity_mut(owner)
            .take::<ImpactSeverity>()
            .map_or((velocity.length() / 65.0).clamp(0.1, 1.0), |s| s.0);
        let frontal_release = world
            .entity_mut(owner)
            .take::<reactions::FrontalRelease>()
            .is_some();
        world.entity_mut(root).insert((
            Brain {
                control: CrashControl::impact(severity, &settings.config.activation),
                targets: targets.try_into().unwrap(),
                supported: false,
                roll_assisted: false,
                frontal_release,
            },
            AdditionalSolverIterations(settings.config.extra_solver_iterations),
        ));
        if let Some(wreck) = world.get::<Recovery>(owner).and_then(|r| r.wreck) {
            if let Some(mut v) = world.get_mut::<Velocity>(wreck) {
                v.angular = omega;
            }
            if let Some(mut envelope) = world.get_mut::<crate::recovery::CrashEnvelope>(wreck) {
                *envelope = envelope.with_angular_velocity(omega);
            }
        }
        // These are the same exact baseline identities registered before the
        // upgrade. A mounted horse shares logical ownership with its cowboy,
        // but its ten quadruped parts must never receive humanoid anatomy.
        debug_assert!(entities.iter().all(|e| {
            world
                .get::<OwnedBody>(*e)
                .is_some_and(|body| body.owner == owner && body.kind == BodyKind::Ragdoll)
        }));
        match registry {
            PartRegistry::Recovery => world
                .get_mut::<Recovery>(owner)
                .expect("validated recovery registry")
                .parts
                .extend_from_slice(&entities[11..]),
            PartRegistry::Npc => world
                .get_mut::<crate::npc::Npc>(owner)
                .expect("validated NPC registry")
                .parts
                .extend_from_slice(&entities[11..]),
            PartRegistry::MountedCowboy => {
                let registered = world
                    .get_mut::<crate::world_gen::hills::mounted::Mounted>(owner)
                    .expect("validated mounted registry")
                    .register_cowboy_anatomy(&entities[..11], &entities[11..]);
                assert!(
                    registered,
                    "validated mounted cowboy baseline changed during exclusive initialization"
                );
            }
            PartRegistry::Untracked => {}
        }
    }
}
pub struct BiomechanicsPlugin;
impl Plugin for BiomechanicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .init_resource::<reactions::Tuning>()
            .init_resource::<velocity::Tuning>()
            .add_systems(
                FixedUpdate,
                (initialize, muscles::update, velocity::update)
                    .chain()
                    .after(crate::runtime::SimSet::Gameplay)
                    .before(PhysicsSet::SyncBackend),
            );
        // Lab uses MinimalPlugins and does not install rendering resources.
    }
}
pub fn install_debug(app: &mut App) {
    app.add_systems(Update, (debug::draw, velocity::hud));
}

#[cfg(test)]
mod registration_tests {
    use super::*;
    fn baseline(world: &mut World, owner: Entity) -> Vec<Entity> {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let parts = crate::recovery::humanoid_physical(
            &mut Commands::new(&mut queue, world),
            owner,
            4,
            Vec3::Y * 3.,
            Quat::IDENTITY,
            Vec3::ZERO,
        );
        queue.apply(world);
        parts
    }
    fn assert_rig(world: &World, owner: Entity, baseline: &[Entity], registered: &[Entity]) {
        let rig = &world.get::<PhysicalRig>(owner).unwrap().0;
        assert_eq!(&rig[..11], baseline);
        assert_eq!(registered, rig);
        for (i, &entity) in rig.iter().enumerate() {
            let body = world.get::<OwnedBody>(entity).unwrap();
            assert_eq!(body.owner, owner);
            assert!(body.kind == BodyKind::Ragdoll);
            assert_eq!(world.get::<Segment>(entity).unwrap().part, i);
            if let Some(parent) = specs()[i].parent {
                assert_eq!(
                    world.get::<ImpulseJoint>(entity).unwrap().parent,
                    rig[parent]
                );
            }
        }
    }
    #[test]
    fn rider_and_pedestrian_keep_their_exact_registered_baseline_and_sixteen_parts() {
        let mut world = World::new();
        world.insert_resource(Settings {
            enabled: true,
            ..default()
        });
        let rider = world.spawn(crate::game::Rider::new(0)).id();
        let rider_parts = baseline(&mut world, rider);
        world.get_mut::<Recovery>(rider).unwrap().parts = rider_parts.clone();
        let pedestrian = world
            .spawn(crate::npc::Npc::new(
                crate::npc::NpcKind::Pedestrian,
                Transform::IDENTITY,
            ))
            .id();
        let npc_parts = baseline(&mut world, pedestrian);
        world.get_mut::<crate::npc::Npc>(pedestrian).unwrap().parts = npc_parts.clone();
        initialize(&mut world);
        assert_rig(
            &world,
            rider,
            &rider_parts,
            &world.get::<Recovery>(rider).unwrap().parts,
        );
        assert_rig(
            &world,
            pedestrian,
            &npc_parts,
            &world.get::<crate::npc::Npc>(pedestrian).unwrap().parts,
        );
        let before = world.query::<&OwnedBody>().iter(&world).count();
        initialize(&mut world);
        assert_eq!(world.query::<&OwnedBody>().iter(&world).count(), before);
    }
    #[test]
    fn untracked_comparison_owners_keep_legacy_upgrade_behavior() {
        let mut world = World::new();
        world.insert_resource(Settings {
            enabled: true,
            ..default()
        });
        let plain = world.spawn_empty().id();
        let parts = baseline(&mut world, plain);
        initialize(&mut world);
        assert_eq!(&world.get::<PhysicalRig>(plain).unwrap().0[..11], &parts);
        assert!(world.get::<Recovery>(plain).is_none());
        assert_eq!(world.query::<&OwnedBody>().iter(&world).count(), 16);
    }
    #[test]
    fn invalid_candidate_indices_or_unregistered_active_recovery_do_not_allocate_anatomy() {
        for bad_indices in [false, true] {
            let mut world = World::new();
            world.insert_resource(Settings {
                enabled: true,
                ..default()
            });
            let owner = world.spawn(crate::game::Rider::new(0)).id();
            let parts = baseline(&mut world, owner);
            {
                let mut recovery = world.get_mut::<Recovery>(owner).unwrap();
                recovery.stage = crate::recovery::RecoveryStage::Falling;
                if bad_indices {
                    recovery.parts = parts.clone();
                }
            }
            if bad_indices {
                world.get_mut::<Candidate>(parts[3]).unwrap().0 = 2;
            }
            initialize(&mut world);
            assert!(world.get::<PhysicalRig>(owner).is_none());
            assert_eq!(world.query::<&OwnedBody>().iter(&world).count(), 11);
            assert!(parts.iter().all(|&e| world.get::<Segment>(e).is_none()));
        }
    }
}
