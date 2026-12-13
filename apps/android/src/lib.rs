use dioxus::prelude::*;
use mini_games_ui::HubRoot;

/// Entry point invoked by the Android JNI/WryActivity trampoline (`dioxus-desktop::mobile::start_app`).
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn main() {
    start_android();
}

pub fn start_android() {
    dioxus::launch(AndroidApp);
}

#[component]
pub fn AndroidApp() -> Element {
    rsx! {
        HubRoot { platform_name: "Android Mobile" }
    }
}
