//! Bounded actor-specific physical knockdowns; no bike/wreck is spawned for NPCs.
use crate::{
    combat::NpcHit,
    game::{Debris, Phase, Race, Rider, Traffic},
    recovery::{self, BodyKind, OwnedBody},
    world::{self, Art},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
mod respawn_diagnostic;
pub(crate) use respawn_diagnostic::RespawnProbe;
const MAX_ACTIVE_RAGDOLLS: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcKind {
    Cow,
    Pedestrian,
}
#[derive(Component)]
pub struct Npc {
    pub kind: NpcKind,
    // Immutable factory identity; the respawn pose below follows actual impacts.
    authored_origin: Vec3,
    pub hits: rr_core::HitChain,
    pub parts: Vec<Entity>,
    pub spawn: Transform,
    pub elapsed: f32,
    pub fresh: bool,
    /// Physical parts have retired; standing still awaits the unchanged clear-spot gate.
    pub retired_awaiting_clear: bool,
}
impl Npc {
    pub fn new(kind: NpcKind, spawn: Transform) -> Self {
        Self {
            kind,
            authored_origin: spawn.translation,
            hits: default(),
            parts: vec![],
            spawn,
            elapsed: 0.0,
            fresh: false,
            retired_awaiting_clear: false,
        }
    }
    pub fn authored_origin(&self) -> Vec3 {
        self.authored_origin
    }
    pub fn active(&self) -> bool {
        self.parts.is_empty() && !self.retired_awaiting_clear
    }
}
pub(crate) type CowSpec = (Vec3, Vec3, Option<(usize, Vec3)>, f32);
pub(crate) fn cow_specs() -> Vec<CowSpec> {
    let mut specs = vec![
        (Vec3::Y, Vec3::new(2.1, 1.0, 0.9), None, 220.0),
        (
            Vec3::new(1.25, 1.25, 0.0),
            Vec3::new(0.65, 0.7, 0.65),
            Some((0, Vec3::new(0.95, 1.2, 0.0))),
            35.0,
        ),
    ];
    for x in [-0.7, 0.7] {
        for z in [-0.32, 0.32] {
            let parent = specs.len();
            specs.push((
                Vec3::new(x, 0.55, z),
                Vec3::new(0.22, 0.65, 0.22),
                Some((0, Vec3::new(x, 0.85, z))),
                18.0,
            ));
            specs.push((
                Vec3::new(x, 0.15, z),
                Vec3::new(0.20, 0.4, 0.20),
                Some((parent, Vec3::new(x, 0.3, z))),
                9.0,
            ));
        }
    }
    specs
}
pub(crate) fn cow_ragdoll_physical(
    commands: &mut Commands,
    owner: Entity,
    t: &Transform,
    velocity: Vec3,
    appearance: Option<&str>,
) -> Vec<Entity> {
    let specs = cow_specs();
    let mut bodies = vec![];
    for (i, (p, size, parent, mass)) in specs.iter().enumerate() {
        let e = commands
            .spawn((
                Transform::from_translation(t.translation + t.rotation * *p)
                    .with_rotation(t.rotation),
                Visibility::default(),
                RigidBody::Dynamic,
                Collider::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5),
                ColliderMassProperties::Mass(*mass),
                Velocity::linear(velocity),
                Damping {
                    linear_damping: 0.35,
                    angular_damping: 1.8,
                },
                Ccd::enabled(),
                Friction::coefficient(0.75),
                Restitution::coefficient(0.1),
                OwnedBody {
                    owner,
                    kind: BodyKind::Ragdoll,
                },
                Debris(f32::INFINITY),
            ))
            .id();
        if let Some((parent, anchor)) = parent {
            let hinge = i >= 3 && i % 2 == 1;
            let mut j = GenericJointBuilder::new(if hinge {
                JointAxesMask::LIN_AXES | JointAxesMask::ANG_X | JointAxesMask::ANG_Y
            } else {
                JointAxesMask::LIN_AXES
            })
            .local_anchor1(*anchor - specs[*parent].0)
            .local_anchor2(*anchor - *p)
            .build();
            for axis in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ] {
                if hinge && axis != JointAxis::AngZ {
                    continue;
                }
                j.set_limits(
                    axis,
                    if hinge {
                        if p.x > 0.0 { [-1.6, 0.1] } else { [-0.1, 1.6] }
                    } else {
                        [-0.6, 0.6]
                    },
                );
                j.set_motor_position(axis, 0.0, 5.0, 3.0);
                j.set_motor_max_force(axis, 20.0);
            }
            j.set_contacts_enabled(false);
            commands.entity(e).insert(ImpulseJoint::new(
                bodies[*parent],
                TypedJoint::GenericJoint(j),
            ));
        }
        bodies.push(e);
    }
    commands.entity(bodies[0]).insert(PendingCow {
        bodies: bodies.clone(),
        appearance: appearance.map(str::to_owned),
    });

    bodies
}
#[derive(Component)]
pub(crate) struct PendingCow {
    bodies: Vec<Entity>,
    appearance: Option<String>,
}
fn attach_cow(commands: &mut Commands, art: &Art, bodies: &[Entity], appearance: Option<&str>) {
    let sizes = [
        Vec3::new(2.1, 1., 0.9),
        Vec3::new(0.65, 0.7, 0.65),
        Vec3::new(0.22, 0.65, 0.22),
        Vec3::new(0.20, 0.4, 0.20),
        Vec3::new(0.22, 0.65, 0.22),
        Vec3::new(0.20, 0.4, 0.20),
        Vec3::new(0.22, 0.65, 0.22),
        Vec3::new(0.20, 0.4, 0.20),
        Vec3::new(0.22, 0.65, 0.22),
        Vec3::new(0.20, 0.4, 0.20),
    ];
    let mut drivers = vec![];
    for (i, &e) in bodies.iter().enumerate() {
        if appearance.is_none() || art.props.is_none() {
            let mesh = world::part(
                commands,
                art.cube.clone(),
                if i == 0 {
                    art.white.clone()
                } else {
                    art.dark.clone()
                },
                Vec3::ZERO,
                sizes[i],
                Quat::IDENTITY,
            );
            crate::runtime::attach_visuals(commands, e, &[mesh]);
        }
        if appearance.is_some() && art.props.is_some() {
            let driver = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .id();
            crate::runtime::attach_visuals(commands, e, &[driver]);
            drivers.push(driver);
        }
    }
    if let (Some(props), Some(name)) = (&art.props, appearance) {
        crate::props::cow_skin_or_lease(commands, props, name, bodies, drivers);
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn attach_pending(
    mut commands: Commands,
    art: Res<Art>,
    pending: Query<(Entity, &PendingCow)>,
    alive: Query<()>,
    mounts: Query<(&crate::world_gen::hills::mounted::Mounted, &Npc)>,
    skins: Query<(
        Entity,
        &crate::world_gen::hills::mounted::fall_presentation::HorseFallSkin,
    )>,
    owned: Query<&OwnedBody>,
    limbs: crate::world_gen::hills::mounted::fall_presentation::LimbLocals,
    library: Option<Res<crate::world_gen::hills::mounted::fall_presentation::Library>>,
    mut binds: Option<ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>>,
) {
    // Presentation-only stale-generation cleanup; never touches physical actors.
    for (entity, skin) in &skins {
        if !mounts
            .get(skin.owner)
            .is_ok_and(|(_, npc)| npc.parts == skin.bodies)
            || skin.bodies.iter().any(|e| {
                !alive.contains(*e)
                    || !owned
                        .get(*e)
                        .is_ok_and(|b| b.owner == skin.owner && b.kind == BodyKind::Ragdoll)
            })
        {
            commands.entity(entity).despawn();
        }
    }
    for (root, cow) in &pending {
        if cow.bodies.iter().all(|e| alive.contains(*e)) {
            let owner = cow
                .bodies
                .first()
                .and_then(|e| owned.get(*e).ok())
                .map(|b| b.owner);
            let mounted = owner.and_then(|e| mounts.get(e).ok().map(|m| (e, m)));
            let mut attached = false;
            if cow.appearance.is_none()
                && let Some((owner, (mount, npc))) = mounted
                && npc.parts == cow.bodies
                && cow.bodies.iter().all(|e| {
                    owned
                        .get(*e)
                        .is_ok_and(|b| b.owner == owner && b.kind == BodyKind::Ragdoll)
                })
                && let (Some(library), Some(binds)) = (library.as_deref(), binds.as_deref_mut())
                && let Some(actual_limbs) =
                    crate::world_gen::hills::mounted::fall_presentation::current_bindings(
                        owner,
                        mount.index,
                        &limbs,
                    )
            {
                attached = crate::world_gen::hills::mounted::fall_presentation::attach(
                    &mut commands,
                    library,
                    binds,
                    owner,
                    &cow.bodies,
                    npc.spawn,
                    mount.index,
                    &actual_limbs,
                );
            }
            if !attached {
                attach_cow(&mut commands, &art, &cow.bodies, cow.appearance.as_deref());
            }
        }
        commands.entity(root).remove::<PendingCow>();
    }
}
/// Keep the production collision source's original priority and total-speed
/// semantics shared with crossing motion: measured BikeState first, Rider next.
pub(crate) fn rider_impact_velocity(
    rider: Option<&Rider>,
    bike: Option<&crate::vehicle::BikeState>,
) -> Option<Vec3> {
    bike.map(|b| b.impact_velocity)
        .or_else(|| rider.map(|r| r.motion_velocity))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn knockdowns(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    race: Res<Race>,
    mut hits: MessageReader<NpcHit>,
    mut events: MessageReader<CollisionEvent>,
    mut sweeps: MessageReader<recovery::SweptContact>,
    mut npcs: Query<(Entity, &mut Npc, &mut Transform, &mut Visibility)>,
    sources: Query<
        (
            Option<&Rider>,
            Option<&Traffic>,
            Option<&Velocity>,
            Option<&crate::environment::Patrol>,
            Option<&crate::vehicle::BikeState>,
            &Transform,
        ),
        Without<Npc>,
    >,
    bodies: Query<&Transform, (With<OwnedBody>, Without<Npc>)>,
    mut patrols: Query<&mut crate::environment::Patrol, With<Npc>>,
    context: ReadRapierContext,
    owned: Query<&OwnedBody>,
    ground: Query<(), With<crate::world::Ground>>,
    mut audio: MessageWriter<crate::sound::AudioCue>,
    appearances: Query<&crate::props::ActorAppearance>,
    mut respawn_diagnostics: respawn_diagnostic::Diagnostics,
) {
    if race.phase == Phase::Paused {
        hits.clear();
        events.clear();
        sweeps.clear();
        return;
    }
    let dt = time.delta_secs();
    let mut requests: Vec<_> = hits.read().map(|h| (h.0, h.1, h.2, false)).collect();
    for (a, b) in events
        .read()
        .filter_map(|e| match e {
            CollisionEvent::Started(a, b, _) => Some((*a, *b)),
            _ => None,
        })
        .chain(sweeps.read().map(|c| (c.0, c.1)))
    {
        for (target, source) in [(a, b), (b, a)] {
            // Rapier reports the collider entity, including a horse's child
            // limbs. Knockdown state belongs to the collider's rigid-body root.
            let target = if npcs.contains(target) {
                target
            } else if let Some(root) = context.single().ok().and_then(|context| {
                context
                    .colliders
                    .collider_parent(context.rigidbody_set, target)
            }) && npcs.contains(root)
            {
                root
            } else {
                continue;
            };
            let source = context
                .single()
                .ok()
                .and_then(|context| {
                    context
                        .colliders
                        .collider_parent(context.rigidbody_set, source)
                })
                .unwrap_or(source);
            if let Ok((rider, car, v, patrol, bike, t)) = sources.get(source) {
                let velocity = if let Some(v) = rider_impact_velocity(rider, bike) {
                    v
                } else if let Some(car) = car {
                    t.rotation * Vec3::Z * car.speed.abs()
                } else if let Some(path) = patrol {
                    let phase =
                        (race.elapsed * path.speed / path.extent + path.phase).rem_euclid(4.);
                    path.axis * path.speed * if path.one_way || phase < 2. { 1. } else { -1. }
                } else {
                    v.map_or(Vec3::ZERO, |velocity| velocity.linear)
                };
                if velocity.length() >= rr_core::crash::NPC_KNOCKDOWN_SPEED {
                    let target_mass = npcs.get(target).map_or(56.5, |(_, npc, _, _)| {
                        if npc.kind == NpcKind::Cow {
                            363.0
                        } else {
                            56.5
                        }
                    });
                    let source_mass = rider.map_or(1000.0, |r| r.bike_mass + 70.0);
                    requests.push((
                        target,
                        velocity * rr_core::crash::shared_speed_fraction(source_mass, target_mass),
                        false,
                        rider.is_none(),
                    ));
                }
            }
        }
    }
    let mut active = npcs.iter().filter(|(_, n, _, _)| !n.active()).count();
    for (entity, velocity, direct, traffic_impact) in requests {
        let Ok((_, mut npc, t, mut visible)) = npcs.get_mut(entity) else {
            continue;
        };
        if !npc.active() || race.phase != Phase::Racing {
            continue;
        }
        let knockout = !direct || npc.hits.direct_hit(race.elapsed);
        if knockout && active < MAX_ACTIVE_RAGDOLLS {
            npc.spawn = *t;
            npc.elapsed = 0.0;
            npc.fresh = true;
            npc.retired_awaiting_clear = false;
            let velocity = if direct {
                velocity * if npc.kind == NpcKind::Cow { 0.55 } else { 0.7 }
            } else {
                velocity
            };
            let appearance = appearances.get(entity).ok().map(|a| a.0.as_str());
            npc.parts = match npc.kind {
                NpcKind::Cow => {
                    cow_ragdoll_physical(&mut commands, entity, &t, velocity, appearance)
                }
                NpcKind::Pedestrian => recovery::humanoid_with_prop_physical(
                    &mut commands,
                    entity,
                    4,
                    t.translation,
                    t.rotation,
                    velocity,
                    appearance,
                ),
            };
            let cue = if direct || npc.kind == NpcKind::Cow {
                Some(crate::sound::Cue::Land)
            } else if traffic_impact {
                Some(crate::sound::Cue::Runover)
            } else {
                None
            };
            if let Some(cue) = cue {
                audio.write(crate::sound::AudioCue::new(cue, t.translation));
            }
            *visible = Visibility::Hidden;
            // A mounted actor also has child limb colliders. Disabling only
            // the root collider leaves an invisible upright obstacle behind.
            commands
                .entity(entity)
                .insert((ColliderDisabled, RigidBodyDisabled));
            active += 1;
        }
    }
    for (entity, mut npc, mut t, mut visible) in &mut npcs {
        if npc.active() {
            npc.hits.expire(race.elapsed);
            continue;
        }
        // Patrol motion is evaluated against the global race clock. Pause
        // its phase while the collider is disabled so standing up cannot
        // create a high-speed kinematic sweep across the crossing.
        if let Ok(mut path) = patrols.get_mut(entity) {
            path.phase = (path.phase - dt * path.speed / path.extent).rem_euclid(4.);
        }
        if npc.fresh {
            npc.fresh = false;
            continue;
        }
        npc.elapsed += dt;
        if !npc.retired_awaiting_clear {
            if let Some(torso) = npc.parts.first().and_then(|e| bodies.get(*e).ok()) {
                t.translation = torso.translation;
            } else {
                npc.elapsed = 20.0;
            }
        }
        if npc.elapsed > rr_core::recovery::NPC_PHYSICAL_LIFETIME_SECONDS
            || matches!(race.phase, Phase::Countdown | Phase::Garage)
        {
            // Real physical lifetime ends before the standing occupancy query.
            // Elapsed becomes only the retry timer after this transition.
            if !npc.retired_awaiting_clear {
                for part in npc.parts.drain(..) {
                    commands.entity(part).despawn();
                }
                npc.retired_awaiting_clear = true;
                commands
                    .entity(entity)
                    .remove::<crate::biomechanics::PhysicalRig>();
            }
            if race.phase == Phase::Racing {
                let Ok(context) = context.single() else {
                    // Unknown standing clearance is not permission to stand.
                    // Physical retirement has already completed above.
                    npc.elapsed = 17.5;
                    continue;
                };
                let shape = Collider::cuboid(
                    if npc.kind == NpcKind::Cow { 1.2 } else { 0.3 },
                    if npc.kind == NpcKind::Cow {
                        0.9
                    } else {
                        crate::human::HEIGHT * 0.5
                    },
                    if npc.kind == NpcKind::Cow { 0.6 } else { 0.3 },
                );
                let predicate = |other, _: &bevy_rapier3d::rapier::geometry::Collider| {
                    !ground.contains(other)
                        && !owned.get(other).is_ok_and(|body| body.owner == entity)
                };
                let mut occupied = false;
                let mut first_blocker = None;
                context.intersect_shape(
                    npc.spawn.translation
                        + Vec3::Y
                            * if npc.kind == NpcKind::Cow {
                                0.95
                            } else {
                                crate::human::HEIGHT * 0.5
                            },
                    npc.spawn.rotation,
                    shape.raw.as_ref(),
                    QueryFilter::default()
                        .exclude_rigid_body(entity)
                        .exclude_sensors()
                        .predicate(&predicate),
                    |other, _| {
                        first_blocker = Some(other);
                        occupied = true;
                        false
                    },
                );
                if let Some(probe) = respawn_diagnostics.probe.as_deref_mut() {
                    respawn_diagnostic::record(
                        probe,
                        &context,
                        &respawn_diagnostics.metadata,
                        entity,
                        &npc,
                        race.elapsed,
                        respawn_diagnostics.clock.as_ref().map(|c| c.ticks),
                        &shape,
                        npc.spawn.translation
                            + Vec3::Y
                                * if npc.kind == NpcKind::Cow {
                                    0.95
                                } else {
                                    crate::human::HEIGHT * 0.5
                                },
                        first_blocker,
                    );
                }
                if occupied {
                    npc.elapsed = 17.5;
                    continue;
                }
            }
            npc.retired_awaiting_clear = false;
            npc.elapsed = 0.;
            npc.fresh = false;
            *t = npc.spawn;
            crate::environment::teleport_kinematic(&mut commands, entity, npc.spawn);
            *visible = Visibility::Visible;
            npc.hits = default();
            commands
                .entity(entity)
                .remove::<(ColliderDisabled, RigidBodyDisabled)>();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(kind: NpcKind) -> (App, Entity) {
        let mut app = crate::game::tests::simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let (p, q) = app
            .world()
            .resource::<crate::track::Track>()
            .sample(-8.0, -3.7);
        let t = Transform::from_translation(p).with_rotation(q);
        let e = app
            .world_mut()
            .spawn((
                Npc::new(kind, t),
                t,
                Visibility::default(),
                RigidBody::Fixed,
                Collider::compound(vec![(
                    Vec3::Y,
                    Quat::IDENTITY,
                    Collider::cuboid(0.45, 0.9, 0.4),
                )]),
            ))
            .id();
        (app, e)
    }
    #[test]
    fn new_actor_skins_preserve_physical_specs_and_ejection_momentum() {
        for kind in [NpcKind::Cow, NpcKind::Pedestrian] {
            let (mut old, a) = fixture(kind);
            let (mut new, b) = fixture(kind);
            new.world_mut().resource_mut::<Art>().props = Some(crate::props::PropArt {
                catalog: rr_content::props::Catalog::from_json(crate::props::JSON).unwrap(),
                server: None,
            });
            new.world_mut()
                .entity_mut(b)
                .insert(crate::props::ActorAppearance(
                    if kind == NpcKind::Cow {
                        "COWB2"
                    } else {
                        "CTM1A00"
                    }
                    .into(),
                ));
            for (app, owner) in [(&mut old, a), (&mut new, b)] {
                app.world_mut()
                    .write_message(NpcHit(owner, Vec3::new(3.0, 0.0, 9.0), false));
                app.update();
            }
            let aa = old.world().get::<Npc>(a).unwrap().parts.clone();
            let bb = new.world().get::<Npc>(b).unwrap().parts.clone();
            assert_eq!(aa.len(), if kind == NpcKind::Cow { 10 } else { 11 });
            assert_eq!(aa.len(), bb.len());
            for (&a, &b) in aa.iter().zip(&bb) {
                let wa = old.world();
                let wb = new.world();
                assert_eq!(
                    format!(
                        "{:?}",
                        wa.get::<Collider>(a)
                            .unwrap()
                            .as_cuboid()
                            .unwrap()
                            .half_extents()
                    ),
                    format!(
                        "{:?}",
                        wb.get::<Collider>(b)
                            .unwrap()
                            .as_cuboid()
                            .unwrap()
                            .half_extents()
                    )
                );
                assert_eq!(
                    format!("{:?}", wa.get::<ColliderMassProperties>(a)),
                    format!("{:?}", wb.get::<ColliderMassProperties>(b))
                );
                assert_eq!(
                    format!("{:?}", wa.get::<Damping>(a)),
                    format!("{:?}", wb.get::<Damping>(b))
                );
                assert_eq!(
                    format!("{:?}", wa.get::<ImpulseJoint>(a).map(|j| &j.data)),
                    format!("{:?}", wb.get::<ImpulseJoint>(b).map(|j| &j.data))
                );
            }
            for (&a, &b) in aa.iter().zip(&bb) {
                let va = old.world().get::<Velocity>(a).unwrap();
                let vb = new.world().get::<Velocity>(b).unwrap();
                assert!(va.linear.distance(vb.linear) < 0.0001);
                assert!(va.angular.distance(vb.angular) < 0.0001);
            }
            // Entity/archetype allocation changes contact ordering. Do not demand
            // bitwise equality of chaotic contact trajectories across two ECS worlds.
            // Verify the unchanged body definitions above and bounded simulations.
            for _ in 0..180 {
                for (app, parts) in [(&mut old, &aa), (&mut new, &bb)] {
                    app.update();
                    for &part in parts {
                        if let Some(t) = app.world().get::<Transform>(part) {
                            assert!(t.translation.is_finite() && t.rotation.is_finite());
                            assert!(t.translation.y > -2.0 && t.translation.y < 20.0);
                        }
                        if let Some(v) = app.world().get::<Velocity>(part) {
                            assert!(v.linear.is_finite() && v.angular.is_finite());
                            assert!(v.linear.length() < 50.0 && v.angular.length() < 100.0);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn direct_melee_spawns_human_and_quadruped_topologies_without_bikes() {
        for (kind, parts, joints) in [(NpcKind::Pedestrian, 11, 10), (NpcKind::Cow, 10, 9)] {
            let (mut app, e) = fixture(kind);
            for count in 1..=3 {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .release(KeyCode::KeyJ);
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::KeyJ);
                {
                    let mut q = app.world_mut().query::<&mut Rider>();
                    q.single_mut(app.world_mut()).unwrap().attack = 0.0;
                }
                for _ in 0..12 {
                    app.update();
                }
                if count < 3 {
                    assert_eq!(app.world().get::<Npc>(e).unwrap().hits.count, count);
                    for _ in 0..20 {
                        app.update();
                    }
                }
            }
            assert_eq!(app.world().get::<Npc>(e).unwrap().parts.len(), parts);
            assert!(app.world().get::<ColliderDisabled>(e).is_some());
            assert_eq!(
                app.world_mut()
                    .query::<&ImpulseJoint>()
                    .iter(app.world())
                    .count(),
                joints
            );
            assert!(
                app.world_mut()
                    .query::<&OwnedBody>()
                    .iter(app.world())
                    .all(|b| b.kind == BodyKind::Ragdoll)
            );
            for _ in 0..120 {
                app.update();
            }
            for t in app
                .world_mut()
                .query_filtered::<&Transform, With<OwnedBody>>()
                .iter(app.world())
            {
                assert!(t.translation.is_finite() && t.translation.y > -0.5);
            }
            app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
            app.update();
            assert!(app.world().get::<Npc>(e).unwrap().active());
            assert!(app.world().get::<ColliderDisabled>(e).is_none());
        }
    }
    #[test]
    fn actor_ragdolls_are_bounded_and_reset_cleans_every_part() {
        let (mut app, _) = fixture(NpcKind::Cow);
        let mut actors = vec![];
        for i in 0..MAX_ACTIVE_RAGDOLLS + 2 {
            let t = Transform::from_xyz(i as f32 * 4.0, 0.0, 25.0);
            let e = app
                .world_mut()
                .spawn((Npc::new(NpcKind::Cow, t), t, Visibility::default()))
                .id();
            actors.push(e);
            app.world_mut()
                .resource_mut::<Messages<NpcHit>>()
                .write(NpcHit(e, Vec3::Z * 15.0, false));
        }
        app.update();
        assert_eq!(
            actors
                .iter()
                .filter(|e| !app.world().get::<Npc>(**e).unwrap().active())
                .count(),
            MAX_ACTIVE_RAGDOLLS
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&OwnedBody>()
                .iter(app.world())
                .count(),
            0
        );
    }
    #[test]
    fn child_collider_impacts_knock_down_the_owner_and_disable_its_whole_body() {
        let (mut app, actor) = fixture(NpcKind::Cow);
        let limb = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0., 0.5, 0.),
                Collider::cuboid(0.1, 0.5, 0.1),
                ChildOf(actor),
            ))
            .id();
        let source = app
            .world_mut()
            .spawn((
                Transform::from_xyz(1000., 10., 1000.),
                Velocity::linear(Vec3::Z * 12.),
            ))
            .id();
        app.update();
        app.world_mut().write_message(CollisionEvent::Started(
            limb,
            source,
            bevy_rapier3d::rapier::geometry::CollisionEventFlags::empty(),
        ));
        app.update();
        assert!(!app.world().get::<Npc>(actor).unwrap().active());
        assert!(app.world().get::<RigidBodyDisabled>(actor).is_some());
        let enabled = |app: &mut App| {
            let context = app
                .world_mut()
                .query::<&RapierContextColliders>()
                .single(app.world())
                .unwrap();
            context
                .colliders
                .iter()
                .find(|(_, collider)| collider.user_data == limb.to_bits() as u128)
                .unwrap()
                .1
                .is_enabled()
        };
        assert!(!enabled(&mut app));
        app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
        app.update();
        assert!(app.world().get::<Npc>(actor).unwrap().active());
        assert!(app.world().get::<RigidBodyDisabled>(actor).is_none());
        assert!(enabled(&mut app));
    }
    #[test]
    fn knocked_down_crossing_patrol_does_not_advance_its_path_phase() {
        let (mut app, actor) = fixture(NpcKind::Cow);
        let center = app.world().get::<Transform>(actor).unwrap().translation;
        app.world_mut()
            .entity_mut(actor)
            .insert(crate::environment::Patrol {
                center,
                axis: Vec3::X,
                extent: 10.,
                speed: 1.,
                phase: 0.25,
                one_way: false,
            });
        app.update();
        app.world_mut()
            .write_message(NpcHit(actor, Vec3::Z * 15., false));
        app.update();
        assert!(!app.world().get::<Npc>(actor).unwrap().active());
        let phase = |world: &World| {
            let path = world.get::<crate::environment::Patrol>(actor).unwrap();
            (world.resource::<Race>().elapsed * path.speed / path.extent + path.phase)
                .rem_euclid(4.)
        };
        let before = phase(app.world());
        for _ in 0..60 {
            app.update();
        }
        assert!((phase(app.world()) - before).abs() < 0.0001);
    }

    #[test]
    fn respawn_diagnostic_is_absent_by_default_through_a_real_gate_attempt() {
        let (mut app, entity) = fixture(NpcKind::Pedestrian);
        assert!(!app.world().contains_resource::<RespawnProbe>());
        app.world_mut()
            .resource_mut::<Messages<NpcHit>>()
            .write(NpcHit(entity, Vec3::Z * 8.0, false));
        for _ in 0..3 {
            app.update();
        }
        app.world_mut().get_mut::<Npc>(entity).unwrap().elapsed = 19.0;
        app.update();
        assert!(!app.world().contains_resource::<RespawnProbe>());
    }

    #[test]
    fn respawn_diagnostic_observes_the_original_blocker_without_overriding_it() {
        let (mut app, entity) = fixture(NpcKind::Pedestrian);
        let position = app.world().get::<Transform>(entity).unwrap().translation;
        app.world_mut().insert_resource(RespawnProbe::new(entity));
        app.world_mut()
            .resource_mut::<Messages<NpcHit>>()
            .write(NpcHit(entity, Vec3::Z * 8.0, false));
        for _ in 0..3 {
            app.update();
        }
        let blocker = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                Collider::cuboid(1., 1.5, 1.),
                Transform::from_translation(position + Vec3::Y),
            ))
            .id();
        app.update();
        app.world_mut().get_mut::<Npc>(entity).unwrap().elapsed = 19.;
        app.update();
        assert!(!app.world().get::<Npc>(entity).unwrap().active());
        let rows = app.world().resource::<RespawnProbe>().rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["original_gate_occupied"], true);
        assert_eq!(
            rows[0]["original_first_blocker"]["entity"],
            blocker.to_bits()
        );
        app.world_mut().entity_mut(blocker).despawn();
        for _ in 0..40 {
            app.update();
        }
        assert!(app.world().get::<Npc>(entity).unwrap().active());
        assert_eq!(
            app.world()
                .resource::<RespawnProbe>()
                .rows()
                .last()
                .unwrap()["original_gate_occupied"],
            false
        );
    }

    #[test]
    fn standing_respawn_waits_until_the_original_spot_is_clear() {
        let (mut app, e) = fixture(NpcKind::Pedestrian);
        let pose = app.world().get::<Transform>(e).unwrap().translation;
        app.world_mut()
            .resource_mut::<Messages<NpcHit>>()
            .write(NpcHit(e, Vec3::Z * 8.0, false));
        for _ in 0..3 {
            app.update();
        }
        let blocker = app
            .world_mut()
            .spawn((
                RigidBody::Fixed,
                Collider::cuboid(1.0, 1.5, 1.0),
                Transform::from_translation(pose + Vec3::Y),
            ))
            .id();
        app.update();
        app.world_mut().get_mut::<Npc>(e).unwrap().elapsed = 19.0;
        app.update();
        assert!(!app.world().get::<Npc>(e).unwrap().active());
        app.world_mut().entity_mut(blocker).despawn();
        for _ in 0..40 {
            app.update();
        }
        assert!(app.world().get::<Npc>(e).unwrap().active());
    }
    #[test]
    fn original_cow_and_pedestrian_retire_physics_while_spawn_remains_blocked() {
        use bevy::ecs::system::RunSystemOnce;
        for kind in [NpcKind::Cow, NpcKind::Pedestrian] {
            let mut app = crate::game::tests::simulation();
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let (p, q) = app
                .world()
                .resource::<crate::track::Track>()
                .sample(180., 20.);
            let owner = app
                .world_mut()
                .run_system_once(move |mut commands: Commands, art: Res<Art>| match kind {
                    NpcKind::Cow => crate::environment::spawn_cow(&mut commands, &art, p, q),
                    NpcKind::Pedestrian => crate::environment::spawn_pedestrian_patrol(
                        &mut commands,
                        &art,
                        p,
                        q,
                        1.,
                        6.,
                    ),
                })
                .unwrap();
            app.world_mut()
                .write_message(NpcHit(owner, Vec3::Z * 8., false));
            app.update();
            app.update();
            let original = app.world().get::<Npc>(owner).unwrap().parts.clone();
            assert!(!original.is_empty());
            let blocker = app
                .world_mut()
                .spawn((
                    RigidBody::Fixed,
                    Collider::cuboid(1.4, 1.5, 1.4),
                    Transform::from_translation(p + Vec3::Y),
                ))
                .id();
            let blocker_pose = *app.world().get::<Transform>(blocker).unwrap();
            for _ in 0..900 {
                app.update();
            }
            assert!(
                !app.world()
                    .get::<crate::npc::Npc>(owner)
                    .unwrap()
                    .retired_awaiting_clear
            );
            assert!(
                !app.world()
                    .get::<crate::npc::Npc>(owner)
                    .unwrap()
                    .parts
                    .is_empty()
            );
            for _ in 0..300 {
                app.update();
            }
            let npc = app.world().get::<Npc>(owner).unwrap();
            assert!(npc.retired_awaiting_clear && npc.parts.is_empty() && !npc.active());
            assert!(original.iter().all(|&e| app.world().get_entity(e).is_err()));
            assert!(app.world().get::<ColliderDisabled>(owner).is_some());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_some());
            assert_eq!(
                *app.world().get::<Visibility>(owner).unwrap(),
                Visibility::Hidden
            );
            assert_eq!(
                *app.world().get::<Transform>(blocker).unwrap(),
                blocker_pose
            );
            let mut maximum_retry_age = 0.0_f32;
            for _ in 0..90 {
                app.update();
                let n = app.world().get::<Npc>(owner).unwrap();
                assert!(n.retired_awaiting_clear && !n.active() && n.parts.is_empty());
                maximum_retry_age = maximum_retry_age.max(n.elapsed);
            }
            assert!(
                maximum_retry_age > 17.6,
                "retired actor must not take missing-torso fastpath/query every tick"
            );
            app.world_mut().entity_mut(blocker).despawn();
            for _ in 0..60 {
                app.update();
                if app.world().get::<Npc>(owner).unwrap().active() {
                    break;
                }
            }
            let npc = app.world().get::<Npc>(owner).unwrap();
            assert!(npc.active() && !npc.retired_awaiting_clear && npc.parts.is_empty());
            assert!(app.world().get::<ColliderDisabled>(owner).is_none());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_none());
            assert_eq!(
                app.world_mut()
                    .query::<&OwnedBody>()
                    .iter(app.world())
                    .filter(|b| b.owner == owner)
                    .count(),
                0
            );
        }
    }
    #[test]
    fn paused_clock_preserves_deadline_and_countdown_clears_retired_wait() {
        let (mut app, owner) = fixture(NpcKind::Cow);
        app.world_mut()
            .write_message(NpcHit(owner, Vec3::Z * 8., false));
        app.update();
        app.update();
        let parts = app.world().get::<Npc>(owner).unwrap().parts.clone();
        let elapsed = app.world().get::<Npc>(owner).unwrap().elapsed;
        app.world_mut().resource_mut::<Race>().phase = Phase::Paused;
        for _ in 0..1200 {
            app.update();
        }
        let npc = app.world().get::<Npc>(owner).unwrap();
        assert_eq!(npc.elapsed.to_bits(), elapsed.to_bits());
        assert_eq!(npc.parts, parts);
        assert!(!npc.retired_awaiting_clear);
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let p = app.world().get::<Npc>(owner).unwrap().spawn.translation;
        app.world_mut().spawn((
            RigidBody::Fixed,
            Collider::cuboid(1.5, 1.5, 1.5),
            Transform::from_translation(p + Vec3::Y),
        ));
        for _ in 0..1200 {
            app.update();
        }
        assert!(
            app.world()
                .get::<Npc>(owner)
                .unwrap()
                .retired_awaiting_clear
        );
        app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
        app.update();
        let npc = app.world().get::<Npc>(owner).unwrap();
        assert!(npc.active() && !npc.retired_awaiting_clear);
        assert_eq!(npc.elapsed, 0.);
    }
    #[test]
    fn retired_standing_waits_for_missing_or_ambiguous_real_context_then_retries() {
        use bevy::ecs::system::RunSystemOnce;
        for ambiguous in [false, true] {
            let (mut app, owner) = fixture(NpcKind::Cow);
            app.update();
            let context = app
                .world_mut()
                .query_filtered::<Entity, With<DefaultRapierContext>>()
                .single(app.world())
                .unwrap();
            let held = Transform::from_xyz(150., 3., 150.);
            {
                let mut npc = app.world_mut().get_mut::<Npc>(owner).unwrap();
                npc.retired_awaiting_clear = true;
                npc.elapsed = 19.;
            }
            app.world_mut().entity_mut(owner).insert((
                held,
                Visibility::Hidden,
                ColliderDisabled,
                RigidBodyDisabled,
            ));
            let duplicate = if ambiguous {
                Some(
                    app.world_mut()
                        .spawn((DefaultRapierContext, RapierContextSimulation::default()))
                        .id(),
                )
            } else {
                app.world_mut()
                    .entity_mut(context)
                    .remove::<DefaultRapierContext>();
                None
            };
            app.world_mut().run_system_once(knockdowns).unwrap();
            let npc = app.world().get::<Npc>(owner).unwrap();
            assert!(npc.retired_awaiting_clear && !npc.active() && npc.parts.is_empty());
            assert_eq!(npc.elapsed.to_bits(), 17.5_f32.to_bits());
            assert_eq!(*app.world().get::<Transform>(owner).unwrap(), held);
            assert_eq!(
                *app.world().get::<Visibility>(owner).unwrap(),
                Visibility::Hidden
            );
            assert!(app.world().get::<ColliderDisabled>(owner).is_some());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_some());
            if let Some(duplicate) = duplicate {
                app.world_mut().despawn(duplicate);
            } else {
                app.world_mut()
                    .entity_mut(context)
                    .insert(DefaultRapierContext);
            }
            // Restore genuine backend availability and use the normal retry age,
            // never force the actor active or overwrite the retry timer again.
            for _ in 0..40 {
                app.world_mut().run_system_once(knockdowns).unwrap();
            }
            assert!(app.world().get::<Npc>(owner).unwrap().active());
            assert!(
                !app.world()
                    .get::<Npc>(owner)
                    .unwrap()
                    .retired_awaiting_clear
            );
            assert!(app.world().get::<ColliderDisabled>(owner).is_none());
            assert!(app.world().get::<RigidBodyDisabled>(owner).is_none());
        }
    }
}
