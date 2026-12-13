use dioxus::prelude::*;
use mini_games_core::{GameInput, ReflexSnapshot};

#[component]
pub fn ReflexView(snapshot: ReflexSnapshot, on_input: EventHandler<GameInput>) -> Element {
    let grid_side: u8 = if snapshot.lanes >= 16 { 4 } else if snapshot.lanes >= 9 { 3 } else { 0 };

    rsx! {
        h3 { style: "margin:0;", "{snapshot.prompt}" }
        p { class: "shortcut-legend", "{snapshot.phase_label} — {snapshot.last_feedback}" }

        div { class: "reflex-track",
            div {
                class: "reflex-sweet-spot",
                style: "left: {snapshot.sweet_start_pct}%; width: {snapshot.sweet_width_pct}%;",
            }
            div {
                class: "reflex-cursor",
                style: "left: {snapshot.cursor_pct}%;",
            }
        }

        if grid_side > 0 {
            div {
                class: "grid-board",
                style: "grid-template-columns: repeat({grid_side}, minmax(0, 1fr)); max-width: 320px;",
                for r in 0..grid_side {
                    for c in 0..grid_side {
                        {
                            let idx = r * grid_side + c;
                            let is_active = snapshot.active_target == Some(idx);
                            let cls = if is_active { "grid-cell lit" } else { "grid-cell" };
                            rsx! {
                                button {
                                    key: "{r}-{c}",
                                    class: "{cls}",
                                    onpointerdown: move |_| on_input.call(GameInput::GridCellTap { row: r, col: c, secondary: false }),
                                    if is_active { "🎯" } else { "·" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
