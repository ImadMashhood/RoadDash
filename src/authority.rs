//! Authoritative fixed-step lifecycle adapter. No render transform can award an
//! outcome; publishers observe already adjudicated gameplay, on host/offline only.
use crate::{
    game::{Phase, Race, Rider},
    recovery::{Recovery, RecoveryStage},
};
use bevy::prelude::*;
use rr_core::events::{AttackOutcome, Event, Journal, RacerId};

#[derive(Resource, Default)]
pub struct Authority {
    pub journal: Journal,
}
#[derive(Message, Clone, Copy, Debug)]
pub struct AuthoritativeEvent(pub Event);

#[derive(Clone, Copy)]
struct Observation {
    stage: RecoveryStage,
    finished: bool,
    busted: bool,
}
#[derive(Resource)]
struct Observed([Option<Observation>; rr_core::events::MAX_RACERS]);
impl Default for Observed {
    fn default() -> Self {
        Self([None; rr_core::events::MAX_RACERS])
    }
}

fn publish(world: &mut World, update: impl FnOnce(&mut Journal)) {
    if !crate::online::has_authority(world) {
        return;
    }
    let emitted: Vec<_> = {
        let Some(mut authority) = world.get_resource_mut::<Authority>() else {
            return;
        };
        let before = authority.journal.sequence();
        update(&mut authority.journal);
        if authority.journal.sequence() == before {
            return;
        }
        authority
            .journal
            .events()
            .copied()
            .filter(|e| e.stamp().sequence > before)
            .collect()
    };
    for event in emitted {
        world.write_message(AuthoritativeEvent(event));
    }
}

/// Explicit retry boundary runs in PreUpdate, including zero-fixed-tick frames.
pub fn begin_race(world: &mut World) {
    if !crate::online::has_authority(world) {
        return;
    }
    if let Some(mut authority) = world.get_resource_mut::<Authority>() {
        authority.journal.begin_race();
    }
    if let Some(mut observed) = world.get_resource_mut::<Observed>() {
        observed.0.fill(None);
    }
    if let Some(mut messages) = world.get_resource_mut::<Messages<AuthoritativeEvent>>() {
        messages.clear();
    }
}
pub fn attack_started(world: &mut World, racer: usize, action: rr_core::AttackSide) {
    if let Some(racer) = RacerId::new(racer) {
        publish(world, |j| {
            j.attack(racer, action);
        });
    }
}
pub fn attack_resolved(world: &mut World, racer: usize, outcome: AttackOutcome) {
    if let Some(racer) = RacerId::new(racer) {
        publish(world, |j| {
            if let Some(attack) = j.pending(racer) {
                j.resolve(attack, outcome);
            }
        });
    }
}
pub fn crash_started(world: &mut World, racer: usize) {
    if let Some(racer) = RacerId::new(racer) {
        publish(world, |j| {
            j.crash(racer);
        });
    }
}
pub fn recovery_completed(world: &mut World, racer: usize) {
    if let Some(racer) = RacerId::new(racer) {
        publish(world, |j| {
            j.recovered(racer);
        });
    }
}

fn prepare_tick(
    clock: Res<crate::runtime::SimulationClock>,
    mut authority: ResMut<Authority>,
    mut observed: ResMut<Observed>,
    riders: Query<(&Rider, &Recovery)>,
    race: Res<Race>,
) {
    authority.journal.at_tick(clock.ticks.saturating_add(1));
    for (rider, recovery) in &riders {
        if let Some(id) = RacerId::new(rider.id) {
            observed.0[id.slot()].get_or_insert(Observation {
                stage: recovery.stage,
                finished: rider.finished.is_some(),
                busted: rider.online_busted || (rider.id == 0 && race.arrested),
            });
        }
    }
}

fn observe(world: &mut World) {
    if !crate::online::has_authority(world) {
        return;
    }
    let arrested = world.resource::<Race>().arrested;
    let phase = world.resource::<Race>().phase;
    let mut query = world.query::<(&Rider, &Recovery)>();
    let mut states: Vec<_> = query
        .iter(world)
        .filter_map(|(r, recovery)| {
            RacerId::new(r.id).map(|id| {
                (
                    id,
                    Observation {
                        stage: recovery.stage,
                        finished: r.finished.is_some(),
                        busted: r.online_busted || (r.id == 0 && arrested),
                    },
                    r.finished,
                    r.finished_on_foot,
                    r.police,
                    r.strike.is_some_and(|clock| clock.pending()),
                )
            })
        })
        .collect();
    // Preserve authoritative fractional finish ordering; grid ID breaks exact ties.
    states.sort_by(|a, b| {
        a.2.unwrap_or(f32::INFINITY)
            .total_cmp(&b.2.unwrap_or(f32::INFINITY))
            .then(a.0.slot().cmp(&b.0.slot()))
    });
    let mut place = 0u16;
    for (id, now, elapsed, on_foot, police, strike_pending) in states {
        let old = world.resource::<Observed>().0[id.slot()];
        if elapsed.is_some() && !police && !now.busted {
            place += 1;
        }
        // Merely initializing/restoring a component is not a gameplay transition.
        if let Some(old) = old {
            if old.stage != RecoveryStage::Falling && now.stage == RecoveryStage::Falling {
                crash_started(world, id.slot());
            }
            if old.stage != RecoveryStage::Riding && now.stage == RecoveryStage::Riding {
                recovery_completed(world, id.slot());
            }
            if !old.busted && now.busted {
                publish(world, |j| {
                    j.bust(id);
                });
            }
            if !old.finished
                && now.finished
                && !police
                && !now.busted
                && let Some(elapsed) = elapsed
            {
                publish(world, |j| {
                    j.finish(id, elapsed, place, on_foot);
                });
            }
        }
        // AI safety, equipment loss and police interruptions can remove a clock
        // outside melee. Those still terminate the previously admitted intent.
        if !strike_pending && world.resource::<Authority>().journal.pending(id).is_some() {
            attack_resolved(world, id.slot(), AttackOutcome::Interrupted);
        }
        world.resource_mut::<Observed>().0[id.slot()] = Some(now);
    }
    // Pause freezes the real strike clock, so retain its matching intent for
    // resume. Terminal/non-racing boundaries still cancel unfinished attacks.
    if !matches!(phase, Phase::Racing | Phase::Paused) {
        for slot in 0..rr_core::events::MAX_RACERS {
            if RacerId::new(slot)
                .is_some_and(|id| world.resource::<Authority>().journal.pending(id).is_some())
            {
                attack_resolved(world, slot, AttackOutcome::Interrupted);
            }
        }
    }
}

pub struct AuthorityPlugin;
impl Plugin for AuthorityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Authority>()
            .init_resource::<Observed>()
            .add_message::<AuthoritativeEvent>()
            .add_systems(
                FixedPreUpdate,
                prepare_tick.run_if(crate::online::simulates),
            )
            .add_systems(
                FixedUpdate,
                observe
                    .after(crate::runtime::SimSet::AfterPhysics)
                    .run_if(crate::online::simulates),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use rr_core::{AttackSide, events::TargetId};

    fn fixture() -> (App, Entity) {
        let mut app = App::new();
        app.init_resource::<crate::runtime::SimulationClock>()
            .insert_resource(Race {
                phase: Phase::Racing,
                ..default()
            })
            .add_plugins(AuthorityPlugin);
        let rider = app
            .world_mut()
            .spawn((Rider::new(0), Recovery::default()))
            .id();
        (app, rider)
    }
    fn events(app: &App) -> Vec<Event> {
        app.world()
            .resource::<Authority>()
            .journal
            .events()
            .copied()
            .collect()
    }
    fn fixed(app: &mut App) {
        app.world_mut().run_schedule(FixedPreUpdate);
        app.world_mut().run_schedule(FixedUpdate);
        app.world_mut()
            .resource_mut::<crate::runtime::SimulationClock>()
            .ticks += 1;
    }
    #[test]
    fn observed_fixed_lifecycle_publishes_once_without_render_or_physics_dependencies() {
        let (mut app, owner) = fixture();
        fixed(&mut app);
        assert!(events(&app).is_empty());
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Falling;
        fixed(&mut app);
        fixed(&mut app);
        assert_eq!(
            events(&app)
                .iter()
                .filter(|e| matches!(e, Event::CrashStarted(_)))
                .count(),
            1
        );
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Riding;
        fixed(&mut app);
        app.world_mut().get_mut::<Rider>(owner).unwrap().finished = Some(4.25);
        fixed(&mut app);
        fixed(&mut app);
        let events = events(&app);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::RecoveryCompleted(_)))
                .count(),
            1
        );
        let Event::RaceFinished(finish) = events.last().unwrap() else {
            panic!("finish")
        };
        assert_eq!(finish.elapsed_seconds, 4.25);
        assert_eq!(finish.place, 1);
        assert!(finish.stamp.tick > 0);
    }
    #[test]
    fn initialization_and_guest_snapshots_cannot_adjudicate_outcomes() {
        let (mut app, owner) = fixture();
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Falling;
        app.world_mut().get_mut::<Rider>(owner).unwrap().finished = Some(1.);
        fixed(&mut app);
        assert!(events(&app).is_empty());
        app.insert_resource(crate::online::Online {
            lobby: Some(crate::online::LobbyView {
                code: "TEST".into(),
                public: false,
                host: false,
                map: default(),
                players: vec![],
                countdown: None,
            }),
            ..default()
        });
        begin_race(app.world_mut());
        attack_started(app.world_mut(), 0, AttackSide::Kick);
        crash_started(app.world_mut(), 0);
        recovery_completed(app.world_mut(), 0);
        app.world_mut().resource_mut::<Race>().arrested = true;
        fixed(&mut app);
        assert!(events(&app).is_empty());
        assert_eq!(app.world().resource::<Authority>().journal.epoch(), 0);
    }
    #[test]
    fn safety_removed_strike_clock_terminates_its_intent_once() {
        let (mut app, owner) = fixture();
        fixed(&mut app);
        attack_started(app.world_mut(), 0, AttackSide::Left);
        app.world_mut().get_mut::<Rider>(owner).unwrap().strike = None;
        fixed(&mut app);
        fixed(&mut app);
        assert_eq!(events(&app).iter().filter(|e| matches!(e, Event::AttackResolved(r) if r.outcome == AttackOutcome::Interrupted)).count(), 1);
    }
    #[test]
    #[cfg(feature = "netplay")]
    fn actual_guest_transport_never_runs_authoritative_fixed_observation() {
        let (mut app, owner) = fixture();
        app.insert_resource(crate::online::guest_state_for_test());
        app.world_mut().get_mut::<Recovery>(owner).unwrap().stage = RecoveryStage::Falling;
        app.world_mut().get_mut::<Rider>(owner).unwrap().finished = Some(8.);
        app.world_mut().run_schedule(FixedPreUpdate);
        app.world_mut().run_schedule(FixedUpdate);
        crash_started(app.world_mut(), 0);
        attack_started(app.world_mut(), 0, AttackSide::Right);
        begin_race(app.world_mut());
        assert!(events(&app).is_empty());
        assert!(
            app.world()
                .resource::<Observed>()
                .0
                .iter()
                .all(Option::is_none)
        );
        assert_eq!(app.world().resource::<Authority>().journal.epoch(), 0);
    }
    #[test]
    fn police_result_does_not_also_emit_a_race_finish() {
        let (mut app, owner) = fixture();
        fixed(&mut app);
        app.world_mut().resource_mut::<Race>().arrested = true;
        app.world_mut().get_mut::<Rider>(owner).unwrap().finished = Some(10.);
        fixed(&mut app);
        fixed(&mut app);
        assert_eq!(
            events(&app)
                .iter()
                .filter(|e| matches!(e, Event::PoliceBusted(_)))
                .count(),
            1
        );
        assert!(
            !events(&app)
                .iter()
                .any(|e| matches!(e, Event::RaceFinished(_)))
        );
    }
    #[test]
    fn scheduled_input_and_confirmed_melee_publish_real_attack_outcomes() {
        let mut app = crate::game::tests::simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        let owner = app
            .world_mut()
            .query_filtered::<Entity, With<Rider>>()
            .single(app.world())
            .unwrap();
        app.world_mut()
            .write_message(crate::combat::AttackIntent(owner, AttackSide::Left));
        for _ in 0..80 {
            app.update();
        }
        let events = events(&app);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::AttackIntent(_)))
                .count(),
            1
        );
        assert_eq!(
            events
                .iter()
                .filter(
                    |e| matches!(e, Event::AttackResolved(r) if r.outcome == AttackOutcome::Miss)
                )
                .count(),
            1
        );

        let pose = *app.world().get::<Transform>(owner).unwrap();
        let right = (pose.rotation * Vec3::Z).cross(Vec3::Y).normalize();
        let mut victim = Rider::new(1);
        victim.immunity = 0.;
        app.world_mut().spawn((
            victim,
            Transform::from_translation(pose.translation + right * 1.4)
                .with_rotation(pose.rotation),
            Visibility::Visible,
            bevy_rapier3d::prelude::Velocity::zero(),
        ));
        app.world_mut()
            .write_message(crate::combat::AttackAttempt(owner, AttackSide::Right));
        app.world_mut()
            .run_system_once(crate::combat::melee)
            .unwrap();
        let events = self::events(&app);
        assert_eq!(events.iter().filter(|e| matches!(e, Event::AttackResolved(r) if r.outcome == AttackOutcome::Hit { target: TargetId::Racer(RacerId::new(1).unwrap()), bike: false })).count(), 1);
        let mut reader = app
            .world()
            .resource::<Messages<AuthoritativeEvent>>()
            .get_cursor();
        assert!(
            reader
                .read(app.world().resource::<Messages<AuthoritativeEvent>>())
                .any(|e| matches!(e.0, Event::AttackResolved(_)))
        );
    }
    #[test]
    fn paused_windup_resumes_into_one_real_contact_with_the_same_attack_id() {
        let mut app = crate::game::tests::simulation();
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        for _ in 0..5 {
            app.update();
        }
        let (owner, pose) = app
            .world_mut()
            .query::<(Entity, &Rider, &Transform)>()
            .iter(app.world())
            .find(|(_, r, _)| r.id == 0)
            .map(|(e, _, t)| (e, *t))
            .unwrap();
        let right = (pose.rotation * Vec3::Z).cross(Vec3::Y).normalize();
        let target_pose = Transform::from_translation(pose.translation - right * 1.7);
        let target = app
            .world_mut()
            .spawn((
                crate::npc::Npc::new(crate::npc::NpcKind::Pedestrian, target_pose),
                target_pose,
                Visibility::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyJ);
        app.update();
        let clock = app
            .world()
            .get::<Rider>(owner)
            .unwrap()
            .strike
            .expect("actual input must start windup");
        assert!(clock.age < clock.contact);
        let racer = RacerId::new(0).unwrap();
        let attack = app
            .world()
            .resource::<Authority>()
            .journal
            .pending(racer)
            .expect("windup must publish its intent");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(app.world().resource::<Race>().phase, Phase::Paused);
        assert_eq!(
            app.world().get::<Rider>(owner).unwrap().strike.unwrap().age,
            clock.age
        );
        assert_eq!(
            app.world().resource::<Authority>().journal.pending(racer),
            Some(attack)
        );
        assert_eq!(
            app.world()
                .get::<crate::npc::Npc>(target)
                .unwrap()
                .hits
                .count,
            0
        );
        assert!(!events(&app).iter().any(
            |event| matches!(event, Event::AttackResolved(resolved) if resolved.attack == attack)
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Escape);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        for _ in 0..80 {
            app.update();
        }
        assert_eq!(app.world().resource::<Race>().phase, Phase::Racing);
        assert_eq!(
            app.world()
                .get::<crate::npc::Npc>(target)
                .unwrap()
                .hits
                .count,
            1,
            "production contact must occur after resume"
        );
        let expected = AttackOutcome::Hit {
            target: TargetId::Npc(target.to_bits()),
            bike: false,
        };
        let resolved: Vec<_> = events(&app)
            .into_iter()
            .filter_map(|event| match event {
                Event::AttackResolved(resolved) if resolved.attack == attack => Some(resolved),
                _ => None,
            })
            .collect();
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].outcome, expected);
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(
            events(&app)
                .iter()
                .filter(
                    |event| matches!(event, Event::AttackIntent(intent) if intent.attack == attack)
                )
                .count(),
            1
        );
        assert_eq!(events(&app).iter().filter(|event| matches!(event, Event::AttackResolved(resolved) if resolved.attack == attack)).count(), 1);
    }

    #[test]
    fn terminal_phase_still_interrupts_a_pending_clock_once() {
        let (mut app, owner) = fixture();
        fixed(&mut app);
        app.world_mut().get_mut::<Rider>(owner).unwrap().strike = Some(
            rr_core::motion::StrikeClock::new(AttackSide::Left, -1., 0.26),
        );
        attack_started(app.world_mut(), 0, AttackSide::Left);
        app.world_mut().resource_mut::<Race>().phase = Phase::Finished;
        fixed(&mut app);
        fixed(&mut app);
        assert_eq!(events(&app).iter().filter(|event| matches!(event, Event::AttackResolved(resolved) if resolved.outcome == AttackOutcome::Interrupted)).count(), 1);
    }

    #[test]
    fn actual_retry_resets_epoch_and_pending_attack_on_a_zero_tick_frame() {
        let mut app = crate::game::tests::simulation();
        for _ in 0..3 {
            app.update();
        }
        app.world_mut().resource_mut::<Race>().phase = Phase::Racing;
        attack_started(app.world_mut(), 0, AttackSide::Left);
        let before = app.world().resource::<Authority>().journal.epoch();
        let ticks = app
            .world()
            .resource::<crate::runtime::SimulationClock>()
            .ticks;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        app.update();
        assert_eq!(
            app.world()
                .resource::<crate::runtime::SimulationClock>()
                .ticks,
            ticks
        );
        assert_eq!(
            app.world().resource::<Authority>().journal.epoch(),
            before + 1
        );
        assert!(events(&app).is_empty());
        assert!(
            app.world()
                .resource::<Authority>()
                .journal
                .pending(RacerId::new(0).unwrap())
                .is_none()
        );
        assert_eq!(app.world().resource::<Race>().phase, Phase::Countdown);
    }
}
