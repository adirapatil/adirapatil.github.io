use dioxus::prelude::*;
use mini_games_ui::HubRoot;

fn main() {
    console_error_panic_hook::set_once();
    dioxus::launch(WebApp);
}

#[component]
fn WebApp() -> Element {
    rsx! {
        HubRoot { platform_name: "Web (WASM)" }
    }
}
