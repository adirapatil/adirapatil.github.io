# 100+ Mini-Games Hub (Dioxus v0.7+ Cross-Platform Workspace)

A modular, pure-Rust **112 Mini-Games Hub** built on **Dioxus v0.7+** targeting **Web (WASM)**, **macOS Desktop (`.app` / `.dmg`)**, and **Android Mobile (`.apk` / `.aab`)** with zero Cargo feature leakage and zero root-level `index.html` / `Dioxus.toml` / `src/`.

- **Live Web App:** https://adirapatil.com/ (deployed from `dist/web/` via GitHub Actions)

## Architecture
- `crates/game-core` (`mini-games-core`): Renderer-free traits, `GameInput`, 27 `InputProfile`s, `ViewportClass`, and `Seed64`/`RngSource`.
- `crates/game-engines` (`mini-games-engines`): 7 data-driven micro-engines (`Grid`, `Reflex`, `Arcade`, `WordMath`, `Strategy`, `Memory`, `Tabletop`).
- `crates/game-catalog` (`mini-games-catalog`): 112 distinct games (`IDs 1..=112`) and `getrandom`-backed non-repeating `RandomizerState`.
- `crates/hub-storage` (`mini-games-storage`): Cross-platform persistence (`localStorage` on WASM, atomic JSON file on macOS/Android).
- `crates/hub-ui` (`mini-games-ui`): Shared Dioxus v0.7+ RSX shell, unified keyboard + touch input, and 7 renderers (zero platform renderer features).
- `apps/{web,macos,android}`: Strictly isolated leaf entrypoints with dedicated `Dioxus.toml` and `Cargo.toml`.

## Isolated Commands (Never Run `cargo build --workspace`)

```bash
# Clean bundle outputs (or `make clean-all` for full `cargo clean`)
make clean              # or: just clean

# Run all shared library & 112-game catalog tests
make test-shared        # or: just test-shared

# Verify zero cross-platform Dioxus/getrandom feature leakage
make verify-isolation   # or: just verify-isolation

# Build isolated target bundles into dist/{web,macos,android}/
make build-web          # or: just build-web
make build-macos        # or: just build-macos
make build-android      # or: just build-android

# Serve dist/web/ locally
make serve-web          # http://127.0.0.1:8080/
```

## GitHub Pages Deployment

[`.github/workflows/deploy-pages.yml`](./.github/workflows/deploy-pages.yml) runs `make test-shared`, `make verify-isolation`, and `make build-web` on every push to `main`, copies `CNAME` and `.nojekyll` into `dist/web/`, and deploys via GitHub Pages (**Settings → Pages → Build and deployment → Source: GitHub Actions**).

See [PLAN.md](./PLAN.md) for the full architectural blueprint and 112-game specification.
