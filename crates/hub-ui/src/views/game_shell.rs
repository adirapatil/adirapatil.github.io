use crate::i18n::{format_signed_score, format_template, pick_localized, t, TextKey};
use crate::sound::unlock_audio;
use crate::stage_controller::{ActiveDialogKind, ProjectedLabel, RendererStatus, StageController};
use crate::webview_stage::{
    close_native_dialog, open_native_dialog, DIALOG_CLOSE_WATCHER_JS,
};
use dioxus::prelude::*;
use mini_games_core::{GameFrameSnapshot, GameMeta, Locale, MetricTone};

fn tone_attr(tone: MetricTone) -> &'static str {
    match tone {
        MetricTone::Neutral => "neutral",
        MetricTone::Positive => "positive",
        MetricTone::Negative => "negative",
        MetricTone::Warning => "warning",
    }
}

fn chip_info(status: &RendererStatus, locale: Locale) -> (&'static str, &'static str) {
    match status {
        RendererStatus::WebGpu => ("webgpu", t(TextKey::RendererWebgpu, locale)),
        RendererStatus::Checking => ("checking", t(TextKey::RendererChecking, locale)),
        RendererStatus::Unavailable(_) => ("unavailable", t(TextKey::RendererUnavailable, locale)),
    }
}

#[component]
pub fn GameShellView(
    controller: StageController,
    locale: Locale,
    muted: bool,
    renderer_status: RendererStatus,
    snapshot: GameFrameSnapshot,
    projected_labels: Vec<ProjectedLabel>,
    current_mode: String,
    active_dialog: Option<ActiveDialogKind>,
    on_back: EventHandler<()>,
    on_toggle_locale: EventHandler<()>,
    on_toggle_mute: EventHandler<()>,
    on_restart: EventHandler<Option<String>>,
    on_open_dialog: EventHandler<ActiveDialogKind>,
    on_dialog_closed: EventHandler<()>,
    on_canvas_mounted: EventHandler<()>,
    on_retry_webgpu: EventHandler<()>,
) -> Element {
    let meta = controller.meta();
    let title = pick_localized(meta.title, locale);
    let score_str = format_signed_score(snapshot.score);
    let canvas_aria = format_template(
        TextKey::CanvasAriaLabelTemplate,
        &[("game", title), ("score", &score_str)],
        locale,
    );

    let ctrl_ptr_down = controller.clone();
    let ctrl_ptr_up = controller.clone();
    let ctrl_ptr_cancel = controller.clone();
    let ctrl_ptr_leave = controller.clone();
    let ctrl_key = controller.clone();

    let is_unavailable = matches!(renderer_status, RendererStatus::Unavailable(_));

    use_effect(move || {
        spawn(async move {
            let mut eval = dioxus::document::eval(DIALOG_CLOSE_WATCHER_JS);
            while eval.recv::<String>().await.is_ok() {
                on_dialog_closed.call(());
            }
        });
    });

    use_effect(use_reactive!(|active_dialog| {
        if let Some(kind) = active_dialog {
            let closedby_any = !matches!(kind, ActiveDialogKind::Summary);
            open_native_dialog("arcade-dialog", closedby_any);
        } else {
            close_native_dialog("arcade-dialog");
        }
    }));

    rsx! {
        div { class: "game-shell",
            GameHudHeader {
                meta,
                locale,
                muted,
                snapshot: snapshot.clone(),
                on_back,
                on_toggle_locale,
                on_toggle_mute,
                on_restart: move |_| on_restart.call(None),
                on_open_dialog,
            }

            main {
                id: "main-content",
                class: "game-stage-main",
                tabindex: "-1",
                "aria-label": "{t(TextKey::GameStageAriaLabel, locale)}",

                div { class: "canvas-stage",
                    WebGpuStageCanvas {
                        key: "{controller.session_id()}",
                        aria_label: canvas_aria,
                        on_canvas_mounted,
                    }

                    StageLabelsLayer { labels: projected_labels }

                    if let Some((toast_text, toast_tone)) = &snapshot.toast {
                        if !toast_text.trim().is_empty() {
                            div {
                                class: "game-toast",
                                role: "status",
                                "data-tone": "{tone_attr(*toast_tone)}",
                                "{toast_text}"
                            }
                        }
                    }

                    if let Some(action_label) = meta.action_button_label {
                        if !is_unavailable {
                            {
                                let lbl = pick_localized(action_label, locale);
                                rsx! {
                                    button {
                                        r#type: "button",
                                        class: "floating-action-btn",
                                        "data-testid": "floating-action-btn",
                                        "aria-label": "{lbl}",
                                        onpointerdown: move |evt| {
                                            evt.prevent_default();
                                            unlock_audio();
                                            ctrl_ptr_down.set_virtual_action(true);
                                        },
                                        onpointerup: move |_| {
                                            ctrl_ptr_up.set_virtual_action(false);
                                        },
                                        onpointercancel: move |_| {
                                            ctrl_ptr_cancel.set_virtual_action(false);
                                        },
                                        onpointerleave: move |_| {
                                            ctrl_ptr_leave.set_virtual_action(false);
                                        },
                                        onkeydown: move |evt| {
                                            let key = evt.key();
                                            if matches!(key, Key::Enter) || matches!(key, Key::Character(ref c) if c == " ") {
                                                unlock_audio();
                                                ctrl_key.pulse_virtual_action();
                                            }
                                        },
                                        "{lbl}"
                                    }
                                }
                            }
                        }
                    }

                    if let RendererStatus::Unavailable(reason) = &renderer_status {
                        div { class: "webgpu-unavailable-panel", role: "alert",
                            div { class: "webgpu-unavailable-card",
                                h2 { class: "webgpu-unavailable-title",
                                    "{t(TextKey::WebgpuUnavailableTitle, locale)}"
                                }
                                p { class: "webgpu-unavailable-body",
                                    "{t(TextKey::WebgpuUnavailableBody, locale)}"
                                }
                                if !reason.is_empty() {
                                    p { class: "webgpu-unavailable-reason", "{reason}" }
                                }
                                div { class: "dialog-footer-form",
                                    button {
                                        r#type: "button",
                                        class: "btn btn-ghost",
                                        onclick: move |_| on_back.call(()),
                                        "{t(TextKey::BackToDashboard, locale)}"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-primary",
                                        onclick: move |_| on_retry_webgpu.call(()),
                                        "{t(TextKey::RetryWebgpu, locale)}"
                                    }
                                }
                            }
                        }
                    }
                }

                GameDialogs {
                    controller,
                    locale,
                    muted,
                    renderer_status,
                    snapshot,
                    current_mode,
                    active_dialog,
                    on_back,
                    on_toggle_locale,
                    on_toggle_mute,
                    on_restart,
                    on_open_dialog,
                    on_dialog_closed,
                }
            }
        }
    }
}

#[component]
fn GameHudHeader(
    meta: &'static GameMeta,
    locale: Locale,
    muted: bool,
    snapshot: GameFrameSnapshot,
    on_back: EventHandler<()>,
    on_toggle_locale: EventHandler<()>,
    on_toggle_mute: EventHandler<()>,
    on_restart: EventHandler<()>,
    on_open_dialog: EventHandler<ActiveDialogKind>,
) -> Element {
    let title = pick_localized(meta.title, locale);
    let sound_label = if muted {
        t(TextKey::SoundOff, locale)
    } else {
        t(TextKey::SoundOn, locale)
    };
    let sound_icon = if muted { "🔇" } else { "🔊" };
    let sound_aria = format!(
        "{} ({sound_label})",
        t(TextKey::SoundToggleAriaLabel, locale)
    );
    let is_muted_attr = if muted { "true" } else { "false" };
    let is_hi = if locale == Locale::Hi { "true" } else { "false" };

    let score_tone = if snapshot.score > 0 {
        "positive"
    } else if snapshot.score < 0 {
        "negative"
    } else {
        "neutral"
    };
    let best_tone = if snapshot.best_score > 0 {
        "positive"
    } else {
        "neutral"
    };

    rsx! {
        header {
            class: "game-hud-header",
            "aria-label": "{t(TextKey::HudLandmarkAriaLabel, locale)}",
            a {
                href: "#main-content",
                class: "skip-link visually-hidden",
                "{t(TextKey::SkipToContent, locale)}"
            }

            div { class: "hud-row-primary",
                div { class: "hud-nav-cluster",
                    button {
                        r#type: "button",
                        class: "hud-btn",
                        "data-testid": "hud-back-btn",
                        "aria-label": "{t(TextKey::BackButtonAriaLabel, locale)}",
                        onclick: move |_| on_back.call(()),
                        span { "aria-hidden": "true", "←" }
                        span { class: "hud-btn-label-mobile-hide",
                            "{t(TextKey::BackToDashboard, locale)}"
                        }
                    }
                    h1 { class: "hud-title", "{title}" }
                }

                div { class: "hud-controls-cluster",
                    div { class: "hud-desktop-actions",
                        button {
                            r#type: "button",
                            class: "hud-btn",
                            "data-testid": "hud-sound-btn",
                            "aria-label": "{sound_aria}",
                            "aria-pressed": "{is_muted_attr}",
                            onclick: move |_| {
                                unlock_audio();
                                on_toggle_mute.call(());
                            },
                            span { "aria-hidden": "true", "{sound_icon}" }
                            span { class: "visually-hidden", "{sound_label}" }
                        }
                        button {
                            r#type: "button",
                            class: "hud-btn",
                            "data-testid": "hud-rules-btn",
                            "aria-label": "{t(TextKey::HelpButtonAriaLabel, locale)}",
                            onclick: move |_| on_open_dialog.call(ActiveDialogKind::Rules),
                            span { "aria-hidden": "true", "?" }
                            span { class: "visually-hidden", "{t(TextKey::HelpRules, locale)}" }
                        }
                        button {
                            r#type: "button",
                            class: "hud-btn",
                            "data-testid": "hud-restart-btn",
                            "aria-label": "{t(TextKey::RestartRound, locale)}",
                            onclick: move |_| on_restart.call(()),
                            span { "aria-hidden": "true", "↻" }
                            span { class: "visually-hidden", "{t(TextKey::RestartRound, locale)}" }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "hud-btn",
                        "data-testid": "game-lang-toggle",
                        "aria-label": "{t(TextKey::LangToggleAriaLabel, locale)}",
                        "aria-pressed": "{is_hi}",
                        onclick: move |_| on_toggle_locale.call(()),
                        "{t(TextKey::LangToggleLabel, locale)}"
                    }

                    button {
                        r#type: "button",
                        class: "hud-btn",
                        "data-testid": "hud-pause-btn",
                        "aria-label": "{t(TextKey::PauseMenuAriaLabel, locale)}",
                        onclick: move |_| on_open_dialog.call(ActiveDialogKind::Pause),
                        span { "aria-hidden": "true", "☰" }
                        span { class: "hud-btn-label-mobile-hide",
                            "{t(TextKey::PauseMenuButton, locale)}"
                        }
                    }
                }
            }

            div {
                class: "hud-row-metrics",
                tabindex: "0",
                role: "region",
                "aria-label": "{t(TextKey::HudMetricsRegionLabel, locale)}",

                div {
                    class: "metric-pill",
                    "data-tone": "{score_tone}",
                    "data-testid": "hud-score",
                    span { class: "metric-pill-label", "{t(TextKey::ScoreLabel, locale)}:" }
                    span { class: "metric-pill-value", "{format_signed_score(snapshot.score)}" }
                }

                div {
                    class: "metric-pill",
                    "data-tone": "{best_tone}",
                    "data-testid": "hud-best",
                    span { class: "metric-pill-label", "{t(TextKey::BestLabel, locale)}:" }
                    span { class: "metric-pill-value", "{format_signed_score(snapshot.best_score)}" }
                }

                for metric in snapshot.metrics {
                    {
                        let m_label = pick_localized(metric.label, locale);
                        let m_val = metric
                            .localized_value
                            .map(|lv| pick_localized(lv, locale).to_string())
                            .unwrap_or(metric.value);
                        let test_id = format!("metric-{}", metric.id);
                        let m_tone = tone_attr(metric.tone);

                        rsx! {
                            div {
                                key: "{metric.id}",
                                class: "metric-pill",
                                "data-tone": "{m_tone}",
                                "data-testid": "{test_id}",
                                span { class: "metric-pill-label", "{m_label}:" }
                                span { class: "metric-pill-value", "{m_val}" }
                                if let Some(prog) = metric.progress01 {
                                    if prog.is_finite() {
                                        {
                                            let pct = (prog.clamp(0.0, 1.0) * 100.0).round() as i32;
                                            let fill_style = format!("inline-size: {pct}%;");
                                            rsx! {
                                                span { class: "metric-progress", "aria-hidden": "true",
                                                    span { class: "metric-progress-fill", style: "{fill_style}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                span { class: "hud-desktop-hint",
                    "{pick_localized(meta.controls_hint, locale)}"
                }
            }
        }
    }
}

#[component]
fn WebGpuStageCanvas(
    aria_label: String,
    on_canvas_mounted: EventHandler<()>,
) -> Element {
    let mut fired = use_signal(|| false);

    rsx! {
        canvas {
            id: "webgpu-stage",
            class: "game-canvas",
            tabindex: "0",
            "aria-label": "{aria_label}",
            onmounted: move |_| {
                if !*fired.read() {
                    fired.set(true);
                    on_canvas_mounted.call(());
                }
            },
        }
    }
}

#[component]
fn StageLabelsLayer(labels: Vec<ProjectedLabel>) -> Element {
    rsx! {
        div { class: "stage-labels-layer", "aria-hidden": "true",
            for (idx, lbl) in labels.iter().enumerate() {
                {
                    let font_px = (15.0 * lbl.scale).round().max(11.0);
                    let cls = if lbl.pill_bg.is_some() {
                        "stage-float-label stage-float-label-pill"
                    } else {
                        "stage-float-label"
                    };
                    let bg_style = lbl
                        .pill_bg
                        .map(|bg| format!("background: {bg};"))
                        .unwrap_or_default();
                    let style_str = format!(
                        "transform: translate3d({:.1}px, {:.1}px, 0) translate(-50%, -50%); color: {}; opacity: {:.3}; font-size: {:.0}px; {}",
                        lbl.x_px, lbl.y_px, lbl.color, lbl.alpha, font_px, bg_style
                    );
                    rsx! {
                        span {
                            key: "{idx}",
                            class: "{cls}",
                            style: "{style_str}",
                            "{lbl.text}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn GameDialogs(
    controller: StageController,
    locale: Locale,
    muted: bool,
    renderer_status: RendererStatus,
    snapshot: GameFrameSnapshot,
    current_mode: String,
    active_dialog: Option<ActiveDialogKind>,
    on_back: EventHandler<()>,
    on_toggle_locale: EventHandler<()>,
    on_toggle_mute: EventHandler<()>,
    on_restart: EventHandler<Option<String>>,
    on_open_dialog: EventHandler<ActiveDialogKind>,
    on_dialog_closed: EventHandler<()>,
) -> Element {
    let meta = controller.meta();
    let modes = controller.modes();
    let options = controller.options();
    let mut option_rev = use_signal(|| 0u32);
    let _opt_rev = *option_rev.read();
    let (chip_mode, chip_label) = chip_info(&renderer_status, locale);

    let (dialog_title, dialog_subtitle) = match active_dialog {
        Some(ActiveDialogKind::Pause) => (
            t(TextKey::PausedDialogTitle, locale).to_string(),
            t(TextKey::PausedDialogSubtitle, locale).to_string(),
        ),
        Some(ActiveDialogKind::Rules) => (
            format!(
                "{} — {}",
                pick_localized(meta.title, locale),
                t(TextKey::RulesDialogTitle, locale)
            ),
            pick_localized(meta.subtitle, locale).to_string(),
        ),
        Some(ActiveDialogKind::Summary) => {
            if let Some(summary) = &snapshot.round_finished {
                (
                    pick_localized(summary.title, locale).to_string(),
                    pick_localized(summary.subtitle, locale).to_string(),
                )
            } else {
                (
                    t(TextKey::RoundSummaryTitle, locale).to_string(),
                    pick_localized(meta.title, locale).to_string(),
                )
            }
        }
        None => (String::new(), String::new()),
    };

    let sound_text = if muted {
        t(TextKey::SoundOff, locale)
    } else {
        t(TextKey::SoundOn, locale)
    };
    let sound_icon = if muted { "🔇" } else { "🔊" };
    let sound_aria = format!("{sound_text} — {}", t(TextKey::SoundToggleAriaLabel, locale));
    let is_muted_attr = if muted { "true" } else { "false" };
    let is_hi = if locale == Locale::Hi { "true" } else { "false" };

    rsx! {
        dialog {
            id: "arcade-dialog",
            class: "arcade-dialog",
            "aria-labelledby": "arcade-dialog-title",
            div { class: "dialog-body",
                div { class: "dialog-header",
                    div {
                        h1 { id: "arcade-dialog-title", class: "dialog-title", "{dialog_title}" }
                        p { class: "dialog-subtitle", "{dialog_subtitle}" }
                    }
                    span {
                        class: "renderer-chip",
                        "data-mode": "{chip_mode}",
                        "{chip_label}"
                    }
                }

                div { class: "dialog-section",
                    match active_dialog {
                        Some(ActiveDialogKind::Pause) => rsx! {
                            div { class: "dialog-actions-grid",
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    "data-dialog-sound-btn": "true",
                                    "aria-pressed": "{is_muted_attr}",
                                    "aria-label": "{sound_aria}",
                                    onclick: move |_| {
                                        unlock_audio();
                                        on_toggle_mute.call(());
                                    },
                                    "{sound_icon} {sound_text}"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    "data-testid": "dialog-lang-toggle",
                                    "aria-label": "{t(TextKey::LangToggleAriaLabel, locale)}",
                                    "aria-pressed": "{is_hi}",
                                    onclick: move |_| on_toggle_locale.call(()),
                                    "{t(TextKey::LangToggleLabel, locale)}"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    onclick: move |_| on_open_dialog.call(ActiveDialogKind::Rules),
                                    "? {t(TextKey::HelpRules, locale)}"
                                }
                            }

                            if !modes.is_empty() {
                                fieldset { class: "mode-group",
                                    legend { class: "dialog-section-title",
                                        "{t(TextKey::SelectModeTitle, locale)}"
                                    }
                                    for mode_opt in modes {
                                        {
                                            let m_id = mode_opt.id;
                                            let m_label = pick_localized(mode_opt.label, locale);
                                            let m_desc = pick_localized(mode_opt.description, locale);
                                            let checked = current_mode == m_id;
                                            rsx! {
                                                label { key: "{m_id}", class: "mode-radio-card",
                                                    input {
                                                        r#type: "radio",
                                                        name: "arcade-game-mode",
                                                        value: "{m_id}",
                                                        checked: checked,
                                                        class: "visually-hidden",
                                                        onchange: move |_| {
                                                            close_native_dialog("arcade-dialog");
                                                            on_restart.call(Some(m_id.to_string()));
                                                        },
                                                    }
                                                    span { class: "mode-radio-title", "{m_label}" }
                                                    span { class: "mode-radio-desc", "{m_desc}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if !options.is_empty() {
                                div { class: "dialog-section",
                                    h2 { class: "dialog-section-title",
                                        "{t(TextKey::GameOptionsTitle, locale)}"
                                    }
                                    for opt in options {
                                        {
                                            let opt_id = opt.id;
                                            let opt_label = pick_localized(opt.label, locale);
                                            let active_val = controller
                                                .get_option(opt_id)
                                                .unwrap_or_else(|| opt.default_value.to_string());

                                            rsx! {
                                                div { key: "{opt_id}", class: "dialog-section",
                                                    div { class: "mode-radio-title", "{opt_label}" }
                                                    div { class: "option-choices-row",
                                                        for choice in opt.choices {
                                                            {
                                                                let c_val = choice.value;
                                                                let c_lbl = pick_localized(choice.label, locale);
                                                                let pressed = if active_val == c_val { "true" } else { "false" };
                                                                let ctrl_opt = controller.clone();
                                                                rsx! {
                                                                    button {
                                                                        key: "{c_val}",
                                                                        r#type: "button",
                                                                        class: "btn btn-ghost option-choice-btn",
                                                                        "aria-pressed": "{pressed}",
                                                                        onclick: move |_| {
                                                                            ctrl_opt.set_option(opt_id, c_val);
                                                                            option_rev += 1;
                                                                        },
                                                                        "{c_lbl}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "dialog-footer-form",
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                        on_back.call(());
                                    },
                                    "{t(TextKey::BackToDashboard, locale)}"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                        on_restart.call(None);
                                    },
                                    "{t(TextKey::RestartRound, locale)}"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary",
                                    autofocus: true,
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                    },
                                    "{t(TextKey::ResumeGame, locale)}"
                                }
                            }
                        },
                        Some(ActiveDialogKind::Rules) => rsx! {
                            h2 { class: "dialog-section-title", "{t(TextKey::RulesDialogTitle, locale)}" }
                            ul { class: "rules-list",
                                for (idx, rule) in meta.rules.iter().enumerate() {
                                    li { key: "{idx}", "{pick_localized(*rule, locale)}" }
                                }
                            }
                            h2 { class: "dialog-section-title", "{t(TextKey::ControlsHintTitle, locale)}" }
                            p { class: "dialog-subtitle", "{pick_localized(meta.controls_hint, locale)}" }
                            div { class: "dialog-footer-form",
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary",
                                    autofocus: true,
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                    },
                                    "{t(TextKey::ResumeGame, locale)}"
                                }
                            }
                        },
                        Some(ActiveDialogKind::Summary) => rsx! {
                            if let Some(summary) = &snapshot.round_finished {
                                if !summary.summary_stats.is_empty() {
                                    ul { class: "summary-stats-list",
                                        for (idx, (stat_lbl, stat_val)) in summary.summary_stats.iter().enumerate() {
                                            li { key: "{idx}", class: "summary-stat-item",
                                                span { class: "summary-stat-label",
                                                    "{pick_localized(*stat_lbl, locale)}"
                                                }
                                                strong { class: "summary-stat-value", "{stat_val}" }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "dialog-footer-form",
                                button {
                                    r#type: "button",
                                    class: "btn btn-ghost",
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                        on_back.call(());
                                    },
                                    "{t(TextKey::BackToDashboard, locale)}"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary",
                                    autofocus: true,
                                    onclick: move |_| {
                                        close_native_dialog("arcade-dialog");
                                        on_restart.call(None);
                                    },
                                    "{t(TextKey::PlayAgain, locale)}"
                                }
                            }
                        },
                        None => rsx! {},
                    }
                }
            }
        }
    }
}
