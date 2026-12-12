//! The design studio: atmosphere tiles, side / opponent / level /
//! camera choices, the motion switch, and their sync systems.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use super::*;

pub(super) fn spawn_settings(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let layer = commands
        .spawn((
            SettingsLayer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    commands.entity(root).add_child(layer);

    let scrim = commands
        .spawn((
            SettingsScrim,
            Button,
            UiActionComponent(UiAction::CloseSettings),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.022, 0.018, 0.0)),
        ))
        .id();
    commands.entity(layer).add_child(scrim);

    let panel = commands
        .spawn((
            SettingsPanel,
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                right: Val::Px(-440.0),
                width: Val::Px(440.0),
                height: Val::Percent(100.0),
                padding: UiRect::new(Val::Px(30.0), Val::Px(30.0), Val::Px(24.0), Val::Px(18.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                border: UiRect::left(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.075, 0.066, 0.055, 0.995)),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.25)),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.46),
                Val::Px(-8.0),
                Val::Px(0.0),
                Val::Px(0.0),
                Val::Px(48.0),
            ),
        ))
        .id();
    commands.entity(layer).add_child(panel);

    let header = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            ..default()
        },
    );
    let heading = add_node(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        },
    );
    add_text(
        commands,
        heading,
        &assets.sans_bold,
        "DESIGN STUDIO",
        8.5,
        gold(),
    );
    add_text(
        commands,
        heading,
        &assets.serif,
        "The Atelier",
        30.0,
        cream(),
    );
    let close = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::CloseSettings),
            ButtonTone {
                normal: Color::NONE,
                hover: Color::srgba(0.96, 0.91, 0.82, 0.08),
                press: Color::srgba(0.96, 0.91, 0.82, 0.13),
            },
            Node {
                width: Val::Px(34.0),
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .id();
    commands.entity(header).add_child(close);
    add_icon(
        commands,
        close,
        &assets.close,
        13.0,
        cream().with_alpha(0.8),
    );

    add_text(
        commands,
        panel,
        &assets.serif_italic,
        "Set the scene. Choose your opponent.",
        14.0,
        muted(),
    );
    add_divider(commands, panel, false, 1.0, 0.11);

    add_section_label(commands, panel, &assets.sans_bold, "SCENE");
    let grid = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(12.0),
            row_gap: Val::Px(10.0),
            ..default()
        },
    );
    for (index, scene) in SCENES.iter().enumerate() {
        spawn_scene_tile(commands, assets, grid, index, scene.name, scene.thumbnail);
    }
    let caption = add_text(commands, panel, &assets.serif_italic, "", 14.0, muted());
    commands.entity(caption).insert(SceneCaption);

    add_divider(commands, panel, false, 1.0, 0.11);
    add_section_label(commands, panel, &assets.sans_bold, "YOUR SIDE");
    let side_caption = add_text(
        commands,
        panel,
        &assets.sans,
        "White opens every game. You sit on the chosen side.",
        10.0,
        muted(),
    );
    commands.entity(side_caption).insert(SideCaption);
    let side_row = add_segmented_row(commands, assets, panel);
    add_side_choice(
        commands,
        assets,
        side_row,
        ChessColor::White,
        "White",
        UiAction::SetSide(ChessColor::White),
    );
    add_side_choice(
        commands,
        assets,
        side_row,
        ChessColor::Black,
        "Black",
        UiAction::SetSide(ChessColor::Black),
    );

    add_divider(commands, panel, false, 1.0, 0.11);
    add_section_label(commands, panel, &assets.sans_bold, "OPPONENT");
    let opponent_caption = add_text(
        commands,
        panel,
        &assets.sans,
        "Play against the atelier or share the board.",
        10.0,
        muted(),
    );
    commands.entity(opponent_caption).insert(OpponentCaption);
    let opponent_row = add_segmented_row(commands, assets, panel);
    add_opponent_choice(commands, assets, opponent_row, Opponent::Local, "Local");
    add_opponent_choice(commands, assets, opponent_row, Opponent::Atelier, "Atelier");

    add_divider(commands, panel, false, 1.0, 0.11);
    add_section_label(commands, panel, &assets.sans_bold, "SKILL");
    let level_caption = add_text(
        commands,
        panel,
        &assets.sans,
        "How deeply the atelier thinks.",
        10.0,
        muted(),
    );
    commands.entity(level_caption).insert(LevelCaption);
    let level_row = add_segmented_row(commands, assets, panel);
    for level in [Level::Studio, Level::Club, Level::Master] {
        add_level_choice(commands, assets, level_row, level);
    }

    add_section_label(commands, panel, &assets.sans_bold, "CAMERA");
    add_text(
        commands,
        panel,
        &assets.sans,
        "Orbit freely for a closer look at the turning wood.",
        10.0,
        muted(),
    );
    let camera_row = add_segmented_row(commands, assets, panel);
    add_camera_choice(commands, assets, camera_row, false, "Classic");
    add_camera_choice(commands, assets, camera_row, true, "Overhead");

    add_divider(commands, panel, false, 1.0, 0.11);
    spawn_motion_row(commands, assets, panel);

    add_node(
        commands,
        panel,
        Node {
            flex_grow: 1.0,
            ..default()
        },
    );

    let new_game = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::NewGame),
            ButtonTone {
                normal: gold(),
                hover: Color::srgb(0.88, 0.75, 0.50),
                press: Color::srgb(0.72, 0.58, 0.35),
            },
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(46.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(8.0),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(gold()),
        ))
        .id();
    commands.entity(panel).add_child(new_game);
    add_icon(commands, new_game, &assets.restart, 15.0, ink());
    add_text(
        commands,
        new_game,
        &assets.sans_bold,
        "Start a New Game",
        11.0,
        ink(),
    );
}

fn spawn_scene_tile(
    commands: &mut Commands,
    assets: &UiAssets,
    parent: Entity,
    index: usize,
    name: &str,
    thumbnail: &str,
) {
    let tile = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::SetScene(index)),
            SceneTile(index),
            Node {
                width: Val::Px(112.0),
                height: Val::Px(84.0),
                padding: UiRect::all(Val::Px(2.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(tile);

    let image = add_node(
        commands,
        tile,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(62.0),
            ..default()
        },
    );
    commands
        .entity(image)
        .insert(ImageNode::new(assets.scene_thumbs[index].clone()));
    let label = add_text(commands, tile, &assets.sans_medium, name, 10.0, muted());
    commands.entity(label).insert(SceneLabel(index));
    let check = commands
        .spawn((
            SceneCheck(index),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(6.0),
                right: Val::Px(6.0),
                width: Val::Px(14.0),
                height: Val::Px(14.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    commands.entity(tile).add_child(check);
    add_icon(commands, check, &assets.check, 12.0, cream());
    let _ = thumbnail;
}

fn add_segmented_row(commands: &mut Commands, assets: &UiAssets, parent: Entity) -> Entity {
    let _ = assets;
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(42.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.028, 0.023, 0.35)),
            BorderColor::all(Color::srgba(0.96, 0.91, 0.82, 0.08)),
        ))
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn add_side_choice(
    commands: &mut Commands,
    assets: &UiAssets,
    parent: Entity,
    color: ChessColor,
    label: &str,
    action: UiAction,
) {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(action),
            SideButton(color),
            Node {
                flex_grow: 1.0,
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(7.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let dot = commands
        .spawn((
            Node {
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(if color == ChessColor::White {
                ivory_piece()
            } else {
                walnut_piece()
            }),
            BorderColor::all(Color::srgba(0.96, 0.91, 0.82, 0.25)),
        ))
        .id();
    commands.entity(button).add_child(dot);
    let text = add_text(
        commands,
        button,
        &assets.sans_medium,
        label,
        10.5,
        cream().with_alpha(0.72),
    );
    commands.entity(text).insert(SideLabel(color));
}

fn add_opponent_choice(
    commands: &mut Commands,
    assets: &UiAssets,
    parent: Entity,
    opponent: Opponent,
    label: &str,
) {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::SetOpponent(opponent)),
            OpponentButton(opponent),
            Node {
                flex_grow: 1.0,
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let text = add_text(
        commands,
        button,
        &assets.sans_medium,
        label,
        10.5,
        cream().with_alpha(0.72),
    );
    commands.entity(text).insert(OpponentLabel(opponent));
}

fn add_level_choice(commands: &mut Commands, assets: &UiAssets, parent: Entity, level: Level) {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::SetLevel(level)),
            LevelButton(level),
            Node {
                flex_grow: 1.0,
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let text = add_text(
        commands,
        button,
        &assets.sans_medium,
        level.label(),
        10.0,
        cream().with_alpha(0.72),
    );
    commands.entity(text).insert(LevelLabel(level));
}

fn add_camera_choice(
    commands: &mut Commands,
    assets: &UiAssets,
    parent: Entity,
    overhead: bool,
    label: &str,
) {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::SetOverhead(overhead)),
            CameraButton(overhead),
            Node {
                flex_grow: 1.0,
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let text = add_text(
        commands,
        button,
        &assets.sans_medium,
        label,
        10.5,
        cream().with_alpha(0.72),
    );
    commands.entity(text).insert(CameraLabel(overhead));
}

fn spawn_motion_row(commands: &mut Commands, assets: &UiAssets, parent: Entity) {
    let row = add_node(
        commands,
        parent,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    );
    let words = add_node(
        commands,
        row,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            ..default()
        },
    );
    add_text(
        commands,
        words,
        &assets.sans_medium,
        "Ambient motion",
        11.5,
        cream().with_alpha(0.85),
    );
    add_text(
        commands,
        words,
        &assets.sans,
        "Let the light and water breathe",
        10.0,
        faint(),
    );

    let switch = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::ToggleMotion),
            MotionSwitch,
            Node {
                width: Val::Px(42.0),
                height: Val::Px(23.0),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.28)),
        ))
        .id();
    commands.entity(row).add_child(switch);
    let knob = commands
        .spawn((
            MotionKnob,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(3.0),
                top: Val::Px(2.0),
                width: Val::Px(17.0),
                height: Val::Px(17.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(gold()),
        ))
        .id();
    commands.entity(switch).add_child(knob);
}

// ------------------------------------------------------- settings animation

#[allow(clippy::type_complexity)]
pub(super) fn animate_settings_panel(
    time: Res<Time>,
    mut ui: ResMut<UiState>,
    mut layer: Query<&mut Visibility, (With<SettingsLayer>, Without<SettingsScrim>)>,
    mut panel: Query<&mut Node, (With<SettingsPanel>, Without<SettingsScrim>)>,
    mut scrim: Query<
        (&mut BackgroundColor, &mut Visibility),
        (With<SettingsScrim>, Without<SettingsLayer>),
    >,
) {
    let target = if ui.settings_open { 1.0 } else { 0.0 };
    let speed = 7.5;
    ui.settings_anim += (target - ui.settings_anim) * (1.0 - (-speed * time.delta_secs()).exp());
    if (target - ui.settings_anim).abs() < 0.002 {
        ui.settings_anim = target;
    }
    let visible = ui.settings_anim > 0.002 || ui.settings_open;
    for mut visibility in &mut layer {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (_, mut visibility) in &mut scrim {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let eased = ui.settings_anim * ui.settings_anim * (3.0 - 2.0 * ui.settings_anim);
    for mut node in &mut panel {
        node.right = Val::Px(-440.0 * (1.0 - eased));
    }
    for (mut color, _) in &mut scrim {
        color.0 = Color::srgba(0.025, 0.022, 0.018, 0.56 * eased);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_settings(
    atmosphere: Res<Atmosphere>,
    settings: Res<GameSettings>,
    rig: Res<CameraRig>,
    mut tiles: Query<
        (
            &SceneTile,
            Option<&Hovered>,
            Option<&Pressed>,
            &mut BorderColor,
            &mut BackgroundColor,
        ),
        (
            Without<SideButton>,
            Without<CameraButton>,
            Without<MotionSwitch>,
            Without<MotionKnob>,
        ),
    >,
    mut scene_labels: Query<
        (&SceneLabel, &mut TextColor),
        (Without<SideLabel>, Without<CameraLabel>),
    >,
    mut checks: Query<(&SceneCheck, &mut Visibility)>,
    mut side_buttons: Query<
        (
            &SideButton,
            Option<&Hovered>,
            Option<&Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<SceneTile>,
            Without<CameraButton>,
            Without<MotionSwitch>,
            Without<MotionKnob>,
        ),
    >,
    mut side_labels: Query<
        (&SideLabel, &mut TextColor),
        (Without<SceneLabel>, Without<CameraLabel>),
    >,
    mut camera_buttons: Query<
        (
            &CameraButton,
            Option<&Hovered>,
            Option<&Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<SceneTile>,
            Without<SideButton>,
            Without<MotionSwitch>,
            Without<MotionKnob>,
        ),
    >,
    mut camera_labels: Query<
        (&CameraLabel, &mut TextColor),
        (Without<SceneLabel>, Without<SideLabel>),
    >,
    mut switches: Query<
        &mut BackgroundColor,
        (
            With<MotionSwitch>,
            Without<SceneTile>,
            Without<SideButton>,
            Without<CameraButton>,
            Without<MotionKnob>,
        ),
    >,
    mut knobs: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<MotionKnob>,
            Without<SceneTile>,
            Without<SideButton>,
            Without<CameraButton>,
            Without<MotionSwitch>,
        ),
    >,
) {
    for (tile, hovered, pressed, mut border, mut background) in &mut tiles {
        let active = tile.0 == atmosphere.scene;
        let hover = pressed.is_some() || hovered.is_some_and(|h| h.get());
        *border = BorderColor::all(if active {
            gold()
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.35)
        } else {
            Color::srgba(0.96, 0.91, 0.82, 0.08)
        });
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.10)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.04)
        } else {
            Color::NONE
        };
    }
    for (label, mut color) in &mut scene_labels {
        color.0 = if label.0 == atmosphere.scene {
            gold()
        } else {
            muted()
        };
    }
    for (check, mut visibility) in &mut checks {
        *visibility = if check.0 == atmosphere.scene {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (button, hovered, pressed, mut background, mut border) in &mut side_buttons {
        let active = button.0 == settings.side;
        let hover = pressed.is_some() || hovered.is_some_and(|h| h.get());
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        });
    }
    for (label, mut color) in &mut side_labels {
        color.0 = if label.0 == settings.side {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for (button, hovered, pressed, mut background, mut border) in &mut camera_buttons {
        let active = button.0 == rig.is_overhead();
        let hover = pressed.is_some() || hovered.is_some_and(|h| h.get());
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        });
    }
    for (label, mut color) in &mut camera_labels {
        color.0 = if label.0 == rig.is_overhead() {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for mut color in &mut switches {
        color.0 = if atmosphere.motion {
            gold_soft()
        } else {
            Color::srgba(0.96, 0.91, 0.82, 0.04)
        };
    }
    for (mut node, mut color) in &mut knobs {
        node.left = Val::Px(if atmosphere.motion { 21.0 } else { 3.0 });
        color.0 = if atmosphere.motion {
            gold()
        } else {
            Color::srgba(0.96, 0.91, 0.82, 0.35)
        };
    }
}

pub(super) fn sync_scene_caption(
    atmosphere: Res<Atmosphere>,
    mut captions: Query<&mut Text, With<SceneCaption>>,
) {
    let scene = &SCENES[atmosphere.scene.min(SCENES.len() - 1)];
    let string = format!("{} — {}", scene.name, scene.caption);
    for mut caption in &mut captions {
        if caption.0 != string {
            caption.0 = string.clone();
        }
    }
}

/// The level applies to the Atelier's next search immediately, even
/// mid-game; the match record, however, keeps the level the game started
/// at. The caption says so plainly.
fn level_caption_text(is_local: bool, level: Level) -> String {
    if is_local {
        "The level waits until you play the atelier.".to_string()
    } else {
        format!(
            "{}. Applies at once; the ledger keeps the level this game started at.",
            level.blurb()
        )
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_opponent_level(
    settings: Res<GameSettings>,
    mut opponent_buttons: Query<
        (
            &OpponentButton,
            Option<&Hovered>,
            Option<&Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<LevelButton>,
            Without<SceneTile>,
            Without<SideButton>,
            Without<CameraButton>,
            Without<MotionSwitch>,
            Without<MotionKnob>,
        ),
    >,
    mut level_buttons: Query<
        (
            &LevelButton,
            Option<&Hovered>,
            Option<&Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<OpponentButton>,
            Without<SceneTile>,
            Without<SideButton>,
            Without<CameraButton>,
            Without<MotionSwitch>,
            Without<MotionKnob>,
        ),
    >,
    mut opponent_labels: Query<
        (&OpponentLabel, &mut TextColor),
        (
            Without<LevelLabel>,
            Without<SceneLabel>,
            Without<SideLabel>,
            Without<CameraLabel>,
        ),
    >,
    mut level_labels: Query<
        (&LevelLabel, &mut TextColor),
        (
            Without<OpponentLabel>,
            Without<SceneLabel>,
            Without<SideLabel>,
            Without<CameraLabel>,
        ),
    >,
    mut opponent_caption: Query<
        &mut Text,
        (
            With<OpponentCaption>,
            Without<LevelCaption>,
            Without<SideCaption>,
        ),
    >,
    mut level_caption: Query<
        &mut Text,
        (
            With<LevelCaption>,
            Without<OpponentCaption>,
            Without<SideCaption>,
        ),
    >,
    mut side_caption: Query<
        &mut Text,
        (
            With<SideCaption>,
            Without<OpponentCaption>,
            Without<LevelCaption>,
        ),
    >,
) {
    for (button, hovered, pressed, mut background, mut border) in &mut opponent_buttons {
        let active = button.0 == settings.opponent;
        let hover = pressed.is_some() || hovered.is_some_and(|h| h.get());
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        });
    }
    for (label, mut color) in &mut opponent_labels {
        color.0 = if label.0 == settings.opponent {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for (button, hovered, pressed, mut background, mut border) in &mut level_buttons {
        let active = button.0 == settings.level;
        let hover = pressed.is_some() || hovered.is_some_and(|h| h.get());
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        });
    }
    for (label, mut color) in &mut level_labels {
        color.0 = if label.0 == settings.level {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }

    let opponent_string = if settings.is_local() {
        "Two humans, one board."
    } else {
        "Play against the atelier."
    };
    for mut text in &mut opponent_caption {
        if text.0 != opponent_string {
            text.0 = opponent_string.to_string();
        }
    }
    let level_string = level_caption_text(settings.is_local(), settings.level);
    for mut text in &mut level_caption {
        if text.0 != level_string {
            text.0 = level_string.clone();
        }
    }
    let side_string = if settings.is_local() {
        "White opens every game. The board is shared; the side sets the view."
    } else {
        "White opens every game. Changing sides starts a new match."
    };
    for mut text in &mut side_caption {
        if text.0 != side_string {
            text.0 = side_string.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_caption_states_the_ledger_rule() {
        let caption = level_caption_text(false, Level::Club);
        assert!(caption.contains("ledger keeps the level this game started at"));
        assert!(level_caption_text(true, Level::Club).contains("waits until"));
    }
}
