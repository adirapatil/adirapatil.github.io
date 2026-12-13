# WebGPU Arcade (Dioxus v0.7+ Cross-Platform Workspace)

A pure-Rust **WebGPU Arcade** built on **Dioxus v0.7+** targeting **Web (WASM)**, **macOS Desktop (`.app` / `.dmg`)**, and **Android Mobile (`.apk` / `.aab`)** with strict Cargo feature isolation, zero backend server, zero login, English/Hindi (`EN` / `HI`) localization, and a mobile-first Poki-inspired SPA dashboard.

- **Live Web App:** https://adirapatil.com/ (deployed from `dist/web/` via GitHub Actions)

## Curated Games (Strict WebGPU Only)

All 3 games simulate 100% in pure Rust (`mini-games-engines`) and render exclusively via WebGPU (`navigator.gpu`) using shared WGSL shaders (`assets/shaders/{backdrop,instanced2d,particles}.wgsl`) with **zero Canvas2D or WebGL2 fallbacks** and non-lethal signed scoring (`+` / `-` score, no game-over death):

1. **Hungry Hole** (`hungry-hole`): Control a hungry vortex hole with two tracking eyes and snapping teeth in an unlimited-time park & city arena, swallowing props and chasing fleeing Tom & Jerry characters.
2. **Fish Evolution** (`fish-evolution`): Swim as a medium-sized, medium-speed fish across 10 evolution levels, eating fish up to your level, managing fluctuating power, and dodging predators/urchins without ever dying.
3. **Neon Prism** (`neon-prism`): Pilot a luminous prism across a cyber synth-grid with GPU compute particle wakes, Phase Dash magnet pulls, multiplier streaks, and rotating glitch barriers.

## Architecture

- `crates/game-core` (`mini-games-core`): Renderer-free contracts (`ArcadeGameEngine`, `GameId`, `GameInputState`, `RenderScene`, `RenderInstance`, `BackdropUniforms`, `GameFrameSnapshot`, `Locale`/`LocalizedText`, `Seed64`).
- `crates/game-engines` (`mini-games-engines`): Pure-Rust 60fps simulation engines (`hungry_hole`, `fish_evolution`, `neon_prism`).
- `crates/game-catalog` (`mini-games-catalog`): Curated 3-game registry and `getrandom`-backed CSPRNG seed helper.
- `crates/hub-storage` (`mini-games-storage`): Cross-platform persistence (`localStorage` on WASM, atomic JSON file on macOS/Android) for `locale`, `muted`, `best_scores`, and `play_counts`.
- `crates/hub-ui` (`mini-games-ui`): Shared Dioxus v0.7+ SPA shell (`DashboardView`, `GameShellView`, EN/HI i18n, WebAudio SFX, accessible `<dialog>` modals, DOM floating-label overlay, and `WebViewStageHost` for native WebViews; zero platform renderer features).
- `apps/web` (`mini-games-web`): WASM entrypoint with a direct `web-sys` WebGPU renderer (`webgpu_renderer.rs`, enabled via `.cargo/config.toml` `--cfg=web_sys_unstable_apis`).
- `apps/macos` (`mini-games-macos`) & `apps/android` (`mini-games-android`): Strictly isolated native entrypoints wiring `WebViewStageHost`.
- `assets/`: Shared WGSL shaders (`shaders/`), responsive stylesheets (`styles/{tokens,main}.css`), and app icons (`icons/`).

## Isolated Commands (Never Run `cargo build --workspace`)

```bash
# Clean bundle outputs (or `make clean-all` for full `cargo clean`)
make clean              # or: just clean

# Run all shared library & 3-game engine/catalog tests
make test-shared        # or: just test-shared

# Verify zero cross-platform Dioxus/getrandom feature leakage
make verify-isolation   # or: just verify-isolation

# Type-check individual isolated targets
cargo check -p mini-games-web --target wasm32-unknown-unknown
cargo check -p mini-games-macos
cargo check -p mini-games-android --target aarch64-linux-android

# Build isolated target bundles into dist/{web,macos,android}/
make build-web          # or: just build-web
make build-macos        # or: just build-macos
make build-android      # or: just build-android

# Serve dist/web/ locally over HTTP (localhost is a WebGPU Secure Context)
make serve-web          # http://127.0.0.1:8080/
```

## GitHub Pages Deployment

[`.github/workflows/deploy-pages.yml`](./.github/workflows/deploy-pages.yml) runs `make test-shared`, `make verify-isolation`, `cargo check -p mini-games-android --target aarch64-linux-android`, and `make build-web` on every push to `main`, stages `CNAME`, `.nojekyll`, and `404.html` into `dist/web/`, and deploys via GitHub Pages (**Settings → Pages → Build and deployment → Source: GitHub Actions**).

See [PLAN.md](./PLAN.md) for the WebGPU Arcade architectural overview.
