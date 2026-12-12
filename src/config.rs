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

/// Preferences parsed from `settings.conf`; `None` means "keep the default".
/// Unknown values fall back forgivingly, exactly as the loader always has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ParsedPreferences {
    scene: Option<usize>,
    side: Option<ChessColor>,
    sound: Option<bool>,
    motion: Option<bool>,
    opponent: Option<Opponent>,
    level: Option<Level>,
    overhead: Option<bool>,
}

fn parse_preferences(text: &str) -> ParsedPreferences {
    let mut parsed = ParsedPreferences::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "scene" => parsed.scene = value.parse::<usize>().ok(),
            "side" => {
                parsed.side = Some(if value == "black" {
                    ChessColor::Black
                } else {
                    ChessColor::White
                })
            }
            "sound" => parsed.sound = Some(value != "0"),
            "motion" => parsed.motion = Some(value != "0"),
            "opponent" => {
                parsed.opponent = Some(if value == "local" {
                    Opponent::Local
                } else {
                    Opponent::Atelier
                })
            }
            "level" => {
                parsed.level = Some(match value {
                    "studio" => Level::Studio,
                    "master" => Level::Master,
                    _ => Level::Club,
                })
            }
            "view" => parsed.overhead = Some(value == "overhead"),
            _ => {}
        }
    }
    parsed
}

fn format_preferences(
    scene: usize,
    side: ChessColor,
    sound: bool,
    motion: bool,
    overhead: bool,
    opponent: Opponent,
    level: Level,
) -> String {
    format!(
        "scene={}\nside={}\nsound={}\nmotion={}\nview={}\nopponent={}\nlevel={}\n",
        scene,
        match side {
            ChessColor::White => "white",
            ChessColor::Black => "black",
        },
        if sound { 1 } else { 0 },
        if motion { 1 } else { 0 },
        if overhead { "overhead" } else { "classic" },
        if opponent == Opponent::Local {
            "local"
        } else {
            "atelier"
        },
        match level {
            Level::Studio => "studio",
            Level::Club => "club",
            Level::Master => "master",
        },
    )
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
    let parsed = parse_preferences(&text);
    if let Some(scene) = parsed.scene {
        atmosphere.scene = scene.min(crate::backdrop::SCENES.len() - 1);
        atmosphere.from_scene = atmosphere.scene;
        atmosphere.transition = 0.0;
    }
    if let Some(side) = parsed.side {
        settings.side = side;
        camera.set_side(side);
        camera.yaw = camera.target_yaw;
    }
    if let Some(sound) = parsed.sound {
        settings.sound = sound;
    }
    if let Some(motion) = parsed.motion {
        atmosphere.set_motion(motion);
    }
    if let Some(opponent) = parsed.opponent {
        settings.opponent = opponent;
    }
    if let Some(level) = parsed.level {
        settings.level = level;
    }
    if let Some(overhead) = parsed.overhead {
        camera.set_overhead(overhead);
        camera.pitch = camera.target_pitch;
        camera.distance = camera.target_distance;
    }
}

fn persist_preferences(
    atmosphere: Res<Atmosphere>,
    settings: Res<GameSettings>,
    camera: Res<CameraRig>,
    mut cache: ResMut<ConfigCache>,
) {
    let text = format_preferences(
        atmosphere.scene,
        settings.side,
        settings.sound,
        atmosphere.motion,
        camera.is_overhead(),
        settings.opponent,
        settings.level,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip() {
        let text = format_preferences(
            3,
            ChessColor::Black,
            false,
            true,
            true,
            Opponent::Local,
            Level::Master,
        );
        assert_eq!(
            parse_preferences(&text),
            ParsedPreferences {
                scene: Some(3),
                side: Some(ChessColor::Black),
                sound: Some(false),
                motion: Some(true),
                opponent: Some(Opponent::Local),
                level: Some(Level::Master),
                overhead: Some(true),
            }
        );
    }

    #[test]
    fn malformed_preferences_are_tolerated() {
        let parsed = parse_preferences(
            "scene=notanumber\nside=sideways\nsound=\nlevel=grandmaster\nview=sideways\nunknown=1\nnoequals\n",
        );
        assert_eq!(parsed.scene, None);
        assert_eq!(parsed.side, Some(ChessColor::White));
        assert_eq!(parsed.sound, Some(true));
        assert_eq!(parsed.level, Some(Level::Club));
        assert_eq!(parsed.overhead, Some(false));
    }
}
