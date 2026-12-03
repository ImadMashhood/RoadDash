//! Pure snapshot interpolation; no sockets or authoritative adjudication.
use bevy::prelude::*;
use std::time::Instant;
#[derive(Component)]
pub struct NetworkPose {
    pub(crate) from: Transform,
    pub(crate) to: Transform,
    pub(crate) received: Instant,
}
impl NetworkPose {
    const BLEND_SECONDS: f32 = 0.05;

    pub(crate) fn presentation_velocity(&self) -> Vec3 {
        (self.to.translation - self.from.translation) / Self::BLEND_SECONDS
    }

    pub(crate) fn shown(&self) -> Transform {
        let alpha = (self.received.elapsed().as_secs_f32() / Self::BLEND_SECONDS).clamp(0., 1.);
        Transform {
            translation: self.from.translation.lerp(self.to.translation, alpha),
            rotation: self.from.rotation.slerp(self.to.rotation, alpha),
            scale: self.to.scale,
        }
    }
}
