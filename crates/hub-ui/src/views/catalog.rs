use dioxus::prelude::*;
use mini_games_catalog::{filter_games, GameEntry};
use mini_games_core::{EngineKind, GameId};
use std::collections::BTreeMap;

#[component]
pub fn CatalogView(
    selected_engine: Signal<Option<EngineKind>>,
    search_query: Signal<String>,
    high_scores: BTreeMap<u16, u32>,
    on_select_game: EventHandler<GameId>,
) -> Element {
    let games: Vec<GameEntry> = filter_games(*selected_engine.read(), &search_query.read());

    rsx! {
        section { class: "hub-toolbar", aria_label: "Filter and search 112 mini-games",
            div { class: "hub-search-row",
                input {
                    class: "search-input",
                    r#type: "search",
                    placeholder: "Search 112 games (e.g., Sudoku, Snake, Blackjack, Simon)...",
                    aria_label: "Search mini-games",
                    value: "{search_query}",
                    oninput: move |evt| search_query.set(evt.value()),
                }
                span { class: "metric-pill", "{games.len()} / 112 Games" }
            }
            div { class: "category-strip", role: "group", aria_label: "Filter by micro-engine",
                button {
                    class: "btn btn-chip",
                    aria_pressed: if selected_engine.read().is_none() { "true" } else { "false" },
                    onclick: move |_| selected_engine.set(None),
                    "All (112)"
                }
                for kind in EngineKind::ALL {
                    button {
                        key: "{kind:?}",
                        class: "btn btn-chip",
                        aria_pressed: if *selected_engine.read() == Some(kind) { "true" } else { "false" },
                        onclick: move |_| selected_engine.set(Some(kind)),
                        "{kind.label()}"
                    }
                }
            }
        }

        section { class: "catalog-grid", aria_label: "Mini-Games Catalog",
            for entry in games {
                {
                    let gid = entry.meta.id;
                    let best = high_scores.get(&gid.0).copied().unwrap_or(0);
                    rsx! {
                        button {
                            key: "{gid.0}",
                            class: "game-card",
                            onclick: move |_| on_select_game.call(gid),
                            div { class: "game-card-head",
                                span { class: "game-id-pill", "#{gid.0}" }
                                span { class: "game-engine-tag", "{entry.meta.engine.label()}" }
                            }
                            h3 { class: "game-card-title", "{entry.meta.title}" }
                            p { class: "game-card-sub", "{entry.meta.subtitle}" }
                            div { class: "game-card-meta",
                                span { "{entry.meta.difficulty.label()}" }
                                span { "Best: {best}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
