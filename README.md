# Atelier Chess

A cinematic, handcrafted chess atelier for macOS — a turned-wood board, a slow painted
sky, and an interface designed to stay out of the way. Play a friend at the same board,
or sit down against the Atelier: a native engine with three levels of skill, from a
forgiving studio spar to a deep club search.

Built in Rust with [Bevy](https://bevy.org). This is **Stage 2**: the local game, the
computer opponent and configurable skill levels.

![Atelier Chess](screenshots/front.png)

*The default **Alpine Dawn** atmosphere, with the board at its classic camera angle.*

## What is in this stage

- A fully playable chess rules engine — castling, en passant, promotion,
  check, checkmate, stalemate, the fifty-move rule, threefold repetition and
  insufficient material.
- **The Atelier opponent:** an original MIT-licensed engine, written for this app.
  It uses bitboards, alpha-beta/PVS search with a transposition table, quiescence,
  Zobrist hashing and a hand-tuned evaluation. No GPL chess engine is involved.
- **Three levels of skill** — *Studio*, *Club* and *Master* — with distinct search
  depth, time budget and move-sampling behaviour. The Atelier thinks in a cancellable
  worker thread and shows a quiet “thinking” state in the match HUD.
- **Two ways to play:** against the Atelier, or a local two-player match. White always
  moves first; choose a side and the Atelier takes the other chair.
- A real-time 3D set: lathed maple and walnut pieces, a beveled rosewood-and-maple board,
  a dark stone display plinth, brass inlay, soft directional shadows and HDR bloom.
- Camera views that sweep between the classic eye-level composition and a full overhead
  board view. Drag to orbit and tilt, scroll to zoom, or press `V` for the presets.
  Your window's size and corner, and the board's tilt, orbit and zoom, are remembered
  from one launch to the next; the presets still reset the view on demand.
- Six procedural atmospheres, painted live in WESL and subtly animated:
  **Warm Studio**, **Alpine Dawn**, **Aurora**, **Moss Garden**, **Cherry Blossom**
  — a sakura in full bloom; click the tree (not the board) to stir the blossoms — and **Coastal Dusk**.
- A design studio for changing scene, side, opponent, skill, camera style, ambient
  motion and sound. Preferences persist between launches.
- Match UI with legal-move dots, capture rings, last-move glow, selected piece, check
  glow, captured pieces, material advantage, SAN move ledger, undo, new game, promotion
  chooser and game-over card.
- **A house ledger:** wins, losses and draws against the Atelier are recorded at each
  skill level and kept between launches. The quiet record panel above the move ledger
  highlights the level you are playing. Undoing a finished game retracts its result,
  so the ledger holds the outcome of the match as it was actually left.
- A **captured-piece reliquary** that glides in beside the board when the first piece
  falls: both sides' trophies, a material-advantage badge and a soft arrival glow.
  Each tray has room for all fifteen capturable pieces and expands as they arrive.
  On compact windows the reliquary steps aside and the player rows keep a compact
  capture summary.
- Synthesized wooden move, capture, check and finish sounds.
- Mipmapped DDS wood textures and anisotropic filtering for clean grain at every angle.

White always moves first. Choosing a side changes which side of the board you sit on.
In a local match the other colour is a second human; against the Atelier it is the
computer. In an Atelier match, changing sides or switching opponents starts a new
match rather than handing a live position to a different player.

![Overhead camera](screenshots/overhead.png)
*The overhead view keeps the board and both players in sight.*

![Design studio](screenshots/settings.png)
*The design studio changes the atmosphere, side, opponent, skill, camera and motion.*

## Run it

Requires Rust 1.88 or newer (see `rust-toolchain.toml`) and macOS.

```bash
cargo run --release
```

The first build compiles Bevy and can take a while. A debug build is fine too:

```bash
cargo run
```

Please use **release** for everyday play — the atmosphere shader and HDR pipeline are
much happier at 60 fps.

### Build a double-clickable app

```bash
./scripts/package-macos.sh
open "dist/Atelier Chess.app"
```

The app is assembled in `dist/` with its icon, assets, licences and an ad-hoc signature.
No installer is required.

## Controls

| Action | Control |
| --- | --- |
| Select a piece / move to a square | Click |
| Orbit the board | Drag anywhere on the 3D board |
| Zoom | Scroll |
| Toggle classic / overhead | `V`, or the View button |
| Close the design studio / game-over card | `Esc` |
| Undo | Undo in the move ledger, or `Ctrl`/`⌘` + `Z` |

Click a piece to see its legal destinations. Click one to move. Pawns reaching the
eighth rank open the promotion chooser. Against the Atelier, Undo takes back your last
move together with the reply; in a local match it takes back one ply. Starting a new
game mid-match asks for confirmation first (with no moves played, or after the game
has finished, it starts at once).

## The opponent

The Atelier runs on its own workspace crate, `atelier-engine`, and never touches the
board directly. The app sends it a FEN, the engine searches, and the resulting UCI move
is validated against the app's rules before it is animated. That keeps the display-side
rules authoritative and makes a malformed engine move harmless.

| Level | Search | Character |
| --- | --- | --- |
| **Studio** | depth 2, small time budget, samples near-best moves | Forgiving and varied; a relaxed evening game |
| **Club** | depth 4, quiescence, samples a little | Sharp enough to punish loose pieces |
| **Master** | depth 7, longer search, always the best line it finds | The full weight of the atelier |

Searches are cancelled when the position, level or side changes, or when you start a
new game or undo. A short, natural thinking pause keeps the opponent from snapping back
instantly, and the board always settles before the Atelier begins to think.

## Design notes

- **Rules:** `src/chess.rs` is independent of rendering, fully tested, and has no
  dependencies. It owns legality, SAN, status and the animation snapshots.
- **Engine:** `engine/src/lib.rs` is a separate MIT crate with no dependencies. It
  parses FEN, generates moves on a bitboard position, searches with PVS and quiescence,
  tracks repetition keys along the search path, and returns UCI. Its perft, hash,
  mate, draw and cancellation tests live beside it.
- **Threading:** `src/ai.rs` owns the worker thread, minimum thinking time, stale-search
  checks, cancellation and the HUD's thinking state.
- **Camera:** a damped spherical orbit with a classic and overhead framing. The
  point of view moves, the board stays the hero.
- **Atmosphere:** a giant inward-facing sky dome with a custom unlit material. Screen-space
  coordinates are reconstructed from the view ray, so the backdrop stays painterly and
  stable from any camera angle. All scenes are cross-faded in the shader.
- **Light:** a warm key, cool fill, front softboxes, a back rim and a gentle studio
  environment; TonyMcMapface tone mapping, MSAA 4× and DebandDither.
- **UI:** Bevy UI, glass HUD, Cormorant Garamond and Manrope. Settings and modals slide/fade
  into place.

## Project layout

```
src/
  main.rs        app wiring, window, optional QA capture harness
  chess.rs       complete rules engine + perft tests
  game.rs        match state, input, legal-move markers, animations, audio cues
  ai.rs          engine worker, cancellation, thinking state
  board.rs       board, inlay, plinth and contact shadow
  pieces.rs      lathed pieces and the sculpted knight
  geometry.rs    lathe, chamfered silhouettes, rounded slabs, sky dome
  camera.rs      cinematic orbit camera and presets
  backdrop.rs    atmosphere resource and sky material
  ui/
    mod.rs       theme, shared components, UI actions, plugin wiring
    hud.rs       player rows, reliquary, record and move ledgers
    settings_panel.rs  the design studio
    overlays.rs  game-over card and promotion chooser
  input.rs       shared pointer tracking (click vs drag vs UI)
  world.rs       lights and ambient illumination
  record.rs      persisted wins, losses and draws per skill level
  audio.rs       synthesized sound effects
  config.rs      persisted settings
engine/
  src/lib.rs     native bitboard engine, evaluation, PVS search, tests
assets/
  shaders/       animated atmosphere shader (WESL)
  textures/      procedural wood/stone, markers, icons (PNG + mipmapped DDS)
  scenes/        thumbnails, rendered from the real shader
tools/
  gen_assets.py  deterministic regeneration of art, sound and icon assets
scripts/
  package-macos.sh
```

## Testing

```bash
cargo test --workspace
```

The suite includes start-position, Kiwipete and reference-suite perft checks (both
implementations), castling-through-check, en passant, promotion, stalemate, back-rank
mate, SAN generation and threefold repetition in the app rules, plus engine perft,
incremental-hash consistency, exact root sampling for the lower levels, quiescence
checkmates and draws, tactical mates, cancellation and a round-trip test that feeds
real engine moves back through the app's legality checks. Undo semantics for local and
Atelier matches are covered as well, along with the match record's per-level tallies,
its retract-on-undo settlement and the settings file round-trip. CI
(`.github/workflows/ci.yml`) runs formatting, clippy with warnings denied, the test
suite and a dependency audit on every push.

For development, hidden QA modes can render reference captures without a screenshot
tool:

```bash
ATELIER_CAPTURE=1 cargo run     # the full app storyboard
ATELIER_SCENES=1 cargo run      # the six full-frame atmospheres for thumbnails
```

Their output lands in `captures/` and is ignored by git. QA modes use the default
preferences and never read or overwrite your saved settings. Run the app normally to play.

## Art and licences

All board, piece, sky, marker, icon and sound assets in this repository are generated
procedurally by the project's own scripts. To regenerate them, install the Python
dependencies (`tools/requirements.txt`: numpy and Pillow) into a virtualenv and run
`tools/gen_assets.py` from the project root. Fonts are used under the SIL Open Font License:
Cormorant Garamond, Manrope and Noto Sans Symbols 2. Licence texts are in `licenses/`.

## License

Atelier Chess and its native engine are released under the [MIT License](LICENSE).

Copyright © 2026 Greg Moyer.
