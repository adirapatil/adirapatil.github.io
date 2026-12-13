use crate::theme::palette_color;
use dioxus::prelude::*;
use mini_games_core::{GameInput, GridSnapshot};

#[component]
pub fn GridView(snapshot: GridSnapshot, on_input: EventHandler<GameInput>) -> Element {
    let cols = snapshot.cols;
    let rows = snapshot.rows;

    rsx! {
        p { class: "shortcut-legend", "{snapshot.status_line}" }
        div {
            class: "grid-board",
            style: "grid-template-columns: repeat({cols}, minmax(0, 1fr));",
            for r in 0..rows {
                for c in 0..cols {
                    {
                        let idx = (r as usize) * (cols as usize) + (c as usize);
                        let cell = &snapshot.cells[idx];
                        let mut cls = String::from("grid-cell");
                        if cell.lit { cls.push_str(" lit"); }
                        if cell.flagged { cls.push_str(" flagged"); }
                        if cell.mine { cls.push_str(" mine"); }
                        if cell.selected { cls.push_str(" selected"); }
                        let bg_style = cell
                            .color_index
                            .map(|ci| format!("background:{}; color:#0b1120;", palette_color(ci)))
                            .unwrap_or_default();
                        rsx! {
                            button {
                                key: "{r}-{c}",
                                class: "{cls}",
                                style: "{bg_style}",
                                onclick: move |_| on_input.call(GameInput::GridCellTap { row: r, col: c, secondary: false }),
                                oncontextmenu: move |evt| {
                                    evt.prevent_default();
                                    on_input.call(GameInput::GridCellTap { row: r, col: c, secondary: true });
                                },
                                "{cell.text}"
                            }
                        }
                    }
                }
            }
        }
    }
}
