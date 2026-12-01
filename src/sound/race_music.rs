use super::{Muted, mix_gain};
use crate::{
    game::{Phase, Race},
    settings::Preferences,
};
use bevy::{audio::Volume, prelude::*};

const FILE: &str = "Asphalt_Blur_Instrumental_RoFormer.wav";
const GAIN: f32 = 0.32;

#[derive(Resource)]
pub(crate) struct Track(Handle<AudioSource>);

#[derive(Component)]
pub(crate) struct RaceMusic;

pub(crate) fn load(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("local-media")
        .join(FILE);
    match std::fs::read(&path) {
        Ok(bytes) => {
            commands.insert_resource(Track(sources.add(AudioSource {
                bytes: bytes.into(),
            })));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => warn!("Could not load race music from {}: {error}", path.display()),
    }
}

pub(crate) fn update(
    mut commands: Commands,
    track: Option<Res<Track>>,
    race: Res<Race>,
    muted: Res<Muted>,
    preferences: Option<Res<Preferences>>,
    mut playback: Query<(Entity, Option<&mut AudioSink>), With<RaceMusic>>,
) {
    let Some(track) = track else { return };
    let active = race.phase.simulating();
    let master = preferences.as_ref().map_or(1., |p| p.file.master_volume);
    let gain = Volume::Linear(mix_gain(GAIN, master, muted.0));

    if let Ok((entity, sink)) = playback.single_mut() {
        if !active && race.phase != Phase::Paused {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(gain);
            if active {
                sink.play();
            } else {
                sink.pause();
            }
        }
    } else if active {
        commands.spawn((
            Name::new("Asphalt Blur race music"),
            RaceMusic,
            AudioPlayer::new(track.0.clone()),
            PlaybackSettings::LOOP.with_volume(gain),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::PlaybackMode;

    #[test]
    fn race_owns_one_loop_through_countdown_racing_and_pause() {
        let mut app = App::new();
        app.insert_resource(Track(Handle::default()))
            .init_resource::<Race>()
            .init_resource::<Muted>()
            .add_systems(Update, update);
        for (phase, count) in [
            (Phase::Garage, 0),
            (Phase::Countdown, 1),
            (Phase::Racing, 1),
            (Phase::Paused, 1),
            (Phase::Racing, 1),
            (Phase::Finished, 0),
        ] {
            app.world_mut().resource_mut::<Race>().phase = phase;
            app.update();
            let world = app.world_mut();
            let music: Vec<_> = world
                .query_filtered::<&PlaybackSettings, With<RaceMusic>>()
                .iter(world)
                .collect();
            assert_eq!(music.len(), count);
            for settings in music {
                assert!(matches!(settings.mode, PlaybackMode::Loop));
                assert_eq!(settings.volume.to_linear(), GAIN);
            }
        }
    }
}
