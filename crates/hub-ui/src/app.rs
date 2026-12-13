use crate::theme::HUB_STYLESHEET;
use crate::views::{CatalogView, GameShellView, RandomLauncherBar};
use dioxus::prelude::*;
use mini_games_catalog::{all_games, find_game, RandomizerState};
use mini_games_core::{EngineKind, GameId, GameInput, GameMeta, GameOutcome, MicroGameEngine, Seed64};
use mini_games_storage::{default_storage, PersistedHubState, StorageBackend};
use std::rc::Rc;

struct ActiveSession {
    meta: GameMeta,
    engine: Box<dyn MicroGameEngine>,
    paused: bool,
}

fn start_session(
    id: GameId,
    seed: Seed64,
    storage: &Rc<Box<dyn StorageBackend>>,
    mut persisted: Signal<PersistedHubState>,
    randomizer: Signal<RandomizerState>,
    mut active_session: Signal<Option<ActiveSession>>,
    mut tick_rev: Signal<u64>,
) {
    if let Some(entry) = find_game(id) {
        let engine = entry.instantiate(seed);
        let mut st = persisted.write();
        st.increment_play_count(id.0);
        st.randomizer = randomizer.read().history.clone();
        let _ = storage.save_state(&st);
        drop(st);

        active_session.set(Some(ActiveSession {
            meta: entry.meta,
            engine,
            paused: false,
        }));
        tick_rev += 1;
    }
}

#[component]
pub fn HubRoot(#[props(default = "Cross-Platform")] platform_name: &'static str) -> Element {
    let storage = use_hook(|| Rc::new(default_storage()));
    let mut persisted = use_signal(|| storage.load_state());
    let mut randomizer = use_signal(|| RandomizerState::from_history(persisted.read().randomizer.clone()));
    let selected_engine = use_signal(|| Option::<EngineKind>::None);
    let search_query = use_signal(String::new);
    let mut active_session = use_signal(|| Option::<ActiveSession>::None);
    let mut tick_rev = use_signal(|| 0u64);

    let storage_rand1 = storage.clone();
    let storage_rand2 = storage.clone();
    let storage_sel = storage.clone();

    let active_filter = *selected_engine.read();
    let total_pool = all_games()
        .into_iter()
        .filter(|g| active_filter.map_or(true, |k| g.meta.engine == k))
        .count();
    let played_in_cycle = all_games()
        .into_iter()
        .filter(|g| active_filter.map_or(true, |k| g.meta.engine == k))
        .filter(|g| randomizer.read().history.played_ids.contains(&g.meta.id.0))
        .count();
    let cycle_count = randomizer.read().history.cycle_count;

    // Read tick_rev to ensure reactive redraws on engine mutations
    let _rev = *tick_rev.read();

    rsx! {
        style { "{HUB_STYLESHEET}" }
        div { class: "hub-shell",
            header { class: "hub-header",
                div { class: "hub-brand",
                    span { class: "hub-brand-mark", "112" }
                    span { "Mini-Games Hub" }
                }
                div { class: "hub-nav-actions",
                    span { class: "metric-pill", "{platform_name}" }
                    if active_session.read().is_some() {
                        button {
                            class: "btn btn-chip",
                            onclick: move |_| active_session.set(None),
                            "Catalog"
                        }
                    }
                }
            }

            div { class: "hub-main",
                if active_session.read().is_some() {
                    {
                        let (meta, snapshot, outcome, stats, paused) = {
                            let guard = active_session.read();
                            let s = guard.as_ref().unwrap();
                            (
                                s.meta,
                                s.engine.snapshot(),
                                s.engine.outcome(),
                                s.engine.hud_stats(),
                                s.paused,
                            )
                        };
                        rsx! {
                            GameShellView {
                                key: "{meta.id.0}",
                                meta,
                                snapshot,
                                outcome,
                                stats,
                                paused,
                                on_input: {
                                    let storage_inp = storage.clone();
                                    move |inp: GameInput| {
                                    let mut guard = active_session.write();
                                    if let Some(sess) = guard.as_mut() {
                                        if inp == GameInput::PauseToggle {
                                            sess.paused = !sess.paused;
                                        } else if !sess.paused {
                                            sess.engine.handle_input(inp);
                                            sess.engine.tick(33);
                                            let sc = sess.engine.score();
                                            let gid = sess.meta.id.0;
                                            let mut st = persisted.write();
                                            let prev = st.high_scores.get(&gid).copied().unwrap_or(0);
                                            st.record_score(gid, sc);
                                            if sc > prev || !matches!(sess.engine.outcome(), GameOutcome::InProgress) {
                                                let _ = storage_inp.save_state(&st);
                                            }
                                        }
                                    }
                                    drop(guard);
                                    tick_rev += 1;
                                }
                                },
                                on_back: move |_| {
                                    active_session.set(None);
                                },
                                on_restart: move |_| {
                                    let seed = Seed64::new(RandomizerState::os_random_u64());
                                    if let Some(sess) = active_session.write().as_mut() {
                                        sess.engine.reset(seed);
                                        sess.paused = false;
                                    }
                                    tick_rev += 1;
                                },
                                on_next_random: move |_| {
                                    let filter = *selected_engine.read();
                                    let draw_opt = randomizer.write().draw_next(filter);
                                    if let Some(draw) = draw_opt {
                                        start_session(
                                            draw.entry.meta.id,
                                            draw.seed,
                                            &storage_rand1,
                                            persisted,
                                            randomizer,
                                            active_session,
                                            tick_rev,
                                        );
                                    }
                                },
                                on_step_tick: move |_| {
                                    if let Some(sess) = active_session.write().as_mut() {
                                        if !sess.paused {
                                            sess.engine.tick(66);
                                        }
                                    }
                                    tick_rev += 1;
                                }
                            }
                        }
                    }
                } else {
                    RandomLauncherBar {
                        played_in_cycle,
                        total_pool,
                        cycle_count,
                        active_filter,
                        on_roll_random: move |_| {
                            let filter = *selected_engine.read();
                            let draw_opt = randomizer.write().draw_next(filter);
                            if let Some(draw) = draw_opt {
                                start_session(
                                    draw.entry.meta.id,
                                    draw.seed,
                                    &storage_rand2,
                                    persisted,
                                    randomizer,
                                    active_session,
                                    tick_rev,
                                );
                            }
                        },
                        on_reset_history: {
                            let storage_rst = storage.clone();
                            move |_| {
                                randomizer.write().reset_history();
                                let mut st = persisted.write();
                                st.randomizer.clear();
                                let _ = storage_rst.save_state(&st);
                            }
                        }
                    }
                    CatalogView {
                        selected_engine,
                        search_query,
                        high_scores: persisted.read().high_scores.clone(),
                        on_select_game: move |gid: GameId| {
                            let seed = Seed64::new(RandomizerState::os_random_u64());
                            randomizer.write().history.record_played(gid.0);
                            start_session(
                                gid,
                                seed,
                                &storage_sel,
                                persisted,
                                randomizer,
                                active_session,
                                tick_rev,
                            );
                        }
                    }
                }
            }
        }
    }
}
