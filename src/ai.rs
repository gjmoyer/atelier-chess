//! The computer opponent: a cancellable worker thread around the native
//! `atelier-engine` search, presented as a calm “thinking” state in the HUD.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use atelier_engine::{Level, SearchResult, search_with_history};
use bevy::prelude::*;

use crate::chess::{Color as ChessColor, Kind, Square};
use crate::game::{Game, GameRequests, GameSettings, Opponent, PieceAnimation};

#[derive(Resource, Default)]
pub struct AiStatus {
    pub thinking: bool,
}

#[derive(Resource)]
struct AiState {
    thinking: bool,
    active_level: Level,
    active_side: ChessColor,
    active_revision: u64,
    active_history_len: usize,
    receiver: Option<Mutex<Receiver<SearchResult>>>,
    cancel: Option<Arc<AtomicBool>>,
    pending: Option<SearchResult>,
    started: Option<Instant>,
    minimum_think: Duration,
    cooldown_until: Option<Instant>,
}

impl Default for AiState {
    fn default() -> Self {
        Self {
            thinking: false,
            active_level: Level::Club,
            active_side: ChessColor::White,
            active_revision: 0,
            active_history_len: 0,
            receiver: None,
            cancel: None,
            pending: None,
            started: None,
            minimum_think: Duration::from_millis(500),
            cooldown_until: None,
        }
    }
}

impl AiState {
    fn stop(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.thinking = false;
        self.receiver = None;
        self.pending = None;
        self.started = None;
    }
}

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AiState>()
            .init_resource::<AiStatus>()
            .add_systems(Update, drive_ai);
    }
}

fn minimum_think(level: Level) -> Duration {
    match level {
        Level::Studio => Duration::from_millis(450),
        Level::Club => Duration::from_millis(600),
        Level::Master => Duration::from_millis(800),
    }
}

fn fallback_move(game: &Game) -> Option<(Square, Square, Option<Kind>)> {
    game.position
        .legal_moves()
        .first()
        .map(|mv| (mv.from, mv.to, mv.promotion))
}

fn choose_move(
    game: &Game,
    result: Option<SearchResult>,
) -> Option<(Square, Square, Option<Kind>)> {
    let engine_move = result
        .and_then(|result| result.best_move)
        .and_then(|best| parse_uci(best.as_str()))
        .filter(|(from, to, promotion)| {
            game.position
                .legal_moves()
                .into_iter()
                .any(|mv| mv.from == *from && mv.to == *to && mv.promotion == *promotion)
        });
    engine_move.or_else(|| fallback_move(game))
}

fn parse_uci(uci: &str) -> Option<(Square, Square, Option<Kind>)> {
    let bytes = uci.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    let file = |byte: u8| -> Option<u8> { (b'a'..=b'h').contains(&byte).then_some(byte - b'a') };
    let rank = |byte: u8| -> Option<u8> { (b'1'..=b'8').contains(&byte).then_some(byte - b'1') };
    let from = Square::new(file(bytes[0])?, rank(bytes[1])?);
    let to = Square::new(file(bytes[2])?, rank(bytes[3])?);
    let promotion = if bytes.len() >= 5 {
        Some(match bytes[4] {
            b'q' => Kind::Queen,
            b'r' => Kind::Rook,
            b'b' => Kind::Bishop,
            b'n' => Kind::Knight,
            _ => return None,
        })
    } else {
        None
    };
    Some((from, to, promotion))
}

fn drive_ai(
    mut state: ResMut<AiState>,
    mut status: ResMut<AiStatus>,
    settings: Res<GameSettings>,
    game: Res<Game>,
    mut requests: ResMut<GameRequests>,
    animations: Query<(), With<PieceAnimation>>,
) {
    let ai_turn = settings.opponent == Opponent::Atelier
        && !game.status.is_over()
        && game.position.turn != settings.side;
    let controlling = requests.new_game || requests.undo;

    // Cancel a stale or superseded search before it can touch the board.
    if state.thinking {
        // The position can only change through a move (history grows), an
        // undo/new game (revision changes), or a settings change — checking
        // those is equivalent to comparing FENs without rebuilding one per
        // frame.
        let stale = !ai_turn
            || animations.iter().next().is_some()
            || game.history.len() != state.active_history_len
            || settings.level != state.active_level
            || settings.side != state.active_side
            || game.revision != state.active_revision
            || controlling;
        if stale {
            state.stop();
            status.thinking = false;
            return;
        }

        let mut received = None;
        let mut disconnected = false;
        if let Some(receiver) = &state.receiver {
            let receiver = receiver.lock().expect("engine receiver poisoned");
            match receiver.try_recv() {
                Ok(result) => received = Some(result),
                Err(TryRecvError::Disconnected) => disconnected = true,
                Err(TryRecvError::Empty) => {}
            }
        }
        if disconnected {
            state.stop();
            status.thinking = false;
            if let Some(fallback) = fallback_move(&game) {
                requests.external_move = Some(fallback);
            }
            return;
        }
        if let Some(result) = received {
            state.pending = Some(result);
            state.receiver = None;
        }

        let started = state.started.unwrap_or_else(Instant::now);
        let elided = started.elapsed();
        let timed_out = elided > Duration::from_secs(7);
        if timed_out {
            if let Some(cancel) = state.cancel.take() {
                cancel.store(true, Ordering::Relaxed);
            }
            state.pending = None;
        }

        if timed_out || (state.pending.is_some() && elided >= state.minimum_think) {
            let chosen = choose_move(&game, state.pending.take());
            state.stop();
            status.thinking = false;
            if let Some(chosen) = chosen {
                requests.external_move = Some(chosen);
                state.cooldown_until = Some(Instant::now() + Duration::from_millis(80));
            }
            return;
        }
    }

    if state.thinking {
        status.thinking = true;
        return;
    }
    status.thinking = false;

    if !ai_turn || controlling || !animations.is_empty() || game.pending_promotion.is_some() {
        return;
    }
    if state
        .cooldown_until
        .is_some_and(|cooldown| Instant::now() < cooldown)
    {
        return;
    }

    let fen = game.position.to_fen();
    let history = game.repetition_keys.clone();
    let level = settings.level;
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    thread::spawn(move || {
        let result = search_with_history(&fen, &history, level, worker_cancel);
        let _ = sender.send(result);
    });

    state.thinking = true;
    state.active_level = level;
    state.active_side = settings.side;
    state.active_revision = game.revision;
    state.active_history_len = game.history.len();
    state.receiver = Some(Mutex::new(receiver));
    state.cancel = Some(cancel);
    state.pending = None;
    state.started = Some(Instant::now());
    state.minimum_think = minimum_think(level);
    state.cooldown_until = None;
    status.thinking = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chess::Position;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn illegal_engine_moves_fall_back_to_a_legal_move() {
        let game = Game::new();
        let fake = SearchResult {
            best_move: Some("e2e5".into()),
            score: 0,
            depth: 1,
            nodes: 0,
            elapsed_ms: 0,
        };
        let (from, to, promotion) = choose_move(&game, Some(fake)).expect("a fallback move exists");
        assert!(
            game.position
                .legal_moves()
                .into_iter()
                .any(|mv| mv.from == from && mv.to == to && mv.promotion == promotion)
        );
    }

    #[test]
    fn atelier_worker_answers_a_human_move() {
        let mut game = Game::new();
        let e4 = game
            .position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.from == Square::new(4, 1) && mv.to == Square::new(4, 3))
            .expect("e2e4 is legal");
        game.position = game.position.apply(e4).expect("the move applies");
        game.status = game.position.status();

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(GameSettings {
                opponent: Opponent::Atelier,
                side: ChessColor::White,
                level: Level::Club,
                ..default()
            })
            .insert_resource(game)
            .init_resource::<GameRequests>()
            .init_resource::<AiStatus>()
            .init_resource::<AiState>()
            .add_systems(Update, drive_ai);

        let mut saw_thinking = false;
        let mut answered = None;
        for _ in 0..150 {
            app.update();
            saw_thinking |= app.world().resource::<AiStatus>().thinking;
            if let Some(answer) = app.world().resource::<GameRequests>().external_move {
                answered = Some(answer);
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }

        assert!(saw_thinking, "the HUD reports the search");
        let (from, to, promotion) = answered.expect("the atelier answers within three seconds");
        let game = app.world().resource::<Game>();
        assert!(
            game.position
                .legal_moves()
                .into_iter()
                .any(|mv| { mv.from == from && mv.to == to && mv.promotion == promotion }),
            "the app accepts the engine's move"
        );
    }

    #[test]
    fn club_moves_round_trip_through_app_rules() {
        let mut position = Position::initial();
        for ply in 0..10 {
            let result = atelier_engine::search(
                &position.to_fen(),
                Level::Club,
                Arc::new(AtomicBool::new(false)),
            );
            let uci = result.best_move.expect("the engine finds a move");
            let (from, to, promotion) = parse_uci(&uci).expect("a UCI move");
            let mv = position
                .legal_moves()
                .into_iter()
                .find(|mv| mv.from == from && mv.to == to && mv.promotion == promotion)
                .unwrap_or_else(|| panic!("illegal engine move {uci} at ply {ply}"));
            position = position.apply(mv).expect("the move applies");
        }
    }
}
