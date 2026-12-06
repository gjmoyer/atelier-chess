# atelier-engine

The native chess engine behind Atelier Chess. It is a self-contained MIT crate with no
dependencies, deliberately separate from the app's display-side rules so the UI can
validate every engine move before it reaches the board.

```rust
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use atelier_engine::{Level, search};

let result = search(
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    Level::Club,
    Arc::new(AtomicBool::new(false)),
);
assert!(result.best_move.is_some());
```

## Design

- FEN parsing and a bitboard-backed position, with castling, en passant and promotion.
- Pseudo-legal generation filtered by king safety, plus make/unmake for search.
- Zobrist hashing and an incrementally updated position key.
- Alpha-beta/PVS with iterative deepening, a transposition table, killers, history
  ordering and quiescence.
- A compact evaluation covering material, piece-square placement, pawn structure,
  mobility and king safety.
- Three levels (`Studio`, `Club`, `Master`) that change depth, time budget and how
  strictly the engine sticks to its top choice.
- A cooperative cancellation flag checked throughout the search.

The engine returns UCI text; the app owns SAN, animation, undo and game status.

## Tests

```bash
cargo test -p atelier-engine
```

The suite covers start-position and Kiwipete perft, en passant, promotion and castling,
incremental hash consistency, back-rank and queen mates, a free-queen tactic,
cancellation and legal moves at every level.

## License

MIT — see the repository's [LICENSE](../LICENSE). Copyright © 2026 Greg Moyer.
