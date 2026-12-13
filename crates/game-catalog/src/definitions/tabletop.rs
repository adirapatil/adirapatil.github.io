use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{StaticGameConfig, TabletopConfig, TabletopRuleset};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: TabletopConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::CardsAndDice,
            engine: EngineKind::Tabletop,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Tabletop(cfg),
    }
}

pub const TABLETOP_GAMES: &[GameEntry] = &[
    entry(103, "Klondike Draw-1", "Classic 1-card draw solitaire", DifficultyTag::Casual, InputProfile::CardTapSelect, TabletopConfig { ruleset: TabletopRuleset::KlondikeSolitaire, decks_or_dice: 1, draw_or_rolls: 1, target_score_or_rounds: 52, starting_bankroll: 0, allow_double_or_hold: false }),
    entry(104, "Klondike Draw-3", "Challenging 3-card draw solitaire", DifficultyTag::Hard, InputProfile::CardTapSelect, TabletopConfig { ruleset: TabletopRuleset::KlondikeSolitaire, decks_or_dice: 1, draw_or_rolls: 3, target_score_or_rounds: 52, starting_bankroll: 0, allow_double_or_hold: false }),
    entry(105, "Spider Solitaire 1-Suit", "Complete 8 full descending runs", DifficultyTag::Standard, InputProfile::CardTapSelect, TabletopConfig { ruleset: TabletopRuleset::SpiderOneSuit, decks_or_dice: 2, draw_or_rolls: 10, target_score_or_rounds: 8, starting_bankroll: 0, allow_double_or_hold: false }),
    entry(106, "FreeCell Classic", "Open-information 4-free-cell solitaire", DifficultyTag::Hard, InputProfile::CardTapSelect, TabletopConfig { ruleset: TabletopRuleset::FreeCell, decks_or_dice: 1, draw_or_rolls: 4, target_score_or_rounds: 52, starting_bankroll: 0, allow_double_or_hold: false }),
    entry(107, "Blackjack 21", "4-deck 21 table with 500 starting chips", DifficultyTag::Casual, InputProfile::ChoiceButtons, TabletopConfig { ruleset: TabletopRuleset::Blackjack21, decks_or_dice: 4, draw_or_rolls: 1, target_score_or_rounds: 10, starting_bankroll: 500, allow_double_or_hold: true }),
    entry(108, "Jacks or Better Poker", "5-card draw video poker across 15 hands", DifficultyTag::Standard, InputProfile::ChoiceButtons, TabletopConfig { ruleset: TabletopRuleset::VideoPokerJacks, decks_or_dice: 1, draw_or_rolls: 1, target_score_or_rounds: 15, starting_bankroll: 250, allow_double_or_hold: true }),
    entry(109, "Yahtzee Five-Dice", "Roll & hold 5 dice across 13 categories", DifficultyTag::Standard, InputProfile::ChoiceButtons, TabletopConfig { ruleset: TabletopRuleset::YahtzeeFiveDice, decks_or_dice: 5, draw_or_rolls: 3, target_score_or_rounds: 13, starting_bankroll: 0, allow_double_or_hold: true }),
    entry(110, "Farkle Greed 6-Dice", "Push-your-luck 6-dice race to 5,000 pts", DifficultyTag::Standard, InputProfile::ChoiceButtons, TabletopConfig { ruleset: TabletopRuleset::FarkleDice, decks_or_dice: 6, draw_or_rolls: 99, target_score_or_rounds: 5000, starting_bankroll: 0, allow_double_or_hold: true }),
    entry(111, "Pig Single-Die Duel", "Roll or bank to reach 100 points first", DifficultyTag::Casual, InputProfile::DualAction, TabletopConfig { ruleset: TabletopRuleset::PigGreedyDice, decks_or_dice: 1, draw_or_rolls: 99, target_score_or_rounds: 100, starting_bankroll: 0, allow_double_or_hold: false }),
    entry(112, "High-Low Card Streak", "Predict higher or lower through the deck", DifficultyTag::Casual, InputProfile::DualAction, TabletopConfig { ruleset: TabletopRuleset::HigherLowerStreak, decks_or_dice: 1, draw_or_rolls: 1, target_score_or_rounds: 52, starting_bankroll: 100, allow_double_or_hold: false }),
];
