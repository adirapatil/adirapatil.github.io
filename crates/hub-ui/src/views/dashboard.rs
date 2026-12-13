use crate::i18n::{
    format_play_count, format_signed_score, pick_localized, t, TextKey,
};
use crate::stage_controller::RendererStatus;
use dioxus::prelude::*;
use mini_games_catalog::all_games;
use mini_games_core::{GameId, Locale};
use mini_games_storage::PersistedHubState;

#[component]
pub fn DashboardView(
    locale: Locale,
    renderer_status: RendererStatus,
    persisted: PersistedHubState,
    on_select_game: EventHandler<GameId>,
    on_toggle_locale: EventHandler<()>,
) -> Element {
    let games = all_games();
    let (chip_mode, chip_label) = match &renderer_status {
        RendererStatus::WebGpu => ("webgpu", t(TextKey::RendererWebgpu, locale)),
        RendererStatus::Checking => ("checking", t(TextKey::RendererChecking, locale)),
        RendererStatus::Unavailable(_) => ("unavailable", t(TextKey::RendererUnavailable, locale)),
    };

    let is_hi = if locale == Locale::Hi { "true" } else { "false" };

    rsx! {
        div { class: "dashboard-shell",
            header { class: "site-header",
                a {
                    href: "#main-content",
                    class: "skip-link visually-hidden",
                    "{t(TextKey::SkipToContent, locale)}"
                }
                div { class: "site-header-inner",
                    div { class: "brand-lockup",
                        span { class: "brand-mark", "aria-hidden": "true", "WG" }
                        span { class: "brand-name", "{t(TextKey::BrandName, locale)}" }
                    }
                    nav {
                        class: "header-nav",
                        "aria-label": "{t(TextKey::NavAriaLabel, locale)}",
                        span {
                            class: "renderer-chip",
                            role: "status",
                            "data-mode": "{chip_mode}",
                            "aria-label": "{t(TextKey::RendererStatusAriaLabel, locale)}",
                            span { class: "renderer-chip-dot", "aria-hidden": "true" }
                            span { "{chip_label}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-ghost",
                            "data-testid": "dashboard-lang-toggle",
                            "aria-label": "{t(TextKey::LangToggleAriaLabel, locale)}",
                            "aria-pressed": "{is_hi}",
                            onclick: move |_| on_toggle_locale.call(()),
                            "{t(TextKey::LangToggleLabel, locale)}"
                        }
                    }
                }
            }

            main {
                id: "main-content",
                class: "dashboard-main",
                tabindex: "-1",
                section {
                    class: "hero-banner",
                    "aria-labelledby": "hero-heading",
                    p { class: "hero-eyebrow", "{t(TextKey::HeroEyebrow, locale)}" }
                    h1 { id: "hero-heading", class: "hero-title", "{t(TextKey::HeroTitle, locale)}" }
                    p { class: "hero-subtitle", "{t(TextKey::HeroSubtitle, locale)}" }
                    ul { class: "hero-pills",
                        li { span { class: "hero-pill", "{t(TextKey::PillZeroServer, locale)}" } }
                        li { span { class: "hero-pill", "{t(TextKey::PillNoLogin, locale)}" } }
                        li { span { class: "hero-pill", "{t(TextKey::PillNeverDie, locale)}" } }
                        li { span { class: "hero-pill", "{t(TextKey::PillSignedScore, locale)}" } }
                    }
                }

                section {
                    class: "games-section",
                    "aria-label": "{t(TextKey::GamesSectionTitle, locale)}",
                    div { class: "games-grid",
                        for entry in games {
                            {
                                let slug = entry.slug();
                                let title = entry.title(locale);
                                let subtitle = entry.subtitle(locale);
                                let badge = entry.badge(locale);
                                let tagline = entry.tagline(locale);
                                let best_val = persisted.best_score(slug).unwrap_or(0);
                                let best_str = format_signed_score(best_val);
                                let plays_val = persisted.play_counts.get(slug).copied().unwrap_or(0);
                                let plays_str = format_play_count(plays_val);
                                let modes_joined = entry
                                    .modes()
                                    .iter()
                                    .map(|m| pick_localized(m.label, locale))
                                    .collect::<Vec<_>>()
                                    .join(" • ");
                                let play_now = t(TextKey::PlayNow, locale);
                                let play_aria = format!("{play_now} — {title}");
                                let card_style = format!("--card-accent: {};", entry.meta.accent_color);
                                let gid = entry.id;

                                rsx! {
                                    article {
                                        key: "{slug}",
                                        class: "game-card",
                                        style: "{card_style}",
                                        "data-game-card": "{slug}",
                                        div { class: "game-card-top",
                                            div { class: "game-card-identity",
                                                span {
                                                    class: "game-icon",
                                                    "aria-hidden": "true",
                                                    "{entry.meta.icon}"
                                                }
                                                div { class: "game-card-titles",
                                                    h2 { class: "game-card-title", "{title}" }
                                                    p { class: "game-card-subtitle", "{subtitle}" }
                                                }
                                            }
                                            span { class: "game-badge", "{badge}" }
                                        }
                                        p { class: "game-tagline", "{tagline}" }
                                        div { class: "game-stats-row",
                                            div { class: "game-stats-pills",
                                                span { class: "meta-pill",
                                                    span { "{t(TextKey::BestScoreLabel, locale)}:" }
                                                    strong { "{best_str}" }
                                                }
                                                span { class: "meta-pill",
                                                    span { "{t(TextKey::PlaysLabel, locale)}:" }
                                                    strong { "{plays_str}" }
                                                }
                                            }
                                            span { class: "meta-pill",
                                                span { "{t(TextKey::ModesAvailableLabel, locale)}:" }
                                                strong { "{modes_joined}" }
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "btn btn-primary btn-full",
                                            "data-game-id": "{slug}",
                                            "aria-label": "{play_aria}",
                                            onclick: move |_| on_select_game.call(gid),
                                            "{play_now}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            footer { class: "site-footer",
                p { "{t(TextKey::FooterNote, locale)}" }
            }
        }
    }
}
