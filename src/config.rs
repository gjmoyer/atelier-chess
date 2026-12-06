//! Small, human-readable preferences that survive between sessions.

use std::fs;
use std::path::PathBuf;

use atelier_engine::Level;
use bevy::prelude::*;

use crate::backdrop::Atmosphere;
use crate::camera::CameraRig;
use crate::chess::Color as ChessColor;
use crate::game::{GameSettings, Opponent};

#[derive(Resource, Default)]
struct ConfigCache(String);

pub struct ConfigPlugin;

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConfigCache>()
            .add_systems(Startup, load_preferences)
            .add_systems(Update, persist_preferences);
    }
}

pub(crate) fn config_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let dir = PathBuf::from(home).join("Library/Application Support/Atelier Chess");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn config_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.conf"))
}

fn load_preferences(
    mut atmosphere: ResMut<Atmosphere>,
    mut settings: ResMut<GameSettings>,
    mut camera: ResMut<CameraRig>,
    mut cache: ResMut<ConfigCache>,
) {
    let Some(path) = config_path() else {
        return;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    cache.0 = text.clone();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "scene" => {
                if let Ok(value) = value.trim().parse::<usize>() {
                    atmosphere.scene = value.min(crate::backdrop::SCENES.len() - 1);
                    atmosphere.from_scene = atmosphere.scene;
                    atmosphere.transition = 0.0;
                }
            }
            "side" => {
                let side = if value.trim() == "black" {
                    ChessColor::Black
                } else {
                    ChessColor::White
                };
                settings.side = side;
                camera.set_side(side);
                camera.yaw = camera.target_yaw;
            }
            "sound" => {
                settings.sound = value.trim() != "0";
            }
            "motion" => {
                atmosphere.set_motion(value.trim() != "0");
            }
            "opponent" => {
                settings.opponent = if value.trim() == "local" {
                    Opponent::Local
                } else {
                    Opponent::Atelier
                };
            }
            "level" => {
                settings.level = match value.trim() {
                    "studio" => Level::Studio,
                    "master" => Level::Master,
                    _ => Level::Club,
                };
            }
            "view" => {
                camera.set_overhead(value.trim() == "overhead");
                camera.pitch = camera.target_pitch;
                camera.distance = camera.target_distance;
            }
            _ => {}
        }
    }
}

fn persist_preferences(
    atmosphere: Res<Atmosphere>,
    settings: Res<GameSettings>,
    camera: Res<CameraRig>,
    mut cache: ResMut<ConfigCache>,
) {
    let text = format!(
        "scene={}\nside={}\nsound={}\nmotion={}\nview={}\nopponent={}\nlevel={}\n",
        atmosphere.scene,
        match settings.side {
            ChessColor::White => "white",
            ChessColor::Black => "black",
        },
        if settings.sound { 1 } else { 0 },
        if atmosphere.motion { 1 } else { 0 },
        if camera.is_overhead() {
            "overhead"
        } else {
            "classic"
        },
        if settings.opponent == Opponent::Local {
            "local"
        } else {
            "atelier"
        },
        match settings.level {
            Level::Studio => "studio",
            Level::Club => "club",
            Level::Master => "master",
        },
    );
    if text == cache.0 {
        return;
    }
    let Some(path) = config_path() else {
        return;
    };
    let temporary = path.with_extension("tmp");
    if fs::write(&temporary, &text).is_ok() && fs::rename(&temporary, &path).is_ok() {
        cache.0 = text;
    }
}
