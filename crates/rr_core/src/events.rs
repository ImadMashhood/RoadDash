//! Renderer/physics-independent authoritative lifecycle contracts.
//!
//! IDs are scoped to a race epoch, never ECS entities or render frames. The
//! bounded journal is a local publisher/consumer contract, not a new wire format.
use crate::AttackSide;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const MAX_RACERS: usize = 64;
pub const EVENT_CAPACITY: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct RacerId(u8);
impl RacerId {
    pub fn new(slot: usize) -> Option<Self> {
        (slot < MAX_RACERS).then_some(Self(slot as u8))
    }
    pub fn slot(self) -> usize {
        usize::from(self.0)
    }
}
impl TryFrom<u8> for RacerId {
    type Error = &'static str;
    fn try_from(slot: u8) -> Result<Self, Self::Error> {
        Self::new(usize::from(slot)).ok_or("racer ID outside bounded roster")
    }
}
impl From<RacerId> for u8 {
    fn from(id: RacerId) -> Self {
        id.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub epoch: u64,
    pub tick: u64,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackId {
    pub epoch: u64,
    pub racer: RacerId,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetId {
    Racer(RacerId),
    /// Simulation-instance identity, valid only within the event's race epoch.
    Npc(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackOutcome {
    Hit { target: TargetId, bike: bool },
    Miss,
    Interrupted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackIntent {
    pub stamp: Stamp,
    pub attack: AttackId,
    pub action: AttackSide,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackResolved {
    pub stamp: Stamp,
    pub attack: AttackId,
    pub outcome: AttackOutcome,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashStarted {
    pub stamp: Stamp,
    pub racer: RacerId,
    pub crash: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryCompleted {
    pub stamp: Stamp,
    pub racer: RacerId,
    pub crash: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RaceFinished {
    pub stamp: Stamp,
    pub racer: RacerId,
    pub elapsed_seconds: f32,
    pub place: u16,
    pub on_foot: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoliceBusted {
    pub stamp: Stamp,
    pub racer: RacerId,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    AttackIntent(AttackIntent),
    AttackResolved(AttackResolved),
    CrashStarted(CrashStarted),
    RecoveryCompleted(RecoveryCompleted),
    RaceFinished(RaceFinished),
    PoliceBusted(PoliceBusted),
}
impl Event {
    pub fn stamp(self) -> Stamp {
        match self {
            Self::AttackIntent(e) => e.stamp,
            Self::AttackResolved(e) => e.stamp,
            Self::CrashStarted(e) => e.stamp,
            Self::RecoveryCompleted(e) => e.stamp,
            Self::RaceFinished(e) => e.stamp,
            Self::PoliceBusted(e) => e.stamp,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
struct RacerState {
    attacks: u64,
    pending: Option<AttackId>,
    crashes: u64,
    recovering: bool,
    finished: bool,
    busted: bool,
}

/// Only the authoritative adapter calls mutators. Per-racer latches survive
/// journal pruning, so delayed duplicates cannot produce a second outcome.
#[derive(Debug)]
pub struct Journal {
    epoch: u64,
    tick: u64,
    sequence: u64,
    racers: [RacerState; MAX_RACERS],
    events: VecDeque<Event>,
}
impl Default for Journal {
    fn default() -> Self {
        Self {
            epoch: 0,
            tick: 0,
            sequence: 0,
            racers: [RacerState::default(); MAX_RACERS],
            events: VecDeque::new(),
        }
    }
}
impl Journal {
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.events.iter()
    }
    pub fn begin_race(&mut self) {
        self.epoch = self.epoch.checked_add(1).expect("race epoch exhausted");
        self.sequence = 0;
        self.racers.fill(RacerState::default());
        self.events.clear();
    }
    pub fn at_tick(&mut self, tick: u64) {
        self.tick = self.tick.max(tick);
    }
    fn stamp(&mut self) -> Stamp {
        self.sequence = self
            .sequence
            .checked_add(1)
            .expect("event sequence exhausted");
        Stamp {
            epoch: self.epoch,
            tick: self.tick,
            sequence: self.sequence,
        }
    }
    fn push(&mut self, event: Event) {
        if self.events.len() == EVENT_CAPACITY {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
    pub fn pending(&self, racer: RacerId) -> Option<AttackId> {
        self.racers[racer.slot()].pending
    }
    pub fn attack(&mut self, racer: RacerId, action: AttackSide) -> Option<AttackId> {
        let state = &mut self.racers[racer.slot()];
        if state.pending.is_some() || state.finished || state.busted {
            return None;
        }
        state.attacks = state.attacks.checked_add(1)?;
        let attack = AttackId {
            epoch: self.epoch,
            racer,
            sequence: state.attacks,
        };
        state.pending = Some(attack);
        let stamp = self.stamp();
        self.push(Event::AttackIntent(AttackIntent {
            stamp,
            attack,
            action,
        }));
        Some(attack)
    }
    pub fn resolve(&mut self, attack: AttackId, outcome: AttackOutcome) -> bool {
        let state = &mut self.racers[attack.racer.slot()];
        if attack.epoch != self.epoch || state.pending != Some(attack) {
            return false;
        }
        state.pending = None;
        let stamp = self.stamp();
        self.push(Event::AttackResolved(AttackResolved {
            stamp,
            attack,
            outcome,
        }));
        true
    }
    pub fn crash(&mut self, racer: RacerId) -> bool {
        if self.racers[racer.slot()].recovering {
            return false;
        }
        if let Some(attack) = self.pending(racer) {
            self.resolve(attack, AttackOutcome::Interrupted);
        }
        let state = &mut self.racers[racer.slot()];
        state.crashes = state
            .crashes
            .checked_add(1)
            .expect("crash sequence exhausted");
        state.recovering = true;
        let crash = state.crashes;
        let stamp = self.stamp();
        self.push(Event::CrashStarted(CrashStarted {
            stamp,
            racer,
            crash,
        }));
        true
    }
    pub fn recovered(&mut self, racer: RacerId) -> bool {
        let state = &mut self.racers[racer.slot()];
        if !state.recovering {
            return false;
        }
        state.recovering = false;
        let crash = state.crashes;
        let stamp = self.stamp();
        self.push(Event::RecoveryCompleted(RecoveryCompleted {
            stamp,
            racer,
            crash,
        }));
        true
    }
    pub fn finish(
        &mut self,
        racer: RacerId,
        elapsed_seconds: f32,
        place: u16,
        on_foot: bool,
    ) -> bool {
        let state = &mut self.racers[racer.slot()];
        if state.finished
            || state.busted
            || !elapsed_seconds.is_finite()
            || elapsed_seconds < 0.
            || place == 0
        {
            return false;
        }
        state.finished = true;
        if let Some(attack) = state.pending {
            self.resolve(attack, AttackOutcome::Interrupted);
        }
        let stamp = self.stamp();
        self.push(Event::RaceFinished(RaceFinished {
            stamp,
            racer,
            elapsed_seconds,
            place,
            on_foot,
        }));
        true
    }
    pub fn bust(&mut self, racer: RacerId) -> bool {
        let state = &mut self.racers[racer.slot()];
        if state.busted || state.finished {
            return false;
        }
        state.busted = true;
        if let Some(attack) = state.pending {
            self.resolve(attack, AttackOutcome::Interrupted);
        }
        let stamp = self.stamp();
        self.push(Event::PoliceBusted(PoliceBusted { stamp, racer }));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn racer() -> RacerId {
        RacerId::new(0).unwrap()
    }
    #[test]
    fn attacks_resolve_once_and_cannot_cross_race_epochs() {
        let mut journal = Journal::default();
        journal.at_tick(4);
        let attack = journal.attack(racer(), AttackSide::Left).unwrap();
        assert!(journal.attack(racer(), AttackSide::Right).is_none());
        assert!(journal.resolve(attack, AttackOutcome::Miss));
        assert!(!journal.resolve(attack, AttackOutcome::Miss));
        let interrupted = journal.attack(racer(), AttackSide::Right).unwrap();
        journal.begin_race();
        let new = journal.attack(racer(), AttackSide::Right).unwrap();
        assert_ne!(new.epoch, interrupted.epoch);
        assert!(!journal.resolve(interrupted, AttackOutcome::Miss));
        assert!(journal.resolve(new, AttackOutcome::Miss));
    }
    #[test]
    fn lifecycle_results_are_per_racer_and_survive_journal_pruning() {
        let mut journal = Journal::default();
        assert!(!journal.recovered(racer()));
        assert!(journal.crash(racer()));
        assert!(!journal.crash(racer()));
        assert!(journal.recovered(racer()));
        assert!(!journal.recovered(racer()));
        assert!(journal.finish(racer(), 10., 1, false));
        let other = RacerId::new(1).unwrap();
        for _ in 0..EVENT_CAPACITY {
            journal.crash(other);
            journal.recovered(other);
        }
        assert_eq!(journal.events().count(), EVENT_CAPACITY);
        assert!(!journal.finish(racer(), 11., 2, false));
        assert!(!journal.bust(racer()));
        assert!(journal.bust(other));
        assert!(!journal.bust(other));
        journal.begin_race();
        assert!(journal.finish(racer(), 12., 2, true));
    }
    #[test]
    fn crash_interrupts_a_pending_attack_and_preserves_episode_identity() {
        let mut journal = Journal::default();
        journal.at_tick(42);
        let attack = journal.attack(racer(), AttackSide::Kick).unwrap();
        assert!(journal.crash(racer()));
        assert!(!journal.resolve(attack, AttackOutcome::Miss));
        assert!(journal.recovered(racer()));
        let events: Vec<_> = journal.events().copied().collect();
        let Event::CrashStarted(crash) = events[2] else {
            panic!("crash")
        };
        let Event::RecoveryCompleted(recovery) = events[3] else {
            panic!("recovery")
        };
        assert_eq!(crash.crash, recovery.crash);
        assert_eq!(crash.stamp.tick, 42);
        assert_eq!(recovery.stamp.sequence, crash.stamp.sequence + 1);
    }
}
