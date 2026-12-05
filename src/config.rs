//! Small, human-readable preferences that survive between sessions.

use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;

use crate::backdrop::Atmosphere;
use crate::camera::CameraRig;
use crate::chess::Color as ChessColor;
use crate::game::GameSettings;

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

fn config_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let dir = PathBuf::from(home).join("Library/Application Support/Atelier Chess");
    fs::create_dir_all(&dir).ok()?;
    Some(dir.join("settings.conf"))
}

fn load_preferences(
    mut atmosphere: ResMut<Atmosphere>,
    mut settings: ResMut<GameSettings>,
    mut camera: ResMut<CameraRig>,
) {
    let Some(path) = config_path() else {
        return;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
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
                atmosphere.motion = value.trim() != "0";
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
        "scene={}\nside={}\nsound={}\nmotion={}\nview={}\n",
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
    );
    if text == cache.0 {
        return;
    }
    let Some(path) = config_path() else {
        return;
    };
    if fs::write(path, &text).is_ok() {
        cache.0 = text;
    }
}
