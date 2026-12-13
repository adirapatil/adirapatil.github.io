mod webgpu_renderer;

use dioxus::prelude::*;
use mini_games_ui::{HubRoot, StageController};

fn main() {
    console_error_panic_hook::set_once();
    webgpu_renderer::install_debug_hook();
    dioxus::launch(WebApp);
}

#[component]
fn WebApp() -> Element {
    rsx! {
        HubRoot {
            platform_name: "Web (WASM)",
            use_webview_stage: false,
            on_stage_ready: move |stage: StageController| {
                webgpu_renderer::start_webgpu_stage(stage);
            },
        }
    }
}
