use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{MemoryConfig, MemoryPatternMode, StaticGameConfig};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: MemoryConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::MemoryPattern,
            engine: EngineKind::Memory,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Memory(cfg),
    }
}

pub const MEMORY_GAMES: &[GameEntry] = &[
    entry(89, "Memory Pairs 4x4", "Match 8 hidden icon pairs", DifficultyTag::Casual, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::PairFlip, grid_rows: 4, grid_cols: 4, item_pool: 8, preview_ms: 0, start_length: 8, max_mistakes: 99 }),
    entry(90, "Memory Pairs 6x6", "Large 18-pair icon matching board", DifficultyTag::Hard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::PairFlip, grid_rows: 6, grid_cols: 6, item_pool: 18, preview_ms: 0, start_length: 18, max_mistakes: 99 }),
    entry(91, "Flash Peek Pairs", "2.5s peek on 4x5 board with 5-mistake cap", DifficultyTag::Standard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::PairFlip, grid_rows: 4, grid_cols: 5, item_pool: 10, preview_ms: 2500, start_length: 10, max_mistakes: 5 }),
    entry(92, "Triplet Match 3x6", "Uncover matching groups of 3 symbols", DifficultyTag::Hard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::TripletFlip, grid_rows: 3, grid_cols: 6, item_pool: 6, preview_ms: 0, start_length: 6, max_mistakes: 12 }),
    entry(93, "Simon 4-Pad Classic", "Repeat expanding 4-color light sequences", DifficultyTag::Casual, InputProfile::Lane4Tap, MemoryConfig { pattern_mode: MemoryPatternMode::SimonSequence, grid_rows: 2, grid_cols: 2, item_pool: 4, preview_ms: 450, start_length: 1, max_mistakes: 0 }),
    entry(94, "Simon 6-Pad Pro", "Fast 6-pad sequence memory challenge", DifficultyTag::Hard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::SimonSequence, grid_rows: 2, grid_cols: 3, item_pool: 6, preview_ms: 360, start_length: 2, max_mistakes: 0 }),
    entry(95, "Visual Matrix Flash", "Recall 5 flashed tiles on a 5x5 matrix", DifficultyTag::Standard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::MatrixRecall, grid_rows: 5, grid_cols: 5, item_pool: 2, preview_ms: 1400, start_length: 5, max_mistakes: 3 }),
    entry(96, "Chimp Number Order", "Tap hidden digits 1..9 in ascending order", DifficultyTag::Hard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::OrderTap, grid_rows: 5, grid_cols: 8, item_pool: 9, preview_ms: 1200, start_length: 4, max_mistakes: 2 }),
    entry(97, "2-Back Stream", "Match symbol shown 2 steps earlier", DifficultyTag::Hard, InputProfile::DualAction, MemoryConfig { pattern_mode: MemoryPatternMode::SymbolStreamNBack, grid_rows: 1, grid_cols: 1, item_pool: 6, preview_ms: 1500, start_length: 2, max_mistakes: 3 }),
    entry(98, "3-Back Spatial Grid", "Track 3-back positions on a 3x3 grid", DifficultyTag::Expert, InputProfile::DualAction, MemoryConfig { pattern_mode: MemoryPatternMode::SymbolStreamNBack, grid_rows: 3, grid_cols: 3, item_pool: 9, preview_ms: 1600, start_length: 3, max_mistakes: 3 }),
    entry(99, "Pathway Trace 5x5", "Reconstruct a 5-step hidden route", DifficultyTag::Standard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::PathTrace, grid_rows: 5, grid_cols: 5, item_pool: 1, preview_ms: 1800, start_length: 5, max_mistakes: 2 }),
    entry(100, "Pathway Trace 7x7", "Trace a 7-step route across 7x7", DifficultyTag::Hard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::PathTrace, grid_rows: 7, grid_cols: 7, item_pool: 1, preview_ms: 1500, start_length: 7, max_mistakes: 1 }),
    entry(101, "Spot the Shifted Tile", "Detect which icon moved after a 2s flash", DifficultyTag::Standard, InputProfile::GridTap, MemoryConfig { pattern_mode: MemoryPatternMode::DifferenceSpot, grid_rows: 4, grid_cols: 4, item_pool: 8, preview_ms: 2000, start_length: 1, max_mistakes: 2 }),
    entry(102, "Rotated Shape Recall", "Identify matching rotated silhouettes", DifficultyTag::Standard, InputProfile::ChoiceButtons, MemoryConfig { pattern_mode: MemoryPatternMode::RotationMatch, grid_rows: 2, grid_cols: 3, item_pool: 6, preview_ms: 1600, start_length: 10, max_mistakes: 2 }),
];
