# Cross-Platform 100+ Mini-Games Hub — Architectural Plan (`PLAN.md`)

**Target Framework:** Dioxus `v0.7+` (Rust)  
**Target Platforms:** Web (`wasm32-unknown-unknown` WASM), macOS Desktop (`.app`), Android Mobile (`.apk` / `.aab`)  
**Catalog Size:** 112 Distinct Games across 7 Data-Driven Micro-Engines  
**Document Scope:** Pure architectural specification (zero application source code)

---

## 1. Workspace Directory Tree

The repository uses a pure virtual Cargo workspace at the root (`resolver = "2"`). **Zero** `index.html`, `Dioxus.toml`, `src/`, or platform entrypoints exist at the project root. All domain logic and shared RSX components live under `crates/`, while each platform runner is isolated under `apps/`.

```text
mini-games-hub/
├── Cargo.toml                          # Pure virtual Cargo workspace ([workspace], resolver="2", shared pins)
├── justfile                            # Isolated target build, test, bundle, copy-to-dist, and verify recipes
├── README.md                           # Developer setup, prerequisites, and quickstart commands
├── .gitignore                          # Ignores target/, dist/, local IDE files, and Android keystore secrets
│
├── assets/                             # Shared static assets referenced by each apps/<target>/Dioxus.toml
│   ├── styles/
│   │   └── hub.css                     # Responsive CSS (Compact/Medium/Expanded breakpoints, safe-area vars)
│   ├── icons/
│   │   ├── app-icon.svg                # Canonical vector hub icon
│   │   ├── macos-icon.icns             # macOS .app bundle icon
│   │   ├── android-foreground.svg      # Adaptive icon foreground layer
│   │   └── android-background.svg      # Adaptive icon background layer
│   └── sprites/
│       └── cards-and-tiles.svg         # Shared SVG symbol sheet for cards, dice pips, and puzzle glyphs
│
├── crates/                             # Shared, renderer-agnostic libraries (safe for workspace-level unit tests)
│   ├── game-core/                      # Package: mini-games-core (zero Dioxus deps)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                  # Crate exports
│   │       ├── engine.rs               # MicroGameEngine trait, EngineKind, GameStateSnapshot, GameOutcome
│   │       ├── input.rs                # GameInput enum, InputProfile, VirtualControlScheme
│   │       ├── layout.rs               # ViewportClass (Compact/Medium/Expanded) & AspectHint
│   │       ├── metadata.rs             # GameId, GameMeta, GameCategory, DifficultyTag
│   │       └── random.rs               # RngSource trait + Seed64 deterministic seed wrapper
│   │
│   ├── game-engines/                   # Package: mini-games-engines (7 reusable micro-engines, zero Dioxus deps)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                  # Engine factory dispatch (EngineKind + StaticConfig -> Box<dyn MicroGameEngine>)
│   │       ├── grid.rs                 # Engine 1: GridEngine + GridConfig
│   │       ├── reflex.rs               # Engine 2: ReflexEngine + ReflexConfig
│   │       ├── arcade.rs               # Engine 3: ArcadeEngine + ArcadeConfig
│   │       ├── word_math.rs            # Engine 4: WordMathEngine + WordMathConfig + embedded compact lexicons
│   │       ├── strategy.rs             # Engine 5: StrategyEngine + StrategyConfig + bounded AI search
│   │       ├── memory.rs               # Engine 6: MemoryEngine + MemoryConfig
│   │       └── tabletop.rs             # Engine 7: TabletopEngine + TabletopConfig
│   │
│   ├── game-catalog/                   # Package: mini-games-catalog (112 static game entries + Randomizer)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                  # Catalog lookup, search/filter API, and Randomizer exports
│   │       ├── registry.rs             # Static slice of all 112 GameEntry records (IDs 1..112)
│   │       ├── randomizer.rs           # RandomizerState machine, pool filtering, non-repeat & cycle reset logic
│   │       └── definitions/
│   │           ├── mod.rs              # Per-engine definition module aggregation
│   │           ├── grid.rs             # Games 1..20 static configs
│   │           ├── reflex.rs           # Games 21..36 static configs
│   │           ├── arcade.rs           # Games 37..54 static configs
│   │           ├── word_math.rs        # Games 55..72 static configs
│   │           ├── strategy.rs         # Games 73..88 static configs
│   │           ├── memory.rs           # Games 89..102 static configs
│   │           └── tabletop.rs         # Games 103..112 static configs
│   │
│   ├── hub-storage/                    # Package: mini-games-storage (cross-platform persistence, zero Dioxus deps)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                  # Platform-gated StorageBackend factory
│   │       ├── backend.rs              # StorageBackend trait (load_state, save_state, clear_history)
│   │       ├── models.rs               # PersistedHubState (RandomizerHistory, high scores, play counts)
│   │       ├── web_storage.rs          # wasm32 adapter via web-sys Window::local_storage
│   │       └── native_fs.rs            # macOS/Android adapter via atomic JSON file read/write
│   │
│   └── hub-ui/                         # Package: mini-games-ui (Dioxus 0.7+ core RSX ONLY, no renderer feature)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs                  # Public HubRoot component props & exports
│           ├── app.rs                  # HubApp root shell, navigation state, storage sync
│           ├── theme.rs                # Design tokens, dark/light surface CSS variables
│           ├── views/
│           │   ├── mod.rs
│           │   ├── catalog.rs          # Searchable, filterable 112-game grid & category tabs
│           │   ├── game_shell.rs       # Unified HUD (title, score, timer, pause/restart, responsive stage)
│           │   └── random_launcher.rs  # "Random Game" CTA, streak/pool counter, spin reveal, skip/next
│           ├── input/
│           │   ├── mod.rs
│           │   ├── keyboard.rs         # KeyDown/KeyUp -> GameInput mapper + Web scroll-key suppression
│           │   └── touch_controls.rs   # Context-sensitive virtual D-Pad, A/B, 4-lane pads, compact keypad
│           └── renderers/
│               ├── mod.rs              # Dispatches GameStateSnapshot -> specialized RSX/SVG renderer
│               ├── grid_view.rs        # Interactive CSS-grid board for GridEngine
│               ├── reflex_view.rs      # Timing bars, 4-lane hit targets, reaction lights
│               ├── arcade_svg.rs       # Fixed-coordinate SVG scene renderer for ArcadeEngine
│               ├── word_math_view.rs   # Tile/clue/keypad UI for WordMathEngine
│               ├── strategy_view.rs    # Board, piece highlights, AI thinking badge for StrategyEngine
│               ├── memory_view.rs      # Flip cards, Simon pads, N-back stream for MemoryEngine
│               └── tabletop_view.rs    # Card stacks, dice tray, wager/hold controls for TabletopEngine
│
├── apps/                               # Isolated leaf platform entrypoints (never cross-depend or unify)
│   ├── web/                            # Package: mini-games-web (WASM target)
│   │   ├── Cargo.toml                  # Enables dioxus/web + getrandom/js
│   │   ├── Dioxus.toml                 # Web app title, ../../assets path, out_dir config
│   │   ├── index.html                  # Web document shell & mount root
│   │   └── src/
│   │       └── main.rs                 # Calls dioxus::launch(HubRoot) with WebStorage + JsRng
│   │
│   ├── macos/                          # Package: mini-games-macos (macOS Desktop .app target)
│   │   ├── Cargo.toml                  # Enables dioxus/desktop + native OS RNG
│   │   ├── Dioxus.toml                 # Bundle identifier, macOS .icns icon, window defaults
│   │   ├── Info.plist                  # macOS CFBundle metadata & high-DPI flags
│   │   └── src/
│   │       └── main.rs                 # Configures desktop window & launches HubRoot with NativeFs + OsRng
│   │
│   └── android/                        # Package: mini-games-android (Android .apk/.aab target)
│       ├── Cargo.toml                  # crate-type = ["cdylib", "rlib"]; enables dioxus/mobile + native OS RNG
│       ├── Dioxus.toml                 # Android package ID, SDK min/target levels, adaptive icons
│       ├── AndroidManifest.xml         # Orientation, edge-to-edge safe-area, hardware accel overrides
│       └── src/
│           └── lib.rs                  # JNI/android_main entrypoint launching HubRoot with NativeFs + OsRng
│
└── dist/                               # Final packaged artifacts copied out of target/dx/ (gitignored)
    ├── web/                            # Static WASM + JS + index.html + assets ready for HTTP hosting
    ├── macos/                          # Packaged MiniGamesHub.app (and optional zipped/DMG archive)
    └── android/                        # Packaged app-release.apk / app-debug.apk / app-release.aab
```

### Root & Boundary Rules
- **Root `Cargo.toml`:** Contains only `[workspace]`, `[workspace.package]`, and `[workspace.dependencies]`. Zero `[package]` table and zero `src/` folder.
- **No Root Web/Platform Artifacts:** `index.html` resides strictly in `apps/web/index.html`; `Dioxus.toml` resides strictly inside each `apps/{web,macos,android}/` directory.
- **Asset Sharing:** `assets/` sits once at the workspace root and is referenced via relative paths (`../../assets`) inside each `apps/*/Dioxus.toml` so icons, sprites, and CSS remain single-sourced.

---

## 2. Feature-Flag & Dependency Isolation Matrix

### 2.1 Workspace Member Dependency & Feature Matrix

| Workspace Member | Path | Crate Type | Dioxus Dependency & Features | RNG (`getrandom`) Strategy | Persistence / Platform Crates | Direct Workspace Dependencies | Forbidden Dependencies / Features |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `mini-games-core` | `crates/game-core` | `lib` | **None** | **None** (trait-only `RngSource`) | **None** | None | `dioxus`, `web-sys`, `tokio`, `std::fs` (keep `no_std`-friendly / pure Rust) |
| `mini-games-engines` | `crates/game-engines` | `lib` | **None** | Receives `Seed64` / `&mut dyn RngSource` (optional `getrandom` dev-dep only) | `serde` (derive) | `mini-games-core` | `dioxus/*`, `web-sys`, `jni` |
| `mini-games-catalog` | `crates/game-catalog` | `lib` | **None** | `getrandom` (`default-features = false`, NO `js` feature here) | `serde` (derive) | `mini-games-core`, `mini-games-engines` | `dioxus/*`, `getrandom/js`, `web-sys` |
| `mini-games-storage` | `crates/hub-storage` | `lib` | **None** | **None** | `serde`, `serde_json`; `web-sys` + `wasm-bindgen` strictly under `cfg(target_arch = "wasm32")` | `mini-games-core` | `dioxus/*`, `desktop`/`mobile` window crates |
| `mini-games-ui` | `crates/hub-ui` | `lib` | `dioxus` with `default-features = false` (core RSX, hooks, signals, elements only) | **None** | `web-sys` optional ONLY if needed under `wasm32` (prefer Dioxus event `prevent_default()`) | `mini-games-core`, `mini-games-engines`, `mini-games-catalog`, `mini-games-storage` | `dioxus/web`, `dioxus/desktop`, `dioxus/mobile`, `dioxus/fullstack`, `dioxus/server` |
| `mini-games-web` | `apps/web` | `bin` | `dioxus` with `default-features = false`, `features = ["web"]` | `getrandom` with `features = ["js"]` (or `wasm_js` backend if `getrandom` 0.3) | `wasm-bindgen`, `console_error_panic_hook` | `mini-games-core`, `mini-games-catalog`, `mini-games-storage`, `mini-games-ui` | `dioxus/desktop`, `dioxus/mobile`, `apps/macos`, `apps/android` |
| `mini-games-macos` | `apps/macos` | `bin` | `dioxus` with `default-features = false`, `features = ["desktop"]` | Native OS CSPRNG via `getrandom` default (`SecRandomCopyBytes` / `getentropy`) | `dirs` / macOS Application Support path resolver | `mini-games-core`, `mini-games-catalog`, `mini-games-storage`, `mini-games-ui` | `dioxus/web`, `dioxus/mobile`, `getrandom/js`, `web-sys`, `apps/web`, `apps/android` |
| `mini-games-android` | `apps/android` | `cdylib`, `rlib` | `dioxus` with `default-features = false`, `features = ["mobile"]` | Native OS CSPRNG via `getrandom` default (`getrandom(2)` / `/dev/urandom`) | Android app-private files dir resolver (`ndk-context` / Dioxus mobile data path) | `mini-games-core`, `mini-games-catalog`, `mini-games-storage`, `mini-games-ui` | `dioxus/web`, `dioxus/desktop`, `getrandom/js`, `web-sys`, `apps/web`, `apps/macos` |

### 2.2 Anti-Leakage Rules (Cargo Feature Unification Safeguards)

1. **Workspace Pinning Without Defaults:** The root `Cargo.toml` `[workspace.dependencies]` table **must** pin `dioxus = { version = "0.7", default-features = false }` and `getrandom = { version = "0.2", default-features = false }`. No crate can accidentally inherit default renderer features.
2. **Renderer-Free Shared Crates:** `crates/hub-ui` declares `dioxus.workspace = true` with zero additional features. The four domain/storage crates (`game-core`, `game-engines`, `game-catalog`, `hub-storage`) do not depend on `dioxus` at all, keeping `cargo test` fast (<5s incremental) and free of WebView/WASM/JNI linkers.
3. **Target-Gated WASM Shims:** `web-sys` (for `StorageBackend` in `hub-storage`) is declared strictly under `[target.'cfg(target_arch = "wasm32")'.dependencies]`. Native macOS and Android builds never compile or link `wasm-bindgen` or `js-sys`. `getrandom`'s `js` feature is activated exclusively in `apps/web/Cargo.toml` (and never in `game-catalog` or `game-engines`), preventing `js-sys` from entering native dependency graphs while still satisfying `getrandom` feature unification during `wasm32` compilation of `apps/web`. *(Note: if upgrading `getrandom` from `0.2` to `0.3`, replace `features = ["js"]` with `RUSTFLAGS='--cfg getrandom_backend="wasm_js"'` scoped strictly to the Web build recipe.)*
4. **Prohibition of Whole-Workspace Builds:** Running `cargo build --workspace` or `cargo check --workspace` is **explicitly forbidden** because Cargo unifies features across all workspace members (`apps/web`, `apps/macos`, `apps/android`), which would merge `dioxus/web`, `dioxus/desktop`, and `dioxus/mobile` into a single compile graph and fail or bloat binaries.
5. **Explicit Package Scoping:**
   - Tests run exclusively against shared library crates: `cargo test -p mini-games-core -p mini-games-engines -p mini-games-catalog -p mini-games-storage -p mini-games-ui`.
   - Builds and bundles always run with `--manifest-path apps/<target>/Cargo.toml` or inside `apps/<target>/` via `dx bundle`.

---

## 3. 100+ Game Engine & Randomizer Blueprint

### 3.1 Core Trait & Engine Architecture (`mini-games-core`)

To eliminate per-game UI boilerplate and keep binary size and compile times small, all **112 games** are static configuration records (`GameEntry`) executed by **7 reusable micro-engines** implementing a single trait contract:

- **Trait `MicroGameEngine`:**
  - `metadata(&self) -> &GameMeta` — Returns static ID (`1..=112`), title, subtitle, category, engine kind, and difficulty tag.
  - `input_profile(&self) -> InputProfile` — Declares required controls (D-Pad, 4-lane tap, pointer grid, QWERTY/numpad, card actions) so `hub-ui` renders only the relevant shortcuts and touch overlays.
  - `reset(&mut self, seed: Seed64)` — Deterministically initializes/restarts the game from a 64-bit seed drawn from `getrandom`.
  - `handle_input(&mut self, input: GameInput) -> InputOutcome` — Processes unified keyboard/touch/pointer actions; returns whether state changed or sound/haptic cue should fire.
  - `tick(&mut self, dt_ms: u32)` — Advances real-time timers, physics, AI think delays, or preview countdowns.
  - `snapshot(&self) -> GameStateSnapshot` — Produces a lightweight, engine-typed render DTO consumed by `hub-ui/src/renderers/*`.
  - `outcome(&self) -> GameOutcome` — Reports `InProgress`, `Won { score, stars }`, or `Lost { score }`.

---

### 3.2 Specification of the 7 Reusable Micro-Engines

| # | Engine Struct | Domain Focus | Config Struct Fields | Internal State & Loop | Win / Loss & Score Evaluation | Shared UI Renderer |
| :-: | :--- | :--- | :--- | :--- | :--- | :--- |
| **1** | `GridEngine` | Grid logic, spatial puzzles, matching & pathing | `rule_mode`, `rows`, `cols`, `palette_or_symbols`, `win_target`, `constraint_mode`, `wrap_edges`, `seed_preset` | 2D flat cell vector + cursor `(r, c)` + optional move/timer counter; validates swaps/toggles/floods/slides/pushes on `handle_input`; ticks countdown if `TimeLimitSec` | **Win:** Target state/score reached within `constraint_mode`. **Loss:** Mine triggered (`ZeroMistakes`), moves exhausted, or timer hits 0. **Score:** Remaining moves/time bonus + cleared cells. | `grid_view.rs` (CSS Grid + SVG symbols, cell tap & arrow cursor) |
| **2** | `ReflexEngine` | Reaction time, rhythm lanes, Stroop & timing bars | `mechanic`, `lanes_or_targets`, `speed_bpm_or_hz`, `window_ms`, `rounds_or_duration`, `allow_false_start_penalty`, `progressive_speedup_pct` | Phase machine (`Ready` -> `CueWait` -> `ActiveWindow` -> `Feedback`), note/pop queue, elapsed ms accumulator, combo streak | **Win:** Complete all rounds or survive duration above minimum accuracy. **Loss:** False-start cap or missed-beat/life exhaustion. **Score:** `1000 / reaction_ms` or Perfect/Good/Miss weighted combo. | `reflex_view.rs` (Animated timing bar, 4-lane track, color/pop grid) |
| **3** | `ArcadeEngine` | Real-time 2D physics, dodging, shooters & stacks | `archetype`, `arena_w`, `arena_h`, `tick_hz`, `entity_speed`, `lives`, `hazard_density`, `wrap_or_bounce` | Fixed-timestep simulation (`1000 / tick_hz` ms accumulator), player entity, projectiles/obstacles/blocks vec, collision AABB/grid checks | **Win:** Clear wave/level target or endurance milestone. **Loss:** `lives == 0`. **Score:** Survival seconds + cleared bricks/enemies/lines. | `arcade_svg.rs` (Pure declarative SVG scene bound to logical `arena_w x arena_h`) |
| **4** | `WordMathEngine` | Word deduction, trivia, arithmetic & base conversion | `domain`, `item_count`, `difficulty`, `time_limit_sec`, `hint_budget`, `dictionary_or_range` | Current prompt/target from embedded lexicon or seeded math generator, attempt history rows, active input buffer, optional countdown | **Win:** Target solves completed before max guesses or timer expiry. **Loss:** Guesses/timer exhausted. **Score:** Solved count x difficulty multiplier + unused hints/time. | `word_math_view.rs` (Tile rows, prompt card, letter/digit status coloring) |
| **5** | `StrategyEngine` | Turn-based 2-player boards with bounded AI | `ruleset`, `board_rows`, `board_cols`, `win_k_in_row`, `ai_depth`, `misere_mode`, `first_player_rule` | Turn state (`HumanTurn` / `AiPending` / `Finished`), compact board array, legal-move generator, alpha-beta / heuristic evaluator (`ai_depth` ply) | **Win:** Goal condition met (k-in-row, piece count, captures, fleet sunk; inverted if `misere_mode`). **Draw/Loss:** AI wins or stalemate. **Score:** Win bonus + ply efficiency. | `strategy_view.rs` (Board grid, legal-move dots, last-move highlight) |
| **6** | `MemoryEngine` | Card pairs, Simon sequences, N-back & spatial recall | `pattern_mode`, `grid_rows`, `grid_cols`, `item_pool`, `preview_ms`, `start_length`, `max_mistakes` | Phase (`Preview` -> `InputRecall` -> `RoundClear`), hidden target pattern/sequence, revealed mask, mistake counter | **Win:** All pairs matched or target sequence/round length cleared. **Loss:** `mistakes > max_mistakes`. **Score:** Round level x streak bonus minus mistakes. | `memory_view.rs` (Flip cards, lit Simon quadrants, N-back cue card) |
| **7** | `TabletopEngine` | Solitaire, casino 21/poker & push-your-luck dice | `ruleset`, `decks_or_dice`, `draw_or_rolls`, `target_score_or_rounds`, `starting_bankroll`, `allow_double_or_hold` | Seeded Fisher-Yates deck or dice array with hold mask, tableau/stock/waste piles, bankroll/round counter | **Win:** Foundations completed, target points reached, or positive bankroll after N rounds. **Loss:** No legal moves, bust, or bankroll 0. **Score:** Bankroll / foundation count / Yahtzee total. | `tabletop_view.rs` (Card cascades, felt table, pipped SVG dice + hold toggles) |

---

### 3.3 Complete Enumeration of All 112 Distinct Games

Every game below has a unique numeric `GameId` (`1..=112`), unique title, explicit `EngineKind`, `InputProfile`, and concrete static configuration parameters.

#### A. `GridEngine` Games (1–20)

| ID | Title | `rule_mode` | Grid (`rows x cols`) | Palette / Symbols | `win_target` | `constraint_mode` | `wrap_edges` | `seed_preset` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :--- | :-: | :--- | :--- |
| 1 | **Minesweeper Classic** | `Minefield` | `9x9` | `10` mines | `71` safe cells | `ZeroMistakes` | `false` | `RandomSolvable` | `GridTapFlag` |
| 2 | **Minesweeper Expert** | `Minefield` | `16x30` | `99` mines | `381` safe cells | `ZeroMistakes` | `false` | `RandomSolvable` | `GridTapFlag` |
| 3 | **2048 Classic** | `Sliding2048` | `4x4` | `11` ranks | `2048` tile | `None` | `false` | `RandomSolvable` | `DPad4` |
| 4 | **4096 Mega Grid** | `Sliding2048` | `5x5` | `12` ranks | `4096` tile | `None` | `false` | `RandomSolvable` | `DPad4` |
| 5 | **15-Puzzle Slide** | `SlidingTile` | `4x4` | `15` tiles | `15` ordered | `None` | `false` | `RandomSolvable` | `DPadOrGridTap` |
| 6 | **24-Puzzle Slide** | `SlidingTile` | `5x5` | `24` tiles | `24` ordered | `MoveLimit(250)` | `false` | `RandomSolvable` | `DPadOrGridTap` |
| 7 | **Lights Out 5x5** | `LightsToggle` | `5x5` | `2` states | `0` lit cells | `None` | `false` | `RandomSolvable` | `GridTap` |
| 8 | **Lights Out 7x7** | `LightsToggle` | `7x7` | `2` states | `0` lit cells | `MoveLimit(45)` | `false` | `RandomSolvable` | `GridTap` |
| 9 | **Mini Sudoku 6x6** | `SudokuFill` | `6x6` | `6` digits | `36` valid cells | `None` | `false` | `RandomSolvable` | `GridTapNumpad` |
| 10 | **Classic Sudoku 9x9** | `SudokuFill` | `9x9` | `9` digits | `81` valid cells | `None` | `false` | `RandomSolvable` | `GridTapNumpad` |
| 11 | **Nonogram 8x8** | `Nonogram` | `8x8` | `2` states | `100`% pattern | `ZeroMistakes` | `false` | `ProgressiveLevel` | `GridTapFlag` |
| 12 | **Nonogram 12x12** | `Nonogram` | `12x12` | `2` states | `100`% pattern | `None` | `false` | `ProgressiveLevel` | `GridTapFlag` |
| 13 | **Flood-It 14x14** | `FloodFill` | `14x14` | `6` colors | `196` unified | `MoveLimit(25)` | `false` | `RandomSolvable` | `PaletteTap` |
| 14 | **Flood-It Blitz** | `FloodFill` | `10x10` | `5` colors | `100` unified | `TimeLimitSec(60)` | `false` | `RandomSolvable` | `PaletteTap` |
| 15 | **Match-3 Gem Cascade** | `LineMatch` | `8x8` | `6` gems | `2500` pts | `MoveLimit(30)` | `false` | `RandomSolvable` | `GridSwap` |
| 16 | **Tetra-Color Match** | `LineMatch` | `9x7` | `4` gems | `4000` pts | `TimeLimitSec(90)` | `false` | `RandomSolvable` | `GridSwap` |
| 17 | **Pipe Flow 6x6** | `PipeRotate` | `6x6` | `4` shapes | `1` closed path | `None` | `false` | `RandomSolvable` | `GridTap` |
| 18 | **Sokoban Crate Yard** | `SokobanPush` | `8x8` | `4` crates | `4` docked | `None` | `false` | `ProgressiveLevel` | `DPad4` |
| 19 | **Number Link Connect** | `PathConnect` | `7x7` | `6` pairs | `6` linked | `None` | `false` | `RandomSolvable` | `GridDrag` |
| 20 | **Pentomino Block Fit** | `BlockFit` | `10x10` | `8` shapes | `1500` pts | `None` | `false` | `RandomSolvable` | `GridTapRotate` |

#### B. `ReflexEngine` Games (21–36)

| ID | Title | `mechanic` | `lanes_or_targets` | `speed_bpm_or_hz` | `window_ms` | `rounds_or_duration` | `allow_false_start_penalty` | `progressive_speedup_pct` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: | :-: | :-: | :--- |
| 21 | **Green Light Flash** | `ReactionWait` | `1` zone | `0` | `180` | `5` rounds | `true` | `0%` | `SingleAction` |
| 22 | **Audio-Visual Snap** | `ReactionWait` | `2` zones | `0` | `150` | `8` rounds | `true` | `5%` | `DualAction` |
| 23 | **Whack-a-Mole Classic** | `WhackPop` | `9` holes | `18` (1.8 Hz) | `750` | `45`s | `false` | `10%` | `GridTap3x3` |
| 24 | **Mole Frenzy 4x4** | `WhackPop` | `16` holes (`4x4`) | `28` (2.8 Hz) | `520` | `30`s | `true` | `15%` | `GridTap4x4` |
| 25 | **4-Lane Rhythm Beat** | `RhythmLane` | `4` lanes | `120` BPM | `110` | `60`s | `false` | `5%` | `Lane4Tap` |
| 26 | **Hyper Beat 160** | `RhythmLane` | `4` lanes | `160` BPM | `85` | `60`s | `true` | `10%` | `Lane4Tap` |
| 27 | **Sweet-Spot Bar Stop** | `MovingBarStop` | `1` bar | `140` | `45` | `10` rounds | `false` | `12%` | `SingleAction` |
| 28 | **Double Pendulum Drop** | `PendulumRelease` | `2` bars | `110` | `60` | `12` rounds | `true` | `8%` | `DualAction` |
| 29 | **Stroop Color Tap** | `ColorStroopTap` | `4` targets | `15` (1.5 Hz) | `1200` | `25` rounds | `true` | `8%` | `Lane4Tap` |
| 30 | **Stroop Chaos** | `ColorStroopTap` | `6` targets | `22` (2.2 Hz) | `850` | `30` rounds | `true` | `12%` | `PaletteTap` |
| 31 | **Precision 5-Second Hold** | `HoldDuration` | `1` zone | `0` | `90` | `5` rounds | `false` | `0%` | `SingleHold` |
| 32 | **Metronome Blind Tap** | `HoldDuration` | `1` zone | `90` BPM | `75` | `12` beats | `false` | `0%` | `SingleAction` |
| 33 | **Quick-Draw Duel** | `QuickDraw` | `1` zone | `0` | `220` | `7` rounds | `true` | `10%` | `SingleAction` |
| 34 | **Directional Sprint** | `KeyComboSprint` | `4` arrows | `25` (2.5 Hz) | `650` | `40` prompts | `true` | `10%` | `DPad4` |
| 35 | **Rapid Target Aim** | `TargetTap` | `6` spots | `20` (2.0 Hz) | `700` | `30`s | `false` | `15%` | `PointerTap` |
| 36 | **Micro-Tap Burst** | `TargetTap` | `1` target | `0` | `10000` | `10`s | `false` | `0%` | `SingleAction` |

#### C. `ArcadeEngine` Games (37–54)

| ID | Title | `archetype` | `arena_w x arena_h` | `tick_hz` | `entity_speed` | `lives` | `hazard_density` | `wrap_or_bounce` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: | :-: | :--- | :--- |
| 37 | **Classic Snake** | `SnakeWrap` | `240x240` | `30` | `120` | `1` | `1` | `SolidKill` | `DPad4` |
| 38 | **Portal Snake** | `SnakeWrap` | `240x240` | `30` | `145` | `1` | `3` | `WrapWalls` | `DPad4` |
| 39 | **Neon Brick Breaker** | `BrickBreaker` | `360x480` | `60` | `240` | `3` | `5` | `BounceWalls` | `HorizontalPad` |
| 40 | **Turbo Breakout** | `BrickBreaker` | `360x480` | `60` | `320` | `2` | `8` | `BounceWalls` | `HorizontalPad` |
| 41 | **Solo Wall Pong** | `PaddlePong` | `400x300` | `60` | `260` | `3` | `2` | `BounceWalls` | `VerticalPad` |
| 42 | **AI Duel Pong** | `PaddlePong` | `480x320` | `60` | `290` | `5` | `4` | `BounceWalls` | `VerticalPad` |
| 43 | **Starfield Invaders** | `SpaceShooter` | `360x480` | `60` | `180` | `3` | `6` | `BounceWalls` | `HorizontalFire` |
| 44 | **Galactic Bullet Wave** | `SpaceShooter` | `360x480` | `60` | `230` | `3` | `9` | `SolidKill` | `DPadPlusAction` |
| 45 | **Flappy Pixel Hop** | `FlappyHop` | `320x480` | `60` | `160` | `1` | `5` | `SolidKill` | `SingleAction` |
| 46 | **Jetpack Cave Glide** | `FlappyHop` | `400x300` | `60` | `200` | `1` | `7` | `SolidKill` | `SingleHold` |
| 47 | **Asteroid Field Dodge** | `AsteroidDodge` | `400x400` | `60` | `210` | `3` | `7` | `WrapWalls` | `DPadPlusAction` |
| 48 | **Meteor Storm Survival** | `AsteroidDodge` | `400x400` | `60` | `260` | `1` | `9` | `SolidKill` | `DPad4` |
| 49 | **Tetromino Stack** | `FallingBlocks` | `200x400` | `30` | `100` | `1` | `4` | `SolidKill` | `DPadPlusAction` |
| 50 | **Speed Stack Blitz** | `FallingBlocks` | `200x400` | `30` | `175` | `1` | `7` | `SolidKill` | `DPadPlusAction` |
| 51 | **Dino Horizon Runner** | `EndlessRunner` | `480x240` | `60` | `250` | `1` | `6` | `SolidKill` | `DualAction` |
| 52 | **Fruit Basket Catch** | `CatchFall` | `360x420` | `60` | `190` | `3` | `5` | `BounceWalls` | `HorizontalPad` |
| 53 | **Pellet Maze Chomp** | `LabyrinthChomp` | `360x380` | `30` | `130` | `3` | `4` | `WrapWalls` | `DPad4` |
| 54 | **Orbital Ring Dodge** | `OrbitalSlingshot` | `360x360` | `60` | `200` | `2` | `6` | `BounceWalls` | `DualAction` |

#### D. `WordMathEngine` Games (55–72)

| ID | Title | `domain` | `item_count` | `difficulty` | `time_limit_sec` | `hint_budget` | `dictionary_or_range` | `InputProfile` |
| :-: | :--- | :--- | :-: | :--- | :-: | :-: | :-: | :--- |
| 55 | **5-Letter Word Guess** | `WordGuess5` | `6` guesses | `Standard` | `0` | `0` | `2500` words | `Qwerty` |
| 56 | **6-Letter Word Challenge** | `WordGuess6` | `6` guesses | `Hard` | `0` | `1` | `3500` words | `Qwerty` |
| 57 | **Anagram Scramble** | `AnagramUnscramble` | `10` words | `Standard` | `90` | `2` | `2000` words | `Qwerty` |
| 58 | **Speed Anagram 60s** | `AnagramUnscramble` | `20` words | `Hard` | `60` | `0` | `3000` words | `Qwerty` |
| 59 | **Classic Hangman** | `Hangman` | `6` misses | `Standard` | `0` | `1` | `3000` words | `Qwerty` |
| 60 | **Word Ladder 4-Letter** | `WordLadder` | `8` steps | `Standard` | `0` | `2` | `1500` words | `Qwerty` |
| 61 | **4x4 Letter Hunt** | `BoggleGrid` | `15` words | `Standard` | `120` | `1` | `5000` words | `GridDrag` |
| 62 | **Mental Math 60s** | `ArithmeticSprint` | `30` problems | `Standard` | `60` | `0` | `50` max operand | `Numpad` |
| 63 | **Rapid Multiplication** | `ArithmeticSprint` | `25` problems | `Hard` | `45` | `0` | `19` max operand | `Numpad` |
| 64 | **Missing Operator** | `EquationBalance` | `15` puzzles | `Standard` | `90` | `1` | `100` max operand | `Lane4Tap` |
| 65 | **Target 24 Solver** | `EquationBalance` | `8` puzzles | `Hard` | `0` | `2` | `13` max card | `ChoiceButtons` |
| 66 | **Prime or Composite** | `PrimeHunt` | `25` numbers | `Standard` | `45` | `0` | `200` max value | `DualAction` |
| 67 | **Factor Pair Finder** | `PrimeHunt` | `15` numbers | `Hard` | `60` | `1` | `144` max value | `Numpad` |
| 68 | **Fraction Showdown** | `FractionCompare` | `20` pairs | `Standard` | `60` | `0` | `16` max denom | `DualAction` |
| 69 | **Binary-to-Decimal Sprint** | `BinaryConvert` | `15` bytes | `Standard` | `75` | `1` | `255` (8-bit) | `Numpad` |
| 70 | **Hex & Roman Decoder** | `RomanNumerals` | `15` values | `Hard` | `90` | `1` | `3999` max | `Numpad` |
| 71 | **Number Pattern Next** | `SequenceNext` | `12` series | `Standard` | `0` | `2` | `500` max term | `Numpad` |
| 72 | **Typing Speed Burst** | `TypingBurst` | `15` prompts | `Standard` | `60` | `0` | `2500` words | `Qwerty` |

#### E. `StrategyEngine` Games (73–88)

| ID | Title | `ruleset` | Board (`rows x cols`) | `win_k_in_row` | `ai_depth` | `misere_mode` | `first_player_rule` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: | :--- | :--- |
| 73 | **Tic-Tac-Toe 3x3** | `TicTacToe` | `3x3` | `3` | `6` | `false` | `Alternating` | `GridTap` |
| 74 | **Misere Tic-Tac-Toe** | `TicTacToe` | `3x3` | `3` | `6` | `true` | `HumanFirst` | `GridTap` |
| 75 | **Wild 4x4 Tic-Tac-Toe** | `TicTacToe` | `4x4` | `4` | `4` | `false` | `Alternating` | `GridTap` |
| 76 | **Connect Four** | `ConnectLine` | `6x7` | `4` | `5` | `false` | `HumanFirst` | `ColumnTap` |
| 77 | **Connect Five Giant** | `ConnectLine` | `7x9` | `5` | `4` | `false` | `Alternating` | `ColumnTap` |
| 78 | **Reversi 8x8** | `ReversiOthello` | `8x8` | `0` | `4` | `false` | `HumanFirst` | `GridTap` |
| 79 | **Mini Reversi 6x6** | `ReversiOthello` | `6x6` | `0` | `5` | `false` | `Alternating` | `GridTap` |
| 80 | **American Checkers** | `Checkers` | `8x8` | `0` | `5` | `false` | `HumanFirst` | `GridSelectMove` |
| 81 | **Nim Heap Piles** | `NimTakeaway` | `1x4` `[1,3,5,7]` | `0` | `6` | `false` | `RandomCoin` | `ChoiceButtons` |
| 82 | **Misere Nim** | `NimTakeaway` | `1x4` `[2,4,5,7]` | `0` | `6` | `true` | `HumanFirst` | `ChoiceButtons` |
| 83 | **Mancala Kalah** | `MancalaSowing` | `2x6` pits | `0` | `5` | `false` | `HumanFirst` | `ColumnTap` |
| 84 | **Dots & Boxes 4x4** | `DotsAndBoxes` | `4x4` boxes | `0` | `4` | `false` | `Alternating` | `EdgeTap` |
| 85 | **Gomoku Five-in-Row** | `Gomoku5` | `11x11` | `5` | `3` | `false` | `HumanFirst` | `GridTap` |
| 86 | **Hex Bridge 7x7** | `HexConnect` | `7x7` | `0` | `3` | `false` | `HumanFirst` | `GridTap` |
| 87 | **Chocolate Chomp** | `ChompGrid` | `5x7` | `0` | `5` | `true` | `HumanFirst` | `GridTap` |
| 88 | **Fleet Salvo 8x8** | `BattleshipSalvo` | `8x8` | `0` | `3` | `false` | `HumanFirst` | `GridTap` |

#### F. `MemoryEngine` Games (89–102)

| ID | Title | `pattern_mode` | Grid (`rows x cols`) | `item_pool` | `preview_ms` | `start_length` | `max_mistakes` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: | :-: | :--- |
| 89 | **Memory Pairs 4x4** | `PairFlip` | `4x4` | `8` icons | `0` | `8` pairs | `99` | `GridTap` |
| 90 | **Memory Pairs 6x6** | `PairFlip` | `6x6` | `18` icons | `0` | `18` pairs | `99` | `GridTap` |
| 91 | **Flash Peek Pairs** | `PairFlip` | `4x5` | `10` icons | `2500` | `10` pairs | `5` | `GridTap` |
| 92 | **Triplet Match 3x6** | `TripletFlip` | `3x6` | `6` icons | `0` | `6` triplets | `12` | `GridTap` |
| 93 | **Simon 4-Pad Classic** | `SimonSequence` | `2x2` | `4` colors | `450` / step | `1` | `0` | `Lane4Tap` |
| 94 | **Simon 6-Pad Pro** | `SimonSequence` | `2x3` | `6` colors | `360` / step | `2` | `0` | `GridTap` |
| 95 | **Visual Matrix Flash** | `MatrixRecall` | `5x5` | `2` states | `1400` | `5` tiles | `3` | `GridTap` |
| 96 | **Chimp Number Order** | `OrderTap` | `5x8` | `9` digits | `1200` | `4` digits | `2` | `GridTap` |
| 97 | **2-Back Stream** | `SymbolStreamNBack` | `1x1` | `6` symbols | `1500` / step | `2`-back | `3` | `DualAction` |
| 98 | **3-Back Spatial Grid** | `SymbolStreamNBack` | `3x3` | `9` cells | `1600` / step | `3`-back | `3` | `DualAction` |
| 99 | **Pathway Trace 5x5** | `PathTrace` | `5x5` | `1` path | `1800` | `5` steps | `2` | `GridTap` |
| 100 | **Pathway Trace 7x7** | `PathTrace` | `7x7` | `1` path | `1500` | `7` steps | `1` | `GridTap` |
| 101 | **Spot the Shifted Tile** | `DifferenceSpot` | `4x4` | `8` icons | `2000` | `1` shift | `2` | `GridTap` |
| 102 | **Rotated Shape Recall** | `RotationMatch` | `2x3` | `6` shapes | `1600` | `10` rounds | `2` | `ChoiceButtons` |

#### G. `TabletopEngine` Games (103–112)

| ID | Title | `ruleset` | `decks_or_dice` | `draw_or_rolls` | `target_score_or_rounds` | `starting_bankroll` | `allow_double_or_hold` | `InputProfile` |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: | :-: | :--- |
| 103 | **Klondike Draw-1** | `KlondikeSolitaire` | `1` deck | `1` card draw | `52` foundation | `0` | `false` | `CardTapSelect` |
| 104 | **Klondike Draw-3** | `KlondikeSolitaire` | `1` deck | `3` card draw | `52` foundation | `0` | `false` | `CardTapSelect` |
| 105 | **Spider Solitaire 1-Suit** | `SpiderOneSuit` | `2` decks | `10` stock deal | `8` runs | `0` | `false` | `CardTapSelect` |
| 106 | **FreeCell Classic** | `FreeCell` | `1` deck | `4` free cells | `52` foundation | `0` | `false` | `CardTapSelect` |
| 107 | **Blackjack 21** | `Blackjack21` | `4` decks | `1` deal/round | `10` rounds | `500` | `true` | `ChoiceButtons` |
| 108 | **Jacks or Better Poker** | `VideoPokerJacks` | `1` deck | `1` redraw | `15` hands | `250` | `true` | `ChoiceButtons` |
| 109 | **Yahtzee Five-Dice** | `YahtzeeFiveDice` | `5` dice | `3` rolls/turn | `13` categories | `0` | `true` | `ChoiceButtons` |
| 110 | **Farkle Greed 6-Dice** | `FarkleDice` | `6` dice | Unlimited push | `5000` pts | `0` | `true` | `ChoiceButtons` |
| 111 | **Pig Single-Die Duel** | `PigGreedyDice` | `1` die | Unlimited push | `100` pts | `0` | `false` | `DualAction` |
| 112 | **High-Low Card Streak** | `HigherLowerStreak` | `1` deck | `1` flip/turn | `52` max streak | `100` | `false` | `DualAction` |

**Catalog Verification Totals:** `20 (Grid) + 16 (Reflex) + 18 (Arcade) + 18 (WordMath) + 16 (Strategy) + 14 (Memory) + 10 (Tabletop) = 112 distinct games`.

---

### 3.4 Random Game Launcher State Machine

#### Cross-Platform RNG Contract
- **WASM Web (`apps/web`):** `getrandom::getrandom(&mut buf)` delegates to `crypto.getRandomValues` via `getrandom`'s `js` feature.
- **macOS Desktop (`apps/macos`):** `getrandom::getrandom(&mut buf)` delegates to Apple OS CSPRNG (`SecRandomCopyBytes` / `getentropy`) with zero `js` feature.
- **Android Mobile (`apps/android`):** `getrandom::getrandom(&mut buf)` delegates to Linux/Bionic `getrandom(2)` / `/dev/urandom` with zero `js` feature.
- **Unbiased Selection:** Draw an 8-byte buffer into `u64`, derive an unbiased index in `[0, candidate_len)` via rejection sampling (`Lemire` / modulo-bias-free threshold), and generate a separate `Seed64` to seed the chosen game's internal board/deck/puzzle.

#### State Machine Transitions

```text
[Idle] --(Trigger "Random Game" + active_filter)--> [FilteringPool]
  |                                                        |
  |                                       (candidates = filter(1..=112) \ played_ids)
  |                                                        v
  |                                            { candidates.is_empty()? }
  |                                               /                \
  |                                            Yes                  No
  |                                             /                    \
  |                                            v                      v
  |                                     [CycleReset]              [Sampling]
  |                         (clear played_ids for pool;               |
  |                          if pool.len() >= 2, keep                 |
  |                          last_played_id excluded)                 |
  |                                            \                      /
  |                                             v                    v
  |                                       [Sampling via getrandom CSPRNG]
  |                                                      |
  |                                                      v
  |                                                [RevealedCard] --(Auto-launch or Tap Play)--> [Playing]
  |                                                      |                                           |
  |<---(Exit to Catalog)---------------------------------+---(Win/Loss OR Skip -> Save History)------+
```

#### Persisted History & Cycle Reset Rules (`hub-storage`)
- **Persisted Struct (`RandomizerHistory`):**
  - `played_ids`: `Vec<u16>` (or fixed 112-bit `[u64; 2]` bitset serialized cleanly to JSON) tracking every game already played in the current cycle.
  - `recent_queue`: Bounded `VecDeque<u16>` (max capacity 20) for UI "Recently Played" breadcrumbs.
  - `last_played_id`: `Option<u16>` persisted across app restarts.
  - `cycle_count`: `u32` incremented each time all games in the active pool are exhausted.
- **Persistence Timing:** Every transition into `[Playing]` updates `played_ids`, `last_played_id`, and `recent_queue`, and immediately flushes via `StorageBackend::save_state` (`localStorage` key `mini_games_hub_v1` on Web; `hub_state.json` via atomic write-and-rename in app data directory on macOS/Android).
- **Zero Back-to-Back Repeat Guarantee:**
  1. Normal draw excludes every ID in `played_ids` **and** `last_played_id`.
  2. When all games in the current filter pool (e.g., all 112 games, or all 18 Arcade games) have been played, `CycleReset` clears `played_ids` for that pool, increments `cycle_count`, and still excludes `last_played_id` for that boundary draw (provided the filtered pool has size >= 2).
  3. A manual "Reset History" action in the Randomizer drawer clears `played_ids` and `recent_queue` on demand.

---

### 3.5 Unified Cross-Platform Input & Responsive Layout Specification

#### Unified `GameInput` Trait Binding (`mini-games-core` -> `mini-games-ui`)
All platform events normalize into a single `GameInput` enum before calling `MicroGameEngine::handle_input(&mut self, input: GameInput)`:
- `Direction(Dir4)` — `Up`, `Down`, `Left`, `Right` (repeat-throttled where appropriate).
- `PrimaryAction` / `SecondaryAction` — Jump/Fire/Flip/Confirm/Rotate (`A`) and Flag/Hold/Cancel (`B`).
- `PrimaryHold(bool)` — Press-and-release state for `HoldDuration` / `Jetpack Cave Glide`.
- `LaneTrigger(u8)` — Direct lane, column, color-palette swatch, or choice button index `0..=7`.
- `GridCellTap { row: u8, col: u8, secondary: bool }` — Cell, card-pile, or board-edge tap; `secondary: true` for right-click/long-press flag or alternate action.
- `GridSwipe { row: u8, col: u8, dir: Dir4 }` — Adjacent tile swap (`GridSwap`) or cell-to-cell path drag (`GridDrag`).
- `PointerNormalized { x: f32, y: f32, phase: PointerPhase }` — Drag/aim/paddle coordinates normalized `0.0..=1.0` inside the SVG/canvas stage.
- `CharKey(char)` / `DigitKey(u8)` / `Backspace` / `Submit` — Word, numpad, and Sudoku digit entry.
- `PauseToggle` / `Restart`.

#### Platform Input Mapping Matrix (1:1 Coverage of All 27 `InputProfile` Variants)

| `InputProfile` | Emitted `GameInput` Variants | macOS & Web Keyboard Shortcuts | Android & Mobile Web Touch / Tap Controls | Web Browser Ergonomics |
| :--- | :--- | :--- | :--- | :--- |
| `DPad4` | `Direction(Dir4)` | `ArrowUp/Down/Left/Right` or `W/A/S/D` | Docked virtual D-Pad (>=48dp buttons) + directional swipe on stage | `prevent_default()` on Arrow keys while game stage focused |
| `DPadOrGridTap` | `Direction(Dir4)`, `GridCellTap` | `Arrows`/`WASD` or mouse click on adjacent tile | Virtual D-Pad OR direct tap on movable tile | `prevent_default()` on Arrow keys; click works seamlessly |
| `DPadPlusAction` | `Direction(Dir4)`, `PrimaryAction`, `SecondaryAction` | `Arrows`/`WASD` + `Space`/`Z` (`Primary`), `X`/`Shift` (`Secondary`) | Left-thumb virtual D-Pad + right-thumb `A`/`B` pills (>=48dp) | `KeyUp` tracked for smooth held movement without OS repeat jitter |
| `HorizontalPad` | `Direction(Left\|Right)`, `PointerNormalized` | `Left/Right` or `A/D` or mouse hover/drag along X axis | Horizontal touch slider bar + direct finger slide on stage | `touch-action: none` on slider/stage prevents browser back-swipe |
| `VerticalPad` | `Direction(Up\|Down)`, `PointerNormalized` | `Up/Down` or `W/S` or mouse hover/drag along Y axis | Vertical thumb rail on left/right flank + direct finger slide | `touch-action: none` prevents vertical page bounce |
| `HorizontalFire` | `Direction(Left\|Right)`, `PrimaryAction` | `Left/Right` (`A/D`) + `Space`/`Z` (`PrimaryAction`) | Bottom horizontal thumb slider + dedicated right-thumb `Fire` button | `prevent_default()` on `Space` & Arrows; multi-touch pointer capture |
| `SingleAction` | `PrimaryAction` | `Space` / `Enter` / primary mouse click | Full-width bottom tap pad (>=64px tall) or tap anywhere on stage | `onpointerdown` triggers immediately to avoid 300ms click delay |
| `DualAction` | `PrimaryAction`, `SecondaryAction` | `Space`/`Left` (`Primary`), `Shift`/`Right`/`Backspace` (`Secondary`) | Split 50%/50% Left/Right bottom action pads (`>=48dp` tall) | Multi-pointer `onpointerdown` with distinct left/right active highlight |
| `SingleHold` | `PrimaryHold(bool)` | Press & hold `Space`/`Enter`/mouse button; release emits `false` | Press & hold full-width touch pad; `onpointerup`/`onpointercancel` releases | `onpointercancel` + blur listener prevent stuck-hold state |
| `Lane4Tap` | `LaneTrigger(0..=3)` | `D`, `F`, `J`, `K` or `1`, `2`, `3`, `4` | 4-column bottom hit strip (>=56px tall) with instant visual ripple | Simultaneous multi-zone pointer support |
| `PointerTap` | `PointerNormalized` | Mouse click / move inside target arena | Direct tap on target coordinates inside SVG stage | `touch-action: none` + `getBoundingClientRect` normalization |
| `GridTap` | `GridCellTap` | Mouse click or `Arrows` cursor + `Space`/`Enter` | Direct cell tap (>=48dp cell min or auto-zoom fit) | Focus ring hidden on touch, visible on keyboard nav |
| `GridTapFlag` | `GridCellTap { secondary }` | Left-click = reveal; Right-click / `F` + `Arrows` = flag | Direct tap = reveal/flag per segmented `Reveal \| Flag` pill, or 350ms long-press | `oncontextmenu` `prevent_default()` suppresses browser context menu |
| `GridTapNumpad` | `GridCellTap`, `DigitKey(1..=9)`, `Backspace` | Click/Arrow cell + `1–9` keys (`0`/`Backspace` to clear) | Tap cell + compact 1–9 numpad strip docked in `VirtualControls` | Suppresses OS soft-keyboard popup on mobile browsers |
| `GridTapRotate` | `GridCellTap`, `SecondaryAction` | Click/Arrow cell to place; `R`/`Right-click`/`Space` to rotate piece | Tap piece/cell + dedicated `Rotate` (`B`) pill in bottom bar | `oncontextmenu` `prevent_default()` when rotating via right-click |
| `GridTap3x3` | `GridCellTap` (`0..=2, 0..=2`) | Direct mouse click or numeric keypad `1–9` mapped 1:1 to 3x3 holes | Direct tap on 3x3 oversized mole holes (`>=64dp` targets) | `onpointerdown` hits immediately for low-latency reflex scoring |
| `GridTap4x4` | `GridCellTap` (`0..=3, 0..=3`) | Direct mouse click or `1-4 / Q-R / A-F / Z-V` 4x4 key matrix | Direct tap on 4x4 mole holes (`>=56dp` targets) | `onpointerdown` hits immediately; prevents double-tap zoom |
| `GridSwap` | `GridCellTap`, `GridSwipe` | Click two adjacent cells or Arrow cursor + `Space` + direction | Tap-tap adjacent tiles OR swipe across two neighboring tiles | `touch-action: none` prevents page scroll during swipe |
| `GridDrag` | `GridCellTap`, `GridSwipe`, `PointerNormalized` | Mouse press-drag across cells or `Arrows` + `Shift` pathing | Continuous finger drag across grid cells (`pointermove` hit-test) | `touch-action: none` + pointer capture outside cell bounds |
| `GridSelectMove` | `GridCellTap`, `SecondaryAction` | Click piece then destination cell (or `Arrows` + `Space`) | Tap piece to highlight legal moves, tap destination cell to execute | Highlights valid targets cleanly on hover/selection |
| `PaletteTap` | `LaneTrigger(0..=5)` | Keys `1–6` or click color swatch bar below board | Horizontal row of >=48dp color swatches docked below board | Color-blind safe pattern/number badges inside each swatch |
| `ColumnTap` | `LaneTrigger(0..=6)` | Keys `1–7` (or `Left/Right` + `Space`) or click column header | Tap anywhere in column lane (`>=48dp` wide tap target) | Hover ghost preview on desktop; immediate drop on mobile tap |
| `EdgeTap` | `GridCellTap` (encoded edge coord) | Mouse click on box edge or `Arrows` + `Space` | Generous invisible hit-box (`>=24dp` band / >=48dp midpoint) on grid edges | Snaps pointer to nearest unclaimed edge for forgiving touch accuracy |
| `ChoiceButtons` | `LaneTrigger(0..=5)`, `PrimaryAction` | Keys `1–6` / `Enter` or mouse click on action buttons | Docked row of labeled pill buttons (`Hit/Stand`, `Roll/Bank`, `Take 1–3`) | Keyboard shortcut badge shown inside each button on Expanded view |
| `CardTapSelect` | `GridCellTap`, `PrimaryAction`, `SecondaryAction` | Click card/pile to select/move; Double-click / `Space` auto-moves to foundation | Tap source card/stack then destination pile; double-tap auto-sends to foundation | `user-select: none` prevents accidental text selection on rapid taps |
| `Qwerty` | `CharKey('A'..='Z')`, `Backspace`, `Submit` | Physical `A–Z`, `Backspace`, `Enter` | Built-in compact on-screen QWERTY drawer inside `VirtualControls` | Prevents OS soft-keyboard viewport squash on mobile browsers |
| `Numpad` | `DigitKey(0..=9)`, `Backspace`, `Submit` | Physical `0–9` / numpad, `Backspace`, `Enter` | Built-in compact 3x4 on-screen Numpad drawer inside `VirtualControls` | Physical keyboard remains active on tablet/web alongside on-screen keys |
| **Global Shell Shortcuts** *(all profiles)* | `PauseToggle`, `Restart` | `Esc` or `P` = Pause, `R` = Restart, `Space` on Randomizer = Roll | Top HUD Pause & Restart icon buttons (`>=48dp` hit area) | `Esc` closes modal overlays before pausing active game |

#### Responsive Viewport Layout Behavior (`ViewportClass`)

| Viewport Class | Breakpoint | Navigation & Catalog | `GameShell` Stage & Aspect Scaling | Control Surface Placement | Safe-Area & Chrome Rules |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Compact** (Android phones, narrow mobile web) | `< 640px` | Bottom tab bar (`Catalog`, `Random`, `Stats`) + single-column/2-col compact cards | Full-width square/portrait stage constrained by `calc(100dvh - header - controls)` | `VirtualControls` docked permanently in bottom thumb zone (`>=48dp` targets) | `env(safe-area-inset-top/bottom)` padding for Android punch-hole/gesture bar |
| **Medium** (Tablets, landscape phones, half-screen desktop) | `640px .. 1023px` | Collapsible left rail + 3-column catalog grid | Centered stage capped at `min(88vw, 68vh)` | Virtual controls docked below or split left/right flanks in landscape; compact shortcut footer if hardware keyboard detected | Landscape auto-switches `VirtualControls` to split left/right thumb overlay |
| **Expanded** (macOS `.app`, desktop browsers) | `>= 1024px` | Persistent left sidebar (category filters + Random Game card) + 4–5 column catalog grid | Centered stage capped at `min(70vw, 76vh)` with crisp SVG scaling | `VirtualControls` hidden by default (toggleable for touch-laptops); clean bottom keyboard shortcut legend | macOS respects custom titlebar/padding; desktop window min-size `800x600` |

---

## 4. Separate Build & Verification Pipeline

### 4.1 Isolated Build & Test Architecture (`justfile` / `Makefile`)

Each platform target is built and bundled in strict isolation so Cargo never unifies `dioxus/web`, `dioxus/desktop`, and `dioxus/mobile`.

- **Shared Crate Test Target (`test-shared`):** Runs unit tests strictly on the 5 renderer-free shared crates:
  - `cargo test -p mini-games-core -p mini-games-engines -p mini-games-catalog -p mini-games-storage -p mini-games-ui`
- **Catalog Integrity Test (inside `mini-games-catalog`):** Verifies all 112 game IDs (`1..=112`) are present, unique in ID and title, instantiate cleanly via their micro-engine factory, accept `reset(Seed64)`, and pass 1000-draw non-repeating cycle tests for `RandomizerState`.
- **Clean Packaging Rule:** `justfile` / `Makefile` recipes for `build-web`, `build-macos`, and `build-android` always clear their respective `dist/<target>/` folder before copying fresh outputs from `target/dx/`, ensuring zero stale artifacts.

---

### 4.2 Target-Specific `dx bundle` Commands & `dist/` Artifact Routing

#### Prerequisites
- Rust toolchain (`stable`) + Dioxus CLI `dx` (`0.7+`) installed on PATH.
- **Web:** `rustup target add wasm32-unknown-unknown` (and `wasm-opt` optional via `dx`).
- **macOS:** Xcode Command Line Tools + Apple Silicon/universal Rust target (`aarch64-apple-darwin` / `x86_64-apple-darwin`).
- **Android:** Android SDK (`API 34+`), Android NDK (`r26+`), `ANDROID_HOME` & `ANDROID_NDK_HOME` exported, plus `aarch64-linux-android` (and `x86_64-linux-android` for local x86_64 emulator if applicable) Rust targets installed via `rustup target add`.

#### Target Pipeline Table

| Platform | Working Directory / Package Flag | Exact `dx bundle` Command | `target/dx/` Source Output Path | Copy / Package Rule into `dist/` | Final `dist/` Deliverable |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Web (WASM)** | `apps/web` (`mini-games-web`) | `dx bundle --platform web --package mini-games-web --release` (run inside `apps/web` or with `--manifest-path apps/web/Cargo.toml`) | `target/dx/mini-games-web/release/web/public/` | `rm -rf dist/web && mkdir -p dist/web && cp -R target/dx/mini-games-web/release/web/public/. dist/web/` | `dist/web/index.html`, `dist/web/assets/*.wasm`, `dist/web/assets/*.js`, CSS/SVG assets |
| **macOS (`.app`)** | `apps/macos` (`mini-games-macos`) | `dx bundle --platform macos --package mini-games-macos --release` | `target/dx/mini-games-macos/release/macos/MiniGamesHub.app` (or bundle `.app` dir under `release/macos/`) | `rm -rf dist/macos && mkdir -p dist/macos && cp -R target/dx/mini-games-macos/release/macos/*.app dist/macos/` | `dist/macos/MiniGamesHub.app` (self-contained macOS application bundle) |
| **Android (`.apk` / `.aab`)** | `apps/android` (`mini-games-android`) | `dx bundle --platform android --package mini-games-android --release` (or `--debug` for unsigned emulator testing; `--bundle aab` / Gradle `bundleRelease` for Play Store `.aab`) | `target/dx/mini-games-android/release/android/` (Gradle APK/AAB output under `app/build/outputs/{apk,bundle}/`) | `rm -rf dist/android && mkdir -p dist/android && cp target/dx/mini-games-android/release/android/**/outputs/apk/**/*.apk dist/android/ && cp target/dx/mini-games-android/release/android/**/outputs/bundle/**/*.aab dist/android/ 2>/dev/null \|\| true` | `dist/android/app-release.apk` (or `app-debug.apk`) and `dist/android/app-release.aab` |

*(Note: Verify exact `dx` v0.7 sub-directory name under `target/dx/<pkg>/release/<platform>/` on first run of `dx bundle` and lock the exact path in `justfile` without altering the `dist/{web,macos,android}/` destination contract.)*

---

### 4.3 Local Verification Matrix

| Target | Launch / Serve Command | Automated & Manual Verification Checks | Pass Criteria |
| :--- | :--- | :--- | :--- |
| **Web (WASM)** | `python3 -m http.server 8080 --directory dist/web` | 1. Open `http://localhost:8080` in Chrome/Safari.<br>2. Check DevTools Console & Network tabs for WASM `200 OK` and `application/wasm` MIME.<br>3. Trigger **Random Game** 5 times, play 1 Grid game (`2048 Classic`) via Arrow keys + 1 Arcade game (`Classic Snake`) without page scroll.<br>4. Reload page and verify `localStorage` retains `mini_games_hub_v1` history without repeating prior games. | Zero console/panic errors; Arrow/Space do not scroll viewport; all 112 games searchable; `RandomizerHistory` persists across reload. |
| **macOS (`.app`)** | `open dist/macos/MiniGamesHub.app` (plus CLI sanity check on `dist/macos/MiniGamesHub.app/Contents/MacOS/*`) | 1. Verify `.app` bundle structure (`Contents/Info.plist`, `Contents/MacOS/`, `Contents/Resources/`).<br>2. Launch app via `open` and verify native WebView window opens with shared CSS & SVG assets.<br>3. Play 1 Strategy game (`Connect Four`), 1 Word game (`5-Letter Word Guess`), and roll **Random Game**.<br>4. Quit (`Cmd+Q`) and relaunch to verify `hub_state.json` persistence and OS CSPRNG non-repeating sequence. | App launches cleanly without missing resource panics; keyboard shortcuts (`Arrows`, `A–Z`, `Esc`, `R`) work immediately; state persists across quit/relaunch. |
| **Android (`.apk`)** | `adb devices` -> `adb install -r dist/android/app-debug.apk` (or signed release APK) -> `adb shell am start -n <app_id>/.MainActivity` | 1. Boot Android Virtual Device (`emulator -avd <name>`) and verify `adb devices` reports `device`.<br>2. Install APK from `dist/android/` and launch MainActivity.<br>3. Stream `adb logcat -s RustStdoutStderr AndroidRuntime:E` during launch, **Random Game** rolls, and gameplay.<br>4. Test Compact portrait & Medium landscape rotations, virtual D-Pad/A/B, 4-lane Rhythm touch pads, and built-in QWERTY drawer.<br>5. Force-stop and relaunch via `am start` to confirm `hub_state.json` persistence. | Zero JNI/panic/fatal `AndroidRuntime` errors in `logcat`; touch targets >=48dp with zero clipping behind system bars; state persists across app kill. |

---

## 5. Phased Execution Checklist

Each phase below defines explicit file ownership, dependency order (serial vs. parallelizable), and checkable acceptance criteria for multi-agent execution.

### Dependency Flow
- **Phase 0** (Serial prerequisite) -> **Phase 1** (Serial core contracts) -> **Phase 2A + Phase 2B + Phase 2C** (Parallelizable engine batches & storage) -> **Phase 3** (112-game catalog & Randomizer) -> **Phase 4** (`hub-ui` shell, input & 7 renderers) -> **Phase 5A + Phase 5B + Phase 5C** (Parallelizable platform runners) -> **Phase 6** (Build recipes, `dist/` packaging & 3-platform verification).

---

### Phase 0 — Virtual Workspace & Asset Scaffold (Serial)
- **Owned Paths:** `Cargo.toml`, `.gitignore`, `README.md`, `justfile`, `assets/**`
- **Tasks:**
  - Create root pure virtual `Cargo.toml` (`resolver = "2"`, shared `[workspace.dependencies]` with `dioxus` `default-features = false` and `getrandom` `default-features = false`).
  - Create shared `assets/styles/hub.css`, `assets/icons/*`, and `assets/sprites/cards-and-tiles.svg`.
  - Stub `justfile` target signatures (`test-shared`, `build-web`, `build-macos`, `build-android`, `verify-isolation`).
- **Acceptance Criteria:**
  - [ ] Root directory contains zero `index.html`, zero `Dioxus.toml`, and zero `src/` directories.
  - [ ] `cargo metadata --no-deps` parses the virtual workspace cleanly once crate stubs are registered.

### Phase 1 — Core Domain Contracts (`mini-games-core`) (Serial)
- **Owned Paths:** `crates/game-core/**`
- **Tasks:**
  - Define `MicroGameEngine`, `EngineKind`, `GameMeta`, `GameStateSnapshot`, `GameOutcome`, `GameInput`, `InputProfile`, `ViewportClass`, `Seed64`, and `RngSource`.
- **Acceptance Criteria:**
  - [ ] `crates/game-core/Cargo.toml` has zero `dioxus`, `web-sys`, or platform dependencies.
  - [ ] `cargo check -p mini-games-core` and `cargo test -p mini-games-core` pass with zero warnings.

### Phase 2 — Micro-Engines & Persistence (Parallel Workstreams 2A, 2B, 2C)
- **Workstream 2A (Owned Paths:** `crates/game-engines/src/{lib.rs, grid.rs, reflex.rs, arcade.rs}`**):**
  - Implement `GridEngine`, `ReflexEngine`, and `ArcadeEngine` with full `MicroGameEngine` compliance and deterministic seeded initialization.
- **Workstream 2B (Owned Paths:** `crates/game-engines/src/{word_math.rs, strategy.rs, memory.rs, tabletop.rs}`**):**
  - Implement `WordMathEngine` (with compact embedded word list), `StrategyEngine` (bounded minimax/alpha-beta AI), `MemoryEngine`, and `TabletopEngine`.
- **Workstream 2C (Owned Paths:** `crates/hub-storage/**`**):**
  - Implement `StorageBackend`, `PersistedHubState`, `web_storage.rs` (strictly `cfg(target_arch = "wasm32")`), and `native_fs.rs` (atomic JSON save).
- **Acceptance Criteria:**
  - [ ] All 7 micro-engines compile without any `dioxus` dependency and pass unit tests covering win, loss, invalid input, and deterministic replay from identical `Seed64`.
  - [ ] `cargo test -p mini-games-engines -p mini-games-storage` passes on host; `cargo check -p mini-games-storage --target wasm32-unknown-unknown` succeeds cleanly.

### Phase 3 — 112-Game Catalog & Non-Repeating Randomizer (`mini-games-catalog`) (Serial after Phase 2)
- **Owned Paths:** `crates/game-catalog/**`
- **Tasks:**
  - Encode all 112 distinct `GameEntry` configs across `definitions/{grid,reflex,arcade,word_math,strategy,memory,tabletop}.rs` matching Section 3.3.
  - Implement `RandomizerState` using `getrandom` (without enabling `getrandom/js` in `game-catalog`) with pool filtering, `played_ids` tracking, and zero-repeat `CycleReset`.
- **Acceptance Criteria:**
  - [ ] Unit tests assert `ALL_GAMES.len() == 112`, all IDs `1..=112` are contiguous, all 112 titles are unique, and every entry constructs a valid `Box<dyn MicroGameEngine>`.
  - [ ] Randomizer stress test verifies 500 consecutive draws across both full-catalog and single-category pools produce zero back-to-back repeats and accurate `CycleReset` counts.

### Phase 4 — Shared Dioxus UI, Unified Input & 7 Renderers (`mini-games-ui`) (Serial after Phase 3)
- **Owned Paths:** `crates/hub-ui/**`
- **Tasks:**
  - Build `HubApp`, `CatalogView`, `RandomGameLauncher`, `GameShell`, `keyboard.rs` (with Web scroll-key suppression), `touch_controls.rs` (`>=48dp` targets), and all 7 specialized views under `renderers/`.
  - Implement `Compact`/`Medium`/`Expanded` responsive layout rules tied to `assets/styles/hub.css`.
- **Acceptance Criteria:**
  - [ ] `crates/hub-ui/Cargo.toml` depends on `dioxus` with `default-features = false` and zero renderer features (`web`/`desktop`/`mobile`).
  - [ ] `cargo test -p mini-games-ui` passes input-mapping, layout-breakpoint, and component smoke tests.

### Phase 5 — Platform Entrypoints (Parallel Workstreams 5A, 5B, 5C after Phase 4)
- **Workstream 5A (Owned Paths:** `apps/web/**`**):** Configure `mini-games-web` (`dioxus/web` + `getrandom/js`), `apps/web/Dioxus.toml`, `apps/web/index.html`, and `apps/web/src/main.rs`.
- **Workstream 5B (Owned Paths:** `apps/macos/**`**):** Configure `mini-games-macos` (`dioxus/desktop`), `apps/macos/Dioxus.toml`, `apps/macos/Info.plist`, and `apps/macos/src/main.rs`.
- **Workstream 5C (Owned Paths:** `apps/android/**`**):** Configure `mini-games-android` (`crate-type = ["cdylib", "rlib"]`, `dioxus/mobile`), `apps/android/Dioxus.toml`, `apps/android/AndroidManifest.xml`, and `apps/android/src/lib.rs`.
- **Acceptance Criteria:**
  - [ ] `cargo tree -p mini-games-web -e features` contains `dioxus/web` and `getrandom/js`, and contains **neither** `dioxus/desktop` **nor** `dioxus/mobile`.
  - [ ] `cargo tree -p mini-games-macos -e features` contains `dioxus/desktop`, and contains **neither** `dioxus/web`, `dioxus/mobile`, **nor** `getrandom/js`.
  - [ ] `cargo tree -p mini-games-android -e features` contains `dioxus/mobile`, and contains **neither** `dioxus/web`, `dioxus/desktop`, **nor** `getrandom/js`.

### Phase 6 — Bundling, `dist/` Artifact Routing & 3-Platform Verification (Serial after Phase 5)
- **Owned Paths:** `justfile`, `dist/{web,macos,android}/`
- **Tasks:**
  - Execute `dx bundle` for Web, macOS, and Android; populate `dist/web/`, `dist/macos/`, and `dist/android/`.
  - Run all Section 4.3 verification checks across browser, macOS `.app`, and Android emulator/ADB.
- **Acceptance Criteria:**
  - [ ] `just test-shared` passes 100% of workspace unit and catalog tests.
  - [ ] `dist/web/`, `dist/macos/MiniGamesHub.app`, and `dist/android/*.apk` (plus `.aab` when release-signed) are generated cleanly from `target/dx/` without cross-feature leakage.
  - [ ] Live smoke checks pass on all three targets: Web browser (`http://localhost:8080`), macOS desktop launch (`open`), and Android emulator (`adb install` + `am start` + clean `logcat`), including Random Game persistence across restarts.
