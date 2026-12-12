//! The atelier's interface: a restrained glass HUD, a design studio for the
//! atmosphere, and a match view that stays out of the board's way.
//!
//! The panels live in submodules — `hud` (player rows, reliquary, ledgers),
//! `settings_panel` (the design studio) and `overlays` (game-over and
//! promotion layers) — while this module owns the theme, shared components,
//! UI actions and the plugin wiring.

mod hud;
mod overlays;
mod settings_panel;

use hud::*;
use overlays::*;
use settings_panel::*;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, Justify};
use bevy::ui::Pressed;
use bevy::ui::{FocusPolicy, UiScale};
use bevy::ui_widgets::Button;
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
    pub confirm_new_game: bool,
    last_history_len: usize,
    last_captured: [Vec<Kind>; 2],
    last_capture_lead: i32,
    capture_anim: f32,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            settings_open: false,
            settings_anim: 0.0,
            gameover_dismissed: false,
            gameover_delay: 0.0,
            confirm_new_game: false,
            last_history_len: usize::MAX,
            last_captured: [Vec::new(), Vec::new()],
            last_capture_lead: i32::MIN,
            capture_anim: 0.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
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
    ConfirmNewGame,
    CancelNewGame,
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

#[derive(Component)]
struct NewGameConfirmLayer;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiState>()
            .add_systems(Startup, setup_ui)
            // Registered outside the chain below: the chained tuple is at
            // Bevy's 20-system arity limit.
            .add_systems(Update, ensure_hover_components.before(handle_ui_actions))
            .add_systems(Update, clear_stuck_pressed.after(handle_ui_actions))
            .add_systems(Update, sync_new_game_confirmation)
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

#[allow(clippy::too_many_arguments)]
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
            font: FontSource::Handle(font.clone()),
            font_size: FontSize::Px(size),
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
        Some(TextLayout::justify(Justify::Center)),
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
                border_radius: BorderRadius::all(Val::Px(21.0)),
                ..default()
            },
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
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(width),
                padding: UiRect::all(Val::Px(padding)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(18.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.075, 0.066, 0.055, 1.0)),
            BorderColor::all(glass_border()),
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
    spawn_new_game_confirmation(&mut commands, &assets, root);
}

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

/// Changing sides mid-match against the Atelier starts a new game (never
/// hand a live position to a different chair), but re-selecting the side
/// already chosen must not.
fn side_change_starts_new_game(
    current: ChessColor,
    requested: ChessColor,
    was_local: bool,
    history_empty: bool,
) -> bool {
    requested != current && !was_local && !history_empty
}

fn opponent_change_starts_new_game(
    was_local: bool,
    requested_is_local: bool,
    history_empty: bool,
) -> bool {
    was_local != requested_is_local && !history_empty
}

fn execute_new_game(requests: &mut GameRequests, ui: &mut UiState, queue: &mut SfxQueue) {
    ui.confirm_new_game = false;
    requests.new_game = true;
    ui.settings_open = false;
    ui.gameover_dismissed = false;
    ui.gameover_delay = 0.0;
    queue.0.push(Sfx::Ui);
}

/// Starting over mid-game asks first; with no moves played yet, or once
/// the game is finished, there is nothing to lose and it starts at once.
fn start_new_game(
    game: &Game,
    requests: &mut GameRequests,
    ui: &mut UiState,
    queue: &mut SfxQueue,
) {
    if !game.history.is_empty() && !game.status.is_over() {
        ui.confirm_new_game = true;
        queue.0.push(Sfx::Ui);
    } else {
        execute_new_game(requests, ui, queue);
    }
}

fn request_undo(
    game: &Game,
    settings: &GameSettings,
    requests: &mut GameRequests,
    ui: &mut UiState,
    queue: &mut SfxQueue,
) {
    if game.can_undo(settings) {
        requests.undo = true;
        ui.gameover_dismissed = false;
        ui.gameover_delay = 0.0;
        queue.0.push(Sfx::Ui);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_ui_actions(
    actions: Query<(&UiActionComponent, &Pressed), (Changed<Pressed>, With<Button>)>,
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
        if ui.confirm_new_game {
            ui.confirm_new_game = false;
        } else if ui.settings_open {
            ui.settings_open = false;
        } else if game.status.is_over() {
            ui.gameover_dismissed = true;
        }
    }

    let undo_shortcut = keys.just_pressed(KeyCode::KeyZ)
        && (keys.pressed(KeyCode::ControlLeft)
            || keys.pressed(KeyCode::ControlRight)
            || keys.pressed(KeyCode::SuperLeft)
            || keys.pressed(KeyCode::SuperRight));
    if undo_shortcut {
        request_undo(&game, &settings, &mut requests, &mut ui, &mut queue);
    }

    // `Pressed` is inserted by the button widget on pointer-down and
    // removed on release, so `Changed<Pressed>` with the component
    // present fires exactly on the press-down frame.
    for (action, _) in &actions {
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
                let restart = side_change_starts_new_game(
                    settings.side,
                    side,
                    was_local,
                    game.history.is_empty(),
                );
                settings.side = side;
                rig.set_side(side);
                if restart {
                    // Ownership only changes between matches; never hand the
                    // same position to a different side halfway through.
                    requests.new_game = true;
                }
                queue.0.push(Sfx::Ui);
            }
            UiAction::SetOpponent(opponent) => {
                let was_local = settings.is_local();
                let restart = opponent_change_starts_new_game(
                    was_local,
                    opponent == Opponent::Local,
                    game.history.is_empty(),
                );
                settings.opponent = opponent;
                if restart {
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
                start_new_game(&game, &mut requests, &mut ui, &mut queue);
            }
            UiAction::ConfirmNewGame => {
                execute_new_game(&mut requests, &mut ui, &mut queue);
            }
            UiAction::CancelNewGame => {
                ui.confirm_new_game = false;
                queue.0.push(Sfx::Ui);
            }
            UiAction::Undo => {
                request_undo(&game, &settings, &mut requests, &mut ui, &mut queue);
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

/// The picking backend only maintains `Hovered` on entities that have
/// the component, so make sure every UI node gets one (the read-side
/// needs are hover tints and `over_ui` detection in `input.rs`).
fn ensure_hover_components(
    mut commands: Commands,
    nodes: Query<(Entity, Option<&Hovered>), With<Node>>,
) {
    for (entity, hovered) in &nodes {
        if hovered.is_none() {
            commands.entity(entity).insert(Hovered::default());
        }
    }
}

/// Clear any stuck `Pressed` once the mouse button is up. The button
/// widget only removes `Pressed` when the release lands on the button
/// itself; a press that opens an overlay over the button (Settings) or
/// dismisses the layer the button lives in (promotion, game-over) never
/// delivers that release, leaving the button painted pressed forever
/// — and unable to fire again, since re-pressing is a no-op while
/// `Pressed` is present. The old focus system reset this globally on
/// release; this restores that guarantee. (Mouse-centric, like the
/// rest of `input.rs`.)
///
/// Registered *after* `handle_ui_actions`: on a fast click the mouse is
/// already up by the frame `Pressed` is first observed, and clearing it
/// earlier in the frame would eat the action before the handler sees
/// `Changed<Pressed>`.
fn clear_stuck_pressed(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    pressed_buttons: Query<Entity, With<Pressed>>,
) {
    if !mouse.pressed(MouseButton::Left) {
        for entity in &pressed_buttons {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}

#[allow(clippy::type_complexity)]
fn paint_generic_buttons(
    mut buttons: Query<
        (
            Option<&Hovered>,
            Option<&Pressed>,
            &ButtonTone,
            &mut BackgroundColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, tone, mut background) in &mut buttons {
        background.0 = if pressed.is_some() {
            tone.press
        } else if hovered.is_some_and(|hovered| hovered.get()) {
            tone.hover
        } else {
            tone.normal
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reselecting_the_current_side_keeps_the_game() {
        assert!(!side_change_starts_new_game(
            ChessColor::White,
            ChessColor::White,
            false,
            false,
        ));
        assert!(side_change_starts_new_game(
            ChessColor::White,
            ChessColor::Black,
            false,
            false,
        ));
        // Before the first move, and in a local match, no restart either.
        assert!(!side_change_starts_new_game(
            ChessColor::White,
            ChessColor::Black,
            false,
            true,
        ));
        assert!(!side_change_starts_new_game(
            ChessColor::White,
            ChessColor::Black,
            true,
            false,
        ));
    }

    #[test]
    fn hover_component_is_inserted_on_ui_nodes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Update, ensure_hover_components);
        let entity = app.world_mut().spawn(Node::default()).id();
        app.update();
        assert!(
            app.world().get::<Hovered>(entity).is_some(),
            "UI nodes must carry Hovered or the picking backend never updates it"
        );
    }

    #[test]
    fn stuck_pressed_clears_but_its_action_still_fires() {
        // Fast click: the mouse is already up on the first frame Pressed
        // is observed (the button widget inserts it from a PostUpdate
        // observer). The action must still fire that frame, and the stuck
        // Pressed (release landed on the overlay, not the button) must be
        // cleared afterwards so the button does not stay highlighted.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(UiState::default())
            .insert_resource(GameSettings::default())
            .insert_resource(CameraRig::default())
            .insert_resource(crate::backdrop::Atmosphere::default())
            .insert_resource(GameRequests::default())
            .insert_resource(Game::new())
            .insert_resource(SfxQueue::default())
            .add_systems(Update, ensure_hover_components.before(handle_ui_actions))
            .add_systems(Update, clear_stuck_pressed.after(handle_ui_actions))
            .add_systems(Update, handle_ui_actions);
        let entity = app
            .world_mut()
            .spawn((Button, Pressed, UiActionComponent(UiAction::ToggleSound)))
            .id();
        app.update();
        assert!(
            !app.world().resource::<GameSettings>().sound,
            "fast click must still fire its action"
        );
        assert!(
            app.world().get::<Pressed>(entity).is_none(),
            "stuck Pressed must clear once the mouse button is up"
        );
    }

    #[test]
    fn pressed_button_activates_its_action() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(UiState::default())
            .insert_resource(GameSettings::default())
            .insert_resource(CameraRig::default())
            .insert_resource(crate::backdrop::Atmosphere::default())
            .insert_resource(GameRequests::default())
            .insert_resource(Game::new())
            .insert_resource(SfxQueue::default())
            .add_systems(Update, handle_ui_actions);
        app.world_mut()
            .spawn((Button, Pressed, UiActionComponent(UiAction::ToggleSound)));
        app.update();
        assert!(
            !app.world().resource::<GameSettings>().sound,
            "a newly pressed button must fire its action on the press frame"
        );
    }

    /// Build an app with `handle_ui_actions` and one pressed button for
    /// `action`; `setup` tweaks the world first (preconditions).
    fn pressed_action_app(action: UiAction, setup: impl FnOnce(&mut World)) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(UiState::default())
            .insert_resource(GameSettings::default())
            .insert_resource(CameraRig::default())
            .insert_resource(crate::backdrop::Atmosphere::default())
            .insert_resource(GameRequests::default())
            .insert_resource(Game::new())
            .insert_resource(SfxQueue::default())
            .add_systems(Update, handle_ui_actions);
        setup(app.world_mut());
        app.world_mut()
            .spawn((Button, Pressed, UiActionComponent(action)));
        app.update();
        app
    }

    #[test]
    fn every_ui_action_fires_when_its_button_is_pressed() {
        let app = pressed_action_app(UiAction::ToggleView, |_| {});
        assert!(app.world().resource::<CameraRig>().is_overhead());

        let app = pressed_action_app(UiAction::ToggleSound, |_| {});
        assert!(!app.world().resource::<GameSettings>().sound);

        let app = pressed_action_app(UiAction::OpenSettings, |_| {});
        assert!(app.world().resource::<UiState>().settings_open);

        let app = pressed_action_app(UiAction::CloseSettings, |world| {
            world.resource_mut::<UiState>().settings_open = true;
        });
        assert!(!app.world().resource::<UiState>().settings_open);

        let app = pressed_action_app(UiAction::SetScene(2), |_| {});
        assert_eq!(
            app.world().resource::<crate::backdrop::Atmosphere>().scene,
            2
        );

        let app = pressed_action_app(UiAction::SetSide(ChessColor::Black), |_| {});
        assert_eq!(
            app.world().resource::<GameSettings>().side,
            ChessColor::Black
        );

        let app = pressed_action_app(UiAction::SetOpponent(Opponent::Local), |_| {});
        assert_eq!(
            app.world().resource::<GameSettings>().opponent,
            Opponent::Local
        );

        let app = pressed_action_app(UiAction::SetLevel(Level::Master), |_| {});
        assert_eq!(app.world().resource::<GameSettings>().level, Level::Master);

        let app = pressed_action_app(UiAction::SetOverhead(true), |_| {});
        assert!(app.world().resource::<CameraRig>().is_overhead());

        let app = pressed_action_app(UiAction::ToggleMotion, |_| {});
        assert!(!app.world().resource::<crate::backdrop::Atmosphere>().motion);

        let app = pressed_action_app(UiAction::NewGame, |_| {});
        assert!(app.world().resource::<GameRequests>().new_game);

        let app = pressed_action_app(UiAction::ConfirmNewGame, |world| {
            world.resource_mut::<UiState>().confirm_new_game = true;
        });
        assert!(app.world().resource::<GameRequests>().new_game);
        assert!(!app.world().resource::<UiState>().confirm_new_game);

        let app = pressed_action_app(UiAction::CancelNewGame, |world| {
            world.resource_mut::<UiState>().confirm_new_game = true;
        });
        assert!(!app.world().resource::<GameRequests>().new_game);
        assert!(!app.world().resource::<UiState>().confirm_new_game);

        let app = pressed_action_app(UiAction::Undo, |world| {
            world
                .resource_mut::<Game>()
                .history
                .push(crate::game::HistoryEntry {
                    mv: crate::chess::Move::normal(
                        crate::chess::Square::new(4, 1),
                        crate::chess::Square::new(4, 3),
                    ),
                    san: "e4".to_string(),
                    by: ChessColor::White,
                    by_human: true,
                });
        });
        assert!(app.world().resource::<GameRequests>().undo);

        let app = pressed_action_app(UiAction::DismissGameOver, |_| {});
        assert!(app.world().resource::<UiState>().gameover_dismissed);

        let app = pressed_action_app(UiAction::Promote(Kind::Knight), |_| {});
        assert_eq!(
            app.world().resource::<GameRequests>().promotion,
            Some(Kind::Knight)
        );
    }

    fn game_with_one_move() -> Game {
        let mut game = Game::new();
        game.history.push(crate::game::HistoryEntry {
            mv: crate::chess::Move::normal(
                crate::chess::Square::new(4, 1),
                crate::chess::Square::new(4, 3),
            ),
            san: "e4".to_string(),
            by: ChessColor::White,
            by_human: true,
        });
        game
    }

    #[test]
    fn new_game_during_a_game_asks_for_confirmation_first() {
        let app = pressed_action_app(UiAction::NewGame, |world| {
            world.insert_resource(game_with_one_move());
        });
        assert!(
            !app.world().resource::<GameRequests>().new_game,
            "mid-game New Game must not take effect before confirmation"
        );
        assert!(app.world().resource::<UiState>().confirm_new_game);
    }

    #[test]
    fn new_game_after_game_over_needs_no_confirmation() {
        let app = pressed_action_app(UiAction::NewGame, |world| {
            let mut game = game_with_one_move();
            game.status = crate::chess::GameStatus::Checkmate {
                winner: ChessColor::White,
            };
            world.insert_resource(game);
        });
        assert!(app.world().resource::<GameRequests>().new_game);
        assert!(!app.world().resource::<UiState>().confirm_new_game);
    }

    #[test]
    fn confirming_new_game_starts_it() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(UiState::default())
            .insert_resource(GameSettings::default())
            .insert_resource(CameraRig::default())
            .insert_resource(crate::backdrop::Atmosphere::default())
            .insert_resource(GameRequests::default())
            .insert_resource(game_with_one_move())
            .insert_resource(SfxQueue::default())
            .add_systems(Update, handle_ui_actions);
        app.world_mut()
            .spawn((Button, Pressed, UiActionComponent(UiAction::NewGame)));
        app.update();
        assert!(app.world().resource::<UiState>().confirm_new_game);
        assert!(!app.world().resource::<GameRequests>().new_game);

        app.world_mut()
            .spawn((Button, Pressed, UiActionComponent(UiAction::ConfirmNewGame)));
        app.update();
        assert!(app.world().resource::<GameRequests>().new_game);
        assert!(!app.world().resource::<UiState>().confirm_new_game);
    }

    #[test]
    fn escape_dismisses_the_new_game_confirmation() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(UiState {
                confirm_new_game: true,
                ..default()
            })
            .insert_resource(GameSettings::default())
            .insert_resource(CameraRig::default())
            .insert_resource(crate::backdrop::Atmosphere::default())
            .insert_resource(GameRequests::default())
            .insert_resource(Game::new())
            .insert_resource(SfxQueue::default())
            .add_systems(Update, handle_ui_actions);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<UiState>().confirm_new_game);
        assert!(!app.world().resource::<GameRequests>().new_game);
    }

    #[test]
    fn every_spawned_action_button_carries_button() {
        // Run the real setup_ui spawn path and verify every entity wired
        // to an action is an actual Button (the press handler queries
        // With<Button>; a spawn site forgetting it would be dead on click
        // while looking perfectly fine).
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::asset::AssetPlugin::default())
            .init_asset::<bevy::text::Font>()
            .init_asset::<bevy::image::Image>()
            .add_systems(Startup, setup_ui);
        app.update();

        let spawned: Vec<(Entity, UiAction)> = {
            let mut query = app.world_mut().query::<(Entity, &UiActionComponent)>();
            query
                .iter(app.world())
                .map(|(entity, action)| (entity, action.0))
                .collect()
        };
        assert!(!spawned.is_empty(), "setup_ui spawned no action buttons");
        for (entity, action) in &spawned {
            assert!(
                app.world().get::<Button>(*entity).is_some(),
                "spawned button for {action:?} is missing the Button component"
            );
        }

        let expected = [
            UiAction::ToggleView,
            UiAction::ToggleSound,
            UiAction::OpenSettings,
            UiAction::CloseSettings,
            UiAction::SetScene(0),
            UiAction::SetSide(ChessColor::White),
            UiAction::SetOpponent(Opponent::Local),
            UiAction::SetLevel(Level::Studio),
            UiAction::SetOverhead(true),
            UiAction::ToggleMotion,
            UiAction::NewGame,
            UiAction::ConfirmNewGame,
            UiAction::CancelNewGame,
            UiAction::Undo,
            UiAction::DismissGameOver,
            UiAction::Promote(Kind::Queen),
        ];
        let actions: Vec<UiAction> = spawned.iter().map(|(_, action)| *action).collect();
        for want in expected {
            assert!(
                actions.contains(&want),
                "no spawned button found for {want:?}"
            );
        }
    }

    #[test]
    fn turn_pill_column_is_picking_transparent() {
        // The full-width column behind the turn pill is spawned after the
        // move panel; if it blocks picking, it swallows presses aimed at
        // the Undo/New Game buttons beneath it.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::asset::AssetPlugin::default())
            .init_asset::<bevy::text::Font>()
            .init_asset::<bevy::image::Image>()
            .add_systems(Startup, setup_ui);
        app.update();

        let pill = app
            .world_mut()
            .query_filtered::<Entity, With<TurnPill>>()
            .single(app.world())
            .expect("exactly one turn pill");
        let column = app.world().get::<ChildOf>(pill).map(|c| c.parent());
        let pickable = column.and_then(|c| app.world().get::<bevy::picking::Pickable>(c));
        let pickable = pickable.expect("turn pill column must carry Pickable");
        assert!(
            !pickable.should_block_lower && !pickable.is_hoverable,
            "turn pill column must be Pickable::IGNORE so it cannot cover the ledger buttons"
        );
    }

    #[test]
    fn switching_opponent_mode_mid_game_starts_a_new_game() {
        assert!(opponent_change_starts_new_game(false, true, false));
        assert!(opponent_change_starts_new_game(true, false, false));
        assert!(!opponent_change_starts_new_game(false, false, false));
        assert!(!opponent_change_starts_new_game(true, true, false));
        assert!(!opponent_change_starts_new_game(false, true, true));
    }
}
