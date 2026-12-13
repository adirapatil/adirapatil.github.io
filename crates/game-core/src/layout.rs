use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ViewportClass {
    /// `< 640px` (Android phones, narrow mobile web)
    Compact,
    /// `640px ..= 1023px` (tablets, landscape phones)
    Medium,
    /// `>= 1024px` (macOS desktop, wide web browsers)
    Expanded,
}

impl ViewportClass {
    pub const fn from_width(width_px: u32) -> Self {
        if width_px < 640 {
            ViewportClass::Compact
        } else if width_px < 1024 {
            ViewportClass::Medium
        } else {
            ViewportClass::Expanded
        }
    }

    pub const fn show_virtual_controls_by_default(self) -> bool {
        !matches!(self, ViewportClass::Expanded)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AspectHint {
    Square,
    Portrait,
    Landscape,
}
