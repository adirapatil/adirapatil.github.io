use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{FirstPlayerRule, StaticGameConfig, StrategyConfig, StrategyRuleset};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: StrategyConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::BoardStrategy,
            engine: EngineKind::Strategy,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Strategy(cfg),
    }
}

pub const STRATEGY_GAMES: &[GameEntry] = &[
    entry(73, "Tic-Tac-Toe 3x3", "Classic 3-in-a-row vs bounded AI", DifficultyTag::Casual, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::TicTacToe, board_rows: 3, board_cols: 3, win_k_in_row: 3, ai_depth: 6, misere_mode: false, first_player_rule: FirstPlayerRule::Alternating }),
    entry(74, "Misere Tic-Tac-Toe", "Avoid completing 3-in-a-row!", DifficultyTag::Standard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::TicTacToe, board_rows: 3, board_cols: 3, win_k_in_row: 3, ai_depth: 6, misere_mode: true, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(75, "Wild 4x4 Tic-Tac-Toe", "4-in-a-row tactical 4x4 grid", DifficultyTag::Standard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::TicTacToe, board_rows: 4, board_cols: 4, win_k_in_row: 4, ai_depth: 4, misere_mode: false, first_player_rule: FirstPlayerRule::Alternating }),
    entry(76, "Connect Four", "Gravity drop 4-in-a-row on 6x7", DifficultyTag::Standard, InputProfile::ColumnTap, StrategyConfig { ruleset: StrategyRuleset::ConnectLine, board_rows: 6, board_cols: 7, win_k_in_row: 4, ai_depth: 5, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(77, "Connect Five Giant", "Expanded 7x9 Connect Five board", DifficultyTag::Hard, InputProfile::ColumnTap, StrategyConfig { ruleset: StrategyRuleset::ConnectLine, board_rows: 7, board_cols: 9, win_k_in_row: 5, ai_depth: 4, misere_mode: false, first_player_rule: FirstPlayerRule::Alternating }),
    entry(78, "Reversi 8x8", "Outflank and flip opponent discs on 8x8", DifficultyTag::Hard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::ReversiOthello, board_rows: 8, board_cols: 8, win_k_in_row: 0, ai_depth: 4, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(79, "Mini Reversi 6x6", "Fast-paced 6x6 Reversi duel", DifficultyTag::Standard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::ReversiOthello, board_rows: 6, board_cols: 6, win_k_in_row: 0, ai_depth: 5, misere_mode: false, first_player_rule: FirstPlayerRule::Alternating }),
    entry(80, "American Checkers", "Diagonal captures and kings on 8x8", DifficultyTag::Hard, InputProfile::GridSelectMove, StrategyConfig { ruleset: StrategyRuleset::Checkers, board_rows: 8, board_cols: 8, win_k_in_row: 0, ai_depth: 5, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(81, "Nim Heap Piles", "Classic [1,3,5,7] mathematical heap game", DifficultyTag::Standard, InputProfile::ChoiceButtons, StrategyConfig { ruleset: StrategyRuleset::NimTakeaway, board_rows: 1, board_cols: 4, win_k_in_row: 0, ai_depth: 6, misere_mode: false, first_player_rule: FirstPlayerRule::RandomCoin }),
    entry(82, "Misere Nim", "Force AI to take the final stone", DifficultyTag::Hard, InputProfile::ChoiceButtons, StrategyConfig { ruleset: StrategyRuleset::NimTakeaway, board_rows: 1, board_cols: 4, win_k_in_row: 0, ai_depth: 6, misere_mode: true, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(83, "Mancala Kalah", "Sow seeds across 2x6 pits for captures", DifficultyTag::Standard, InputProfile::ColumnTap, StrategyConfig { ruleset: StrategyRuleset::MancalaSowing, board_rows: 2, board_cols: 6, win_k_in_row: 0, ai_depth: 5, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(84, "Dots & Boxes 4x4", "Claim box edges and chain combos", DifficultyTag::Standard, InputProfile::EdgeTap, StrategyConfig { ruleset: StrategyRuleset::DotsAndBoxes, board_rows: 4, board_cols: 4, win_k_in_row: 0, ai_depth: 4, misere_mode: false, first_player_rule: FirstPlayerRule::Alternating }),
    entry(85, "Gomoku Five-in-Row", "11x11 open-board five-in-a-row", DifficultyTag::Expert, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::Gomoku5, board_rows: 11, board_cols: 11, win_k_in_row: 5, ai_depth: 3, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(86, "Hex Bridge 7x7", "Link opposite borders across a 7x7 hex grid", DifficultyTag::Hard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::HexConnect, board_rows: 7, board_cols: 7, win_k_in_row: 0, ai_depth: 3, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(87, "Chocolate Chomp", "Bite the 5x7 bar without eating the poison corner", DifficultyTag::Standard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::ChompGrid, board_rows: 5, board_cols: 7, win_k_in_row: 0, ai_depth: 5, misere_mode: true, first_player_rule: FirstPlayerRule::HumanFirst }),
    entry(88, "Fleet Salvo 8x8", "Hunt & sink the hidden AI fleet on 8x8", DifficultyTag::Standard, InputProfile::GridTap, StrategyConfig { ruleset: StrategyRuleset::BattleshipSalvo, board_rows: 8, board_cols: 8, win_k_in_row: 0, ai_depth: 3, misere_mode: false, first_player_rule: FirstPlayerRule::HumanFirst }),
];
