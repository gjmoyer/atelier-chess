//! Small, human-readable preferences that survive between sessions.

use std::fs;
use std::path::PathBuf;

use atelier_engine::Level;
use bevy::prelude::*;
use bevy::window::{Monitor, PrimaryWindow, WindowPosition, WindowResized};

use crate::backdrop::Atmosphere;
use crate::camera::CameraRig;
use crate::chess::Color as ChessColor;
use crate::game::{GameSettings, Opponent};

/// The primary window's size and top-left corner, in physical pixels:
/// the units `WindowPosition::At` and `WindowResolution` speak, so a
/// saved window comes back exactly where it was left on this machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct WindowGeometry {
    physical_size: Option<UVec2>,
    physical_position: Option<IVec2>,
}

impl WindowGeometry {
    fn from_parsed(parsed: &ParsedPreferences) -> Self {
        Self {
            physical_size: match (parsed.window_width, parsed.window_height) {
                (Some(width), Some(height)) if width > 0 && height > 0 => {
                    Some(UVec2::new(width, height))
                }
                _ => None,
            },
            physical_position: match (parsed.window_x, parsed.window_y) {
                (Some(x), Some(y)) => Some(IVec2::new(x, y)),
                _ => None,
            },
        }
    }
}

#[derive(Resource, Default)]
struct ConfigCache {
    text: String,
    /// The window's physical size is only trustworthy once the windowing
    /// backend has reported the size it actually created (its first
    /// resize). Until then the saved geometry is written back verbatim,
    /// so a launch never overwrites it with the pre-resize placeholder.
    saved_window: WindowGeometry,
    window_ready: bool,
}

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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ParsedPreferences {
    scene: Option<usize>,
    side: Option<ChessColor>,
    sound: Option<bool>,
    motion: Option<bool>,
    opponent: Option<Opponent>,
    level: Option<Level>,
    overhead: Option<bool>,
    pitch: Option<f32>,
    distance: Option<f32>,
    yaw_offset: Option<f32>,
    window_width: Option<u32>,
    window_height: Option<u32>,
    window_x: Option<i32>,
    window_y: Option<i32>,
}

fn parse_finite(value: &str) -> Option<f32> {
    value
        .parse::<f32>()
        .ok()
        .filter(|number| number.is_finite())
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
            "camera_pitch" => parsed.pitch = parse_finite(value),
            "camera_distance" => parsed.distance = parse_finite(value),
            "camera_yaw" => parsed.yaw_offset = parse_finite(value),
            "window_width" => parsed.window_width = value.parse::<u32>().ok().filter(|w| *w > 0),
            "window_height" => parsed.window_height = value.parse::<u32>().ok().filter(|h| *h > 0),
            "window_x" => parsed.window_x = value.parse::<i32>().ok(),
            "window_y" => parsed.window_y = value.parse::<i32>().ok(),
            _ => {}
        }
    }
    parsed
}

#[allow(clippy::too_many_arguments)]
fn format_preferences(
    scene: usize,
    side: ChessColor,
    sound: bool,
    motion: bool,
    overhead: bool,
    opponent: Opponent,
    level: Level,
    pitch: f32,
    distance: f32,
    yaw_offset: f32,
    window: WindowGeometry,
) -> String {
    // The window and camera lines are appended after the originals, so a
    // settings file written by an older build upgrades in place: the
    // loader keeps honouring `view=` whenever no pitch was saved.
    let mut text = format!(
        "scene={}\nside={}\nsound={}\nmotion={}\nview={}\nopponent={}\nlevel={}\n\
         camera_pitch={:.3}\ncamera_distance={:.3}\ncamera_yaw={:.3}\n",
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
        pitch,
        distance,
        yaw_offset,
    );
    if let Some(size) = window.physical_size {
        text.push_str(&format!(
            "window_width={}\nwindow_height={}\n",
            size.x, size.y
        ));
    }
    if let Some(position) = window.physical_position {
        text.push_str(&format!(
            "window_x={}\nwindow_y={}\n",
            position.x, position.y
        ));
    }
    text
}

fn load_preferences(
    mut atmosphere: ResMut<Atmosphere>,
    mut settings: ResMut<GameSettings>,
    mut camera: ResMut<CameraRig>,
    mut cache: ResMut<ConfigCache>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
) {
    let Some(path) = config_path() else {
        return;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    cache.text = text.clone();
    let parsed = parse_preferences(&text);
    cache.saved_window = WindowGeometry::from_parsed(&parsed);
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
    // A saved tilt/zoom/orbit overrides the classic-overhead preset
    // field by field: files from before these lines existed keep the
    // preset behaviour above, a hand-trimmed file keeps the rest.
    if parsed.pitch.is_some() || parsed.distance.is_some() || parsed.yaw_offset.is_some() {
        let pitch = parsed.pitch.unwrap_or(camera.target_pitch);
        let distance = parsed.distance.unwrap_or(camera.target_distance);
        let yaw_offset = parsed.yaw_offset.unwrap_or_else(|| camera.yaw_offset());
        camera.restore_orbit(pitch, distance, yaw_offset);
    }

    restore_window(&cache.saved_window, &monitors, &mut windows);
}

/// Put the primary window back where it was left. A remembered corner
/// that no connected screen covers any more (the docked monitor is
/// gone) is dropped, leaving the window centred as it would be on a
/// first launch rather than stranded off-screen.
fn restore_window(
    saved: &WindowGeometry,
    monitors: &Query<&Monitor>,
    windows: &mut Query<&mut Window, With<PrimaryWindow>>,
) {
    if saved.physical_size.is_none() && saved.physical_position.is_none() {
        return;
    }
    let screens: Vec<(IVec2, UVec2)> = monitors
        .iter()
        .map(|monitor| (monitor.physical_position, monitor.physical_size()))
        .collect();
    for mut window in windows.iter_mut() {
        if let Some(size) = saved.physical_size {
            window.resolution.set_physical_resolution(size.x, size.y);
        }
        if let Some(position) = saved.physical_position
            && position_on_known_screen(position, &screens)
        {
            window.position = WindowPosition::At(position);
        }
    }
}

fn position_on_known_screen(position: IVec2, screens: &[(IVec2, UVec2)]) -> bool {
    // With no screen reported yet there is nothing to check against;
    // trust the saved corner rather than dropping it.
    screens.is_empty()
        || screens.iter().any(|&(origin, size)| {
            let (x, y) = (i64::from(position.x), i64::from(position.y));
            x >= i64::from(origin.x)
                && x < i64::from(origin.x) + i64::from(size.x)
                && y >= i64::from(origin.y)
                && y < i64::from(origin.y) + i64::from(size.y)
        })
}

fn persist_preferences(
    atmosphere: Res<Atmosphere>,
    settings: Res<GameSettings>,
    camera: Res<CameraRig>,
    mut cache: ResMut<ConfigCache>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    mut resized: MessageReader<WindowResized>,
) {
    // Until the backend reports the size it created the window at, the
    // component still carries the creation request, whose physical
    // pixels are not yet the real ones on a scaled display. Keep
    // writing back the geometry the loader restored (or none) until
    // the first resize settles it; from then on the live window is
    // authoritative, through every drag and move.
    let mut window_geometry = cache.saved_window;
    if let Ok((entity, window)) = windows.single() {
        if resized.read().any(|event| event.window == entity) {
            cache.window_ready = true;
        }
        if cache.window_ready {
            window_geometry = WindowGeometry {
                physical_size: Some(window.resolution.physical_size()),
                physical_position: match window.position {
                    WindowPosition::At(position) => Some(position),
                    _ => None,
                },
            };
        }
    } else {
        // No window to attribute resizes to; drain anyway so stale
        // messages do not linger for the next reader.
        for _ in resized.read() {}
    }
    let text = format_preferences(
        atmosphere.scene,
        settings.side,
        settings.sound,
        atmosphere.motion,
        camera.is_overhead(),
        settings.opponent,
        settings.level,
        camera.target_pitch,
        camera.target_distance,
        camera.yaw_offset(),
        window_geometry,
    );
    if text == cache.text {
        return;
    }
    let Some(path) = config_path() else {
        return;
    };
    let temporary = path.with_extension("tmp");
    if fs::write(&temporary, &text).is_ok() && fs::rename(&temporary, &path).is_ok() {
        cache.text = text;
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
            1.250,
            18.800,
            0.400,
            WindowGeometry {
                physical_size: Some(UVec2::new(3360, 2100)),
                physical_position: Some(IVec2::new(-120, 200)),
            },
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
                pitch: Some(1.250),
                distance: Some(18.800),
                yaw_offset: Some(0.400),
                window_width: Some(3360),
                window_height: Some(2100),
                window_x: Some(-120),
                window_y: Some(200),
            }
        );
        assert_eq!(
            WindowGeometry::from_parsed(&parse_preferences(&text)),
            WindowGeometry {
                physical_size: Some(UVec2::new(3360, 2100)),
                physical_position: Some(IVec2::new(-120, 200)),
            }
        );
    }

    #[test]
    fn malformed_preferences_are_tolerated() {
        let parsed = parse_preferences(
            "scene=notanumber\nside=sideways\nsound=\nlevel=grandmaster\nview=sideways\n\
             camera_pitch=up\ncamera_distance=inf\ncamera_yaw=NaN\n\
             window_width=-5\nwindow_height=0\nwindow_x=1.5\nwindow_y=\nunknown=1\nnoequals\n",
        );
        assert_eq!(parsed.scene, None);
        assert_eq!(parsed.side, Some(ChessColor::White));
        assert_eq!(parsed.sound, Some(true));
        assert_eq!(parsed.level, Some(Level::Club));
        assert_eq!(parsed.overhead, Some(false));
        assert_eq!(parsed.pitch, None);
        assert_eq!(parsed.distance, None);
        assert_eq!(parsed.yaw_offset, None);
        assert_eq!(parsed.window_width, None);
        assert_eq!(parsed.window_height, None);
        assert_eq!(parsed.window_x, None);
        assert_eq!(parsed.window_y, None);
    }

    #[test]
    fn a_window_corner_must_land_on_a_connected_screen() {
        let screens = [
            (IVec2::new(0, 0), UVec2::new(1920, 1080)),
            (IVec2::new(-1920, 0), UVec2::new(1920, 1080)),
        ];
        assert!(position_on_known_screen(IVec2::new(100, 100), &screens));
        assert!(position_on_known_screen(IVec2::new(-1900, 0), &screens));
        assert!(!position_on_known_screen(IVec2::new(1920, 0), &screens));
        // No screen reported yet: nothing to check against.
        assert!(position_on_known_screen(IVec2::new(500, 2000), &[]));
    }
}
