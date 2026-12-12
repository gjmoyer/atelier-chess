//! Modal layers: the game-over card, the promotion chooser, and the
//! new-game confirmation.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::*;

pub(super) fn spawn_game_over(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(430.0),
                padding: UiRect::all(Val::Px(36.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(22.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.085, 0.075, 0.062, 0.995)),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.33)),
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
                border_radius: BorderRadius::all(Val::Px(9.0)),
                ..default()
            },
            BackgroundColor(gold()),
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
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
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

pub(super) fn spawn_promotion(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(430.0),
                padding: UiRect::all(Val::Px(30.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.085, 0.075, 0.062, 0.995)),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.33)),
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
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.96, 0.91, 0.82, 0.05)),
                BorderColor::all(Color::srgba(0.96, 0.91, 0.82, 0.10)),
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

pub(super) fn sync_promotion(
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

pub(super) fn sync_game_over(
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
    let full_moves = game.history.len().div_ceil(2).max(1);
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

pub(super) fn spawn_new_game_confirmation(
    commands: &mut Commands,
    assets: &UiAssets,
    root: Entity,
) {
    let layer = commands
        .spawn((
            NewGameConfirmLayer,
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
            UiActionComponent(UiAction::CancelNewGame),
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
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                width: Val::Px(380.0),
                padding: UiRect::all(Val::Px(30.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.085, 0.075, 0.062, 0.995)),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.33)),
            shadow_panel(),
        ))
        .id();
    commands.entity(layer).add_child(card);

    add_text(commands, card, &assets.sans_bold, "NEW GAME", 8.5, gold());
    add_text_center(
        commands,
        card,
        &assets.serif,
        "Abandon this game?",
        30.0,
        cream(),
        Node {
            width: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(2.0)),
            ..default()
        },
    );
    add_text_center(
        commands,
        card,
        &assets.sans,
        "The current game will be lost.",
        11.0,
        muted(),
        Node {
            width: Val::Percent(100.0),
            margin: UiRect::bottom(Val::Px(6.0)),
            ..default()
        },
    );

    let row = add_node(
        commands,
        card,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
    );

    let keep = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::CancelNewGame),
            ButtonTone {
                normal: Color::NONE,
                hover: Color::srgba(0.96, 0.91, 0.82, 0.08),
                press: Color::srgba(0.96, 0.91, 0.82, 0.13),
            },
            Node {
                width: Val::Px(150.0),
                height: Val::Px(40.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .id();
    commands.entity(row).add_child(keep);
    add_text(
        commands,
        keep,
        &assets.sans_medium,
        "Keep Playing",
        10.5,
        muted(),
    );

    let confirm = commands
        .spawn((
            Button,
            UiActionComponent(UiAction::ConfirmNewGame),
            ButtonTone {
                normal: gold(),
                hover: Color::srgb(0.88, 0.75, 0.50),
                press: Color::srgb(0.72, 0.58, 0.35),
            },
            Node {
                width: Val::Px(150.0),
                height: Val::Px(40.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(gold()),
        ))
        .id();
    commands.entity(row).add_child(confirm);
    add_text(
        commands,
        confirm,
        &assets.sans_bold,
        "New Game",
        11.0,
        ink(),
    );
}

pub(super) fn sync_new_game_confirmation(
    game: Res<Game>,
    mut ui: ResMut<UiState>,
    mut layers: Query<&mut Visibility, With<NewGameConfirmLayer>>,
) {
    // A game that ends while the prompt is up (e.g. the Atelier replies)
    // needs no confirmation any more.
    if game.status.is_over() {
        ui.confirm_new_game = false;
    }
    let show = ui.confirm_new_game;
    for mut visibility in &mut layers {
        *visibility = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
