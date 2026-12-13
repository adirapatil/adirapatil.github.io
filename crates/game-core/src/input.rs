use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dir4 {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PointerPhase {
    Down,
    Move,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameInput {
    Direction(Dir4),
    PrimaryAction,
    SecondaryAction,
    PrimaryHold(bool),
    LaneTrigger(u8),
    GridCellTap { row: u8, col: u8, secondary: bool },
    GridSwipe { row: u8, col: u8, dir: Dir4 },
    PointerNormalized { x: f32, y: f32, phase: PointerPhase },
    CharKey(char),
    DigitKey(u8),
    Backspace,
    Submit,
    PauseToggle,
    Restart,
}

/// Complete set of 27 cross-platform input profiles mapped 1:1 in `hub-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InputProfile {
    DPad4,
    DPadOrGridTap,
    DPadPlusAction,
    HorizontalPad,
    VerticalPad,
    HorizontalFire,
    SingleAction,
    DualAction,
    SingleHold,
    Lane4Tap,
    PointerTap,
    GridTap,
    GridTapFlag,
    GridTapNumpad,
    GridTapRotate,
    GridTap3x3,
    GridTap4x4,
    GridSwap,
    GridDrag,
    GridSelectMove,
    PaletteTap,
    ColumnTap,
    EdgeTap,
    ChoiceButtons,
    CardTapSelect,
    Qwerty,
    Numpad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualControlScheme {
    DPad,
    DPadAndAction,
    HorizontalSlider,
    HorizontalSliderAndFire,
    VerticalSlider,
    SinglePad,
    DualPad,
    FourLanes,
    Palette,
    Choices,
    QwertyDrawer,
    NumpadDrawer,
    DirectStageOnly,
    FlagToggle,
    RotateButton,
}

impl InputProfile {
    pub const fn control_scheme(self) -> VirtualControlScheme {
        match self {
            InputProfile::DPad4 | InputProfile::DPadOrGridTap => VirtualControlScheme::DPad,
            InputProfile::DPadPlusAction => VirtualControlScheme::DPadAndAction,
            InputProfile::HorizontalPad => VirtualControlScheme::HorizontalSlider,
            InputProfile::HorizontalFire => VirtualControlScheme::HorizontalSliderAndFire,
            InputProfile::VerticalPad => VirtualControlScheme::VerticalSlider,
            InputProfile::SingleAction | InputProfile::SingleHold => VirtualControlScheme::SinglePad,
            InputProfile::DualAction => VirtualControlScheme::DualPad,
            InputProfile::Lane4Tap => VirtualControlScheme::FourLanes,
            InputProfile::PaletteTap => VirtualControlScheme::Palette,
            InputProfile::ChoiceButtons | InputProfile::ColumnTap => VirtualControlScheme::Choices,
            InputProfile::Qwerty => VirtualControlScheme::QwertyDrawer,
            InputProfile::Numpad | InputProfile::GridTapNumpad => VirtualControlScheme::NumpadDrawer,
            InputProfile::GridTapFlag => VirtualControlScheme::FlagToggle,
            InputProfile::GridTapRotate => VirtualControlScheme::RotateButton,
            InputProfile::PointerTap
            | InputProfile::GridTap
            | InputProfile::GridTap3x3
            | InputProfile::GridTap4x4
            | InputProfile::GridSwap
            | InputProfile::GridDrag
            | InputProfile::GridSelectMove
            | InputProfile::EdgeTap
            | InputProfile::CardTapSelect => VirtualControlScheme::DirectStageOnly,
        }
    }

    pub const fn shortcut_hint(self) -> &'static str {
        match self {
            InputProfile::DPad4 | InputProfile::DPadOrGridTap => "Arrows / WASD • R Restart",
            InputProfile::DPadPlusAction => "Arrows / WASD + Space / Shift • R Restart",
            InputProfile::HorizontalPad => "Left/Right or A/D • R Restart",
            InputProfile::HorizontalFire => "A/D Move + Space Fire • R Restart",
            InputProfile::VerticalPad => "Up/Down or W/S • R Restart",
            InputProfile::SingleAction | InputProfile::SingleHold => "Space / Enter / Tap • R Restart",
            InputProfile::DualAction => "Space / Left vs Shift / Right • R Restart",
            InputProfile::Lane4Tap => "D / F / J / K or 1-4 • R Restart",
            InputProfile::GridTapFlag => "Click Reveal • Right-Click / F Flag • R Restart",
            InputProfile::GridTapNumpad => "Click Cell + Keys 1-9 / Backspace",
            InputProfile::GridTapRotate => "Click Place • R / Space Rotate",
            InputProfile::Qwerty => "Type A-Z • Backspace • Enter",
            InputProfile::Numpad => "Digits 0-9 • Backspace • Enter",
            InputProfile::ChoiceButtons | InputProfile::ColumnTap | InputProfile::PaletteTap => {
                "Keys 1-7 or Tap Choices • R Restart"
            }
            _ => "Tap / Click Stage • P Pause • R Restart",
        }
    }
}
