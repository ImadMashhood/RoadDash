//! Authoritative actor roots and optional client presentation attachment.
//! No GPU resource is needed to create or advance these actors.
use crate::world::Art;
use bevy::prelude::*;
#[derive(Component)]
pub(crate) enum PendingActor {
    Bike { color: usize, rider: bool },
    Runner { color: usize, pose: Entity },
}
pub(crate) struct PendingHuman {
    pub owner: Entity,
    pub color: usize,
    pub bodies: Vec<Entity>,
    pub appearance: Option<String>,
}
/// Presentation descriptions never change an authoritative body's archetype.
#[derive(Resource, Default)]
pub(crate) struct PendingHumans(pub Vec<PendingHuman>);
pub(crate) fn request_human(commands: &mut Commands, human: PendingHuman) {
    commands.queue(move |world: &mut World| {
        world.init_resource::<PendingHumans>();
        world.resource_mut::<PendingHumans>().0.push(human);
    });
}
pub(crate) fn cancel_human(commands: &mut Commands, root: Entity) {
    commands.queue(move |world: &mut World| {
        if let Some(mut pending) = world.get_resource_mut::<PendingHumans>() {
            pending
                .0
                .retain(|human| human.bodies.first() != Some(&root));
        }
    });
}
pub(crate) fn prune_humans(pending: Option<ResMut<PendingHumans>>, alive: Query<()>) {
    if let Some(mut pending) = pending {
        pending
            .0
            .retain(|human| human.bodies.iter().all(|body| alive.contains(*body)));
    }
}
pub(crate) fn bike(commands: &mut Commands, color: usize, rider: bool) -> Entity {
    commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            PendingActor::Bike { color, rider },
        ))
        .id()
}
pub(crate) fn runner(commands: &mut Commands, color: usize) -> (Entity, Entity) {
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let pose = commands
        .spawn((Transform::from_xyz(0., -0.95, 0.), Visibility::default()))
        .id();
    commands
        .entity(root)
        .add_child(pose)
        .insert(PendingActor::Runner { color, pose });
    (root, pose)
}
#[derive(Component)]
pub(crate) struct PendingTraffic {
    pub index: usize,
    pub heavy: Option<crate::heavy_traffic::Kind>,
}
fn attach_traffic(
    mut commands: Commands,
    art: Res<Art>,
    pending: Query<(Entity, &PendingTraffic)>,
) {
    for (root, request) in &pending {
        crate::game::attach_traffic(&mut commands, &art, root, request.index, request.heavy);
        commands.entity(root).remove::<PendingTraffic>();
    }
}
/// Shared authoritative roster, traffic and officer lifecycle startup.
pub struct AuthoritativeActorsPlugin;
impl Plugin for AuthoritativeActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingHumans>()
            .add_systems(Update, prune_humans);
        app.add_systems(
            Startup,
            (crate::game::setup_race, crate::police::setup)
                .in_set(crate::runtime::StartupSet::Race),
        );
    }
}
pub(crate) struct ActorPresentationPlugin;
impl Plugin for ActorPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                attach,
                attach_traffic,
                crate::npc::attach_pending,
                crate::weapons::attach_pickups,
                runner_poses,
                crate::runtime::interpolate_visuals,
                crate::vehicle::visuals,
            )
                .chain()
                .run_if(resource_exists::<Art>),
        );
    }
}
/// Client only, before transform propagation; pending descriptions survive until
/// presentation assets are ready. Despawning an actor also removes its request.
pub(crate) fn attach(
    mut commands: Commands,
    art: Res<Art>,
    actors: Query<(Entity, &PendingActor)>,
    humans: Option<ResMut<PendingHumans>>,
    alive: Query<()>,
) {
    for (root, actor) in &actors {
        match *actor {
            PendingActor::Bike { color, rider } => {
                crate::world::attach_bike(&mut commands, &art, root, color, rider)
            }
            PendingActor::Runner { color, pose } => {
                crate::world::attach_runner(&mut commands, &art, root, pose, color)
            }
        }
        commands.entity(root).remove::<PendingActor>();
    }
    let Some(mut humans) = humans else { return };
    for human in humans.0.drain(..) {
        if human.bodies.iter().all(|e| alive.contains(*e)) {
            crate::recovery::attach_humanoid(
                &mut commands,
                &art,
                human.owner,
                human.color,
                &human.bodies,
                human.appearance.as_deref(),
            );
        }
    }
}

pub(crate) fn runner_poses(
    art: Res<Art>,
    recovery: Query<&crate::recovery::Recovery>,
    mut poses: Query<&mut Transform, Without<crate::game::Rider>>,
) {
    for recovery in &recovery {
        let Some(pose) = recovery.pose else { continue };
        let Ok(mut t) = poses.get_mut(pose) else {
            continue;
        };
        match recovery.stage {
            crate::recovery::RecoveryStage::GettingUp => {
                let fraction = (recovery.elapsed / 0.9).min(1.);
                t.scale.y = if art.models.is_some() {
                    1.
                } else {
                    0.4 + 0.6 * fraction
                };
                t.translation.y = -0.95;
            }
            crate::recovery::RecoveryStage::Mounting => {
                let fraction = (recovery.elapsed / 0.75).min(1.);
                if art.models.is_none() {
                    t.rotation = Quat::from_rotation_z(-fraction * 0.4);
                    t.translation.y = -0.95 + fraction * 0.35;
                } else {
                    t.rotation = Quat::IDENTITY;
                    t.translation.y = -0.95;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{Phase, Race, Rider},
        recovery::{Recovery, RecoveryStage},
    };
    use bevy_rapier3d::prelude::*;

    #[test]
    fn authoritative_startup_crash_run_remount_needs_no_client_resources() {
        for enabled in [false, true] {
            let mut app = App::new();
            app.insert_resource(crate::biomechanics::Settings {
                enabled,
                ..default()
            });
            app.add_plugins((
                MinimalPlugins,
                TransformPlugin,
                crate::content::RoadContentPlugin,
                crate::runtime::RoadSimulationPlugin,
            ))
            .init_resource::<crate::controls::Controls>()
            .insert_resource(crate::game::Persistence(false))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1. / 60.),
            ))
            .add_plugins(AuthoritativeActorsPlugin);
            app.world_mut().spawn((
                RigidBody::Fixed,
                Collider::cuboid(650., 0.5, 650.),
                crate::world::Ground,
                Transform::from_xyz(0., -0.5, 0.),
            ));
            app.update();
            app.world_mut().resource_mut::<Race>().phase = Phase::Countdown;
            app.update();
            assert_eq!(
                app.world_mut()
                    .query::<&crate::weapons::Pickup>()
                    .iter(app.world())
                    .count(),
                6,
                "actual inventory startup needs no presentation"
            );
            assert!(
                app.world_mut()
                    .query::<&crate::game::Traffic>()
                    .iter(app.world())
                    .count()
                    >= 24
            );
            let traffic: Vec<_> = app
                .world_mut()
                .query_filtered::<Entity, With<crate::game::Traffic>>()
                .iter(app.world())
                .collect();
            for entity in traffic {
                app.world_mut().despawn(entity);
            }
            let racers: Vec<_> = app
                .world_mut()
                .query::<(Entity, &Rider)>()
                .iter(app.world())
                .map(|(e, r)| (e, r.id))
                .collect();
            assert_eq!(racers.len(), crate::game::NAMES.len());
            let player = racers.iter().find(|(_, id)| *id == 0).unwrap().0;
            for (e, id) in racers {
                if id != 0 {
                    app.world_mut().despawn(e);
                }
            }
            app.world_mut()
                .get_mut::<Transform>(player)
                .unwrap()
                .translation = Vec3::ZERO;
            {
                let mut rider = app.world_mut().get_mut::<Rider>(player).unwrap();
                rider.progress = 0.;
                rider.lane = 0.;
                rider.route = 0;
                rider.speed = 8.;
                rider.motion_velocity = Vec3::new(3., 0., 8.);
                rider.health = 0.;
            }
            app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
            let mut visited = [false; 4];
            let mut remounted = false;
            for _ in 0..1800 {
                app.update();
                assert!(!app.world().contains_resource::<crate::ui::MenuAction>());
                assert!(!app.world().contains_resource::<Art>());
                assert!(!app.world().contains_resource::<Assets<Mesh>>());
                assert!(!app.world().contains_resource::<Assets<StandardMaterial>>());
                assert!(!app.world().contains_resource::<AssetServer>());
                assert_eq!(
                    app.world_mut().query::<&Mesh3d>().iter(app.world()).count(),
                    0
                );
                assert_eq!(
                    app.world_mut()
                        .query::<&Camera3d>()
                        .iter(app.world())
                        .count(),
                    0
                );
                let stage = app.world().get::<Recovery>(player).unwrap().stage;
                match stage {
                    RecoveryStage::Falling => visited[0] = true,
                    RecoveryStage::GettingUp => visited[1] = true,
                    RecoveryStage::Running => visited[2] = true,
                    RecoveryStage::Mounting => visited[3] = true,
                    RecoveryStage::Riding if visited[0] => {
                        remounted = true;
                        break;
                    }
                    _ => {}
                }
            }
            if !remounted {
                use bevy::ecs::system::RunSystemOnce;
                let w = app.world_mut();
                let rec = w.get::<Recovery>(player).unwrap();
                let rider = w.get::<Rider>(player).unwrap();
                eprintln!(
                    "HEADLESS_RECOVERY rig={enabled} stage={:?} elapsed={} watch={:?} wasted={:?} torso={:?} pose={:?} velocity={:?} sleeping={:?} brain={:?} pilot={:?}",
                    rec.stage,
                    rec.elapsed,
                    rec.standup_watch,
                    rider.wasted,
                    rec.torso,
                    rec.torso.and_then(|e| w.get::<Transform>(e)),
                    rec.torso.and_then(|e| w.get::<Velocity>(e)),
                    rec.torso
                        .and_then(|e| w.get::<Sleeping>(e))
                        .map(|s| s.sleeping),
                    rec.torso
                        .and_then(|e| w.get::<crate::biomechanics::Brain>(e))
                        .map(|b| (b.control, b.supported)),
                    rec.torso
                        .and_then(|e| w.get::<crate::biomechanics::velocity::Pilot>(e))
                        .map(|p| (p.state, p.supported, p.guide_blocked))
                );
                let bodies: Vec<_> = w
                    .query::<(
                        Entity,
                        &crate::recovery::OwnedBody,
                        &Transform,
                        Option<&Velocity>,
                    )>()
                    .iter(w)
                    .filter(|(_, o, _, _)| o.owner == player)
                    .map(|(e, o, t, v)| (e, o.kind as u8, *t, v.copied()))
                    .collect();
                let ground: Vec<_> = w
                    .query_filtered::<Entity, With<crate::world::Ground>>()
                    .iter(w)
                    .collect();
                eprintln!(
                    "HEADLESS_BODIES count={} finite={}",
                    bodies.len(),
                    bodies.iter().all(|(_, _, t, v)| t.translation.is_finite()
                        && v.is_none_or(|v| v.linear.is_finite() && v.angular.is_finite()))
                );
                for row in &bodies {
                    eprintln!("HEADLESS_BODY {row:?}");
                }
                w.run_system_once(move |context: ReadRapierContext| {
                    if let Ok(context)=context.single() {
                        for (entity,_,_,_) in &bodies {
                            for pair in context.contact_pairs_with(*entity) {
                                let first=pair.collider1()==Some(*entity);
                                let other=if first {pair.collider2()} else {pair.collider1()};
                                if !other.is_some_and(|e|ground.contains(&e)) {continue;}
                                for manifold in pair.manifolds() {
                                    eprintln!("HEADLESS_GROUND entity={entity:?} active={} solvers={} normal={:?}", pair.has_any_active_contact(),manifold.num_solver_contacts(),if first {-manifold.normal()} else {manifold.normal()});
                                }
                            }
                        }
                    }
                }).unwrap();
            }
            assert!(
                visited.into_iter().all(|v| v) && remounted,
                "real recovery did not complete: rig={enabled}, stages={visited:?}, final={:?}",
                app.world().get::<Recovery>(player).unwrap().stage
            );
            assert_eq!(
                app.world_mut()
                    .query::<&crate::recovery::OwnedBody>()
                    .iter(app.world())
                    .count(),
                0
            );
        }
    }
}
