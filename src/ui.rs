//! The atelier's interface: a restrained glass HUD, a design studio for the
//! atmosphere, and a match view that stays out of the board's way.

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, UiScale};
use bevy::window::PrimaryWindow;

use atelier_engine::Level;

use crate::ai::AiStatus;
use crate::audio::{Sfx, SfxQueue};
use crate::backdrop::{Atmosphere, SCENES};
use crate::camera::CameraRig;
use crate::chess::{Color as ChessColor, GameStatus, Kind, Piece};
use crate::game::{Game, GameRequests, GameSettings, Opponent};
use crate::record::{LEVELS, MatchRecord, Outcome};

// --------------------------------------------------------------------- theme

fn cream() -> Color {
    Color::srgb(0.955, 0.925, 0.860)
}
fn muted() -> Color {
    Color::srgba(0.94, 0.90, 0.82, 0.58)
}
fn faint() -> Color {
    Color::srgba(0.94, 0.90, 0.82, 0.34)
}
fn gold() -> Color {
    Color::srgb(0.824, 0.675, 0.420)
}
fn gold_soft() -> Color {
    Color::srgba(0.824, 0.675, 0.420, 0.18)
}
fn ink() -> Color {
    Color::srgb(0.105, 0.090, 0.070)
}
fn glass(alpha: f32) -> Color {
    Color::srgba(0.075, 0.066, 0.055, alpha)
}
fn glass_border() -> Color {
    Color::srgba(0.96, 0.91, 0.82, 0.13)
}
fn ivory_piece() -> Color {
    Color::srgb(0.90, 0.85, 0.73)
}
fn walnut_piece() -> Color {
    Color::srgb(0.54, 0.34, 0.22)
}
fn capture_glyph(color: ChessColor) -> Color {
    match color {
        ChessColor::White => ivory_piece(),
        ChessColor::Black => Color::srgb(0.79, 0.59, 0.40),
    }
}
fn capture_chip_bg(color: ChessColor) -> Color {
    match color {
        ChessColor::White => Color::srgba(0.96, 0.91, 0.82, 0.055),
        ChessColor::Black => Color::srgba(0.83, 0.61, 0.40, 0.075),
    }
}
fn capture_chip_border(color: ChessColor) -> Color {
    match color {
        ChessColor::White => Color::srgba(0.96, 0.91, 0.82, 0.11),
        ChessColor::Black => Color::srgba(0.85, 0.66, 0.45, 0.15),
    }
}
fn capture_index(color: ChessColor) -> usize {
    match color {
        ChessColor::White => 0,
        ChessColor::Black => 1,
    }
}
fn danger() -> Color {
    Color::srgb(0.92, 0.52, 0.40)
}

fn shadow_panel() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.34),
        Val::Px(0.0),
        Val::Px(18.0),
        Val::Px(0.0),
        Val::Px(38.0),
    )
}

// --------------------------------------------------------------------- data

#[derive(Resource, Clone)]
struct UiAssets {
    serif: Handle<Font>,
    serif_medium: Handle<Font>,
    serif_italic: Handle<Font>,
    sans: Handle<Font>,
    sans_medium: Handle<Font>,
    sans_bold: Handle<Font>,
    symbols: Handle<Font>,
    gear: Handle<Image>,
    eye: Handle<Image>,
    close: Handle<Image>,
    undo: Handle<Image>,
    restart: Handle<Image>,
    volume: Handle<Image>,
    mute: Handle<Image>,
    check: Handle<Image>,
    scene_thumbs: Vec<Handle<Image>>,
}

#[derive(Resource)]
pub struct UiState {
    pub settings_open: bool,
    pub settings_anim: f32,
    pub gameover_dismissed: bool,
    pub gameover_delay: f32,
    last_history_len: usize,
    last_captured: [Vec<Kind>; 2],
    capture_anim: f32,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            settings_open: false,
            settings_anim: 0.0,
            gameover_dismissed: false,
            gameover_delay: 0.0,
            last_history_len: usize::MAX,
            last_captured: [Vec::new(), Vec::new()],
            capture_anim: 0.0,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    ToggleView,
    ToggleSound,
    OpenSettings,
    CloseSettings,
    SetScene(usize),
    SetSide(ChessColor),
    SetOpponent(Opponent),
    SetLevel(Level),
    SetOverhead(bool),
    ToggleMotion,
    NewGame,
    Undo,
    DismissGameOver,
    Promote(Kind),
}

#[derive(Component, Clone, Copy)]
struct ButtonTone {
    normal: Color,
    hover: Color,
    press: Color,
}

#[derive(Component)]
struct UiRoot;

#[derive(Component)]
struct TurnLabel;

#[derive(Component)]
struct TurnDot;

#[derive(Component)]
struct TurnPill;

#[derive(Component)]
struct AmbientHint;

#[derive(Component)]
struct PlayerRow(ChessColor);

#[derive(Component)]
struct PlayerName(ChessColor);

#[derive(Component)]
struct ActiveBar(ChessColor);

#[derive(Component)]
struct ActiveRail(ChessColor);

#[derive(Component)]
struct YouChip(ChessColor);

#[derive(Component)]
struct AiChip(ChessColor);

#[derive(Component)]
struct MatchModeLabel;

#[derive(Component)]
struct CapturedLabel(ChessColor);

#[derive(Component)]
struct ScoreLabel(ChessColor);

#[derive(Component)]
struct CapturePanel;

#[derive(Component)]
struct CaptureGrid(ChessColor);

#[derive(Component)]
struct CaptureCount(ChessColor);

#[derive(Component)]
struct CaptureAdvantage;

#[derive(Component)]
struct CaptureChip(ChessColor);

#[derive(Component)]
struct CaptureAppear {
    elapsed: f32,
}

#[derive(Component)]
struct MoveList;

#[derive(Component)]
struct MoveMeta;

#[derive(Component)]
struct RecordRow(Level);

#[derive(Component)]
struct RecordLevelLabel(Level);

#[derive(Component)]
struct RecordCount {
    level: Level,
    outcome: Outcome,
}

#[derive(Component)]
struct RecordTotal;

#[derive(Component)]
struct ViewLabel;

#[derive(Component)]
struct SoundLabel;

#[derive(Component)]
struct SoundIcon;

#[derive(Component)]
struct SceneTile(usize);

#[derive(Component)]
struct SceneLabel(usize);

#[derive(Component)]
struct SceneCheck(usize);

#[derive(Component)]
struct SceneCaption;

#[derive(Component)]
struct SideButton(ChessColor);

#[derive(Component)]
struct SideLabel(ChessColor);

#[derive(Component)]
struct SideCaption;

#[derive(Component)]
struct OpponentButton(Opponent);

#[derive(Component)]
struct OpponentLabel(Opponent);

#[derive(Component)]
struct OpponentCaption;

#[derive(Component)]
struct LevelButton(Level);

#[derive(Component)]
struct LevelLabel(Level);

#[derive(Component)]
struct LevelCaption;

#[derive(Component)]
struct CameraButton(bool);

#[derive(Component)]
struct CameraLabel(bool);

#[derive(Component)]
struct MotionSwitch;

#[derive(Component)]
struct MotionKnob;

#[derive(Component)]
struct SettingsLayer;

#[derive(Component)]
struct SettingsScrim;

#[derive(Component)]
struct SettingsPanel;

#[derive(Component)]
struct GameOverLayer;

#[derive(Component)]
struct GameOverTitle;

#[derive(Component)]
struct UndoButton;

#[derive(Component)]
struct GameOverSubtitle;

#[derive(Component)]
struct PromotionLayer;

#[derive(Component)]
struct PromotionTitle;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiState>()
            .add_systems(Startup, setup_ui)
            .add_systems(
                Update,
                (
                    adapt_ui_scale,
                    handle_ui_actions,
                    animate_settings_panel,
                    animate_capture_panel,
                    sync_undo_button,
                    paint_generic_buttons,
                    sync_topbar,
                    sync_players,
                    sync_record,
                    sync_capture_meta,
                    sync_capture_grid,
                    sync_turn,
                    sync_ambient_hint,
                    sync_move_list,
                    sync_settings,
                    sync_opponent_level,
                    sync_promotion,
                    sync_game_over,
                    sync_scene_caption,
                    animate_capture_chips,
                )
                    .chain(),
            );
    }
}

// ------------------------------------------------------------------- helpers

fn add_node(commands: &mut Commands, parent: Entity, node: Node) -> Entity {
    let id = commands.spawn(node).id();
    commands.entity(parent).add_child(id);
    id
}

fn add_text(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    content: impl Into<String>,
    size: f32,
    color: Color,
) -> Entity {
    add_text_styled(
        commands,
        parent,
        font,
        content,
        size,
        color,
        Node::default(),
        None,
    )
}

fn add_text_styled(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    content: impl Into<String>,
    size: f32,
    color: Color,
    node: Node,
    layout: Option<TextLayout>,
) -> Entity {
    let mut entity = commands.spawn((
        Text::new(content),
        TextFont {
            font: font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
        node,
    ));
    if let Some(layout) = layout {
        entity.insert(layout);
    }
    let id = entity.id();
    commands.entity(parent).add_child(id);
    id
}

fn add_text_center(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    content: impl Into<String>,
    size: f32,
    color: Color,
    node: Node,
) -> Entity {
    add_text_styled(
        commands,
        parent,
        font,
        content,
        size,
        color,
        node,
        Some(TextLayout::new_with_justify(JustifyText::Center)),
    )
}

fn add_icon(
    commands: &mut Commands,
    parent: Entity,
    image: &Handle<Image>,
    size: f32,
    color: Color,
) -> Entity {
    let id = commands
        .spawn((
            ImageNode {
                image: image.clone(),
                color,
                ..default()
            },
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
        ))
        .id();
    commands.entity(parent).add_child(id);
    id
}

fn add_icon_button(
    commands: &mut Commands,
    parent: Entity,
    icon: &Handle<Image>,
    label: &str,
    font: &Handle<Font>,
    action: UiAction,
    width: f32,
) -> (Entity, Entity, Entity) {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(action),
            ButtonTone {
                normal: Color::NONE,
                hover: Color::srgba(0.96, 0.91, 0.82, 0.075),
                press: Color::srgba(0.96, 0.91, 0.82, 0.12),
            },
            Node {
                width: Val::Px(width),
                height: Val::Px(42.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(8.0),
                padding: UiRect::horizontal(Val::Px(10.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(21.0)),
            BackgroundColor(Color::NONE),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let icon_entity = add_icon(commands, button, icon, 16.0, cream().with_alpha(0.82));
    let label_entity = add_text(
        commands,
        button,
        font,
        label,
        11.5,
        cream().with_alpha(0.82),
    );
    (button, icon_entity, label_entity)
}

fn add_divider(
    commands: &mut Commands,
    parent: Entity,
    vertical: bool,
    extent: f32,
    alpha: f32,
) -> Entity {
    if vertical {
        let id = add_node(
            commands,
            parent,
            Node {
                width: Val::Px(1.0),
                height: Val::Px(extent),
                margin: UiRect::horizontal(Val::Px(3.0)),
                ..default()
            },
        );
        commands
            .entity(id)
            .insert(BackgroundColor(Color::srgba(0.96, 0.91, 0.82, alpha)));
        id
    } else {
        let id = add_node(
            commands,
            parent,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(1.0),
                margin: UiRect::vertical(Val::Px(4.0)),
                ..default()
            },
        );
        commands
            .entity(id)
            .insert(BackgroundColor(Color::srgba(0.96, 0.91, 0.82, alpha)));
        id
    }
}

fn add_panel(commands: &mut Commands, parent: Entity, width: f32, padding: f32) -> Entity {
    let id = commands
        .spawn((
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(width),
                padding: UiRect::all(Val::Px(padding)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.075, 0.066, 0.055, 1.0)),
            BorderColor(glass_border()),
            BorderRadius::all(Val::Px(18.0)),
            shadow_panel(),
        ))
        .id();
    commands.entity(parent).add_child(id);
    // A fine highlight along the top edge.
    let shine = add_node(
        commands,
        id,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(18.0),
            right: Val::Px(18.0),
            top: Val::Px(0.0),
            height: Val::Px(1.0),
            ..default()
        },
    );
    commands
        .entity(shine)
        .insert(BackgroundColor(Color::srgba(1.0, 0.96, 0.87, 0.16)));
    id
}

fn add_section_label(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    label: &str,
) -> Entity {
    add_text(commands, parent, font, label, 9.0, gold())
}

// Bevy does not allow two `Node` components, so the helper above uses a
// wrapper component type defined here only to keep the action typing clear.
#[derive(Component, Clone, Copy)]
struct UiActionComponent(pub UiAction);

// --------------------------------------------------------------------- build

fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    let assets = UiAssets {
        serif: asset_server.load("fonts/CormorantGaramond-SemiBold.ttf"),
        serif_medium: asset_server.load("fonts/CormorantGaramond-Medium.ttf"),
        serif_italic: asset_server.load("fonts/CormorantGaramond-Italic.ttf"),
        sans: asset_server.load("fonts/Manrope-Regular.ttf"),
        sans_medium: asset_server.load("fonts/Manrope-Medium.ttf"),
        sans_bold: asset_server.load("fonts/Manrope-SemiBold.ttf"),
        symbols: asset_server.load("fonts/NotoSansSymbols2-Regular.ttf"),
        gear: asset_server.load("icons/gear.png"),
        eye: asset_server.load("icons/eye.png"),
        close: asset_server.load("icons/close.png"),
        undo: asset_server.load("icons/undo.png"),
        restart: asset_server.load("icons/restart.png"),
        volume: asset_server.load("icons/volume.png"),
        mute: asset_server.load("icons/mute.png"),
        check: asset_server.load("icons/check.png"),
        scene_thumbs: SCENES
            .iter()
            .map(|scene| asset_server.load(scene.thumbnail))
            .collect(),
    };
    commands.insert_resource(assets.clone());

    let root = commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .id();

    spawn_brand(&mut commands, &assets, root);
    spawn_topbar(&mut commands, &assets, root);
    spawn_player_panel(&mut commands, &assets, root);
    spawn_capture_panel(&mut commands, &assets, root);
    spawn_record_panel(&mut commands, &assets, root);
    spawn_move_panel(&mut commands, &assets, root);
    spawn_turn_pill(&mut commands, &assets, root);
    spawn_settings(&mut commands, &assets, root);
    spawn_game_over(&mut commands, &assets, root);
    spawn_promotion(&mut commands, &assets, root);
}

fn spawn_brand(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let brand = commands
        .spawn((
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(44.0),
                top: Val::Px(32.0),
                padding: UiRect::new(Val::Px(9.0), Val::Px(15.0), Val::Px(7.0), Val::Px(7.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(11.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(glass(0.38)),
            BorderColor(Color::srgba(0.96, 0.91, 0.82, 0.10)),
            BorderRadius::all(Val::Px(25.0)),
        ))
        .id();
    commands.entity(root).add_child(brand);

    let badge = commands
        .spawn((
            Node {
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.07, 0.06, 0.6)),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.55)),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(brand).add_child(badge);
    add_text(commands, badge, &assets.symbols, "\u{265e}", 21.0, gold());

    let words = add_node(
        commands,
        brand,
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            ..default()
        },
    );
    add_text(commands, words, &assets.sans_bold, "ATELIER", 9.0, gold());
    add_text(commands, words, &assets.serif, "Chess", 26.0, cream());
}

fn spawn_topbar(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let bar = commands
        .spawn((
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(44.0),
                top: Val::Px(32.0),
                height: Val::Px(54.0),
                padding: UiRect::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(glass(0.58)),
            BorderColor(glass_border()),
            BorderRadius::all(Val::Px(27.0)),
            shadow_panel(),
        ))
        .id();
    commands.entity(root).add_child(bar);

    let (_, _, view_label) = add_icon_button(
        commands,
        bar,
        &assets.eye,
        "Classic",
        &assets.sans_medium,
        UiAction::ToggleView,
        102.0,
    );
    commands.entity(view_label).insert(ViewLabel);
    add_divider(commands, bar, true, 22.0, 0.11);
    let (_, sound_icon, sound_label) = add_icon_button(
        commands,
        bar,
        &assets.volume,
        "Sound",
        &assets.sans_medium,
        UiAction::ToggleSound,
        92.0,
    );
    commands.entity(sound_icon).insert(SoundIcon);
    commands.entity(sound_label).insert(SoundLabel);
    add_divider(commands, bar, true, 22.0, 0.11);
    let _ = add_icon_button(
        commands,
        bar,
        &assets.gear,
        "Settings",
        &assets.sans_medium,
        UiAction::OpenSettings,
        104.0,
    );
}

fn spawn_player_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let panel = add_panel(commands, root, 306.0, 16.0);
    commands.entity(panel).insert((Node {
        position_type: PositionType::Absolute,
        left: Val::Px(44.0),
        bottom: Val::Px(40.0),
        width: Val::Px(306.0),
        min_height: Val::Px(198.0),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(10.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    },));

    let header = add_node(
        commands,
        panel,
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            width: Val::Percent(100.0),
            margin: UiRect::bottom(Val::Px(2.0)),
            ..default()
        },
    );
    add_text(commands, header, &assets.sans_bold, "PLAYERS", 9.5, gold());
    let match_mode = add_text(commands, header, &assets.sans, "VS ATELIER", 9.0, faint());
    commands.entity(match_mode).insert(MatchModeLabel);

    for color in [ChessColor::White, ChessColor::Black] {
        spawn_player_row(commands, assets, panel, color);
    }

    let footer = add_node(
        commands,
        panel,
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(2.0)),
            ..default()
        },
    );
    add_text(
        commands,
        footer,
        &assets.sans,
        "White always moves first",
        10.0,
        faint(),
    );
    add_text(
        commands,
        footer,
        &assets.serif_italic,
        "a quiet game",
        15.0,
        muted(),
    );
}

fn spawn_player_row(commands: &mut Commands, assets: &UiAssets, parent: Entity, color: ChessColor) {
    let row = commands
        .spawn((
            Interaction::default(),
            PlayerRow(color),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::new(Val::Px(12.0), Val::Px(10.0), Val::Px(9.0), Val::Px(9.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(12.0)),
        ))
        .id();
    commands.entity(parent).add_child(row);
    let rail = commands
        .spawn((
            ActiveRail(color),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(10.0),
                bottom: Val::Px(10.0),
                width: Val::Px(2.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(row).add_child(rail);

    let swatch_bg = match color {
        ChessColor::White => ivory_piece(),
        ChessColor::Black => walnut_piece(),
    };
    let swatch = commands
        .spawn((
            Node {
                width: Val::Px(24.0),
                height: Val::Px(24.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(swatch_bg),
            BorderColor(Color::srgba(0.98, 0.94, 0.84, 0.35)),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(row).add_child(swatch);

    let info = add_node(
        commands,
        row,
        Node {
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            ..default()
        },
    );
    let name_row = add_node(
        commands,
        info,
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        },
    );
    let name = add_text(
        commands,
        name_row,
        &assets.serif_medium,
        if color == ChessColor::White {
            "White"
        } else {
            "Black"
        },
        20.0,
        cream(),
    );
    commands.entity(name).insert(PlayerName(color));

    let chip = commands
        .spawn((
            YouChip(color),
            Node {
                padding: UiRect::new(Val::Px(5.0), Val::Px(5.0), Val::Px(2.0), Val::Px(2.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.35)),
            BorderRadius::all(Val::Px(5.0)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(name_row).add_child(chip);
    add_text(commands, chip, &assets.sans_bold, "YOU", 7.0, gold());

    let ai_chip = commands
        .spawn((
            AiChip(color),
            Node {
                padding: UiRect::new(Val::Px(5.0), Val::Px(5.0), Val::Px(2.0), Val::Px(2.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.82, 0.70, 0.48, 0.10)),
            BorderColor(Color::srgba(0.82, 0.70, 0.48, 0.28)),
            BorderRadius::all(Val::Px(5.0)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(name_row).add_child(ai_chip);
    add_text(commands, ai_chip, &assets.sans_bold, "ATELIER", 7.0, gold());

    let captured = add_text(
        commands,
        info,
        &assets.symbols,
        "",
        17.0,
        if color == ChessColor::White {
            Color::srgb(0.80, 0.63, 0.45)
        } else {
            Color::srgb(0.91, 0.86, 0.75)
        },
    );
    commands.entity(captured).insert(CapturedLabel(color));

    let right = add_node(
        commands,
        row,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(2.0),
            ..default()
        },
    );
    let score = add_text(commands, right, &assets.sans_medium, "", 11.5, gold());
    commands.entity(score).insert(ScoreLabel(color));
    let turn_mark = commands
        .spawn((
            ActiveBar(color),
            Node {
                width: Val::Px(18.0),
                height: Val::Px(2.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(right).add_child(turn_mark);
}

fn spawn_capture_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let panel = add_panel(commands, root, 204.0, 16.0);
    commands.entity(panel).insert(CapturePanel);
    commands.entity(panel).insert(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(-280.0),
        top: Val::Px(150.0),
        width: Val::Px(204.0),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(10.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    });

    let header = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
    );
    let titles = add_node(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(1.0),
            ..default()
        },
    );
    add_text(commands, titles, &assets.sans_bold, "CAPTURED", 8.5, gold());
    add_text(
        commands,
        titles,
        &assets.serif_italic,
        "The fallen",
        12.5,
        muted(),
    );

    let badge = commands
        .spawn((
            Node {
                padding: UiRect::new(Val::Px(6.0), Val::Px(6.0), Val::Px(3.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.24)),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .id();
    commands.entity(header).add_child(badge);
    let advantage = add_text(commands, badge, &assets.sans_bold, "EVEN", 8.0, faint());
    commands.entity(advantage).insert(CaptureAdvantage);

    add_divider(commands, panel, false, 1.0, 0.10);
    spawn_capture_section(commands, assets, panel, ChessColor::Black);
    add_divider(commands, panel, false, 1.0, 0.10);
    spawn_capture_section(commands, assets, panel, ChessColor::White);
}

fn spawn_capture_section(
    commands: &mut Commands,
    assets: &UiAssets,
    panel: Entity,
    captured_color: ChessColor,
) {
    let section = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            ..default()
        },
    );
    let header = add_node(
        commands,
        section,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
    );
    let label = add_node(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        },
    );
    let swatch = commands
        .spawn((
            Node {
                width: Val::Px(6.0),
                height: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(if captured_color == ChessColor::White {
                ivory_piece()
            } else {
                walnut_piece()
            }),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(label).add_child(swatch);
    let caption = if captured_color == ChessColor::White {
        "TAKEN BY BLACK"
    } else {
        "TAKEN BY WHITE"
    };
    add_text(commands, label, &assets.sans_bold, caption, 8.0, muted());
    let count = add_text(commands, header, &assets.sans_medium, "0", 9.0, faint());
    commands.entity(count).insert(CaptureCount(captured_color));

    let grid = commands
        .spawn((
            CaptureGrid(captured_color),
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(36.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .id();
    commands.entity(section).add_child(grid);
    spawn_capture_empty(commands, assets, grid);
}

fn spawn_capture_empty(commands: &mut Commands, assets: &UiAssets, grid: Entity) {
    let wrap = add_node(
        commands,
        grid,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(36.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    );
    add_text(
        commands,
        wrap,
        &assets.serif_italic,
        "Nothing taken",
        12.5,
        faint(),
    );
}

fn spawn_record_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let panel = add_panel(commands, root, 312.0, 16.0);
    commands.entity(panel).insert(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(44.0),
        top: Val::Px(150.0),
        width: Val::Px(312.0),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    });

    let header = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
    );
    let title = add_node(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(1.0),
            ..default()
        },
    );
    add_text(
        commands,
        title,
        &assets.sans_bold,
        "MATCH RECORD",
        9.5,
        gold(),
    );
    add_text(
        commands,
        title,
        &assets.serif_medium,
        "The Record",
        24.0,
        cream(),
    );
    add_text(commands, header, &assets.sans, "VS ATELIER", 9.0, faint());

    add_divider(commands, panel, false, 1.0, 0.10);

    let table = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        },
    );
    let headings = add_node(
        commands,
        table,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(14.0),
            padding: UiRect::horizontal(Val::Px(6.0)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        },
    );
    add_text_styled(
        commands,
        headings,
        &assets.sans_bold,
        "LEVEL",
        8.0,
        faint(),
        Node {
            flex_grow: 1.0,
            ..default()
        },
        None,
    );
    for label in ["WON", "LOST", "DRAWN"] {
        add_text_center(
            commands,
            headings,
            &assets.sans_bold,
            label,
            8.0,
            faint(),
            Node {
                width: Val::Px(44.0),
                ..default()
            },
        );
    }
    for level in LEVELS {
        spawn_record_row(commands, assets, table, level);
    }

    add_divider(commands, panel, false, 1.0, 0.10);
    let total = add_text(commands, panel, &assets.serif_italic, "", 12.5, muted());
    commands.entity(total).insert(RecordTotal);
}

fn spawn_record_row(commands: &mut Commands, assets: &UiAssets, parent: Entity, level: Level) {
    let row = commands
        .spawn((
            RecordRow(level),
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(26.0),
                padding: UiRect::horizontal(Val::Px(6.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .id();
    commands.entity(parent).add_child(row);

    let label = add_text_styled(
        commands,
        row,
        &assets.serif_medium,
        level.label(),
        15.0,
        cream().with_alpha(0.78),
        Node {
            flex_grow: 1.0,
            ..default()
        },
        None,
    );
    commands.entity(label).insert(RecordLevelLabel(level));

    for outcome in [Outcome::Win, Outcome::Loss, Outcome::Draw] {
        let count = add_text_center(
            commands,
            row,
            &assets.sans_bold,
            "0",
            12.0,
            faint(),
            Node {
                width: Val::Px(44.0),
                ..default()
            },
        );
        commands
            .entity(count)
            .insert(RecordCount { level, outcome });
    }
}

fn spawn_move_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let panel = add_panel(commands, root, 312.0, 16.0);
    commands.entity(panel).insert(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(44.0),
        bottom: Val::Px(40.0),
        width: Val::Px(312.0),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(10.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    });

    let header = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
    );
    let title_col = add_node(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(1.0),
            ..default()
        },
    );
    add_text(
        commands,
        title_col,
        &assets.sans_bold,
        "MOVE LEDGER",
        9.5,
        gold(),
    );
    add_text(
        commands,
        title_col,
        &assets.serif_medium,
        "The Game",
        24.0,
        cream(),
    );
    let meta = add_text(commands, header, &assets.sans, "Ready", 10.0, faint());
    commands.entity(meta).insert(MoveMeta);

    let list = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(158.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(5.0),
            overflow: Overflow::clip_y(),
            ..default()
        },
    );
    commands.entity(list).insert(MoveList);

    add_divider(commands, panel, false, 1.0, 0.10);
    let buttons = add_node(
        commands,
        panel,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        },
    );
    let undo = spawn_small_button(
        commands,
        assets,
        buttons,
        &assets.undo,
        "Undo",
        UiAction::Undo,
    );
    commands.entity(undo).insert(UndoButton);
    spawn_small_button(
        commands,
        assets,
        buttons,
        &assets.restart,
        "New Game",
        UiAction::NewGame,
    );
}

fn spawn_small_button(
    commands: &mut Commands,
    assets: &UiAssets,
    parent: Entity,
    icon: &Handle<Image>,
    label: &str,
    action: UiAction,
) -> Entity {
    let button = commands
        .spawn((
            Button,
            UiActionComponent(action),
            ButtonTone {
                normal: Color::srgba(0.96, 0.91, 0.82, 0.045),
                hover: Color::srgba(0.824, 0.675, 0.420, 0.16),
                press: Color::srgba(0.824, 0.675, 0.420, 0.24),
            },
            Node {
                flex_grow: 1.0,
                height: Val::Px(34.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.96, 0.91, 0.82, 0.045)),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .id();
    commands.entity(parent).add_child(button);
    add_icon(commands, button, icon, 13.0, cream().with_alpha(0.66));
    add_text(
        commands,
        button,
        &assets.sans_medium,
        label,
        10.5,
        cream().with_alpha(0.78),
    );
    button
}

fn spawn_turn_pill(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let column = add_node(
        commands,
        root,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(26.0),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            ..default()
        },
    );
    let pill = commands
        .spawn((
            Interaction::default(),
            TurnPill,
            Node {
                height: Val::Px(39.0),
                padding: UiRect::horizontal(Val::Px(15.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(glass(0.78)),
            BorderColor(glass_border()),
            BorderRadius::all(Val::Px(20.0)),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.28),
                Val::Px(0.0),
                Val::Px(8.0),
                Val::Px(0.0),
                Val::Px(20.0),
            ),
        ))
        .id();
    commands.entity(column).add_child(pill);
    let dot = commands
        .spawn((
            TurnDot,
            Node {
                width: Val::Px(7.0),
                height: Val::Px(7.0),
                ..default()
            },
            BackgroundColor(cream()),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(pill).add_child(dot);
    let label = add_text(
        commands,
        pill,
        &assets.sans_bold,
        "WHITE TO MOVE",
        11.5,
        cream(),
    );
    commands.entity(label).insert(TurnLabel);
    let hint = add_text(
        commands,
        column,
        &assets.sans,
        "DRAG TO ORBIT   ·   SCROLL TO ZOOM",
        9.5,
        Color::srgba(0.96, 0.92, 0.84, 0.52),
    );
    commands.entity(hint).insert(AmbientHint);
}

// ------------------------------------------------------------------ settings

fn spawn_settings(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
            Interaction::default(),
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
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.25)),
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderRadius::MAX,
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
                ..default()
            },
            BackgroundColor(gold()),
            BorderRadius::all(Val::Px(10.0)),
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(10.0)),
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
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.028, 0.023, 0.35)),
            BorderColor(Color::srgba(0.96, 0.91, 0.82, 0.08)),
            BorderRadius::all(Val::Px(12.0)),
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .id();
    commands.entity(parent).add_child(button);
    let dot = commands
        .spawn((
            Node {
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(if color == ChessColor::White {
                ivory_piece()
            } else {
                walnut_piece()
            }),
            BorderColor(Color::srgba(0.96, 0.91, 0.82, 0.25)),
            BorderRadius::MAX,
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(8.0)),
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(8.0)),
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
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor(Color::NONE),
            BorderRadius::all(Val::Px(8.0)),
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
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.28)),
            BorderRadius::MAX,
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
                ..default()
            },
            BackgroundColor(gold()),
            BorderRadius::MAX,
        ))
        .id();
    commands.entity(switch).add_child(knob);
}

// ---------------------------------------------------------------- game over

fn spawn_game_over(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let layer = commands
        .spawn((
            GameOverLayer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    commands.entity(root).add_child(layer);

    let scrim = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::DismissGameOver),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.022, 0.018, 0.60)),
        ))
        .id();
    commands.entity(layer).add_child(scrim);

    let card = commands
        .spawn((
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(430.0),
                padding: UiRect::all(Val::Px(36.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.085, 0.075, 0.062, 0.995)),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.33)),
            BorderRadius::all(Val::Px(22.0)),
            shadow_panel(),
        ))
        .id();
    commands.entity(layer).add_child(card);

    add_text(commands, card, &assets.sans_bold, "GAME OVER", 8.5, gold());
    let title = add_text_center(
        commands,
        card,
        &assets.serif,
        "Checkmate",
        40.0,
        cream(),
        Node {
            width: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(2.0)),
            ..default()
        },
    );
    commands.entity(title).insert(GameOverTitle);
    let subtitle = add_text_center(
        commands,
        card,
        &assets.sans,
        "",
        11.0,
        muted(),
        Node {
            width: Val::Percent(100.0),
            margin: UiRect::bottom(Val::Px(13.0)),
            ..default()
        },
    );
    commands.entity(subtitle).insert(GameOverSubtitle);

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
                height: Val::Px(42.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(gold()),
            BorderRadius::all(Val::Px(9.0)),
        ))
        .id();
    commands.entity(card).add_child(new_game);
    add_text(
        commands,
        new_game,
        &assets.sans_bold,
        "Begin Again",
        11.0,
        ink(),
    );

    let review = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::DismissGameOver),
            ButtonTone {
                normal: Color::NONE,
                hover: Color::srgba(0.96, 0.91, 0.82, 0.08),
                press: Color::srgba(0.96, 0.91, 0.82, 0.13),
            },
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(34.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .id();
    commands.entity(card).add_child(review);
    add_text(
        commands,
        review,
        &assets.sans_medium,
        "Review the Board",
        10.0,
        muted(),
    );
}

fn spawn_promotion(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let layer = commands
        .spawn((
            PromotionLayer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    commands.entity(root).add_child(layer);

    let scrim = commands
        .spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.022, 0.018, 0.54)),
        ))
        .id();
    commands.entity(layer).add_child(scrim);

    let card = commands
        .spawn((
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(430.0),
                padding: UiRect::all(Val::Px(30.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.085, 0.075, 0.062, 0.995)),
            BorderColor(Color::srgba(0.824, 0.675, 0.420, 0.33)),
            BorderRadius::all(Val::Px(20.0)),
            shadow_panel(),
        ))
        .id();
    commands.entity(layer).add_child(card);
    add_text(commands, card, &assets.sans_bold, "PROMOTION", 8.5, gold());
    let title = add_text_center(
        commands,
        card,
        &assets.serif,
        "Promote the Pawn",
        30.0,
        cream(),
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
    );
    commands.entity(title).insert(PromotionTitle);
    let row = add_node(
        commands,
        card,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            justify_content: JustifyContent::Center,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
    );
    for (kind, glyph, name) in [
        (Kind::Queen, "\u{265b}", "Queen"),
        (Kind::Rook, "\u{265c}", "Rook"),
        (Kind::Bishop, "\u{265d}", "Bishop"),
        (Kind::Knight, "\u{265e}", "Knight"),
    ] {
        let button = commands
            .spawn((
                Button,
                UiActionComponent(UiAction::Promote(kind)),
                ButtonTone {
                    normal: Color::srgba(0.96, 0.91, 0.82, 0.05),
                    hover: gold_soft(),
                    press: Color::srgba(0.824, 0.675, 0.420, 0.30),
                },
                Node {
                    width: Val::Px(88.0),
                    height: Val::Px(108.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(2.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.96, 0.91, 0.82, 0.05)),
                BorderColor(Color::srgba(0.96, 0.91, 0.82, 0.10)),
                BorderRadius::all(Val::Px(10.0)),
            ))
            .id();
        commands.entity(row).add_child(button);
        add_text(commands, button, &assets.symbols, glyph, 42.0, gold());
        add_text(
            commands,
            button,
            &assets.sans_medium,
            name,
            9.5,
            cream().with_alpha(0.8),
        );
    }
    add_text(
        commands,
        card,
        &assets.sans,
        "The pawn is exchanged at the eighth rank.",
        9.5,
        faint(),
    );
}

// ------------------------------------------------------------------ systems

fn adapt_ui_scale(windows: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let based_on_width = window.width() / 1680.0;
    let based_on_height = window.height() / 1050.0;
    let target = based_on_width.min(based_on_height).clamp(0.82, 2.2);
    if (scale.0 - target).abs() > 0.005 {
        scale.0 = target;
    }
}

fn handle_ui_actions(
    actions: Query<(&Interaction, &UiActionComponent), (Changed<Interaction>, With<Button>)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<UiState>,
    mut settings: ResMut<GameSettings>,
    mut rig: ResMut<CameraRig>,
    mut atmosphere: ResMut<Atmosphere>,
    mut requests: ResMut<GameRequests>,
    game: Res<Game>,
    mut queue: ResMut<SfxQueue>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if ui.settings_open {
            ui.settings_open = false;
        } else if game.status.is_over() {
            ui.gameover_dismissed = true;
        }
    }

    for (interaction, action) in &actions {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action.0 {
            UiAction::ToggleView => {
                rig.toggle_view();
                queue.0.push(Sfx::Ui);
            }
            UiAction::ToggleSound => {
                settings.sound = !settings.sound;
                queue.0.push(Sfx::Ui);
            }
            UiAction::OpenSettings => {
                ui.settings_open = true;
                queue.0.push(Sfx::Ui);
            }
            UiAction::CloseSettings => {
                if ui.settings_open {
                    ui.settings_open = false;
                    queue.0.push(Sfx::Ui);
                }
            }
            UiAction::SetScene(index) => {
                atmosphere.set_scene(index);
                queue.0.push(Sfx::Ui);
            }
            UiAction::SetSide(side) => {
                let was_local = settings.is_local();
                settings.side = side;
                rig.set_side(side);
                if !was_local && !game.history.is_empty() {
                    // Ownership only changes between matches; never hand the
                    // same position to a different side halfway through.
                    requests.new_game = true;
                }
                queue.0.push(Sfx::Ui);
            }
            UiAction::SetOpponent(opponent) => {
                let was_local = settings.is_local();
                settings.opponent = opponent;
                if was_local != settings.is_local() && !game.history.is_empty() {
                    requests.new_game = true;
                }
                queue.0.push(Sfx::Ui);
            }
            UiAction::SetLevel(level) => {
                settings.level = level;
                queue.0.push(Sfx::Ui);
            }
            UiAction::SetOverhead(overhead) => {
                rig.set_overhead(overhead);
                queue.0.push(Sfx::Ui);
            }
            UiAction::ToggleMotion => {
                atmosphere.toggle_motion();
                queue.0.push(Sfx::Ui);
            }
            UiAction::NewGame => {
                requests.new_game = true;
                ui.settings_open = false;
                ui.gameover_dismissed = false;
                ui.gameover_delay = 0.0;
                queue.0.push(Sfx::Ui);
            }
            UiAction::Undo => {
                if game.can_undo(&settings) {
                    requests.undo = true;
                    ui.gameover_dismissed = false;
                    ui.gameover_delay = 0.0;
                    queue.0.push(Sfx::Ui);
                }
            }
            UiAction::DismissGameOver => {
                ui.gameover_dismissed = true;
                queue.0.push(Sfx::Ui);
            }
            UiAction::Promote(kind) => {
                requests.promotion = Some(kind);
                queue.0.push(Sfx::Ui);
            }
        }
    }
}

fn animate_settings_panel(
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

fn sync_undo_button(
    game: Res<Game>,
    settings: Res<GameSettings>,
    mut buttons: Query<&mut ButtonTone, With<UndoButton>>,
) {
    let enabled = game.can_undo(&settings);
    for mut tone in &mut buttons {
        if enabled {
            tone.normal = Color::srgba(0.96, 0.91, 0.82, 0.045);
            tone.hover = Color::srgba(0.824, 0.675, 0.420, 0.16);
            tone.press = Color::srgba(0.824, 0.675, 0.420, 0.24);
        } else {
            tone.normal = Color::srgba(0.96, 0.91, 0.82, 0.018);
            tone.hover = Color::srgba(0.96, 0.91, 0.82, 0.026);
            tone.press = Color::srgba(0.96, 0.91, 0.82, 0.030);
        }
    }
}

fn paint_generic_buttons(
    mut buttons: Query<(&Interaction, &ButtonTone, &mut BackgroundColor), With<Button>>,
) {
    for (interaction, tone, mut background) in &mut buttons {
        background.0 = match interaction {
            Interaction::Pressed => tone.press,
            Interaction::Hovered => tone.hover,
            Interaction::None => tone.normal,
        };
    }
}

fn sync_topbar(
    assets: Res<UiAssets>,
    rig: Res<CameraRig>,
    settings: Res<GameSettings>,
    mut view_labels: Query<&mut Text, (With<ViewLabel>, Without<SoundLabel>)>,
    mut sound_labels: Query<&mut Text, (With<SoundLabel>, Without<ViewLabel>)>,
    mut sound_icons: Query<&mut ImageNode, With<SoundIcon>>,
) {
    let view = if rig.is_overhead() {
        "Overhead"
    } else {
        "Classic"
    };
    for mut label in &mut view_labels {
        if label.0 != view {
            label.0 = view.to_string();
        }
    }
    let sound = if settings.sound { "Sound" } else { "Muted" };
    for mut label in &mut sound_labels {
        if label.0 != sound {
            label.0 = sound.to_string();
        }
    }
    for mut image in &mut sound_icons {
        let wanted = if settings.sound {
            assets.volume.clone()
        } else {
            assets.mute.clone()
        };
        if image.image != wanted {
            image.image = wanted;
        }
        image.color = if settings.sound {
            cream().with_alpha(0.82)
        } else {
            muted()
        };
    }
}

fn animate_capture_panel(
    time: Res<Time>,
    game: Res<Game>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ui: ResMut<UiState>,
    mut panels: Query<(&mut Node, &mut Visibility), With<CapturePanel>>,
) {
    let target = if game.captured_of(ChessColor::White).is_empty()
        && game.captured_of(ChessColor::Black).is_empty()
    {
        0.0
    } else {
        1.0
    };
    let blend = 1.0 - (-time.delta_secs() * 7.5).exp();
    ui.capture_anim += (target - ui.capture_anim) * blend;
    if (ui.capture_anim - target).abs() < 0.001 {
        ui.capture_anim = target;
    }
    let eased = ui.capture_anim * ui.capture_anim * (3.0 - 2.0 * ui.capture_anim);
    let left = Val::Px(-280.0 + 324.0 * eased);
    let compact = windows
        .single()
        .map(|window| window.width() < 1550.0 || window.height() < 980.0)
        .unwrap_or(false);
    for (mut node, mut visibility) in &mut panels {
        *visibility = if compact {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if node.left != left {
            node.left = left;
        }
    }
}

fn sync_capture_meta(
    game: Res<Game>,
    mut counts: Query<(&CaptureCount, &mut Text), Without<CaptureAdvantage>>,
    mut advantage: Query<
        (&mut Text, &mut TextColor),
        (With<CaptureAdvantage>, Without<CaptureCount>),
    >,
) {
    for (label, mut text) in &mut counts {
        let value = game.captured_of(label.0).len().to_string();
        if text.0 != value {
            text.0 = value;
        }
    }
    let lead = game.material_score(ChessColor::White);
    let (label, color) = if lead > 0 {
        (format!("WHITE +{lead}"), gold())
    } else if lead < 0 {
        (format!("BLACK +{}", -lead), gold())
    } else {
        ("EVEN".to_string(), faint())
    };
    for (mut text, mut text_color) in &mut advantage {
        if text.0 != label {
            text.0 = label.clone();
        }
        text_color.0 = color;
    }
}

fn sync_capture_grid(
    mut commands: Commands,
    assets: Res<UiAssets>,
    game: Res<Game>,
    mut ui: ResMut<UiState>,
    grids: Query<(Entity, &CaptureGrid)>,
    children: Query<&Children>,
) {
    let captured = [
        game.captured_of(ChessColor::White).to_vec(),
        game.captured_of(ChessColor::Black).to_vec(),
    ];
    if ui.last_captured[0] == captured[0] && ui.last_captured[1] == captured[1] {
        return;
    }
    let previous = std::mem::replace(&mut ui.last_captured, captured.clone());

    for (grid, marker) in &grids {
        if let Ok(kids) = children.get(grid) {
            for child in kids.iter() {
                commands.entity(child).despawn();
            }
        }
        let index = capture_index(marker.0);
        let kinds = &captured[index];
        if kinds.is_empty() {
            spawn_capture_empty(&mut commands, &assets, grid);
            continue;
        }
        let previous_len = previous[index].len();
        for (order, kind) in kinds.iter().enumerate() {
            spawn_capture_chip(
                &mut commands,
                &assets,
                grid,
                marker.0,
                *kind,
                order >= previous_len,
            );
        }
    }
}

fn spawn_capture_chip(
    commands: &mut Commands,
    assets: &UiAssets,
    grid: Entity,
    color: ChessColor,
    kind: Kind,
    appear: bool,
) {
    let background = if appear {
        Color::srgba(0.824, 0.675, 0.420, 0.18)
    } else {
        capture_chip_bg(color)
    };
    let border = if appear {
        Color::srgba(0.92, 0.76, 0.48, 0.62)
    } else {
        capture_chip_border(color)
    };
    let glyph = if appear {
        capture_glyph(color).with_alpha(0.0)
    } else {
        capture_glyph(color)
    };
    let chip = commands
        .spawn((
            CaptureChip(color),
            Node {
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor(border),
            BorderRadius::all(Val::Px(9.0)),
        ))
        .id();
    commands.entity(grid).add_child(chip);
    add_text(
        commands,
        chip,
        &assets.symbols,
        Piece::new(color, kind).glyph().to_string(),
        23.0,
        glyph,
    );
    if appear {
        commands.entity(chip).insert(CaptureAppear { elapsed: 0.0 });
    }
}

fn animate_capture_chips(
    time: Res<Time>,
    mut commands: Commands,
    mut chips: Query<(
        Entity,
        &mut CaptureAppear,
        &CaptureChip,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut text_colors: Query<&mut TextColor>,
) {
    for (entity, mut appear, chip, mut background, mut border, children) in &mut chips {
        appear.elapsed += time.delta_secs();
        let t = (appear.elapsed / 0.55).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let glow_background = Color::srgba(0.824, 0.675, 0.420, 0.18);
        let glow_border = Color::srgba(0.92, 0.76, 0.48, 0.62);
        background.0 = capture_chip_bg(chip.0).mix(&glow_background, 1.0 - eased);
        border.0 = capture_chip_border(chip.0).mix(&glow_border, 1.0 - eased);
        for child in children.iter() {
            if let Ok(mut color) = text_colors.get_mut(child) {
                color.0 = capture_glyph(chip.0).with_alpha(eased);
            }
        }
        if t >= 1.0 {
            background.0 = capture_chip_bg(chip.0);
            border.0 = capture_chip_border(chip.0);
            commands.entity(entity).remove::<CaptureAppear>();
        }
    }
}

fn sync_players(
    game: Res<Game>,
    settings: Res<GameSettings>,
    mut rows: Query<
        (
            &PlayerRow,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<ActiveBar>,
    >,
    mut names: Query<(&PlayerName, &mut TextColor)>,
    mut bars: Query<(&ActiveBar, &mut BackgroundColor), Without<PlayerRow>>,
    mut rails: Query<(&ActiveRail, &mut BackgroundColor), (Without<ActiveBar>, Without<PlayerRow>)>,
    mut chips: Query<(&YouChip, &mut Visibility), Without<AiChip>>,
    mut ai_chips: Query<(&AiChip, &mut Visibility), Without<YouChip>>,
    mut match_mode: Query<
        &mut Text,
        (
            With<MatchModeLabel>,
            Without<CapturedLabel>,
            Without<ScoreLabel>,
        ),
    >,
    mut captured: Query<
        (&CapturedLabel, &mut Text),
        (Without<ScoreLabel>, Without<MatchModeLabel>),
    >,
    mut scores: Query<(&ScoreLabel, &mut Text), (Without<CapturedLabel>, Without<MatchModeLabel>)>,
) {
    let active_side = game.position.turn;
    for (row, interaction, mut background, mut border) in &mut rows {
        let active = row.0 == active_side && !game.status.is_over();
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.10)
        } else if matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            Color::srgba(0.96, 0.91, 0.82, 0.035)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.36)
        } else {
            Color::NONE
        };
    }
    for (name, mut color) in &mut names {
        let active = name.0 == active_side && !game.status.is_over();
        color.0 = if active {
            cream()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for (bar, mut color) in &mut bars {
        color.0 = if bar.0 == active_side && !game.status.is_over() {
            gold()
        } else {
            Color::NONE
        };
    }
    for (rail, mut color) in &mut rails {
        color.0 = if rail.0 == active_side && !game.status.is_over() {
            gold()
        } else {
            Color::NONE
        };
    }
    for (chip, mut visibility) in &mut chips {
        *visibility = if !settings.is_local() && chip.0 == settings.side {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let ai_color = settings.ai_color();
    for (chip, mut visibility) in &mut ai_chips {
        *visibility = if ai_color == Some(chip.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let mode = if settings.is_local() {
        "LOCAL MATCH"
    } else {
        "VS ATELIER"
    };
    for mut text in &mut match_mode {
        if text.0 != mode {
            text.0 = mode.to_string();
        }
    }
    for (label, mut text) in &mut captured {
        let mut kinds = game.captured_of(label.0.opposite()).to_vec();
        kinds.sort_by_key(|kind| -kind.value());
        let mut string = String::new();
        for kind in kinds {
            string.push(crate::chess::Piece::new(label.0.opposite(), kind).glyph());
            string.push(' ');
        }
        if text.0 != string {
            text.0 = string;
        }
    }
    for (label, mut text) in &mut scores {
        let score = game.material_score(label.0);
        let string = if score > 0 {
            format!("+{score}")
        } else {
            String::new()
        };
        if text.0 != string {
            text.0 = string;
        }
    }
}

fn sync_record(
    record: Res<MatchRecord>,
    settings: Res<GameSettings>,
    mut rows: Query<(&RecordRow, &mut BackgroundColor, &mut BorderColor)>,
    mut labels: Query<(&RecordLevelLabel, &mut TextColor), Without<RecordCount>>,
    mut counts: Query<
        (&RecordCount, &mut Text, &mut TextColor),
        (Without<RecordTotal>, Without<RecordLevelLabel>),
    >,
    mut total: Query<&mut Text, (With<RecordTotal>, Without<RecordCount>)>,
) {
    for (row, mut background, mut border) in &mut rows {
        let active = row.0 == settings.level;
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.10)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.22)
        } else {
            Color::NONE
        };
    }
    for (label, mut color) in &mut labels {
        color.0 = if label.0 == settings.level {
            gold()
        } else {
            cream().with_alpha(0.78)
        };
    }
    for (count, mut text, mut color) in &mut counts {
        let entry = record.at(count.level);
        let value = match count.outcome {
            Outcome::Win => entry.wins,
            Outcome::Loss => entry.losses,
            Outcome::Draw => entry.draws,
        };
        let string = value.to_string();
        if text.0 != string {
            text.0 = string;
        }
        color.0 = if value == 0 {
            faint()
        } else {
            match count.outcome {
                Outcome::Win => gold(),
                Outcome::Loss => cream().with_alpha(0.82),
                Outcome::Draw => muted(),
            }
        };
    }
    let overall = record.total();
    let string = if overall.games() == 0 {
        "No matches yet — the board awaits.".to_string()
    } else {
        format!(
            "All levels · {} won · {} lost · {} drawn",
            overall.wins, overall.losses, overall.draws
        )
    };
    for mut text in &mut total {
        if text.0 != string {
            text.0 = string.clone();
        }
    }
}

fn sync_ambient_hint(atmosphere: Res<Atmosphere>, mut hints: Query<&mut Text, With<AmbientHint>>) {
    let string = if atmosphere.scene == 4 && atmosphere.motion {
        "DRAG TO ORBIT   ·   CLICK TO STIR THE BLOSSOMS   ·   SCROLL TO ZOOM"
    } else {
        "DRAG TO ORBIT   ·   SCROLL TO ZOOM"
    };
    for mut text in &mut hints {
        if text.0 != string {
            text.0 = string.to_string();
        }
    }
}

fn sync_turn(
    time: Res<Time>,
    game: Res<Game>,
    settings: Res<GameSettings>,
    ai: Res<AiStatus>,
    mut labels: Query<(&mut Text, &mut TextColor), With<TurnLabel>>,
    mut dots: Query<&mut BackgroundColor, With<TurnDot>>,
    mut pills: Query<&mut BorderColor, With<TurnPill>>,
) {
    let turn = game.position.turn;
    let local = settings.is_local();
    let ai_turn = !local && turn != settings.side;
    let (text, ink_color) = match game.status {
        GameStatus::Active if ai_turn && ai.thinking => ("ATELIER IS THINKING".to_string(), gold()),
        GameStatus::Active if ai_turn => ("ATELIER TO MOVE".to_string(), cream()),
        GameStatus::Active if !local => ("YOUR MOVE".to_string(), cream()),
        GameStatus::Active => (format!("{} TO MOVE", turn.name().to_uppercase()), cream()),
        GameStatus::Check if !local && turn == settings.side => {
            ("YOU'RE IN CHECK".to_string(), danger())
        }
        GameStatus::Check => (format!("{} IN CHECK", turn.name().to_uppercase()), danger()),
        GameStatus::Checkmate { winner } if !local && winner == settings.side => {
            ("CHECKMATE · YOU WIN".to_string(), gold())
        }
        GameStatus::Checkmate { .. } if !local => ("CHECKMATE · ATELIER WINS".to_string(), gold()),
        GameStatus::Checkmate { winner } => (
            format!("CHECKMATE · {} WINS", winner.name().to_uppercase()),
            gold(),
        ),
        GameStatus::Draw(_) => ("DRAW · GAME COMPLETE".into(), cream()),
    };
    for (mut label, mut color) in &mut labels {
        if label.0 != text {
            label.0 = text.clone();
        }
        color.0 = ink_color;
    }
    let pulse = 0.68 + 0.32 * ((time.elapsed_secs() * 1.9).sin() * 0.5 + 0.5);
    let dot_color = if ai.thinking && ai_turn {
        gold().with_alpha(pulse)
    } else {
        match turn {
            ChessColor::White => cream().with_alpha(pulse),
            ChessColor::Black => Color::srgba(0.66, 0.47, 0.32, pulse),
        }
    };
    for mut color in &mut dots {
        color.0 = if game.status.is_over() {
            faint()
        } else {
            dot_color
        };
    }
    let border = match game.status {
        GameStatus::Check => Color::srgba(0.92, 0.52, 0.40, 0.45),
        GameStatus::Checkmate { .. } => Color::srgba(0.824, 0.675, 0.420, 0.50),
        _ if ai.thinking && ai_turn => Color::srgba(0.824, 0.675, 0.420, 0.50),
        _ => glass_border(),
    };
    for mut color in &mut pills {
        color.0 = border;
    }
}

fn sync_move_list(
    mut commands: Commands,
    assets: Res<UiAssets>,
    game: Res<Game>,
    mut ui: ResMut<UiState>,
    lists: Query<Entity, With<MoveList>>,
    children: Query<&Children>,
    mut meta: Query<&mut Text, With<MoveMeta>>,
) {
    for mut label in &mut meta {
        let string = if game.history.is_empty() {
            "Ready".to_string()
        } else {
            let moves = (game.history.len() + 1) / 2;
            if moves == 1 {
                "1 move".to_string()
            } else {
                format!("{moves} moves")
            }
        };
        if label.0 != string {
            label.0 = string;
        }
    }
    if game.history.len() == ui.last_history_len {
        return;
    }
    ui.last_history_len = game.history.len();
    let Ok(list) = lists.single() else {
        return;
    };
    if let Ok(kids) = children.get(list) {
        for child in kids.iter() {
            commands.entity(child).despawn();
        }
    }

    if game.history.is_empty() {
        let empty = add_node(
            &mut commands,
            list,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(3.0),
                ..default()
            },
        );
        add_text(
            &mut commands,
            empty,
            &assets.serif_italic,
            "The board awaits.",
            17.0,
            muted(),
        );
        add_text(
            &mut commands,
            empty,
            &assets.sans,
            "White opens the game.",
            9.0,
            faint(),
        );
        return;
    }

    let pairs = (game.history.len() + 1) / 2;
    let first = pairs.saturating_sub(6);
    for pair in first..pairs {
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(21.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
                BorderRadius::all(Val::Px(4.0)),
            ))
            .id();
        commands.entity(list).add_child(row);
        add_text(
            &mut commands,
            row,
            &assets.sans,
            format!("{}.", pair + 1),
            9.0,
            faint(),
        );
        for column in 0..2 {
            let index = pair * 2 + column;
            let cell = add_node(
                &mut commands,
                row,
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Percent(0.0),
                    ..default()
                },
            );
            if let Some(entry) = game.history.get(index) {
                add_text(
                    &mut commands,
                    cell,
                    &assets.sans_medium,
                    entry.san.clone(),
                    11.5,
                    cream().with_alpha(0.88),
                );
            }
        }
    }
}

fn sync_settings(
    atmosphere: Res<Atmosphere>,
    settings: Res<GameSettings>,
    rig: Res<CameraRig>,
    mut tiles: Query<
        (
            &SceneTile,
            &Interaction,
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
            &Interaction,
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
            &Interaction,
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
    for (tile, interaction, mut border, mut background) in &mut tiles {
        let active = tile.0 == atmosphere.scene;
        let hover = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        border.0 = if active {
            gold()
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.35)
        } else {
            Color::srgba(0.96, 0.91, 0.82, 0.08)
        };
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
    for (button, interaction, mut background, mut border) in &mut side_buttons {
        let active = button.0 == settings.side;
        let hover = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        };
    }
    for (label, mut color) in &mut side_labels {
        color.0 = if label.0 == settings.side {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for (button, interaction, mut background, mut border) in &mut camera_buttons {
        let active = button.0 == rig.is_overhead();
        let hover = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        };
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

fn sync_scene_caption(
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

fn sync_opponent_level(
    settings: Res<GameSettings>,
    mut opponent_buttons: Query<
        (
            &OpponentButton,
            &Interaction,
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
            &Interaction,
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
    for (button, interaction, mut background, mut border) in &mut opponent_buttons {
        let active = button.0 == settings.opponent;
        let hover = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        };
    }
    for (label, mut color) in &mut opponent_labels {
        color.0 = if label.0 == settings.opponent {
            gold()
        } else {
            cream().with_alpha(0.70)
        };
    }
    for (button, interaction, mut background, mut border) in &mut level_buttons {
        let active = button.0 == settings.level;
        let hover = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.16)
        } else if hover {
            Color::srgba(0.96, 0.91, 0.82, 0.05)
        } else {
            Color::NONE
        };
        border.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.52)
        } else {
            Color::NONE
        };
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
    let level_string = if settings.is_local() {
        "The level waits until you play the atelier.".to_string()
    } else {
        settings.level.blurb().to_string()
    };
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

fn sync_promotion(
    game: Res<Game>,
    mut layers: Query<&mut Visibility, With<PromotionLayer>>,
    mut title: Query<&mut Text, With<PromotionTitle>>,
) {
    let pending = game.pending_promotion;
    for mut visibility in &mut layers {
        *visibility = if pending.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Some(pending) = pending {
        let string = format!(
            "A {} pawn reaches the far rank",
            match pending.color {
                ChessColor::White => "white",
                ChessColor::Black => "black",
            }
        );
        for mut text in &mut title {
            if text.0 != string {
                text.0 = string.clone();
            }
        }
    }
}

fn sync_game_over(
    time: Res<Time>,
    game: Res<Game>,
    settings: Res<GameSettings>,
    mut ui: ResMut<UiState>,
    mut layers: Query<&mut Visibility, With<GameOverLayer>>,
    mut titles: Query<&mut Text, (With<GameOverTitle>, Without<GameOverSubtitle>)>,
    mut subtitles: Query<&mut Text, (With<GameOverSubtitle>, Without<GameOverTitle>)>,
) {
    let over = game.status.is_over();
    if !over {
        ui.gameover_dismissed = false;
        ui.gameover_delay = 0.0;
    } else if !ui.gameover_dismissed {
        ui.gameover_delay += time.delta_secs();
    }
    let show = over && !ui.gameover_dismissed && ui.gameover_delay >= 0.55;
    for mut visibility in &mut layers {
        *visibility = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !show {
        return;
    }
    let full_moves = ((game.history.len() + 1) / 2).max(1);
    let move_word = if full_moves == 1 { "move" } else { "moves" };
    let (title, subtitle) = match game.status {
        GameStatus::Checkmate { winner } if !settings.is_local() && winner == settings.side => (
            "Victory",
            format!("You win after {full_moves} {move_word}."),
        ),
        GameStatus::Checkmate { .. } if !settings.is_local() => (
            "Checkmate",
            format!("The atelier wins after {full_moves} {move_word}."),
        ),
        GameStatus::Checkmate { winner } => (
            "Checkmate",
            format!("{} wins after {full_moves} {move_word}.", winner.name()),
        ),
        GameStatus::Draw(crate::chess::DrawReason::Stalemate) => (
            "Stalemate",
            "No legal moves remain. The game is drawn.".to_string(),
        ),
        GameStatus::Draw(reason) => ("A Draw", format!("{}. The game is drawn.", reason.label())),
        _ => ("The Game", String::new()),
    };
    for mut text in &mut titles {
        if text.0 != title {
            text.0 = title.to_string();
        }
    }
    for mut text in &mut subtitles {
        if text.0 != subtitle {
            text.0 = subtitle.clone();
        }
    }
}
