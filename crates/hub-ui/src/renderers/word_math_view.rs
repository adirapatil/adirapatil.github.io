use dioxus::prelude::*;
use mini_games_core::{GameInput, WordMathSnapshot};

#[component]
pub fn WordMathView(snapshot: WordMathSnapshot, on_input: EventHandler<GameInput>) -> Element {
    rsx! {
        h3 { style: "margin:0;", "{snapshot.prompt_body}" }
        if snapshot.choices.is_empty() {
            div { class: "metric-pill", style: "font-size: 1.25rem; min-width: 180px; text-align: center;",
                if snapshot.current_input.is_empty() { "Type answer..." } else { "{snapshot.current_input}" }
            }
        } else {
            div { class: "hub-nav-actions",
                for (idx, choice) in snapshot.choices.iter().enumerate() {
                    button {
                        key: "{idx}",
                        class: "btn btn-primary",
                        onclick: move |_| on_input.call(GameInput::LaneTrigger(idx as u8)),
                        "{choice}"
                    }
                }
            }
        }
        if !snapshot.history_rows.is_empty() {
            div { class: "hud-metrics",
                for (i, row) in snapshot.history_rows.iter().enumerate() {
                    span { key: "{i}", class: "metric-pill", "{row}" }
                }
            }
        }
    }
}
