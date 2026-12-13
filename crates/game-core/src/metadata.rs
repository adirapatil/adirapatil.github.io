use crate::locale::LocalizedText;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GameId {
    HungryHole,
    FishEvolution,
    NeonPrism,
}

impl GameId {
    pub const ALL: [GameId; 3] = [
        GameId::HungryHole,
        GameId::FishEvolution,
        GameId::NeonPrism,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            GameId::HungryHole => "hungry-hole",
            GameId::FishEvolution => "fish-evolution",
            GameId::NeonPrism => "neon-prism",
        }
    }

    pub fn from_slug(slug: &str) -> Option<GameId> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "hungry-hole" => Some(GameId::HungryHole),
            "fish-evolution" => Some(GameId::FishEvolution),
            "neon-prism" => Some(GameId::NeonPrism),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameModeOption {
    pub id: &'static str,
    pub label: LocalizedText,
    pub description: LocalizedText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameOptionChoice {
    pub value: &'static str,
    pub label: LocalizedText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameOptionDef {
    pub id: &'static str,
    pub label: LocalizedText,
    pub choices: &'static [GameOptionChoice],
    pub default_value: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameMeta {
    pub id: GameId,
    pub title: LocalizedText,
    pub subtitle: LocalizedText,
    pub tagline: LocalizedText,
    pub badge: LocalizedText,
    pub rules: &'static [LocalizedText],
    pub controls_hint: LocalizedText,
    pub accent_color: &'static str,
    pub icon: &'static str,
    pub action_button_label: Option<LocalizedText>,
}
