use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{GridConfig, GridConstraint, GridRuleMode, GridSeedPreset, StaticGameConfig};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: GridConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::GridPuzzle,
            engine: EngineKind::Grid,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Grid(cfg),
    }
}

pub const GRID_GAMES: &[GameEntry] = &[
    entry(1, "Minesweeper Classic", "9x9 minefield with 10 hidden mines", DifficultyTag::Standard, InputProfile::GridTapFlag, GridConfig { rule_mode: GridRuleMode::Minefield, rows: 9, cols: 9, palette_or_symbols: 10, win_target: 71, constraint_mode: GridConstraint::ZeroMistakes, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(2, "Minesweeper Expert", "16x30 expert minefield with 99 mines", DifficultyTag::Expert, InputProfile::GridTapFlag, GridConfig { rule_mode: GridRuleMode::Minefield, rows: 16, cols: 30, palette_or_symbols: 99, win_target: 381, constraint_mode: GridConstraint::ZeroMistakes, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(3, "2048 Classic", "Slide & merge powers of two on 4x4", DifficultyTag::Standard, InputProfile::DPad4, GridConfig { rule_mode: GridRuleMode::Sliding2048, rows: 4, cols: 4, palette_or_symbols: 11, win_target: 2048, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(4, "4096 Mega Grid", "5x5 exponential tile merge challenge", DifficultyTag::Hard, InputProfile::DPad4, GridConfig { rule_mode: GridRuleMode::Sliding2048, rows: 5, cols: 5, palette_or_symbols: 12, win_target: 4096, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(5, "15-Puzzle Slide", "Classic 4x4 ordered sliding tiles", DifficultyTag::Casual, InputProfile::DPadOrGridTap, GridConfig { rule_mode: GridRuleMode::SlidingTile, rows: 4, cols: 4, palette_or_symbols: 15, win_target: 15, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(6, "24-Puzzle Slide", "5x5 sliding tile puzzle in 250 moves", DifficultyTag::Hard, InputProfile::DPadOrGridTap, GridConfig { rule_mode: GridRuleMode::SlidingTile, rows: 5, cols: 5, palette_or_symbols: 24, win_target: 24, constraint_mode: GridConstraint::MoveLimit(250), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(7, "Lights Out 5x5", "Toggle cross-neighbors to extinguish all lights", DifficultyTag::Standard, InputProfile::GridTap, GridConfig { rule_mode: GridRuleMode::LightsToggle, rows: 5, cols: 5, palette_or_symbols: 2, win_target: 0, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(8, "Lights Out 7x7", "Extended 7x7 toggle matrix in 45 moves", DifficultyTag::Hard, InputProfile::GridTap, GridConfig { rule_mode: GridRuleMode::LightsToggle, rows: 7, cols: 7, palette_or_symbols: 2, win_target: 0, constraint_mode: GridConstraint::MoveLimit(45), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(9, "Mini Sudoku 6x6", "Compact 6x6 digit logic board", DifficultyTag::Casual, InputProfile::GridTapNumpad, GridConfig { rule_mode: GridRuleMode::SudokuFill, rows: 6, cols: 6, palette_or_symbols: 6, win_target: 36, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(10, "Classic Sudoku 9x9", "Full 9x9 deductive number grid", DifficultyTag::Hard, InputProfile::GridTapNumpad, GridConfig { rule_mode: GridRuleMode::SudokuFill, rows: 9, cols: 9, palette_or_symbols: 9, win_target: 81, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(11, "Nonogram 8x8", "8x8 picture-logic grid deduction", DifficultyTag::Standard, InputProfile::GridTapFlag, GridConfig { rule_mode: GridRuleMode::Nonogram, rows: 8, cols: 8, palette_or_symbols: 2, win_target: 100, constraint_mode: GridConstraint::ZeroMistakes, wrap_edges: false, seed_preset: GridSeedPreset::ProgressiveLevel }),
    entry(12, "Nonogram 12x12", "12x12 detailed pixel nonogram", DifficultyTag::Hard, InputProfile::GridTapFlag, GridConfig { rule_mode: GridRuleMode::Nonogram, rows: 12, cols: 12, palette_or_symbols: 2, win_target: 100, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::ProgressiveLevel }),
    entry(13, "Flood-It 14x14", "Unify a 6-color 14x14 board in 25 moves", DifficultyTag::Standard, InputProfile::PaletteTap, GridConfig { rule_mode: GridRuleMode::FloodFill, rows: 14, cols: 14, palette_or_symbols: 6, win_target: 196, constraint_mode: GridConstraint::MoveLimit(25), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(14, "Flood-It Blitz", "10x10 5-color flood race in 60 seconds", DifficultyTag::Standard, InputProfile::PaletteTap, GridConfig { rule_mode: GridRuleMode::FloodFill, rows: 10, cols: 10, palette_or_symbols: 5, win_target: 100, constraint_mode: GridConstraint::TimeLimitSec(60), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(15, "Match-3 Gem Cascade", "Swap gems on 8x8 to score 2,500 in 30 moves", DifficultyTag::Casual, InputProfile::GridSwap, GridConfig { rule_mode: GridRuleMode::LineMatch, rows: 8, cols: 8, palette_or_symbols: 6, win_target: 2500, constraint_mode: GridConstraint::MoveLimit(30), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(16, "Tetra-Color Match", "9x7 4-color cascade sprint in 90s", DifficultyTag::Standard, InputProfile::GridSwap, GridConfig { rule_mode: GridRuleMode::LineMatch, rows: 9, cols: 7, palette_or_symbols: 4, win_target: 4000, constraint_mode: GridConstraint::TimeLimitSec(90), wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(17, "Pipe Flow 6x6", "Rotate 6x6 pipe tiles into one closed circuit", DifficultyTag::Standard, InputProfile::GridTap, GridConfig { rule_mode: GridRuleMode::PipeRotate, rows: 6, cols: 6, palette_or_symbols: 4, win_target: 1, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(18, "Sokoban Crate Yard", "Push 4 warehouse crates onto dock pads", DifficultyTag::Hard, InputProfile::DPad4, GridConfig { rule_mode: GridRuleMode::SokobanPush, rows: 8, cols: 8, palette_or_symbols: 4, win_target: 4, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::ProgressiveLevel }),
    entry(19, "Number Link Connect", "Connect 6 matching endpoint pairs without crossing", DifficultyTag::Standard, InputProfile::GridDrag, GridConfig { rule_mode: GridRuleMode::PathConnect, rows: 7, cols: 7, palette_or_symbols: 6, win_target: 6, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
    entry(20, "Pentomino Block Fit", "Place & rotate polyomino pieces on 10x10", DifficultyTag::Standard, InputProfile::GridTapRotate, GridConfig { rule_mode: GridRuleMode::BlockFit, rows: 10, cols: 10, palette_or_symbols: 8, win_target: 1500, constraint_mode: GridConstraint::None, wrap_edges: false, seed_preset: GridSeedPreset::RandomSolvable }),
];
