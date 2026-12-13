pub const HUB_STYLESHEET: &str = include_str!("../../../assets/styles/hub.css");
pub const APP_ICON_SVG: &str = include_str!("../../../assets/icons/app-icon.svg");

pub const fn palette_color(idx: u8) -> &'static str {
    match idx % 6 {
        1 => "#ef4444",
        2 => "#38bdf8",
        3 => "#4ade80",
        4 => "#fbbf24",
        5 => "#a855f7",
        _ => "#f97316",
    }
}
