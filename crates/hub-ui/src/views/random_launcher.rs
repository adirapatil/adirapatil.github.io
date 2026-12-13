use dioxus::prelude::*;
use mini_games_core::EngineKind;

#[component]
pub fn RandomLauncherBar(
    played_in_cycle: usize,
    total_pool: usize,
    cycle_count: u32,
    active_filter: Option<EngineKind>,
    on_roll_random: EventHandler<()>,
    on_reset_history: EventHandler<()>,
) -> Element {
    let filter_label = active_filter.map(|k| k.label()).unwrap_or("All 112 Games");

    rsx! {
        section { class: "random-banner", aria_label: "Random Game Launcher",
            div {
                strong { "🎲 Random Game Launcher ({filter_label})" }
                p { class: "shortcut-legend", style: "margin:0.2rem 0 0; text-align:left;",
                    "Non-repeating CSPRNG history • Played {played_in_cycle}/{total_pool} • Cycle #{cycle_count + 1}"
                }
            }
            div { class: "hub-nav-actions",
                button {
                    class: "btn btn-random",
                    onclick: move |_| on_roll_random.call(()),
                    "🎲 Play Random Game"
                }
                if played_in_cycle > 0 {
                    button {
                        class: "btn",
                        onclick: move |_| on_reset_history.call(()),
                        "Reset History"
                    }
                }
            }
        }
    }
}
