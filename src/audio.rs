//! Hand-synthesized wooden clicks and quiet chimes.

use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;

use crate::game::GameSettings;

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Select,
    Place,
    Capture,
    Check,
    Finish,
    Ui,
}

#[derive(Resource, Default)]
pub struct SfxQueue(pub Vec<Sfx>);

#[derive(Resource)]
struct SfxAssets {
    select: Handle<AudioSource>,
    place: Handle<AudioSource>,
    capture: Handle<AudioSource>,
    check: Handle<AudioSource>,
    finish: Handle<AudioSource>,
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .add_systems(Startup, setup_sfx)
            .add_systems(Update, play_sfx);
    }
}

fn setup_sfx(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SfxAssets {
        select: asset_server.load("sounds/select.wav"),
        place: asset_server.load("sounds/place.wav"),
        capture: asset_server.load("sounds/capture.wav"),
        check: asset_server.load("sounds/check.wav"),
        finish: asset_server.load("sounds/finish.wav"),
    });
}

fn play_sfx(
    mut commands: Commands,
    assets: Res<SfxAssets>,
    settings: Res<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    if queue.0.is_empty() {
        return;
    }
    let enabled = settings.sound;
    for cue in queue.0.drain(..) {
        if !enabled {
            continue;
        }
        let (handle, volume) = match cue {
            Sfx::Select => (assets.select.clone(), 0.25),
            Sfx::Ui => (assets.select.clone(), 0.18),
            Sfx::Place => (assets.place.clone(), 0.65),
            Sfx::Capture => (assets.capture.clone(), 0.75),
            Sfx::Check => (assets.check.clone(), 0.46),
            Sfx::Finish => (assets.finish.clone(), 0.52),
        };
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(volume),
                ..default()
            },
        ));
    }
}
