use dioxus::prelude::*;
use mini_games_ui::HubRoot;

fn main() {
    dioxus::launch(MacOsApp);
}

#[component]
fn MacOsApp() -> Element {
    rsx! {
        HubRoot { platform_name: "macOS Desktop" }
    }
}
