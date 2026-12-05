# Atelier Chess

A cinematic, handcrafted chess atelier for macOS — a turned-wood board, a slow painted sky,
and an interface designed to stay out of the way.

Built in Rust with [Bevy](https://bevy.org). This is **Stage 1**: a polished local
two-player game. The computer opponent and configurable skill levels are the next stage.

![Atelier Chess](screenshots/front.png)

*The default **Alpine Dawn** atmosphere, with the board at its classic camera angle.*

## What is in this stage

- A fully playable, complete chess rules engine — castling, en passant, promotion,
  check, checkmate, stalemate, the fifty-move rule and insufficient material.
- A real-time 3D set: lathed maple and walnut pieces, a beveled rosewood-and-maple board,
  a dark stone display plinth, brass inlay, soft directional shadows and HDR bloom.
- Camera views that sweep between the classic eye-level composition and a full overhead
  board view. Drag to orbit, scroll to zoom, or press `V`.
- Six procedural atmospheres, painted live in WGSL and subtly animated:
  **Warm Studio**, **Alpine Dawn**, **Aurora**, **Moss Garden**, **Atelier Abstract**,
  **Coastal Dusk**.
- A design studio for changing scene, board side, camera style, ambient motion and sound.
  Preferences persist between launches.
- Local two-player match UI with legal-move dots, capture rings, last-move glow,
  selected piece, check glow, captured pieces, material advantage, SAN move ledger,
  undo, new game, promotion chooser and game-over card.
- Synthesized wooden move, capture, check and finish sounds.
- Mipmapped DDS wood textures and anisotropic filtering for clean grain at every angle.

White always moves first. Choosing a side changes which side of the board you sit on;
the other colour is a second local player in this stage.

![Overhead camera](screenshots/overhead.png)
*The overhead view keeps the board and both players in sight.*

![Design studio](screenshots/settings.png)
*The design studio changes the atmosphere, side, camera and ambient motion.*

## Run it

Requires a recent Rust toolchain and macOS.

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
| Undo | Undo in the move ledger |

Click a piece to see its legal destinations. Click one to move. Pawns reaching the
eighth rank open the promotion chooser.

## Design notes

- **Engine:** `src/chess.rs` is independent of rendering, fully tested, and has no
  dependencies. It is ready to be driven by an engine in Stage 2.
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
  board.rs       board, inlay, plinth and contact shadow
  pieces.rs      lathed pieces and the sculpted knight
  geometry.rs    lathe, chamfered silhouettes, rounded slabs, sky dome
  camera.rs      cinematic orbit camera and presets
  backdrop.rs    atmosphere resource and sky material
  ui.rs          HUD, design studio, match ledger, modals
  audio.rs       synthesized sound effects
  config.rs      persisted settings
assets/
  shaders/       animated atmosphere shader (WGSL)
  textures/      procedural wood/stone, markers, icons (PNG + mipmapped DDS)
  scenes/        thumbnails, rendered from the real shader
tools/
  gen_assets.py  deterministic regeneration of art, sound and icon assets
scripts/
  package-macos.sh
```

## Stage 2 — the computer opponent

Stage 2 will add:

- a small difficulty ladder (a deliberately gentle opening repertoire through to a
  proper search engine),
- side selection as “play as White/Black against the atelier”,
- thinking indicator, evaluation hints and optional coach annotations.

The board, rules engine and animation/input pipeline are already split from the UI so
the opponent can be dropped in without changing the visual layer.

## Testing

```bash
cargo test
```

The suite includes start-position and Kiwipete perft checks, castling-through-check,
en passant, promotion, stalemate, back-rank mate and SAN generation.

For development, hidden QA modes can render reference captures without a screenshot
tool:

```bash
ATELIER_CAPTURE=1 cargo run     # the full app storyboard
ATELIER_SCENES=1 cargo run      # the six full-frame atmospheres for thumbnails
```

Their output lands in `captures/` and is ignored by git. Run the app normally to play.

## Art and licences

All board, piece, sky, marker, icon and sound assets in this repository are generated
procedurally by the project's own scripts. Fonts are used under the SIL Open Font License:
Cormorant Garamond, Manrope and Noto Sans Symbols 2. Licence texts are in `licenses/`.

The application code is MIT licensed; see `LICENSE`.
