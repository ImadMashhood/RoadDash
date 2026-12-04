//! Persisted voice settings remain readable in offline-only builds.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Activation,
    PushToTalk,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub enabled: bool,
    pub microphone: bool,
    pub mode: Mode,
    pub threshold: f32,
    pub volume: f32,
    pub push_key: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            enabled: true,
            microphone: false,
            mode: Mode::Activation,
            threshold: 0.035,
            volume: 1.,
            push_key: "KeyV".into(),
        }
    }
}

impl Preferences {
    pub fn validate(&self) -> bool {
        (0.005..=0.25).contains(&self.threshold)
            && (0. ..=1.).contains(&self.volume)
            && matches!(self.push_key.as_bytes(), [b'K', b'e', b'y', b'A'..=b'Z'])
    }
}
