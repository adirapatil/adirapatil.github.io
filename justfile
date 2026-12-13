# Isolated build, test, bundle, and verification recipes (NEVER run `cargo build --workspace`)

set shell := ["bash", "-euo", "pipefail", "-c"]

# Clean staged bundle outputs (keeps Cargo incremental build cache)
clean:
    rm -rf dist target/dx

# Deep clean all Cargo and bundle artifacts
clean-all:
    cargo clean
    rm -rf dist

# Run unit tests strictly on the 5 renderer-free shared crates
test-shared:
    cargo test -p mini-games-core -p mini-games-engines -p mini-games-catalog -p mini-games-storage -p mini-games-ui

# Audit feature-flag isolation across all 3 platform entrypoints
verify-isolation:
    @echo "=== Checking mini-games-ui (must have NO web/desktop/mobile) ==="
    ! cargo tree -p mini-games-ui -e features | grep -E 'dioxus-web|dioxus-desktop|dioxus feature "web"|dioxus feature "desktop"|dioxus feature "mobile"'
    @echo "=== Checking mini-games-web (web ONLY, NO desktop/mobile) ==="
    cargo tree -p mini-games-web -e features --target wasm32-unknown-unknown | grep -q "dioxus-web"
    ! cargo tree -p mini-games-web -e features --target wasm32-unknown-unknown | grep -E 'dioxus-desktop|dioxus feature "desktop"|dioxus feature "mobile"'
    @echo "=== Checking mini-games-macos (desktop ONLY, NO web/mobile/getrandom js) ==="
    cargo tree -p mini-games-macos -e features | grep -q "dioxus-desktop"
    ! cargo tree -p mini-games-macos -e features | grep -E 'dioxus-web|dioxus feature "web"|dioxus feature "mobile"|getrandom feature "js"'
    @echo "=== Checking mini-games-android (mobile ONLY, NO web/desktop/getrandom js) ==="
    cargo tree -p mini-games-android -e features --target aarch64-linux-android | grep -q 'dioxus feature "mobile"'
    ! cargo tree -p mini-games-android -e features --target aarch64-linux-android | grep -E 'dioxus-web|dioxus feature "web"|dioxus feature "desktop"|getrandom feature "js"'
    @echo "Feature-flag isolation verified: PASS"

# Bundle Web (WASM) into dist/web/
build-web:
    rm -rf target/dx/mini-games-web/release/web/public
    cd apps/web && dx bundle --platform web --package mini-games-web --release
    rm -rf dist/web && mkdir -p dist/web
    cp -R target/dx/mini-games-web/release/web/public/. dist/web/
    @echo "Web bundle ready at dist/web/"

# Bundle macOS Desktop (.app + .dmg) into dist/macos/
build-macos:
    cd apps/macos && dx bundle --platform macos --package mini-games-macos --release
    rm -rf dist/macos && mkdir -p dist/macos
    find target/dx/mini-games-macos/release/macos -maxdepth 3 -name "*.app" -exec cp -R {} dist/macos/ \;
    find target/dx/mini-games-macos/bundle/macos -maxdepth 3 -name "*.dmg" -exec cp {} dist/macos/ \; 2>/dev/null || true
    @echo "macOS bundle ready at dist/macos/"

# Bundle Android (.apk / .aab) into dist/android/
build-android:
    cd apps/android && dx bundle --platform android --package mini-games-android --release
    rm -rf dist/android && mkdir -p dist/android
    find target/dx/mini-games-android/release/android -type f \( -name "*.apk" -o -name "*.aab" \) -exec cp {} dist/android/ \;
    @echo "Android artifacts ready at dist/android/"

# Serve dist/web/ locally for browser verification
serve-web:
    python3 -m http.server 8080 --bind 127.0.0.1 --directory dist/web
