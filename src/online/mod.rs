//! Online session interface. Lobby state is supplied by the shared service.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnlineMap {
    #[default]
    Metropolis,
    Valley,
    City,
    Hills,
}
impl OnlineMap {
    pub fn label(self) -> &'static str {
        match self {
            Self::Metropolis => "Metropolis",
            Self::Valley => "Valley Run",
            Self::City => "City Run",
            Self::Hills => "Hills",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnlinePhase {
    #[default]
    Offline,
    Connecting,
    Lobby,
    Countdown,
    Racing,
    Results,
    Error,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum OnlineAction {
    Host { public: bool, map: OnlineMap },
    Join { code: String },
    QuickPlay,
    SetMap(OnlineMap),
    Start,
    Leave,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LobbyPlayer {
    pub slot: usize,
    pub name: String,
    pub bot: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LobbyView {
    pub code: String,
    pub public: bool,
    pub host: bool,
    pub map: OnlineMap,
    pub players: Vec<LobbyPlayer>,
    pub countdown: Option<f32>,
}
#[cfg(feature = "netplay")]
impl LobbyView {
    fn valid_for_guest(&self) -> bool {
        let mut slots = std::collections::BTreeSet::new();
        !self.host
            && self.code.len() <= 64
            && self.players.len() == rr_core::online::RACERS
            && self.players.iter().all(|p| {
                p.slot < rr_core::online::RACERS
                    && slots.insert(p.slot)
                    && p.name.len() <= 64
                    && !p.name.chars().any(char::is_control)
            })
            && self
                .countdown
                .is_none_or(|t| t.is_finite() && (0.0..=15.1).contains(&t))
    }
}
#[derive(Resource)]
pub struct Online {
    pub status: String,
    pub voice_status: String,
    pub(crate) voice_mutes: BTreeMap<usize, String>,
    pub endpoint: String,
    pub name: String,
    pub phase: OnlinePhase,
    pub error: Option<String>,
    pub lobby: Option<LobbyView>,
    pub actions: VecDeque<OnlineAction>,
}
impl Default for Online {
    fn default() -> Self {
        Self {
            status: String::new(),
            voice_status: String::new(),
            voice_mutes: BTreeMap::new(),
            endpoint: std::env::var("ROADDASH_SERVER").unwrap_or_else(|_| "0.0.0.0:47654".into()),
            name: std::env::var("ROADDASH_PLAYER_NAME").unwrap_or_else(|_| "Rider".into()),
            phase: OnlinePhase::Offline,
            error: None,
            lobby: None,
            actions: VecDeque::new(),
        }
    }
}

impl Online {
    pub fn voice_muted(&self, slot: usize) -> bool {
        self.voice_mutes.get(&slot).is_some_and(|name| {
            self.lobby.as_ref().is_some_and(|l| {
                l.players
                    .iter()
                    .any(|p| p.slot == slot && !p.bot && p.name == *name)
            })
        })
    }

    pub fn toggle_voice_mute(&mut self, slot: usize) {
        if self.voice_muted(slot) {
            self.voice_mutes.remove(&slot);
        } else if let Some(player) = self
            .lobby
            .as_ref()
            .and_then(|l| l.players.iter().find(|p| p.slot == slot && !p.bot))
        {
            self.voice_mutes.insert(slot, player.name.clone());
        }
    }
}

/// Whether this build includes socket transport, discovery and live voice.
pub const AVAILABLE: bool = cfg!(feature = "netplay");
pub const UNAVAILABLE: &str = "Multiplayer is unavailable in this offline build.";

mod presentation;
mod voice_preferences;
#[derive(Resource, Default)]
pub struct AuthorityInputs(pub BTreeMap<usize, rr_core::online::Input>);
impl AuthorityInputs {
    pub fn get(&self, id: usize) -> Option<rr_core::online::Input> {
        self.0.get(&id).copied()
    }
}
#[derive(Component)]
pub struct TrafficId(pub u32);

#[cfg(feature = "netplay")]
mod transport;
#[cfg(all(feature = "netplay", test))]
pub(crate) use transport::guest_state_for_test;
#[cfg(feature = "netplay")]
pub use transport::{
    NetState, OnlinePlugin, discovery, local_slot, remote_client, replication, simulates,
    verification,
};
#[cfg(feature = "netplay")]
pub(crate) use transport::{has_authority, voice};

#[cfg(not(feature = "netplay"))]
mod offline;
#[cfg(not(feature = "netplay"))]
pub use offline::{
    NetState, OnlinePlugin, local_slot, remote_client, replication, simulates, verification,
};
#[cfg(not(feature = "netplay"))]
pub(crate) use offline::{has_authority, voice};
