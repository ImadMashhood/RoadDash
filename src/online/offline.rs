//! Offline-only adapter. This module cannot create sockets or live voice workers.
use super::*;

#[derive(Resource, Default)]
pub struct NetState {
    pub(crate) local_slot: usize,
    pub(crate) launch: bool,
}

pub struct OnlinePlugin;
impl Plugin for OnlinePlugin {
    fn build(&self, app: &mut App) {
        let mut online = Online::default();
        if std::env::var_os("ROADDASH_ONLINE_BOOT").is_some() {
            online.error = Some(UNAVAILABLE.into());
            online.status = UNAVAILABLE.into();
        }
        app.insert_resource(online)
            .init_resource::<NetState>()
            .init_resource::<AuthorityInputs>()
            .add_systems(
                PreUpdate,
                reject_online_actions
                    .after(crate::frontend::FrontendSet::Input)
                    .before(crate::game::input),
            );
    }
}

fn reject_online_actions(mut online: ResMut<Online>) {
    for action in std::mem::take(&mut online.actions) {
        online.lobby = None;
        online.phase = OnlinePhase::Offline;
        if matches!(action, OnlineAction::Leave) {
            online.error = None;
            online.status.clear();
        } else {
            online.error = Some(UNAVAILABLE.into());
            online.status = UNAVAILABLE.into();
        }
    }
}

pub fn simulates(_state: Option<Res<NetState>>) -> bool {
    true
}
pub(crate) fn has_authority(world: &World) -> bool {
    !remote_client(world.get_resource::<Online>())
}
pub fn local_slot(world: &World) -> usize {
    world
        .get_resource::<NetState>()
        .map_or(0, |state| state.local_slot)
}
pub fn remote_client(online: Option<&Online>) -> bool {
    online.is_some_and(|online| online.lobby.as_ref().is_some_and(|lobby| !lobby.host))
}

pub mod replication {
    pub use crate::online::presentation::NetworkPose;
}
pub(crate) mod voice {
    pub use crate::online::voice_preferences::{Mode, Preferences};
}

/// Keep the command-line API recognizable while rejecting an unavailable mode
/// before constructing an app, opening a window or binding a port.
pub mod verification {
    pub fn run(_host: bool, _endpoint: String, _output: String) {
        eprintln!("{}", super::UNAVAILABLE);
        std::process::exit(2);
    }
    pub fn run_native(_host: bool, _endpoint: String, _output: String) -> bevy::app::AppExit {
        eprintln!("{}", super::UNAVAILABLE);
        bevy::app::AppExit::from_code(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_adapter_rejects_transport_actions_and_keeps_simulation_authoritative() {
        let mut app = App::new();
        app.add_plugins(OnlinePlugin);
        for action in [
            OnlineAction::Host {
                public: false,
                map: OnlineMap::Hills,
            },
            OnlineAction::Join {
                code: "127.0.0.1:9".into(),
            },
            OnlineAction::QuickPlay,
            OnlineAction::Start,
        ] {
            app.world_mut()
                .resource_mut::<Online>()
                .actions
                .push_back(action);
            app.update();
            let online = app.world().resource::<Online>();
            assert_eq!(online.phase, OnlinePhase::Offline);
            assert!(online.lobby.is_none() && online.actions.is_empty());
            assert_eq!(online.error.as_deref(), Some(UNAVAILABLE));
            assert!(has_authority(app.world()));
            assert_eq!(local_slot(app.world()), 0);
        }
        app.world_mut()
            .resource_mut::<Online>()
            .actions
            .push_back(OnlineAction::Leave);
        app.update();
        assert!(app.world().resource::<Online>().error.is_none());
    }
}
