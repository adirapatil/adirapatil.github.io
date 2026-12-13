# WebGPU Arcade — Cross-Platform Architecture (`PLAN.md`)

**Target Framework:** Dioxus `v0.7+` (Rust)  
**Target Platforms:** Web (`wasm32-unknown-unknown` WASM), macOS Desktop (`.app` / `.dmg`), Android Mobile (`.apk` / `.aab`)  
**Catalog:** 3 Curated Real-Time WebGPU Games (`Hungry Hole`, `Fish Evolution`, `Neon Prism`)  
**Rendering Policy:** Strict WebGPU only (`navigator.gpu` + WGSL shaders; zero Canvas2D or WebGL2 fallbacks)

---

## 1. Workspace Directory Tree

The repository uses a pure virtual Cargo workspace at the root (`resolver = "2"`). Zero `index.html`, `Dioxus.toml`, or `src/` files exist at the project root. Shared domain logic and UI components live under `crates/`, while each platform runner is isolated under `apps/`.

```text
adirapatil.github.io/
├── Cargo.toml                          # Pure virtual Cargo workspace ([workspace], resolver="2", shared pins)
├── .cargo/config.toml                  # Enables --cfg=web_sys_unstable_apis for wasm32-unknown-unknown
├── Makefile                            # Isolated test, isolation check, build, and local serve targets
├── justfile                            # Equivalent isolated just recipes
├── README.md                           # Developer setup and build commands
├── .github/workflows/deploy-pages.yml  # CI verification + GitHub Pages WASM deployment
│
├── assets/
│   ├── shaders/
│   │   ├── backdrop.wgsl               # Procedural fullscreen arena backdrop shader (themes 0, 1, 2)
│   │   ├── instanced2d.wgsl            # SDF instanced 2D pipeline (Circle, Ellipse, RoundRect, Ring, Star4, Triangle)
│   │   └── particles.wgsl              # GPU compute + additive render particle pipeline (2048 ring buffer)
│   ├── styles/
│   │   ├── tokens.css                  # Design tokens, contrast-safe palette, typography, spacing, safe-area vars
│   │   └── main.css                    # Mobile-first -> iPad -> Desktop Poki-style SPA, HUD, and <dialog> styles
│   └── icons/
│       ├── app-icon.svg
│       ├── android-foreground.svg
│       └── android-background.svg
│
├── crates/
│   ├── game-core/                      # Package: mini-games-core (zero Dioxus deps)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── engine.rs               # ArcadeGameEngine trait, GameFrameSnapshot, HudMetric, RoundSummary, WorldMetrics
│   │       ├── input.rs                # GameInputState (WASD/Arrows + normalized pointer + action)
│   │       ├── locale.rs               # Locale (En / Hi) & LocalizedText / OwnedLocalizedText
│   │       ├── metadata.rs             # GameId (HungryHole, FishEvolution, NeonPrism), GameMeta, modes & options
│   │       ├── random.rs               # Seed64 / SplitMix64 deterministic RNG
│   │       └── render.rs               # RenderScene, RenderInstance (64B), BackdropUniforms (64B), ParticleBurst, FloatingLabel
│   │
│   ├── game-engines/                   # Package: mini-games-engines (pure-Rust 60fps simulations, zero Dioxus deps)
│   │   └── src/
│   │       ├── lib.rs                  # create_engine(GameId) factory
│   │       ├── hungry_hole.rs          # HungryHoleEngine (eyes & teeth hole, unlimited zen mode, fleeing Tom & Jerry)
│   │       ├── fish_evolution.rs       # FishEvolutionEngine (medium start size/speed, 10 levels, fluctuating power, never dies)
│   │       └── neon_prism.rs           # NeonPrismEngine (GPU particle wake, Phase Dash magnet, streaks, glitch barriers)
│   │
│   ├── game-catalog/                   # Package: mini-games-catalog (3 curated entries + CSPRNG seed helper)
│   │   └── src/lib.rs
│   │
│   ├── hub-storage/                    # Package: mini-games-storage (cross-platform persistence, zero Dioxus deps)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── backend.rs              # StorageBackend trait
│   │       ├── models.rs               # PersistedHubState (locale, muted, signed best_scores, play_counts)
│   │       ├── web_storage.rs          # wasm32 localStorage adapter
│   │       └── native_fs.rs            # macOS/Android atomic JSON file persistence
│   │
│   └── hub-ui/                         # Package: mini-games-ui (Dioxus 0.7+ core RSX ONLY, no renderer feature)
│       └── src/
│           ├── lib.rs                  # HubRoot, StageMountProps, StageRendererFn
│           ├── app.rs                  # Hash/memory routing (#/, #/game/<slug>), locale/storage sync, #sr-announcer
│           ├── i18n.rs                 # EN / HI dictionaries, signed score formatter, template helpers
│           ├── sound.rs                # WebAudio SoundEngine unlocked on first user gesture
│           ├── stage_controller.rs     # Shared pause/snapshot/locale/label sync helpers
│           ├── theme.rs                # Embedded CSS & WGSL shader constants (include_str!)
│           ├── webview_stage.rs        # Single-init persistent dioxus::document::eval WebGPU bridge (macOS/Android)
│           └── views/
│               ├── mod.rs
│               ├── dashboard.rs        # Poki-inspired responsive 3-game SPA dashboard (no login, no server)
│               └── game_shell.rs       # 2-row compact HUD, <canvas id="webgpu-stage">, DOM labels, <dialog> modals
│
└── apps/                               # Isolated leaf platform entrypoints (never unified via --workspace)
    ├── web/                            # Package: mini-games-web (dioxus/web + getrandom/js + web-sys WebGPU)
    │   ├── Cargo.toml
    │   ├── Dioxus.toml
    │   ├── index.html
    │   └── src/
    │       ├── main.rs
    │       └── webgpu_renderer.rs      # Pure-Rust web-sys WebGPU renderer + rAF loop + window.__ARCADE_DEBUG__
    ├── macos/                          # Package: mini-games-macos (dioxus/desktop + WebViewStageHost)
    │   ├── Cargo.toml
    │   ├── Dioxus.toml
    │   ├── Info.plist
    │   └── src/main.rs
    └── android/                        # Package: mini-games-android (dioxus/mobile + WebViewStageHost)
        ├── Cargo.toml
        ├── Dioxus.toml
        ├── AndroidManifest.xml
        └── src/lib.rs
```

---

## 2. Feature-Flag Isolation Matrix

Running `cargo build --workspace` or `cargo check --workspace` is **forbidden** because Cargo unifies Dioxus platform features across `apps/web`, `apps/macos`, and `apps/android`.

| Crate | Dioxus Features | `getrandom` | Platform APIs |
| :--- | :--- | :--- | :--- |
| `mini-games-core` | None | None | Pure Rust |
| `mini-games-engines` | None | None | Pure Rust |
| `mini-games-catalog` | None | `default-features = false` | Pure Rust |
| `mini-games-storage` | None | None | `web-sys` (`wasm32` only) / `std::fs` (native) |
| `mini-games-ui` | `features = ["lib"]` | None | Shared Dioxus RSX + `document::eval` |
| `mini-games-web` | `features = ["lib", "launch", "web"]` | `features = ["js"]` | `web-sys` WebGPU, `js-sys`, `wasm-bindgen-futures` |
| `mini-games-macos` | `features = ["lib", "launch", "desktop"]` | Native OS CSPRNG | `WebViewStageHost` (`WKWebView` WebGPU) |
| `mini-games-android` | `features = ["lib", "launch", "mobile"]` | Native OS CSPRNG | `WebViewStageHost` (Android WebView WebGPU) |

---

## 3. Strict WebGPU Pipeline & UI/UX Design

1. **Zero Fallback Rendering**:
   - All three games execute `backdrop.wgsl`, `instanced2d.wgsl`, and `particles.wgsl` via `navigator.gpu`.
   - Zero calls to `getContext('2d')`, `getContext('webgl')`, or `getContext('webgl2')`.
   - World floating text (`+25`, `You • Lv.1`, `Jerry +180!`) renders in a DOM overlay (`div.stage-labels-layer`) rather than a 2D canvas, ensuring clean Devanagari and Latin font shaping.
   - If `navigator.gpu` or an adapter/device is unavailable, the stage renders a localized (`EN` / `HI`) **WebGPU Unavailable** diagnostic card with Retry and Back to Games controls.
2. **Portal & Accessibility**:
   - Standalone client-side SPA: zero server API calls, zero login, and zero player-name gate.
   - Mobile-first (`390x844` 1-column) -> iPad (`768x1024` 2-column with centered 3rd card) -> Desktop (`1440x900` 3-column).
   - Native `<dialog>` modals (`.showModal()`) with `Esc` and light-dismiss synchronized back to Rust pause state, `>= 48px` touch targets, `:focus-visible` outlines, `#sr-announcer` polite live region, and immediate `EN` <-> `HI` switching across portal, HUD, modals, and active game snapshots.
3. **Non-Lethal Signed Scoring**:
   - Every game uses signed `i32` scores (`< 0`, `0`, `> 0`) and never terminates gameplay on hazard contact.
