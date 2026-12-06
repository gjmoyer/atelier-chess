//! The playable atelier: selection, legal moves, animated turns, undo and all
//! the small affordances that make a match feel considered.

use std::sync::atomic::{AtomicU64, Ordering};

use atelier_engine::Level;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::audio::{Sfx, SfxQueue};
use crate::board::{MARKER_Y, SQUARE_Y, square_at_world, square_center};
use crate::camera::MainCamera;
use crate::chess::{
    Color as ChessColor, DrawReason, GameStatus, Kind, Move, Piece, Position, Square,
};
use crate::input::PointerState;
use crate::pieces::{PieceAssets, PieceVisual, spawn_piece};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponent {
    Local,
    Atelier,
}

#[derive(Resource)]
pub struct GameSettings {
    pub side: ChessColor,
    pub sound: bool,
    pub opponent: Opponent,
    pub level: Level,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            side: ChessColor::White,
            sound: true,
            opponent: Opponent::Atelier,
            level: Level::Club,
        }
    }
}

impl GameSettings {
    pub fn is_local(&self) -> bool {
        self.opponent == Opponent::Local
    }

    pub fn is_human_turn(&self, turn: ChessColor) -> bool {
        self.is_local() || turn == self.side
    }

    pub fn ai_color(&self) -> Option<ChessColor> {
        (self.opponent == Opponent::Atelier).then_some(self.side.opposite())
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub mv: Move,
    pub san: String,
    pub by: ChessColor,
    pub by_human: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PendingPromotion {
    pub from: Square,
    pub to: Square,
    pub color: ChessColor,
}

#[derive(Clone)]
struct Snapshot {
    position: Position,
    last_move: Option<Move>,
    history_len: usize,
    captured: [Vec<Kind>; 2],
}

static GAME_REVISION: AtomicU64 = AtomicU64::new(0);

#[derive(Resource)]
pub struct Game {
    pub revision: u64,
    pub position: Position,
    pub status: GameStatus,
    pub selected: Option<Square>,
    pub legal_selected: Vec<Move>,
    pub history: Vec<HistoryEntry>,
    pub last_move: Option<Move>,
    /// Indexed by the colour of the captured pieces.
    pub captured: [Vec<Kind>; 2],
    pub pending_promotion: Option<PendingPromotion>,
    pub repetition_keys: Vec<u64>,
    undo_stack: Vec<Snapshot>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        let position = Position::initial();
        let repetition_key = atelier_engine::repetition_key(&position.to_fen())
            .expect("the initial position is valid");
        Self {
            revision: GAME_REVISION.fetch_add(1, Ordering::Relaxed),
            status: position.status(),
            position,
            selected: None,
            legal_selected: Vec::new(),
            history: Vec::new(),
            last_move: None,
            captured: [Vec::new(), Vec::new()],
            pending_promotion: None,
            repetition_keys: vec![repetition_key],
            undo_stack: Vec::new(),
        }
    }

    pub fn captured_of(&self, color: ChessColor) -> &[Kind] {
        &self.captured[index(color)]
    }

    pub fn material_score(&self, color: ChessColor) -> i32 {
        let value = |color: ChessColor| {
            (0u8..64)
                .filter_map(|raw| self.position.piece_at(Square::from_index(raw)))
                .filter(|piece| piece.color == color)
                .map(|piece| piece.kind.value())
                .sum::<i32>()
        };
        value(color) - value(color.opposite())
    }

    pub fn human_move_index(&self, side: ChessColor) -> Option<usize> {
        self.history
            .iter()
            .rposition(|entry| entry.by == side && entry.by_human)
    }

    fn is_threefold_repetition(&self) -> bool {
        let Some(&key) = self.repetition_keys.last() else {
            return false;
        };
        self.repetition_keys
            .iter()
            .filter(|&&seen| seen == key)
            .count()
            >= 3
    }

    fn refresh_status(&mut self) {
        let base = self.position.status();
        self.status = match base {
            GameStatus::Checkmate { .. } | GameStatus::Draw(_) => base,
            _ if self.is_threefold_repetition() => {
                GameStatus::Draw(DrawReason::ThreefoldRepetition)
            }
            _ => base,
        };
    }

    pub fn undo_index(&self, settings: &GameSettings) -> Option<usize> {
        if settings.is_local() {
            self.history.len().checked_sub(1)
        } else {
            self.human_move_index(settings.side)
        }
    }

    pub fn can_undo(&self, settings: &GameSettings) -> bool {
        self.undo_index(settings).is_some()
    }
}

fn index(color: ChessColor) -> usize {
    match color {
        ChessColor::White => 0,
        ChessColor::Black => 1,
    }
}

#[derive(Resource, Default)]
pub struct GameRequests {
    pub new_game: bool,
    pub undo: bool,
    pub promotion: Option<Kind>,
    pub external_move: Option<(Square, Square, Option<Kind>)>,
}

#[derive(Component)]
struct MoveTween {
    start: Vec3,
    end: Vec3,
    elapsed: f32,
    duration: f32,
    lift: f32,
    promotion: Option<(ChessColor, Kind, Square)>,
}

#[derive(Component)]
struct CaptureTween {
    start: Vec3,
    start_rotation: Quat,
    elapsed: f32,
    duration: f32,
}

#[derive(Component)]
struct SpawnPop {
    elapsed: f32,
    duration: f32,
    delay: f32,
}

#[derive(Component)]
struct LegalDot {
    square: Square,
}

#[derive(Component)]
struct LegalCapture {
    square: Square,
}

#[derive(Component)]
struct SelectionMarker;

#[derive(Component)]
struct LastMoveMarker(u8);

#[derive(Component)]
struct CheckMarker;

/// Present while a move or capture is being animated. The computer opponent
/// waits for the board to settle before it starts thinking.
#[derive(Component)]
pub struct PieceAnimation;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameSettings>()
            .init_resource::<GameRequests>()
            .add_systems(Startup, setup_game.after(crate::pieces::setup_piece_assets))
            .add_systems(
                Update,
                (
                    handle_board_pointer,
                    process_requests,
                    animate_move_tweens,
                    animate_capture_tweens,
                    animate_spawn_pops,
                    sync_markers,
                )
                    .chain(),
            );
    }
}

fn setup_game(
    mut commands: Commands,
    assets: Res<PieceAssets>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let game = Game::new();
    spawn_all_pieces(&mut commands, &assets, &game.position, true);
    commands.insert_resource(game);
    spawn_marker_entities(&mut commands, &asset_server, &mut meshes, &mut materials);
}

fn spawn_all_pieces(
    commands: &mut Commands,
    assets: &PieceAssets,
    position: &Position,
    animate: bool,
) {
    for rank in 0..8u8 {
        for file in 0..8u8 {
            let square = Square::new(file, rank);
            if let Some(piece) = position.piece_at(square) {
                let entity = spawn_piece(commands, assets, piece, square);
                if animate {
                    let rank_wave = match piece.color {
                        ChessColor::White => 7 - rank,
                        ChessColor::Black => rank,
                    };
                    commands.entity(entity).insert(SpawnPop {
                        elapsed: 0.0,
                        duration: 0.52,
                        delay: 0.018 * (rank_wave as f32 + file as f32 * 0.35),
                    });
                }
            }
        }
    }
}

fn spawn_marker_entities(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let plane = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
    let marker_material = |texture: Handle<Image>, tint: Color, mode: AlphaMode| StandardMaterial {
        base_color: tint,
        base_color_texture: Some(texture),
        alpha_mode: mode,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let dot_material = materials.add(marker_material(
        asset_server.load("textures/marker_move.png"),
        Color::srgb(0.85, 0.64, 0.34),
        AlphaMode::Add,
    ));
    let capture_material = materials.add(marker_material(
        asset_server.load("textures/marker_capture.png"),
        Color::srgb(0.85, 0.62, 0.32),
        AlphaMode::Add,
    ));
    let selection_material = materials.add(marker_material(
        asset_server.load("textures/marker_select.png"),
        Color::srgb(1.0, 0.84, 0.52),
        AlphaMode::Blend,
    ));
    let last_material = materials.add(marker_material(
        asset_server.load("textures/marker_last.png"),
        Color::srgb(1.0, 0.80, 0.48),
        AlphaMode::Blend,
    ));
    let check_material = materials.add(marker_material(
        asset_server.load("textures/marker_check.png"),
        Color::WHITE,
        AlphaMode::Add,
    ));

    for rank in 0..8u8 {
        for file in 0..8u8 {
            let square = Square::new(file, rank);
            let center = square_center(square);
            let add = |commands: &mut Commands,
                       mesh: Handle<Mesh>,
                       material: Handle<StandardMaterial>,
                       size: f32,
                       lift: f32,
                       dot: Option<Square>,
                       capture: Option<Square>| {
                let mut entity = commands.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(center + Vec3::Y * (MARKER_Y - SQUARE_Y + lift))
                        .with_scale(Vec3::new(size, 1.0, size)),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
                if let Some(square) = dot {
                    entity.insert(LegalDot { square });
                }
                if let Some(square) = capture {
                    entity.insert(LegalCapture { square });
                }
            };
            add(
                commands,
                plane.clone(),
                dot_material.clone(),
                0.28,
                0.0012,
                Some(square),
                None,
            );
            add(
                commands,
                plane.clone(),
                capture_material.clone(),
                0.92,
                0.0011,
                None,
                Some(square),
            );
        }
    }

    commands.spawn((
        SelectionMarker,
        Mesh3d(plane.clone()),
        MeshMaterial3d(selection_material),
        Transform::from_xyz(0.0, MARKER_Y, 0.0).with_scale(Vec3::new(0.92, 1.0, 0.92)),
        Visibility::Hidden,
        NotShadowCaster,
    ));
    for slot in 0..2u8 {
        commands.spawn((
            LastMoveMarker(slot),
            Mesh3d(plane.clone()),
            MeshMaterial3d(last_material.clone()),
            Transform::from_xyz(0.0, MARKER_Y, 0.0).with_scale(Vec3::new(0.92, 1.0, 0.92)),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    commands.spawn((
        CheckMarker,
        Mesh3d(plane),
        MeshMaterial3d(check_material),
        Transform::from_xyz(0.0, MARKER_Y, 0.0).with_scale(Vec3::new(0.96, 1.0, 0.96)),
        Visibility::Hidden,
        NotShadowCaster,
    ));
}

fn piece_at_ray(ray: &bevy::math::Ray3d, position: &Position) -> Option<Square> {
    let dir = *ray.direction;
    let mut best: Option<(f32, Square)> = None;
    for raw in 0u8..64 {
        let square = Square::from_index(raw);
        let Some(piece) = position.piece_at(square) else {
            continue;
        };
        let center = square_center(square);
        let origin = Vec2::new(ray.origin.x - center.x, ray.origin.z - center.z);
        let direction = Vec2::new(dir.x, dir.z);
        let a = direction.length_squared();
        if a < 1e-6 {
            continue;
        }
        let b = 2.0 * origin.dot(direction);
        let c = origin.length_squared() - 0.34 * 0.34;
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            continue;
        }
        let root = (-b - discriminant.sqrt()) / (2.0 * a);
        if root <= 0.0 {
            continue;
        }
        let height = match piece.kind {
            Kind::King => 1.42,
            Kind::Queen => 1.28,
            Kind::Bishop => 1.04,
            Kind::Knight => 1.06,
            Kind::Rook => 0.92,
            Kind::Pawn => 0.82,
        };
        let y = ray.origin.y + dir.y * root;
        if y < SQUARE_Y - 0.02 || y > SQUARE_Y + height {
            continue;
        }
        if best.is_none_or(|(t, _)| root < t) {
            best = Some((root, square));
        }
    }
    best.map(|(_, square)| square)
}

fn handle_board_pointer(
    pointer: Res<PointerState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut game: ResMut<Game>,
    settings: Res<GameSettings>,
    mut queue: ResMut<SfxQueue>,
    mut commands: Commands,
    piece_assets: Res<PieceAssets>,
    visuals: Query<(Entity, &PieceVisual, &Transform)>,
    tweens: Query<(), Or<(With<MoveTween>, With<CaptureTween>)>>,
) {
    if !pointer.click_released || game.pending_promotion.is_some() {
        return;
    }
    if !tweens.is_empty() || game.status.is_over() {
        return;
    }
    if pointer.over_ui || !settings.is_human_turn(game.position.turn) {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };
    let denominator = ray.direction.y;
    if denominator.abs() < 1e-6 {
        return;
    }
    let distance = (SQUARE_Y - ray.origin.y) / denominator;
    if distance <= 0.0 {
        return;
    }
    let world = ray.origin + *ray.direction * distance;
    let plane_square = square_at_world(world);
    let piece_square = piece_at_ray(&ray, &game.position);
    // When a piece is selected, a legal destination on the board plane wins over
    // a nearby tall piece, so captures and pawn pushes stay easy to click.
    let square = if game.selected.is_some() {
        plane_square
            .filter(|square| game.legal_selected.iter().any(|mv| mv.to == *square))
            .or(piece_square)
            .or(plane_square)
    } else {
        piece_square.or(plane_square)
    };
    let Some(square) = square else {
        game.selected = None;
        game.legal_selected.clear();
        return;
    };

    if let Some(selected) = game.selected {
        if selected == square {
            game.selected = None;
            game.legal_selected.clear();
            return;
        }
        let targets: Vec<Move> = game
            .legal_selected
            .iter()
            .copied()
            .filter(|mv| mv.to == square)
            .collect();
        if !targets.is_empty() {
            if targets.len() > 1 && targets.iter().all(|mv| mv.promotion.is_some()) {
                game.pending_promotion = Some(PendingPromotion {
                    from: selected,
                    to: square,
                    color: game.position.turn,
                });
                queue.0.push(Sfx::Select);
                return;
            }
            apply_move_with_animation(
                &mut commands,
                &piece_assets,
                &mut game,
                targets[0],
                &visuals,
                &mut queue,
                true,
            );
            return;
        }
        let clicked_piece = game.position.piece_at(square);
        if clicked_piece.is_some_and(|piece| piece.color == game.position.turn) {
            select_square(&mut game, square);
            queue.0.push(Sfx::Select);
        } else {
            game.selected = None;
            game.legal_selected.clear();
        }
        return;
    }

    if game
        .position
        .piece_at(square)
        .is_some_and(|piece| piece.color == game.position.turn)
    {
        select_square(&mut game, square);
        queue.0.push(Sfx::Select);
    }
}

fn select_square(game: &mut Game, square: Square) {
    game.selected = Some(square);
    game.legal_selected = game.position.legal_moves_from(square);
}

fn apply_move_with_animation(
    commands: &mut Commands,
    assets: &PieceAssets,
    game: &mut Game,
    mv: Move,
    visuals: &Query<(Entity, &PieceVisual, &Transform)>,
    queue: &mut SfxQueue,
    by_human: bool,
) {
    let Some(next_position) = game.position.apply(mv) else {
        return;
    };
    let snapshot = Snapshot {
        position: game.position.clone(),
        last_move: game.last_move,
        history_len: game.history.len(),
        captured: game.captured.clone(),
    };
    let mover_color = game.position.turn;
    let moving_piece = game.position.piece_at(mv.from).expect("move has a piece");
    let san = game.position.san(mv);
    let capture_square = if mv.en_passant {
        Square::new(mv.to.file(), mv.from.rank())
    } else {
        mv.to
    };
    let captured_piece = game.position.piece_at(capture_square);

    let moving_entity = visuals
        .iter()
        .find(|(_, visual, _)| visual.square == mv.from)
        .map(|(entity, _, _)| entity);
    let captured_visual = visuals.iter().find(|(entity, visual, _)| {
        visual.square == capture_square && Some(*entity) != moving_entity
    });
    let captured_entity = captured_visual.map(|(entity, _, _)| entity);
    let captured_rotation = captured_visual
        .map(|(_, _, transform)| transform.rotation)
        .unwrap_or(Quat::IDENTITY);
    let rook_move = if mv.castle {
        let (from_file, to_file) = if mv.to.file() == 6 {
            (7u8, 5u8)
        } else {
            (0u8, 3u8)
        };
        let rook_from = Square::new(from_file, mv.from.rank());
        let rook_to = Square::new(to_file, mv.from.rank());
        visuals
            .iter()
            .find(|(_, visual, _)| visual.square == rook_from)
            .map(|(entity, _, _)| (entity, rook_from, rook_to))
    } else {
        None
    };

    let start = square_center(mv.from) + Vec3::Y * 0.002;
    let end = square_center(mv.to) + Vec3::Y * 0.002;
    if let Some(entity) = moving_entity {
        if let Some((_, _, transform)) = visuals.iter().find(|(seen, _, _)| *seen == entity) {
            let mut transform = *transform;
            transform.scale = Vec3::ONE;
            commands.entity(entity).insert(transform);
        }
        commands.entity(entity).remove::<SpawnPop>();
        commands.entity(entity).insert((
            MoveTween {
                start,
                end,
                elapsed: 0.0,
                duration: 0.36,
                lift: if moving_piece.kind == Kind::Knight {
                    0.23
                } else {
                    0.14
                },
                promotion: mv.promotion.map(|kind| (mover_color, kind, mv.to)),
            },
            PieceVisual {
                color: mover_color,
                kind: mv.promotion.unwrap_or(moving_piece.kind),
                square: mv.to,
            },
            PieceAnimation,
        ));
    }
    if let Some((rook_entity, rook_from, rook_to)) = rook_move {
        if let Some((_, _, transform)) = visuals.iter().find(|(seen, _, _)| *seen == rook_entity) {
            let mut transform = *transform;
            transform.scale = Vec3::ONE;
            commands.entity(rook_entity).insert(transform);
        }
        commands.entity(rook_entity).remove::<SpawnPop>();
        commands.entity(rook_entity).insert((
            MoveTween {
                start: square_center(rook_from) + Vec3::Y * 0.002,
                end: square_center(rook_to) + Vec3::Y * 0.002,
                elapsed: 0.0,
                duration: 0.36,
                lift: 0.06,
                promotion: None,
            },
            PieceVisual {
                color: mover_color,
                kind: Kind::Rook,
                square: rook_to,
            },
            PieceAnimation,
        ));
    }
    if let Some(entity) = captured_entity {
        if let Some((_, _, transform)) = visuals.iter().find(|(seen, _, _)| *seen == entity) {
            let mut transform = *transform;
            transform.scale = Vec3::ONE;
            commands.entity(entity).insert(transform);
        }
        commands.entity(entity).remove::<SpawnPop>();
        commands.entity(entity).insert((
            CaptureTween {
                start: square_center(capture_square) + Vec3::Y * 0.002,
                start_rotation: captured_rotation,
                elapsed: 0.0,
                duration: 0.28,
            },
            PieceAnimation,
        ));
    }

    if let Some(piece) = captured_piece {
        game.captured[index(piece.color)].push(piece.kind);
    }

    game.position = next_position;
    game.repetition_keys.push(
        atelier_engine::repetition_key(&game.position.to_fen())
            .expect("a legal position has a repetition key"),
    );
    game.refresh_status();
    game.last_move = Some(mv);
    game.history.push(HistoryEntry {
        mv,
        san,
        by: mover_color,
        by_human,
    });
    game.undo_stack.push(snapshot);
    game.selected = None;
    game.legal_selected.clear();

    match game.status {
        GameStatus::Checkmate { .. } | GameStatus::Draw(_) => {
            queue.0.push(if captured_piece.is_some() {
                Sfx::Capture
            } else {
                Sfx::Place
            });
            queue.0.push(Sfx::Finish);
        }
        GameStatus::Check => {
            queue.0.push(if captured_piece.is_some() {
                Sfx::Capture
            } else {
                Sfx::Place
            });
            queue.0.push(Sfx::Check);
        }
        _ => {
            queue.0.push(if captured_piece.is_some() {
                Sfx::Capture
            } else {
                Sfx::Place
            });
        }
    }
    let _ = assets;
}

fn process_requests(
    mut commands: Commands,
    assets: Res<PieceAssets>,
    mut requests: ResMut<GameRequests>,
    mut game: ResMut<Game>,
    settings: Res<GameSettings>,
    visuals: Query<(Entity, &PieceVisual, &Transform)>,
    mut queue: ResMut<SfxQueue>,
) {
    if requests.new_game {
        requests.new_game = false;
        requests.undo = false;
        requests.promotion = None;
        requests.external_move = None;
        for (entity, _, _) in &visuals {
            commands.entity(entity).despawn();
        }
        *game = Game::new();
        spawn_all_pieces(&mut commands, &assets, &game.position, true);
        return;
    }
    if requests.undo {
        requests.undo = false;
        requests.external_move = None;
        if game.pending_promotion.take().is_some() {
            game.selected = None;
            game.legal_selected.clear();
            return;
        }
        if let Some(index) = game.undo_index(&settings) {
            if let Some(snapshot) = game.undo_stack.get(index).cloned() {
                for (entity, _, _) in &visuals {
                    commands.entity(entity).despawn();
                }
                game.undo_stack.truncate(index);
                game.position = snapshot.position;
                game.last_move = snapshot.last_move;
                game.history.truncate(snapshot.history_len);
                game.captured = snapshot.captured;
                game.selected = None;
                game.legal_selected.clear();
                game.pending_promotion = None;
                game.repetition_keys.truncate(snapshot.history_len + 1);
                game.refresh_status();
                spawn_all_pieces(&mut commands, &assets, &game.position, true);
            }
        }
        return;
    }
    if let Some(kind) = requests.promotion.take() {
        if let Some(pending) = game.pending_promotion.take() {
            let mv = game.position.legal_moves().into_iter().find(|mv| {
                mv.from == pending.from && mv.to == pending.to && mv.promotion == Some(kind)
            });
            if let Some(mv) = mv {
                apply_move_with_animation(
                    &mut commands,
                    &assets,
                    &mut game,
                    mv,
                    &visuals,
                    &mut queue,
                    true,
                );
            } else {
                game.pending_promotion = Some(pending);
            }
        }
    }

    if let Some((from, to, promotion)) = requests.external_move.take() {
        if settings.is_local()
            || game.status.is_over()
            || settings.is_human_turn(game.position.turn)
            || game.pending_promotion.is_some()
        {
            return;
        }
        if let Some(mv) = game
            .position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.from == from && mv.to == to && mv.promotion == promotion)
        {
            apply_move_with_animation(
                &mut commands,
                &assets,
                &mut game,
                mv,
                &visuals,
                &mut queue,
                false,
            );
        }
    }
}

fn animate_move_tweens(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<PieceAssets>,
    mut moving: Query<(Entity, &mut Transform, &mut MoveTween)>,
) {
    for (entity, mut transform, mut tween) in &mut moving {
        tween.elapsed += time.delta_secs();
        let t = (tween.elapsed / tween.duration).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        let mut position = tween.start.lerp(tween.end, eased);
        position.y += (std::f32::consts::PI * t).sin() * tween.lift;
        transform.translation = position;
        if t >= 1.0 {
            transform.translation = tween.end;
            if let Some((color, kind, square)) = tween.promotion {
                commands.entity(entity).despawn();
                let promoted = spawn_piece(&mut commands, &assets, Piece::new(color, kind), square);
                commands.entity(promoted).insert((
                    SpawnPop {
                        elapsed: 0.0,
                        duration: 0.32,
                        delay: 0.0,
                    },
                    PieceAnimation,
                ));
            } else {
                commands.entity(entity).remove::<MoveTween>();
                commands.entity(entity).remove::<PieceAnimation>();
            }
        }
    }
}

fn animate_capture_tweens(
    time: Res<Time>,
    mut commands: Commands,
    mut captured: Query<(Entity, &mut Transform, &mut CaptureTween)>,
) {
    for (entity, mut transform, mut tween) in &mut captured {
        tween.elapsed += time.delta_secs();
        let t = (tween.elapsed / tween.duration).clamp(0.0, 1.0);
        transform.translation = tween.start + Vec3::Y * (t * 0.13);
        transform.scale = Vec3::splat((1.0 - t).max(0.0));
        transform.rotation = tween.start_rotation * Quat::from_rotation_y(t * 0.9);
        if t >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn animate_spawn_pops(
    time: Res<Time>,
    mut commands: Commands,
    mut popping: Query<(Entity, &mut Transform, &mut SpawnPop)>,
) {
    for (entity, mut transform, mut pop) in &mut popping {
        pop.elapsed += time.delta_secs();
        let t = ((pop.elapsed - pop.delay) / pop.duration).clamp(0.0, 1.0);
        if t <= 0.0 {
            transform.scale = Vec3::splat(0.01);
            continue;
        }
        let t1 = t - 1.0;
        let back = 1.0 + 2.3 * t1 * t1 * t1 + 1.3 * t1 * t1;
        transform.scale = Vec3::splat(back.max(0.01));
        if t >= 1.0 {
            transform.scale = Vec3::ONE;
            commands.entity(entity).remove::<SpawnPop>();
            commands.entity(entity).remove::<PieceAnimation>();
        }
    }
}

fn sync_markers(
    game: Res<Game>,
    mut markers: Query<
        (
            &mut Visibility,
            &mut Transform,
            Option<&LegalDot>,
            Option<&LegalCapture>,
            Option<&SelectionMarker>,
            Option<&LastMoveMarker>,
            Option<&CheckMarker>,
        ),
        Or<(
            With<LegalDot>,
            With<LegalCapture>,
            With<SelectionMarker>,
            With<LastMoveMarker>,
            With<CheckMarker>,
        )>,
    >,
) {
    let mut dots = [false; 64];
    let mut captures = [false; 64];
    if game.selected.is_some() {
        for mv in &game.legal_selected {
            let capture = mv.en_passant || game.position.piece_at(mv.to).is_some();
            if capture {
                captures[mv.to.index()] = true;
            } else {
                dots[mv.to.index()] = true;
            }
        }
    }

    let check_square = if game.position.is_in_check(game.position.turn) {
        game.position.king_square(game.position.turn)
    } else {
        None
    };

    for (mut visibility, mut transform, dot, capture, selection, last, check) in &mut markers {
        let mut visible = false;
        if let Some(dot) = dot {
            visible = dots[dot.square.index()];
        } else if let Some(capture) = capture {
            visible = captures[capture.square.index()];
        } else if selection.is_some() {
            if let Some(square) = game.selected {
                visible = true;
                transform.translation =
                    square_center(square) + Vec3::Y * (MARKER_Y - SQUARE_Y + 0.0015);
            }
        } else if let Some(last) = last {
            if let Some(mv) = game.last_move {
                let square = if last.0 == 0 { mv.from } else { mv.to };
                visible = true;
                transform.translation = square_center(square) + Vec3::Y * (MARKER_Y - SQUARE_Y);
            }
        } else if check.is_some() {
            if let Some(square) = check_square {
                visible = true;
                transform.translation =
                    square_center(square) + Vec3::Y * (MARKER_Y - SQUARE_Y + 0.0006);
            }
        }
        let target = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != target {
            *visibility = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history(color: ChessColor, index: u8) -> HistoryEntry {
        HistoryEntry {
            mv: Move::normal(Square::new(4, index), Square::new(4, index + 1)),
            san: String::new(),
            by: color,
            by_human: true,
        }
    }

    fn atelier(side: ChessColor) -> GameSettings {
        GameSettings {
            side,
            opponent: Opponent::Atelier,
            ..default()
        }
    }

    #[test]
    fn local_undo_takes_back_one_ply() {
        let mut game = Game::new();
        game.history.push(history(ChessColor::White, 1));
        game.history.push(history(ChessColor::Black, 6));
        let settings = GameSettings {
            opponent: Opponent::Local,
            ..default()
        };
        assert_eq!(game.undo_index(&settings), Some(1));
    }

    #[test]
    fn atelier_undo_reverts_to_before_the_human_reply() {
        let mut game = Game::new();
        let settings = atelier(ChessColor::White);
        game.history.push(history(ChessColor::White, 1));
        game.history.push(history(ChessColor::Black, 6));
        game.history.push(history(ChessColor::White, 1));
        game.history.push(history(ChessColor::Black, 6));
        assert_eq!(game.undo_index(&settings), Some(2));

        let as_black = atelier(ChessColor::Black);
        assert_eq!(game.undo_index(&as_black), Some(3));
    }

    #[test]
    fn atelier_undo_waits_for_a_human_move() {
        let mut game = Game::new();
        game.history.push(history(ChessColor::White, 1));
        assert_eq!(game.undo_index(&atelier(ChessColor::Black)), None);
        assert!(!game.can_undo(&atelier(ChessColor::Black)));
    }

    #[test]
    fn threefold_repetition_is_a_draw() {
        let mut game = Game::new();
        for uci in [
            "g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1", "f6g8",
        ] {
            let mv = game
                .position
                .legal_moves()
                .into_iter()
                .find(|mv| mv.uci() == uci)
                .unwrap_or_else(|| panic!("missing {uci}"));
            game.position = game.position.apply(mv).unwrap();
            game.repetition_keys
                .push(atelier_engine::repetition_key(&game.position.to_fen()).unwrap());
            game.refresh_status();
        }
        assert_eq!(
            game.status,
            GameStatus::Draw(DrawReason::ThreefoldRepetition)
        );
    }

    #[test]
    fn material_score_reads_the_board_not_the_capture_list() {
        let mut game = Game::new();
        game.position = Position::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap();
        assert_eq!(game.material_score(ChessColor::White), 9);
        assert_eq!(game.material_score(ChessColor::Black), -9);
    }

    #[test]
    fn undo_ignores_ai_moves_after_a_side_switch() {
        let mut game = Game::new();
        let mut white = history(ChessColor::White, 1);
        white.by_human = true;
        let mut black = history(ChessColor::Black, 6);
        black.by_human = false;
        game.history.push(white);
        game.history.push(black);
        assert_eq!(game.human_move_index(ChessColor::White), Some(0));
        assert_eq!(game.human_move_index(ChessColor::Black), None);
    }
}
