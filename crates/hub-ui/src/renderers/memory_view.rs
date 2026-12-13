use dioxus::prelude::*;
use mini_games_core::{GameInput, MemorySnapshot};

#[component]
pub fn MemoryView(snapshot: MemorySnapshot, on_input: EventHandler<GameInput>) -> Element {
    let cols = snapshot.cols;
    let rows = snapshot.rows;

    rsx! {
        p { class: "shortcut-legend", "{snapshot.phase_label} • Mistakes {snapshot.mistakes}/{snapshot.max_mistakes}" }
        div {
            class: "grid-board",
            style: "grid-template-columns: repeat({cols}, minmax(0, 1fr)); max-width: 420px;",
            for r in 0..rows {
                for c in 0..cols {
                    {
                        let idx = (r as usize) * (cols as usize) + (c as usize);
                        let rev = snapshot.revealed.get(idx).copied().unwrap_or(false);
                        let hi = snapshot.highlighted == Some(idx);
                        let cls = if hi || rev { "grid-cell lit" } else { "grid-cell" };
                        let face = if rev { snapshot.cards[idx].as_str() } else { "?" };
                        rsx! {
                            button {
                                key: "{r}-{c}",
                                class: "{cls}",
                                onclick: move |_| on_input.call(GameInput::GridCellTap { row: r, col: c, secondary: false }),
                                "{face}"
                            }
                        }
                    }
                }
            }
        }
    }
}
