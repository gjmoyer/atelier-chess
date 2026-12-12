mod ai;
mod audio;
mod backdrop;
mod board;
mod camera;
mod chess;
mod config;
mod game;
mod geometry;
mod input;
mod pieces;
mod record;
mod ui;
mod world;

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{MonitorSelection, PresentMode, WindowPosition, WindowResolution};

use crate::ai::AiPlugin;
use crate::audio::AudioPlugin;
use crate::backdrop::BackdropPlugin;
use crate::board::BoardPlugin;
use crate::camera::{CameraPlugin, CameraRig, MainCamera};
use crate::chess::Color as ChessColor;
use crate::config::ConfigPlugin;
use crate::game::GamePlugin;
use crate::input::InputPlugin;
use crate::pieces::PiecesPlugin;
use crate::record::RecordPlugin;
use crate::ui::{UiPlugin, UiState};
use crate::world::WorldPlugin;

fn asset_root() -> String {
    if let Ok(executable) = std::env::current_exe()
        && let Some(contents) = executable.parent().and_then(|p| p.parent())
    {
        let bundled = contents.join("Resources").join("assets");
        if bundled.exists() {
            return bundled.to_string_lossy().into_owned();
        }
    }
    let local = PathBuf::from("assets");
    if local.exists()
        && let Ok(absolute) = local.canonicalize()
    {
        return absolute.to_string_lossy().into_owned();
    }
    "assets".to_string()
}

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Atelier Chess".into(),
                    resolution: WindowResolution::new(1680, 1050),
                    position: WindowPosition::Centered(MonitorSelection::Primary),
                    present_mode: PresentMode::AutoVsync,
                    resizable: true,
                    resize_constraints: bevy::window::WindowResizeConstraints {
                        min_width: 1360.0,
                        min_height: 900.0,
                        ..default()
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: asset_root(),
                ..default()
            }),
    )
    // Warm dark clear colour (also the camera's below): the first frames
    // presented while shader pipelines compile on a cold launch show this
    // instead of a black window.
    .insert_resource(ClearColor(Color::srgb(0.09, 0.07, 0.055)));

    if std::env::var("ATELIER_SCENES").is_ok() {
        app.add_plugins((InputPlugin, BackdropPlugin, CameraPlugin))
            .init_resource::<SceneSurvey>()
            .add_systems(Update, capture_scenes);
        app.run();
        return;
    }

    app.add_plugins((
        InputPlugin,
        BackdropPlugin,
        CameraPlugin,
        BoardPlugin,
        PiecesPlugin,
        WorldPlugin,
    ));
    // QA storyboards must not read or overwrite the player's real preferences.
    if std::env::var("ATELIER_CAPTURE").is_err() {
        app.add_plugins(ConfigPlugin);
    }
    app.add_plugins((GamePlugin, AiPlugin, AudioPlugin, UiPlugin, RecordPlugin));

    if std::env::var("ATELIER_CAPTURE").is_ok() {
        app.init_resource::<CaptureState>()
            .add_systems(Update, capture_storyboard);
    }

    app.run();
}

#[derive(Resource, Default)]
struct SceneSurvey {
    frame: usize,
    next_at: usize,
    stage: usize,
}

fn capture_scenes(
    mut commands: Commands,
    mut survey: ResMut<SceneSurvey>,
    mut atmosphere: ResMut<backdrop::Atmosphere>,
    mut exit: MessageWriter<AppExit>,
) {
    survey.frame += 1;
    if survey.frame < 70 || survey.frame < survey.next_at {
        return;
    }
    std::fs::create_dir_all("captures/scenes").ok();
    let count = crate::backdrop::SCENES.len();
    let scene_stage = survey.stage / 2;
    let shooting = survey.stage % 2 == 1;
    if scene_stage >= count {
        exit.write(AppExit::Success);
        return;
    }
    if !shooting {
        atmosphere.scene = scene_stage;
        atmosphere.from_scene = scene_stage;
        atmosphere.transition = 0.0;
        survey.next_at = survey.frame + 55;
    } else {
        let name = format!(
            "captures/scenes/{:02}_{}.png",
            scene_stage,
            crate::backdrop::SCENES[scene_stage].short.to_lowercase()
        );
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(name));
        survey.next_at = survey.frame + 25;
    }
    survey.stage += 1;
}

#[derive(Resource, Default)]
struct CaptureState {
    frame: usize,
    stage: usize,
    next_at: usize,
}

// The QA storyboard drives many resources at once; bundling them would
// obscure the staging sequence.
#[allow(clippy::too_many_arguments)]
fn capture_storyboard(
    mut commands: Commands,
    mut state: ResMut<CaptureState>,
    mut atmosphere: ResMut<backdrop::Atmosphere>,
    mut rig: ResMut<CameraRig>,
    mut game: ResMut<game::Game>,
    mut settings: ResMut<game::GameSettings>,
    mut ui: ResMut<UiState>,
    mut exit: MessageWriter<AppExit>,
    camera: Query<(), With<MainCamera>>,
) {
    if camera.is_empty() {
        return;
    }
    state.frame += 1;
    if state.frame == 1 {
        // Keep the storyboard deterministic even if the user's last session
        // left the app on the black side or in a local match.
        settings.side = ChessColor::White;
        settings.opponent = game::Opponent::Atelier;
        settings.level = atelier_engine::Level::Club;
    }
    if state.frame < 90 || state.frame < state.next_at {
        return;
    }
    std::fs::create_dir_all("captures").ok();
    let set_scene = |atmosphere: &mut backdrop::Atmosphere, scene: usize| {
        atmosphere.scene = scene;
        atmosphere.from_scene = scene;
        atmosphere.transition = 0.0;
    };
    let set_camera = |rig: &mut CameraRig, pitch: f32, distance: f32| {
        rig.yaw = 0.0;
        rig.pitch = pitch;
        rig.distance = distance;
        rig.target_yaw = 0.0;
        rig.target_pitch = pitch;
        rig.target_distance = distance;
    };
    match state.stage {
        0 => {
            set_scene(&mut atmosphere, 1);
            set_camera(&mut rig, 0.445, 16.6);
            state.next_at = state.frame + 50;
            state.stage = 1;
        }
        1 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/01_front_alpine.png"));
            state.next_at = state.frame + 40;
            state.stage = 2;
        }
        2 => {
            set_scene(&mut atmosphere, 3);
            ui.settings_open = true;
            state.next_at = state.frame + 70;
            state.stage = 3;
        }
        3 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/02_settings_moss.png"));
            state.next_at = state.frame + 40;
            state.stage = 4;
        }
        4 => {
            ui.settings_open = false;
            set_scene(&mut atmosphere, 2);
            set_camera(&mut rig, 0.445, 16.6);
            state.next_at = state.frame + 65;
            state.stage = 5;
        }
        5 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/03_front_aurora.png"));
            state.next_at = state.frame + 40;
            state.stage = 6;
        }
        6 => {
            set_scene(&mut atmosphere, 1);
            set_camera(&mut rig, 1.50, 18.8);
            state.next_at = state.frame + 70;
            state.stage = 7;
        }
        7 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/04_overhead_alpine.png"));
            state.next_at = state.frame + 40;
            state.stage = 8;
        }
        8 => {
            set_scene(&mut atmosphere, 3);
            set_camera(&mut rig, 0.445, 16.6);
            let b2 = crate::chess::Square::new(1, 1);
            game.selected = Some(b2);
            game.legal_selected = game.position.legal_moves_from(b2);
            state.next_at = state.frame + 55;
            state.stage = 9;
        }
        9 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/05_selected_pawn.png"));
            state.next_at = state.frame + 30;
            state.stage = 10;
        }
        10 => {
            game.selected = None;
            game.legal_selected.clear();
            game.pending_promotion = Some(game::PendingPromotion {
                from: crate::chess::Square::new(4, 1),
                to: crate::chess::Square::new(4, 7),
                color: ChessColor::White,
            });
            state.next_at = state.frame + 40;
            state.stage = 11;
        }
        11 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/06_promotion.png"));
            state.next_at = state.frame + 30;
            state.stage = 12;
        }
        12 => {
            game.pending_promotion = None;
            game.status = crate::chess::GameStatus::Checkmate {
                winner: ChessColor::White,
            };
            ui.gameover_dismissed = false;
            ui.gameover_delay = 1.0;
            state.next_at = state.frame + 40;
            state.stage = 13;
        }
        13 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/07_checkmate.png"));
            state.next_at = state.frame + 25;
            state.stage = 14;
        }
        14 => {
            set_scene(&mut atmosphere, 4);
            set_camera(&mut rig, 0.445, 16.6);
            ui.settings_open = false;
            ui.gameover_dismissed = true;
            ui.gameover_delay = 0.0;
            game.status = crate::chess::GameStatus::Active;
            state.next_at = state.frame + 65;
            state.stage = 15;
        }
        15 => {
            atmosphere.gust = 1.0;
            state.next_at = state.frame + 10;
            state.stage = 16;
        }
        16 => {
            atmosphere.gust = 1.0;
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/08_cherry_blossom.png"));
            state.next_at = state.frame + 25;
            state.stage = 17;
        }
        17 => {
            ui.confirm_new_game = true;
            state.next_at = state.frame + 50;
            state.stage = 18;
        }
        18 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("captures/09_new_game_confirm.png"));
            state.next_at = state.frame + 25;
            state.stage = 19;
        }
        _ => {
            exit.write(AppExit::Success);
        }
    }
}
