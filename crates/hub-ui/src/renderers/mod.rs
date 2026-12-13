pub mod arcade_svg;
pub mod grid_view;
pub mod memory_view;
pub mod reflex_view;
pub mod strategy_view;
pub mod tabletop_view;
pub mod word_math_view;

use dioxus::prelude::*;
use mini_games_core::{GameInput, GameStateSnapshot};

#[component]
pub fn EngineStageView(
    snapshot: GameStateSnapshot,
    on_input: EventHandler<GameInput>,
) -> Element {
    match snapshot {
        GameStateSnapshot::Grid(s) => rsx! { grid_view::GridView { snapshot: s, on_input } },
        GameStateSnapshot::Reflex(s) => rsx! { reflex_view::ReflexView { snapshot: s, on_input } },
        GameStateSnapshot::Arcade(s) => rsx! { arcade_svg::ArcadeSvgView { snapshot: s, on_input } },
        GameStateSnapshot::WordMath(s) => rsx! { word_math_view::WordMathView { snapshot: s, on_input } },
        GameStateSnapshot::Strategy(s) => rsx! { strategy_view::StrategyView { snapshot: s, on_input } },
        GameStateSnapshot::Memory(s) => rsx! { memory_view::MemoryView { snapshot: s, on_input } },
        GameStateSnapshot::Tabletop(s) => rsx! { tabletop_view::TabletopView { snapshot: s, on_input } },
    }
}
