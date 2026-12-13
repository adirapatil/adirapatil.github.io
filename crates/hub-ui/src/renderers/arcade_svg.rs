use dioxus::prelude::*;
use mini_games_core::{ArcadeSnapshot, GameInput};

#[component]
pub fn ArcadeSvgView(snapshot: ArcadeSnapshot, on_input: EventHandler<GameInput>) -> Element {
    let vb = format!("0 0 {} {}", snapshot.arena_w, snapshot.arena_h);
    rsx! {
        p { class: "shortcut-legend", "{snapshot.status_line}" }
        svg {
            class: "arcade-svg",
            view_box: "{vb}",
            onclick: move |_| on_input.call(GameInput::PrimaryAction),
            for (i, ent) in snapshot.entities.iter().enumerate() {
                rect {
                    key: "{i}",
                    x: "{ent.x}",
                    y: "{ent.y}",
                    width: "{ent.w}",
                    height: "{ent.h}",
                    rx: if ent.rounded { "8" } else { "3" },
                    fill: "{ent.fill}",
                }
            }
        }
    }
}
