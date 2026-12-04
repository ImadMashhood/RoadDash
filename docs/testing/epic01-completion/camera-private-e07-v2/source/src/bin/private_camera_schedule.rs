//! Compile-only external-bin contract; never launched for a native case.
use bevy::prelude::*;
fn main() {
    let mut app = App::new();
    app.init_resource::<road_dash::CameraDecision>();
    app.add_systems(PostUpdate, road_dash::game::camera);
    // No app.run() or app.update(): this target only checks external scheduling visibility.
}
