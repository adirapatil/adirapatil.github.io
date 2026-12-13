use crate::input::InputProfile;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GameId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineKind {
    Grid,
    Reflex,
    Arcade,
    WordMath,
    Strategy,
    Memory,
    Tabletop,
}

impl EngineKind {
    pub const ALL: [EngineKind; 7] = [
        EngineKind::Grid,
        EngineKind::Reflex,
        EngineKind::Arcade,
        EngineKind::WordMath,
        EngineKind::Strategy,
        EngineKind::Memory,
        EngineKind::Tabletop,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            EngineKind::Grid => "Grid & Logic",
            EngineKind::Reflex => "Reflex & Rhythm",
            EngineKind::Arcade => "Arcade",
            EngineKind::WordMath => "Word & Math",
            EngineKind::Strategy => "Strategy",
            EngineKind::Memory => "Memory",
            EngineKind::Tabletop => "Cards & Dice",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameCategory {
    GridPuzzle,
    ReflexTiming,
    ArcadeAction,
    WordAndMath,
    BoardStrategy,
    MemoryPattern,
    CardsAndDice,
}

impl GameCategory {
    pub const fn from_engine(engine: EngineKind) -> Self {
        match engine {
            EngineKind::Grid => GameCategory::GridPuzzle,
            EngineKind::Reflex => GameCategory::ReflexTiming,
            EngineKind::Arcade => GameCategory::ArcadeAction,
            EngineKind::WordMath => GameCategory::WordAndMath,
            EngineKind::Strategy => GameCategory::BoardStrategy,
            EngineKind::Memory => GameCategory::MemoryPattern,
            EngineKind::Tabletop => GameCategory::CardsAndDice,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DifficultyTag {
    Casual,
    Standard,
    Hard,
    Expert,
}

impl DifficultyTag {
    pub const fn label(self) -> &'static str {
        match self {
            DifficultyTag::Casual => "Casual",
            DifficultyTag::Standard => "Standard",
            DifficultyTag::Hard => "Hard",
            DifficultyTag::Expert => "Expert",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameMeta {
    pub id: GameId,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub category: GameCategory,
    pub engine: EngineKind,
    pub difficulty: DifficultyTag,
    pub input_profile: InputProfile,
}
