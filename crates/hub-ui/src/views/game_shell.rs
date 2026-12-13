use crate::input::{map_key_to_input, should_prevent_scroll, VirtualControls};
use crate::renderers::EngineStageView;
use dioxus::prelude::*;
use mini_games_core::{GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat};

#[component]
pub fn GameShellView(
    meta: GameMeta,
    snapshot: GameStateSnapshot,
    outcome: GameOutcome,
    stats: Vec<HudStat>,
    paused: bool,
    on_input: EventHandler<GameInput>,
    on_back: EventHandler<()>,
    on_restart: EventHandler<()>,
    on_next_random: EventHandler<()>,
    on_step_tick: EventHandler<()>,
) -> Element {
    let profile = meta.input_profile;

    rsx! {
        div {
            class: "game-shell",
            tabindex: "0",
            autofocus: true,
            onmounted: move |evt| async move {
                let _ = evt.set_focus(true).await;
            },
            onkeydown: move |evt: KeyboardEvent| {
                let key = evt.key();
                if should_prevent_scroll(&key) {
                    evt.prevent_default();
                }
                if let Some(mapped) = map_key_to_input(&key, profile) {
                    match mapped {
                        GameInput::Restart => on_restart.call(()),
                        other => on_input.call(other),
                    }
                }
            },

            header { class: "game-hud",
                div { class: "hub-nav-actions",
                    button { class: "btn", onclick: move |_| on_back.call(()), "← Hub" }
                    div {
                        strong { "#{meta.id.0} {meta.title}" }
                        div { class: "shortcut-legend", style: "text-align:left;", "{meta.engine.label()} • {meta.difficulty.label()}" }
                    }
                }

                div { class: "hud-metrics",
                    for st in stats {
                        span { key: "{st.label}", class: "metric-pill", "{st.label}: {st.value}" }
                    }
                }

                div { class: "hub-nav-actions",
                    button { class: "btn", onclick: move |_| on_step_tick.call(()), "⏭ Tick" }
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::PauseToggle),
                        if paused { "▶ Resume" } else { "⏸ Pause" }
                    }
                    button { class: "btn", onclick: move |_| on_restart.call(()), "🔄 Restart" }
                    button { class: "btn btn-random", onclick: move |_| on_next_random.call(()), "🎲 Next Random" }
                }
            }

            if paused {
                div { class: "outcome-banner", "Game Paused — press P / Esc or click Resume." }
            }

            match outcome {
                GameOutcome::Won { score, stars } => rsx! {
                    div { class: "outcome-banner won",
                        "🏆 Victory! Score: {score} ({stars}★) — Click Restart or Next Random!"
                    }
                },
                GameOutcome::Lost { score } => rsx! {
                    div { class: "outcome-banner lost",
                        "Game Over — Final Score: {score} — Click Restart or Next Random!"
                    }
                },
                GameOutcome::InProgress => rsx! {},
            }

            main { class: "game-stage",
                EngineStageView { snapshot, on_input }
            }

            VirtualControls { profile, on_input }

            p { class: "shortcut-legend", "Shortcuts: {profile.shortcut_hint()}" }
        }
    }
}
