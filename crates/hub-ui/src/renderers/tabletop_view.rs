use dioxus::prelude::*;
use mini_games_core::{GameInput, TabletopSnapshot};

#[component]
pub fn TabletopView(snapshot: TabletopSnapshot, on_input: EventHandler<GameInput>) -> Element {
    rsx! {
        p { class: "shortcut-legend", "{snapshot.status_line} • Round {snapshot.round}/{snapshot.target_rounds}" }
        div { class: "hub-nav-actions",
            for (idx, item) in snapshot.items.iter().enumerate() {
                {
                    let is_held = snapshot.held.get(idx).copied().unwrap_or(false);
                    let cls = if is_held { "btn btn-primary" } else { "btn" };
                    rsx! {
                        button {
                            key: "{idx}",
                            class: "{cls}",
                            onclick: move |_| on_input.call(GameInput::GridCellTap { row: 0, col: idx as u8, secondary: false }),
                            "{item}"
                        }
                    }
                }
            }
        }
        div { class: "hub-nav-actions",
            for (idx, act) in snapshot.actions.iter().enumerate() {
                button {
                    key: "{idx}",
                    class: if idx == 0 { "btn btn-primary" } else { "btn" },
                    onclick: move |_| on_input.call(GameInput::LaneTrigger(idx as u8)),
                    "{act}"
                }
            }
        }
    }
}
