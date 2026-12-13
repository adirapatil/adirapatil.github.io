use crate::i18n::{format_template, pick_localized, t, TextKey};
use crate::sound::{init_audio_bridge, play_sound_cue, sync_audio_muted, unlock_audio};
use crate::stage_controller::{
    ActiveDialogKind, ProjectedLabel, RendererStatus, StageController, StageUiHooks,
};
use crate::theme::{HUB_CSS, TOKENS_CSS};
use crate::views::{DashboardView, GameShellView};
use crate::webview_stage::{
    announce_sr, probe_webgpu_support, set_browser_hash, start_webview_stage,
    sync_document_locale, HASH_WATCHER_JS,
};
use dioxus::prelude::*;
use mini_games_catalog::os_random_u64;
use mini_games_core::{GameFrameSnapshot, GameId, Locale};
use mini_games_storage::{default_storage, PersistedHubState, StorageBackend};
use std::rc::Rc;

pub fn parse_hash_route(hash: &str) -> Option<(GameId, Option<u64>)> {
    let trimmed = hash.trim().trim_start_matches('#').trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let (path, query) = match trimmed.split_once('?') {
        Some((p, q)) => (p.trim_end_matches('/'), Some(q)),
        None => (trimmed.trim_end_matches('/'), None),
    };
    let slug = path.strip_prefix("game/")?;
    let game_id = GameId::from_slug(slug)?;
    let seed = query.and_then(|q| {
        q.split('&').find_map(|pair| {
            let (k, v) = pair.split_once('=')?;
            if k == "seed" {
                v.parse::<u64>().ok()
            } else {
                None
            }
        })
    });
    Some((game_id, seed))
}

#[allow(clippy::too_many_arguments)]
fn return_to_dashboard(
    locale: Signal<Locale>,
    mut active_controller: Signal<Option<StageController>>,
    mut snapshot_sig: Signal<Option<GameFrameSnapshot>>,
    mut labels_sig: Signal<Vec<ProjectedLabel>>,
    mut active_dialog_sig: Signal<Option<ActiveDialogKind>>,
    update_hash: bool,
) {
    if let Some(prev) = active_controller.write().take() {
        prev.deactivate();
    }
    snapshot_sig.set(None);
    labels_sig.set(Vec::new());
    active_dialog_sig.set(None);
    let loc = *locale.read();
    sync_document_locale(loc, t(TextKey::DashboardPageTitle, loc));
    if update_hash {
        set_browser_hash("#/");
    }
}

#[allow(clippy::too_many_arguments)]
fn launch_game_session(
    game_id: GameId,
    seed_opt: Option<u64>,
    update_hash: bool,
    storage: Rc<Box<dyn StorageBackend>>,
    locale: Signal<Locale>,
    muted: Signal<bool>,
    persisted: Signal<PersistedHubState>,
    renderer_status: Signal<RendererStatus>,
    mut active_controller: Signal<Option<StageController>>,
    snapshot_sig: Signal<Option<GameFrameSnapshot>>,
    labels_sig: Signal<Vec<ProjectedLabel>>,
    mut current_mode_sig: Signal<String>,
    mut active_dialog_sig: Signal<Option<ActiveDialogKind>>,
    use_webview_stage: bool,
    on_stage_ready: Option<Callback<StageController>>,
) {
    if let Some(prev) = active_controller.write().take() {
        prev.deactivate();
    }
    active_dialog_sig.set(None);

    let loc = *locale.read();
    let chosen_seed = seed_opt.unwrap_or_else(os_random_u64);
    let initial_status = renderer_status.read().clone();

    let hooks = StageUiHooks {
        on_snapshot: Rc::new(move |snap, lbls| {
            let mut s_sig = snapshot_sig;
            let mut l_sig = labels_sig;
            s_sig.set(Some(snap));
            l_sig.set(lbls);
        }),
        on_renderer_status: Rc::new(move |st| {
            let mut r_sig = renderer_status;
            r_sig.set(st);
        }),
        on_paused_changed: Rc::new(|_paused| {}),
        on_mode_changed: Rc::new(move |mode| {
            let mut m_sig = current_mode_sig;
            m_sig.set(mode);
        }),
        on_sound_cue: Rc::new(move |cue| {
            if !*muted.peek() {
                play_sound_cue(cue);
            }
        }),
        on_announce: Rc::new(move |msg, debounce| {
            announce_sr(&msg, debounce);
        }),
        on_open_dialog: Rc::new(move |kind| {
            if let Some(ctrl) = active_controller.peek().as_ref() {
                ctrl.set_paused(true);
            }
            let mut d_sig = active_dialog_sig;
            d_sig.set(Some(kind));
        }),
        on_toggle_pause_dialog: Rc::new(move || {
            let next = if active_dialog_sig.peek().is_some() {
                None
            } else {
                Some(ActiveDialogKind::Pause)
            };
            if let Some(ctrl) = active_controller.peek().as_ref() {
                ctrl.set_paused(next.is_some());
            }
            let mut d_sig = active_dialog_sig;
            d_sig.set(next);
        }),
        on_persisted_updated: Rc::new(move |st| {
            let mut p_sig = persisted;
            p_sig.set(st);
        }),
        on_back_requested: Rc::new(move || {
            return_to_dashboard(
                locale,
                active_controller,
                snapshot_sig,
                labels_sig,
                active_dialog_sig,
                true,
            );
        }),
        on_retry_webgpu: Rc::new(move || {
            let mut r_sig = renderer_status;
            r_sig.set(RendererStatus::Checking);
            if let Some(ctrl) = active_controller.peek().as_ref() {
                if use_webview_stage {
                    start_webview_stage(ctrl.clone());
                } else if let Some(cb) = on_stage_ready {
                    cb.call(ctrl.clone());
                }
            }
        }),
    };

    let controller = StageController::with_ui_hooks(
        game_id,
        None,
        Some(chosen_seed),
        loc,
        storage,
        initial_status,
        hooks,
    );
    current_mode_sig.set(controller.current_mode());
    let title = pick_localized(controller.meta().title, loc);
    let page_title = format!("{title} | {}", t(TextKey::GamePageTitleSuffix, loc));
    sync_document_locale(loc, &page_title);
    announce_sr(
        &format_template(TextKey::GameStartedAnnouncement, &[("game", title)], loc),
        false,
    );

    active_controller.set(Some(controller));
    if update_hash {
        set_browser_hash(&format!("#/game/{}", game_id.slug()));
    }
}

#[component]
pub fn HubRoot(
    #[props(default = "Cross-Platform")] platform_name: &'static str,
    #[props(default = true)] use_webview_stage: bool,
    #[props(default)] on_stage_ready: Option<Callback<StageController>>,
) -> Element {
    let storage: Rc<Box<dyn StorageBackend>> = use_hook(|| Rc::new(default_storage()));
    let mut persisted = use_signal(|| storage.load_state());
    let mut locale = use_signal(|| {
        persisted
            .read()
            .locale
            .as_deref()
            .and_then(Locale::from_code)
            .unwrap_or(Locale::En)
    });
    let mut muted = use_signal(|| persisted.read().muted);
    let mut renderer_status = use_signal(|| RendererStatus::Checking);
    let active_controller = use_signal(|| Option::<StageController>::None);
    let snapshot_sig = use_signal(|| Option::<GameFrameSnapshot>::None);
    let labels_sig = use_signal(Vec::<ProjectedLabel>::new);
    let current_mode_sig = use_signal(String::new);
    let mut active_dialog_sig = use_signal(|| Option::<ActiveDialogKind>::None);

    // Initial mount: audio bridge, WebGPU probe, document title/lang, and hash watcher
    {
        let storage_hash = storage.clone();
        use_effect(move || {
            let initial_loc = *locale.peek();
            let initial_muted = *muted.peek();
            init_audio_bridge(initial_muted);
            sync_document_locale(initial_loc, t(TextKey::DashboardPageTitle, initial_loc));

            spawn(async move {
                let status = probe_webgpu_support().await;
                if let Some(ctrl) = active_controller.peek().as_ref() {
                    if matches!(ctrl.renderer_status(), RendererStatus::Checking) {
                        ctrl.set_renderer_status(status.clone());
                    }
                }
                if matches!(*renderer_status.peek(), RendererStatus::Checking) {
                    renderer_status.set(status);
                }
            });

            let storage_for_watch = storage_hash.clone();
            spawn(async move {
                let mut eval = dioxus::document::eval(HASH_WATCHER_JS);
                while let Ok(hash) = eval.recv::<String>().await {
                    let trimmed = hash.trim();
                    if let Some((gid, seed)) = parse_hash_route(trimmed) {
                        let already_same = active_controller
                            .peek()
                            .as_ref()
                            .is_some_and(|c| c.game_id() == gid);
                        if !already_same {
                            launch_game_session(
                                gid,
                                seed,
                                false,
                                storage_for_watch.clone(),
                                locale,
                                muted,
                                persisted,
                                renderer_status,
                                active_controller,
                                snapshot_sig,
                                labels_sig,
                                current_mode_sig,
                                active_dialog_sig,
                                use_webview_stage,
                                on_stage_ready,
                            );
                        }
                    } else {
                        let is_root = trimmed.is_empty() || trimmed == "#" || trimmed == "#/";
                        if !is_root {
                            set_browser_hash("#/");
                        }
                        if active_controller.peek().is_some() {
                            return_to_dashboard(
                                locale,
                                active_controller,
                                snapshot_sig,
                                labels_sig,
                                active_dialog_sig,
                                false,
                            );
                        }
                    }
                }
            });
        });
    }

    let toggle_locale_handler = {
        let storage = storage.clone();
        move |_: ()| {
            let next_loc = locale.read().toggle();
            locale.set(next_loc);
            {
                let mut st = persisted.write();
                st.set_locale(Some(next_loc.code()));
                let _ = storage.save_state(&st);
            }
            if let Some(ctrl) = active_controller.read().as_ref() {
                ctrl.set_locale(next_loc);
                let title = pick_localized(ctrl.meta().title, next_loc);
                let page_title =
                    format!("{title} | {}", t(TextKey::GamePageTitleSuffix, next_loc));
                sync_document_locale(next_loc, &page_title);
            } else {
                sync_document_locale(next_loc, t(TextKey::DashboardPageTitle, next_loc));
            }
            announce_sr(t(TextKey::LangSwitchedAnnouncement, next_loc), false);
        }
    };

    let toggle_mute_handler = {
        let storage = storage.clone();
        move |_: ()| {
            let next_muted = !*muted.read();
            muted.set(next_muted);
            sync_audio_muted(next_muted);
            if !next_muted {
                unlock_audio();
            }
            {
                let mut st = persisted.write();
                st.set_muted(next_muted);
                let _ = storage.save_state(&st);
            }
            let loc = *locale.read();
            let msg = if next_muted {
                t(TextKey::SoundMutedAnnouncement, loc)
            } else {
                t(TextKey::SoundUnmutedAnnouncement, loc)
            };
            announce_sr(msg, false);
        }
    };

    let current_locale = *locale.read();
    let current_muted = *muted.read();
    let current_status = renderer_status.read().clone();
    let current_persisted = persisted.read().clone();
    let ctrl_opt = active_controller.read().clone();
    let snap_opt = snapshot_sig.read().clone();
    let current_labels = labels_sig.read().clone();
    let current_mode = current_mode_sig.read().clone();
    let current_dialog = *active_dialog_sig.read();

    rsx! {
        style { "{TOKENS_CSS}\n{HUB_CSS}" }
        div { class: "hub-root", "data-platform": "{platform_name}",
            div {
                id: "sr-announcer",
                class: "visually-hidden",
                "aria-live": "polite",
                "aria-atomic": "true",
            }

            if let (Some(ctrl), Some(snap)) = (ctrl_opt, snap_opt) {
                {
                    let ctrl_mount = ctrl.clone();
                    let ctrl_restart = ctrl.clone();
                    let ctrl_open_dlg = ctrl.clone();
                    let ctrl_close_dlg = ctrl.clone();
                    let ctrl_retry = ctrl.clone();

                    rsx! {
                        GameShellView {
                            key: "{ctrl.session_id()}",
                            controller: ctrl,
                            locale: current_locale,
                            muted: current_muted,
                            renderer_status: current_status,
                            snapshot: snap,
                            projected_labels: current_labels,
                            current_mode,
                            active_dialog: current_dialog,
                            on_back: move |_| {
                                return_to_dashboard(
                                    locale,
                                    active_controller,
                                    snapshot_sig,
                                    labels_sig,
                                    active_dialog_sig,
                                    true,
                                );
                            },
                            on_toggle_locale: toggle_locale_handler,
                            on_toggle_mute: toggle_mute_handler,
                            on_restart: move |mode_opt: Option<String>| {
                                let new_seed = os_random_u64();
                                ctrl_restart.restart(mode_opt.as_deref(), Some(new_seed));
                                active_dialog_sig.set(None);
                            },
                            on_open_dialog: move |kind: ActiveDialogKind| {
                                ctrl_open_dlg.set_paused(true);
                                active_dialog_sig.set(Some(kind));
                            },
                            on_dialog_closed: move |_| {
                                active_dialog_sig.set(None);
                                ctrl_close_dlg.set_paused(false);
                            },
                            on_canvas_mounted: move |_| {
                                if use_webview_stage {
                                    start_webview_stage(ctrl_mount.clone());
                                } else if let Some(cb) = on_stage_ready {
                                    cb.call(ctrl_mount.clone());
                                }
                            },
                            on_retry_webgpu: move |_| {
                                ctrl_retry.request_retry_webgpu();
                            },
                        }
                    }
                }
            } else {
                {
                    let storage_dash = storage.clone();
                    rsx! {
                        DashboardView {
                            locale: current_locale,
                            renderer_status: current_status,
                            persisted: current_persisted,
                            on_select_game: move |gid: GameId| {
                                unlock_audio();
                                launch_game_session(
                                    gid,
                                    None,
                                    true,
                                    storage_dash.clone(),
                                    locale,
                                    muted,
                                    persisted,
                                    renderer_status,
                                    active_controller,
                                    snapshot_sig,
                                    labels_sig,
                                    current_mode_sig,
                                    active_dialog_sig,
                                    use_webview_stage,
                                    on_stage_ready,
                                );
                            },
                            on_toggle_locale: toggle_locale_handler,
                        }
                    }
                }
            }
        }
    }
}
