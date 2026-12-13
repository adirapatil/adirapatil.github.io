use dioxus::prelude::*;
use mini_games_core::{GameInput, StrategySnapshot};

#[component]
pub fn StrategyView(snapshot: StrategySnapshot, on_input: EventHandler<GameInput>) -> Element {
    let cols = snapshot.cols;
    let rows = snapshot.rows;

    rsx! {
        p { class: "shortcut-legend", "{snapshot.turn_label}" }
        if !snapshot.choices.is_empty() {
            div { class: "hub-nav-actions",
                for (idx, label) in snapshot.choices.iter().enumerate() {
                    button {
                        key: "{idx}",
                        class: "btn btn-chip",
                        onclick: move |_| on_input.call(GameInput::LaneTrigger(idx as u8)),
                        "{label}"
                    }
                }
            }
        }
        div {
            class: "grid-board",
            style: "grid-template-columns: repeat({cols}, minmax(0, 1fr)); max-width: 420px;",
            for r in 0..rows {
                for c in 0..cols {
                    {
                        let idx = (r as usize) * (cols as usize) + (c as usize);
                        let val = &snapshot.cells[idx];
                        let selected = snapshot.selected_cell == Some((r, c));
                        let cls = if selected { "grid-cell selected" } else if !val.is_empty() { "grid-cell lit" } else { "grid-cell" };
                        rsx! {
                            button {
                                key: "{r}-{c}",
                                class: "{cls}",
                                onclick: move |_| on_input.call(GameInput::GridCellTap { row: r, col: c, secondary: false }),
                                "{val}"
                            }
                        }
                    }
                }
            }
        }
    }
}
