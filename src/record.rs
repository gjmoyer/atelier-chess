//! The house ledger: results against the atelier, kept at every skill level.

use std::fs;
use std::path::PathBuf;

use atelier_engine::Level;
use bevy::prelude::*;

use crate::chess::{Color as ChessColor, GameStatus};
use crate::game::{Game, GameSettings};

pub const LEVELS: [Level; 3] = [Level::Studio, Level::Club, Level::Master];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win,
    Loss,
    Draw,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelRecord {
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
}

impl LevelRecord {
    pub const fn games(self) -> u32 {
        self.wins + self.losses + self.draws
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchRecord {
    levels: [LevelRecord; 3],
}

impl MatchRecord {
    pub fn at(&self, level: Level) -> LevelRecord {
        self.levels[level_index(level)]
    }

    pub fn total(&self) -> LevelRecord {
        self.levels
            .iter()
            .copied()
            .fold(LevelRecord::default(), |total, level| LevelRecord {
                wins: total.wins + level.wins,
                losses: total.losses + level.losses,
                draws: total.draws + level.draws,
            })
    }

    fn add(&mut self, level: Level, outcome: Outcome) {
        let entry = &mut self.levels[level_index(level)];
        match outcome {
            Outcome::Win => entry.wins = entry.wins.saturating_add(1),
            Outcome::Loss => entry.losses = entry.losses.saturating_add(1),
            Outcome::Draw => entry.draws = entry.draws.saturating_add(1),
        }
    }

    fn remove(&mut self, level: Level, outcome: Outcome) {
        let entry = &mut self.levels[level_index(level)];
        match outcome {
            Outcome::Win => entry.wins = entry.wins.saturating_sub(1),
            Outcome::Loss => entry.losses = entry.losses.saturating_sub(1),
            Outcome::Draw => entry.draws = entry.draws.saturating_sub(1),
        }
    }
}

fn level_index(level: Level) -> usize {
    match level {
        Level::Studio => 0,
        Level::Club => 1,
        Level::Master => 2,
    }
}

/// The game whose result has been counted. A new revision is a new match, so
/// a game can never be counted twice at once; but undoing a finished game
/// retracts its result, so the ledger ends up holding the outcome of the
/// match as it was actually left (see `record_finished_games`).
#[derive(Resource, Debug)]
struct RecordWatch {
    revision: Option<u64>,
    level: Level,
    side: ChessColor,
    atelier: bool,
    counted_outcome: Option<(Level, Outcome)>,
}

impl Default for RecordWatch {
    fn default() -> Self {
        Self {
            revision: None,
            level: Level::Club,
            side: ChessColor::White,
            atelier: true,
            counted_outcome: None,
        }
    }
}

#[derive(Resource, Default)]
struct RecordCache(String);

pub struct RecordPlugin;

impl Plugin for RecordPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MatchRecord>()
            .init_resource::<RecordWatch>();

        // The QA storyboard stages a game-over card and must not read or
        // overwrite the player's real ledger.
        if std::env::var("ATELIER_CAPTURE").is_err() {
            app.init_resource::<RecordCache>()
                .add_systems(Startup, load_record)
                .add_systems(Update, (record_finished_games, persist_record).chain());
        }
    }
}

fn record_path() -> Option<PathBuf> {
    crate::config::config_dir().map(|dir| dir.join("record.conf"))
}

fn load_record(mut record: ResMut<MatchRecord>, mut cache: ResMut<RecordCache>) {
    let Some(path) = record_path() else {
        return;
    };
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    *record = parse_record(&text);
    cache.0 = text;
}

fn persist_record(record: Res<MatchRecord>, mut cache: ResMut<RecordCache>) {
    let text = format_record(&record);
    if text == cache.0 {
        return;
    }
    let Some(path) = record_path() else {
        return;
    };
    let temporary = path.with_extension("tmp");
    if fs::write(&temporary, &text).is_ok() && fs::rename(&temporary, &path).is_ok() {
        cache.0 = text;
    }
}

fn record_finished_games(
    game: Res<Game>,
    settings: Res<GameSettings>,
    mut record: ResMut<MatchRecord>,
    mut watch: ResMut<RecordWatch>,
) {
    if watch.revision != Some(game.revision) {
        // A new match: any result counted for the previous game stands.
        watch.revision = Some(game.revision);
        watch.counted_outcome = None;
    }
    // Settings may change before the first move without starting a new game.
    // Freeze them once the first move is played so the result belongs to the
    // match the player actually began.
    if game.history.is_empty() {
        watch.level = settings.level;
        watch.side = settings.side;
        watch.atelier = !settings.is_local();
    }
    if !game.status.is_over() {
        // The game was reopened (undo after the game-over card): retract the
        // counted result so the ledger reflects how the match now ends.
        if let Some((level, outcome)) = watch.counted_outcome.take() {
            record.remove(level, outcome);
        }
        return;
    }
    if watch.counted_outcome.is_some() || !watch.atelier {
        return;
    }
    if let Some(outcome) = outcome_for(game.status, watch.side) {
        record.add(watch.level, outcome);
        watch.counted_outcome = Some((watch.level, outcome));
    }
}

fn outcome_for(status: GameStatus, side: ChessColor) -> Option<Outcome> {
    match status {
        GameStatus::Checkmate { winner } if winner == side => Some(Outcome::Win),
        GameStatus::Checkmate { .. } => Some(Outcome::Loss),
        GameStatus::Draw(_) => Some(Outcome::Draw),
        _ => None,
    }
}

fn level_key(level: Level) -> &'static str {
    match level {
        Level::Studio => "studio",
        Level::Club => "club",
        Level::Master => "master",
    }
}

fn format_record(record: &MatchRecord) -> String {
    let mut text = String::from("# Atelier Chess match record\n# level=wins,losses,draws\n");
    for level in LEVELS {
        let entry = record.at(level);
        text.push_str(&format!(
            "{}={},{},{}\n",
            level_key(level),
            entry.wins,
            entry.losses,
            entry.draws,
        ));
    }
    text
}

fn parse_record(text: &str) -> MatchRecord {
    let mut record = MatchRecord::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let level = match key.trim() {
            "studio" => Level::Studio,
            "club" => Level::Club,
            "master" => Level::Master,
            _ => continue,
        };
        let numbers: Vec<u32> = value
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if let [wins, losses, draws] = numbers.as_slice() {
            record.levels[level_index(level)] = LevelRecord {
                wins: *wins,
                losses: *losses,
                draws: *draws,
            };
        }
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Opponent;

    #[test]
    fn results_are_kept_per_level() {
        let mut record = MatchRecord::default();
        record.add(Level::Studio, Outcome::Win);
        record.add(Level::Studio, Outcome::Loss);
        record.add(Level::Club, Outcome::Draw);
        record.add(Level::Master, Outcome::Win);

        assert_eq!(
            record.at(Level::Studio),
            LevelRecord {
                wins: 1,
                losses: 1,
                draws: 0,
            }
        );
        assert_eq!(
            record.at(Level::Club),
            LevelRecord {
                wins: 0,
                losses: 0,
                draws: 1,
            }
        );
        assert_eq!(
            record.at(Level::Master),
            LevelRecord {
                wins: 1,
                losses: 0,
                draws: 0,
            }
        );
        assert_eq!(
            record.total(),
            LevelRecord {
                wins: 2,
                losses: 1,
                draws: 1,
            }
        );
    }

    #[test]
    fn record_file_round_trips() {
        let mut record = MatchRecord::default();
        record.add(Level::Studio, Outcome::Win);
        record.add(Level::Club, Outcome::Loss);
        record.add(Level::Master, Outcome::Draw);
        assert_eq!(parse_record(&format_record(&record)), record);
    }

    #[test]
    fn malformed_record_lines_are_ignored() {
        let text = "# comment\nstudio=2,1,0\nclub=nonsense\nmaster=3,4\n";
        let record = parse_record(text);
        assert_eq!(
            record.at(Level::Studio),
            LevelRecord {
                wins: 2,
                losses: 1,
                draws: 0,
            }
        );
        assert_eq!(record.at(Level::Club).games(), 0);
        assert_eq!(record.at(Level::Master).games(), 0);
    }

    #[test]
    fn outcomes_respect_the_human_side() {
        assert_eq!(
            outcome_for(
                GameStatus::Checkmate {
                    winner: ChessColor::White
                },
                ChessColor::White,
            ),
            Some(Outcome::Win)
        );
        assert_eq!(
            outcome_for(
                GameStatus::Checkmate {
                    winner: ChessColor::White
                },
                ChessColor::Black,
            ),
            Some(Outcome::Loss)
        );
        assert_eq!(
            outcome_for(
                GameStatus::Draw(crate::chess::DrawReason::Stalemate),
                ChessColor::Black,
            ),
            Some(Outcome::Draw)
        );
        assert_eq!(outcome_for(GameStatus::Active, ChessColor::White), None);
    }

    fn record_app(opponent: Opponent, level: Level) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Game::new())
            .insert_resource(GameSettings {
                side: ChessColor::White,
                opponent,
                level,
                ..default()
            })
            .init_resource::<MatchRecord>()
            .init_resource::<RecordWatch>()
            .add_systems(Update, record_finished_games);
        app
    }

    #[test]
    fn a_finished_atelier_game_is_recorded_once() {
        let mut app = record_app(Opponent::Atelier, Level::Studio);
        app.world_mut().resource_mut::<Game>().status = GameStatus::Checkmate {
            winner: ChessColor::White,
        };
        app.update();
        app.update();

        let record = *app.world().resource::<MatchRecord>();
        assert_eq!(
            record.at(Level::Studio),
            LevelRecord {
                wins: 1,
                losses: 0,
                draws: 0,
            }
        );
        assert_eq!(record.total().games(), 1);
    }

    #[test]
    fn undoing_a_finished_game_revises_the_record() {
        let mut app = record_app(Opponent::Atelier, Level::Club);
        app.world_mut().resource_mut::<Game>().status = GameStatus::Checkmate {
            winner: ChessColor::White,
        };
        app.update();
        assert_eq!(app.world().resource::<MatchRecord>().total().wins, 1);

        // Undo reopens the game: the counted win is retracted.
        app.world_mut().resource_mut::<Game>().status = GameStatus::Active;
        app.update();
        assert_eq!(app.world().resource::<MatchRecord>().total().games(), 0);

        // Finishing the reopened game the other way counts the new result.
        app.world_mut().resource_mut::<Game>().status = GameStatus::Checkmate {
            winner: ChessColor::Black,
        };
        app.update();
        app.update();
        let record = *app.world().resource::<MatchRecord>();
        assert_eq!(record.at(Level::Club).losses, 1);
        assert_eq!(record.total().games(), 1);
    }

    #[test]
    fn a_finished_local_game_is_not_recorded() {
        let mut app = record_app(Opponent::Local, Level::Master);
        app.world_mut().resource_mut::<Game>().status = GameStatus::Checkmate {
            winner: ChessColor::White,
        };
        app.update();

        let record = *app.world().resource::<MatchRecord>();
        assert_eq!(record.total().games(), 0);
    }

    #[test]
    fn settings_chosen_before_the_first_move_are_respected() {
        let mut app = record_app(Opponent::Local, Level::Studio);
        {
            let mut settings = app.world_mut().resource_mut::<GameSettings>();
            settings.opponent = Opponent::Atelier;
            settings.level = Level::Master;
        }
        app.update();
        app.world_mut().resource_mut::<Game>().status = GameStatus::Checkmate {
            winner: ChessColor::White,
        };
        app.update();

        let record = *app.world().resource::<MatchRecord>();
        assert_eq!(record.at(Level::Master).wins, 1);
        assert_eq!(record.total().games(), 1);
    }
}
