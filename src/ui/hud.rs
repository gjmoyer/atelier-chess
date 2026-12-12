//! HUD panels: brand and top bar, player rows, the captured-piece
//! reliquary, the match-record ledger and the move ledger.

use bevy::picking::Pickable;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use super::*;

pub(super) fn spawn_brand(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let brand = commands
        .spawn((
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(44.0),
                top: Val::Px(32.0),
                padding: UiRect::new(Val::Px(9.0), Val::Px(15.0), Val::Px(7.0), Val::Px(7.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(11.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(25.0)),
                ..default()
            },
            BackgroundColor(glass(0.38)),
            BorderColor::all(Color::srgba(0.96, 0.91, 0.82, 0.10)),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.07, 0.06, 0.6)),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.55)),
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

pub(super) fn spawn_topbar(commands: &mut Commands, assets: &UiAssets, root: Entity) {
    let bar = commands
        .spawn((
            Hovered::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(44.0),
                top: Val::Px(32.0),
                height: Val::Px(54.0),
                padding: UiRect::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(27.0)),
                ..default()
            },
            BackgroundColor(glass(0.58)),
            BorderColor::all(glass_border()),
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

pub(super) fn spawn_player_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
            Hovered::default(),
            PlayerRow(color),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::new(Val::Px(12.0), Val::Px(10.0), Val::Px(9.0), Val::Px(9.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(swatch_bg),
            BorderColor::all(Color::srgba(0.98, 0.94, 0.84, 0.35)),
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
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.35)),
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
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.82, 0.70, 0.48, 0.10)),
            BorderColor::all(Color::srgba(0.82, 0.70, 0.48, 0.28)),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .id();
    commands.entity(right).add_child(turn_mark);
}

pub(super) fn spawn_capture_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(gold_soft()),
            BorderColor::all(Color::srgba(0.824, 0.675, 0.420, 0.24)),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(if captured_color == ChessColor::White {
                ivory_piece()
            } else {
                walnut_piece()
            }),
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

pub(super) fn spawn_record_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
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

pub(super) fn spawn_move_panel(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
            height: Val::Px(172.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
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
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.96, 0.91, 0.82, 0.045)),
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

pub(super) fn spawn_turn_pill(commands: &mut Commands, assets: &UiAssets, root: Entity) {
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
    // The column is a full-width transparent strip; without this it sits
    // on top of the move-ledger buttons in the picking stack and swallows
    // their presses (the old focus system passed through it).
    commands.entity(column).insert(Pickable::IGNORE);
    let pill = commands
        .spawn((
            Hovered::default(),
            FocusPolicy::Block,
            TurnPill,
            Node {
                height: Val::Px(39.0),
                padding: UiRect::horizontal(Val::Px(15.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(glass(0.78)),
            BorderColor::all(glass_border()),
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
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(cream()),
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

// --------------------------------------------------------------------- syncs

pub(super) fn sync_undo_button(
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

pub(super) fn sync_topbar(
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

pub(super) fn animate_capture_panel(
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

#[allow(clippy::type_complexity)]
pub(super) fn sync_capture_meta(
    game: Res<Game>,
    mut ui: ResMut<UiState>,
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
    if lead == ui.last_capture_lead {
        return;
    }
    ui.last_capture_lead = lead;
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

pub(super) fn sync_capture_grid(
    mut commands: Commands,
    assets: Res<UiAssets>,
    game: Res<Game>,
    mut ui: ResMut<UiState>,
    grids: Query<(Entity, &CaptureGrid)>,
    children: Query<&Children>,
) {
    // Compare slices first so the common unchanged case allocates nothing.
    if ui.last_captured[0].as_slice() == game.captured_of(ChessColor::White)
        && ui.last_captured[1].as_slice() == game.captured_of(ChessColor::Black)
    {
        return;
    }
    let captured = [
        game.captured_of(ChessColor::White).to_vec(),
        game.captured_of(ChessColor::Black).to_vec(),
    ];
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
                border_radius: BorderRadius::all(Val::Px(9.0)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor::all(border),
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

pub(super) fn animate_capture_chips(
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
        *border = BorderColor::all(capture_chip_border(chip.0).mix(&glow_border, 1.0 - eased));
        for child in children.iter() {
            if let Ok(mut color) = text_colors.get_mut(child) {
                color.0 = capture_glyph(chip.0).with_alpha(eased);
            }
        }
        if t >= 1.0 {
            background.0 = capture_chip_bg(chip.0);
            *border = BorderColor::all(capture_chip_border(chip.0));
            commands.entity(entity).remove::<CaptureAppear>();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_players(
    game: Res<Game>,
    settings: Res<GameSettings>,
    ui: Res<UiState>,
    mut rows: Query<
        (
            &PlayerRow,
            Option<&Hovered>,
            Option<&Pressed>,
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
    for (row, hovered, pressed, mut background, mut border) in &mut rows {
        let active = row.0 == active_side && !game.status.is_over();
        background.0 = if active {
            Color::srgba(0.824, 0.675, 0.420, 0.10)
        } else if pressed.is_some() || hovered.is_some_and(|h| h.get()) {
            Color::srgba(0.96, 0.91, 0.82, 0.035)
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.36)
        } else {
            Color::NONE
        });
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
        // `last_captured` is refreshed by `sync_capture_grid` (which runs
        // after this system), so it holds last frame's captures: equality
        // means the label is already correct and needs no rebuild.
        let victim = label.0.opposite();
        let kinds = game.captured_of(victim);
        if ui.last_captured[capture_index(victim)].as_slice() == kinds {
            continue;
        }
        let mut sorted = kinds.to_vec();
        sorted.sort_by_key(|kind| std::cmp::Reverse(kind.value()));
        let mut string = String::new();
        for kind in sorted {
            string.push(crate::chess::Piece::new(victim, kind).glyph());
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

#[allow(clippy::type_complexity)]
pub(super) fn sync_record(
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
        *border = BorderColor::all(if active {
            Color::srgba(0.824, 0.675, 0.420, 0.22)
        } else {
            Color::NONE
        });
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

pub(super) fn sync_ambient_hint(
    atmosphere: Res<Atmosphere>,
    mut hints: Query<&mut Text, With<AmbientHint>>,
) {
    let string = if atmosphere.scene == 4 && atmosphere.motion {
        "DRAG TO ORBIT   ·   CLICK THE TREE TO STIR THE BLOSSOMS   ·   SCROLL TO ZOOM"
    } else {
        "DRAG TO ORBIT   ·   SCROLL TO ZOOM"
    };
    for mut text in &mut hints {
        if text.0 != string {
            text.0 = string.to_string();
        }
    }
}

pub(super) fn sync_turn(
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
        *color = BorderColor::all(border);
    }
}

pub(super) fn sync_move_list(
    mut commands: Commands,
    assets: Res<UiAssets>,
    game: Res<Game>,
    mut ui: ResMut<UiState>,
    lists: Query<Entity, With<MoveList>>,
    children: Query<&Children>,
    mut meta: Query<&mut Text, With<MoveMeta>>,
) {
    // Nothing to rebuild (or re-word) when the history has not changed.
    if game.history.len() == ui.last_history_len {
        return;
    }
    for mut label in &mut meta {
        let string = if game.history.is_empty() {
            "Ready".to_string()
        } else {
            let moves = game.history.len().div_ceil(2);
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

    let pairs = game.history.len().div_ceil(2);
    // The panel shows the most recent eight move pairs; the meta label
    // above keeps the full count.
    let first = pairs.saturating_sub(8);
    for pair in first..pairs {
        let row = commands
            .spawn((Node {
                width: Val::Percent(100.0),
                height: Val::Px(18.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },))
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
