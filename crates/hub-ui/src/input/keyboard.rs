use dioxus::prelude::Key;
use mini_games_core::{Dir4, GameInput, InputProfile};

pub fn should_prevent_scroll(key: &Key) -> bool {
    matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
    ) || matches!(key, Key::Character(s) if s == " ")
}

/// Maps hardware keyboard keys (macOS / Web / tablet keyboards) cleanly to unified `GameInput`.
pub fn map_key_to_input(key: &Key, profile: InputProfile) -> Option<GameInput> {
    match key {
        Key::Escape => return Some(GameInput::PauseToggle),
        Key::Backspace => return Some(GameInput::Backspace),
        Key::Enter => {
            return Some(match profile {
                InputProfile::Qwerty | InputProfile::Numpad | InputProfile::GridTapNumpad => {
                    GameInput::Submit
                }
                _ => GameInput::PrimaryAction,
            });
        }
        Key::ArrowUp => return Some(GameInput::Direction(Dir4::Up)),
        Key::ArrowDown => return Some(GameInput::Direction(Dir4::Down)),
        Key::ArrowLeft => return Some(GameInput::Direction(Dir4::Left)),
        Key::ArrowRight => return Some(GameInput::Direction(Dir4::Right)),
        Key::Shift => return Some(GameInput::SecondaryAction),
        _ => {}
    }

    if let Key::Character(raw) = key {
        if raw == " " {
            return Some(GameInput::PrimaryAction);
        }
        let mut chars = raw.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            let upper = ch.to_ascii_uppercase();
            if profile == InputProfile::Qwerty && upper.is_ascii_alphabetic() {
                return Some(GameInput::CharKey(upper));
            }
            if matches!(profile, InputProfile::Numpad | InputProfile::GridTapNumpad)
                && ch.is_ascii_digit()
            {
                return Some(GameInput::DigitKey((ch as u8) - b'0'));
            }
            if upper == 'P' && profile != InputProfile::Qwerty {
                return Some(GameInput::PauseToggle);
            }
            if upper == 'R' && profile != InputProfile::Qwerty {
                return Some(match profile {
                    InputProfile::GridTapRotate => GameInput::SecondaryAction,
                    _ => GameInput::Restart,
                });
            }
            if upper == 'F' && profile == InputProfile::GridTapFlag {
                return Some(GameInput::SecondaryAction);
            }
            if profile == InputProfile::Lane4Tap {
                match upper {
                    'D' | '1' => return Some(GameInput::LaneTrigger(0)),
                    'F' | '2' => return Some(GameInput::LaneTrigger(1)),
                    'J' | '3' => return Some(GameInput::LaneTrigger(2)),
                    'K' | '4' => return Some(GameInput::LaneTrigger(3)),
                    _ => {}
                }
            }
            if matches!(
                profile,
                InputProfile::PaletteTap | InputProfile::ColumnTap | InputProfile::ChoiceButtons
            ) && ('1'..='7').contains(&ch)
            {
                return Some(GameInput::LaneTrigger((ch as u8) - b'1'));
            }
            match upper {
                'W' => return Some(GameInput::Direction(Dir4::Up)),
                'S' => return Some(GameInput::Direction(Dir4::Down)),
                'A' => return Some(GameInput::Direction(Dir4::Left)),
                'D' => return Some(GameInput::Direction(Dir4::Right)),
                'Z' => return Some(GameInput::PrimaryAction),
                'X' => return Some(GameInput::SecondaryAction),
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_qwerty_and_dpad_profiles_cleanly() {
        assert_eq!(
            map_key_to_input(&Key::Character("a".into()), InputProfile::Qwerty),
            Some(GameInput::CharKey('A'))
        );
        assert_eq!(
            map_key_to_input(&Key::Character("a".into()), InputProfile::DPad4),
            Some(GameInput::Direction(Dir4::Left))
        );
        assert_eq!(
            map_key_to_input(&Key::Character("j".into()), InputProfile::Lane4Tap),
            Some(GameInput::LaneTrigger(2))
        );
        assert!(should_prevent_scroll(&Key::ArrowDown));
        assert!(should_prevent_scroll(&Key::Character(" ".into())));
    }
}
