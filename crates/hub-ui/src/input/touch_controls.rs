use crate::theme::palette_color;
use dioxus::prelude::*;
use mini_games_core::{Dir4, GameInput, InputProfile, VirtualControlScheme};

#[component]
pub fn VirtualControls(
    profile: InputProfile,
    on_input: EventHandler<GameInput>,
) -> Element {
    let scheme = profile.control_scheme();
    let qwerty_rows: [&[char]; 3] = [
        &['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
        &['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L'],
        &['Z', 'X', 'C', 'V', 'B', 'N', 'M'],
    ];

    rsx! {
        div { class: "virtual-controls", aria_label: "Touch and quick controls",
            match scheme {
                VirtualControlScheme::DPad | VirtualControlScheme::DPadAndAction => rsx! {
                    div { class: "dpad-grid",
                        span {}
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Up)), "▲" }
                        span {}
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Left)), "◀" }
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Down)), "▼" }
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Right)), "▶" }
                    }
                    if scheme == VirtualControlScheme::DPadAndAction {
                        button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::PrimaryAction), "Action (A)" }
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::SecondaryAction), "Alt (B)" }
                    }
                },
                VirtualControlScheme::HorizontalSlider | VirtualControlScheme::HorizontalSliderAndFire => rsx! {
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Left)), "◀ Left" }
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Right)), "Right ▶" }
                    if scheme == VirtualControlScheme::HorizontalSliderAndFire {
                        button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::PrimaryAction), "Fire" }
                    }
                },
                VirtualControlScheme::VerticalSlider => rsx! {
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Up)), "▲ Up" }
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::Direction(Dir4::Down)), "▼ Down" }
                },
                VirtualControlScheme::SinglePad => rsx! {
                    if profile == InputProfile::SingleHold {
                        button {
                            class: "btn btn-primary",
                            onpointerdown: move |_| on_input.call(GameInput::PrimaryHold(true)),
                            onpointerup: move |_| on_input.call(GameInput::PrimaryHold(false)),
                            onpointercancel: move |_| on_input.call(GameInput::PrimaryHold(false)),
                            "Hold & Release"
                        }
                    } else {
                        button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::PrimaryAction), "Strike / Tap" }
                    }
                },
                VirtualControlScheme::DualPad => rsx! {
                    button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::PrimaryAction), "Primary / Left" }
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::SecondaryAction), "Secondary / Right" }
                },
                VirtualControlScheme::FourLanes => rsx! {
                    for lane in 0u8..4 {
                        button {
                            key: "{lane}",
                            class: "btn btn-primary",
                            onclick: move |_| on_input.call(GameInput::LaneTrigger(lane)),
                            "Lane {lane + 1}"
                        }
                    }
                },
                VirtualControlScheme::Palette => rsx! {
                    for c in 0u8..6 {
                        button {
                            key: "{c}",
                            class: "btn",
                            style: "background: {palette_color(c + 1)}; color: #0b1120;",
                            onclick: move |_| on_input.call(GameInput::LaneTrigger(c)),
                            "{c + 1}"
                        }
                    }
                },
                VirtualControlScheme::FlagToggle => rsx! {
                    button { class: "btn", onclick: move |_| on_input.call(GameInput::SecondaryAction), "Toggle Reveal / Flag 🚩" }
                },
                VirtualControlScheme::RotateButton => rsx! {
                    button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::SecondaryAction), "Rotate Piece ↻" }
                },
                VirtualControlScheme::QwertyDrawer => rsx! {
                    for (ri, row) in qwerty_rows.iter().enumerate() {
                        div { key: "{ri}", class: "qwerty-row",
                            for &ch in row.iter() {
                                button {
                                    key: "{ch}",
                                    class: "key-btn",
                                    onclick: move |_| on_input.call(GameInput::CharKey(ch)),
                                    "{ch}"
                                }
                            }
                        }
                    }
                    div { class: "qwerty-row",
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Backspace), "⌫ Del" }
                        button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::Submit), "Submit ↵" }
                    }
                },
                VirtualControlScheme::NumpadDrawer => rsx! {
                    div { class: "qwerty-row",
                        for d in 0u8..=9 {
                            button {
                                key: "{d}",
                                class: "key-btn",
                                onclick: move |_| on_input.call(GameInput::DigitKey(d)),
                                "{d}"
                            }
                        }
                    }
                    div { class: "qwerty-row",
                        button { class: "btn", onclick: move |_| on_input.call(GameInput::Backspace), "⌫" }
                        button { class: "btn btn-primary", onclick: move |_| on_input.call(GameInput::Submit), "Submit ↵" }
                    }
                },
                VirtualControlScheme::Choices => rsx! {
                    span { class: "shortcut-legend", "Use the action buttons above or keys 1–7." }
                },
                VirtualControlScheme::DirectStageOnly => rsx! {
                    span { class: "shortcut-legend", "Tap or click directly on the game board above." }
                },
            }
        }
    }
}
