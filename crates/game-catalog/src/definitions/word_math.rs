use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{StaticGameConfig, WordMathConfig, WordMathDomain};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: WordMathConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::WordAndMath,
            engine: EngineKind::WordMath,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::WordMath(cfg),
    }
}

pub const WORD_MATH_GAMES: &[GameEntry] = &[
    entry(55, "5-Letter Word Guess", "Deduce a 5-letter word in 6 tries", DifficultyTag::Standard, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::WordGuess5, item_count: 6, difficulty: DifficultyTag::Standard, time_limit_sec: 0, hint_budget: 0, dictionary_or_range: 2500 }),
    entry(56, "6-Letter Word Challenge", "Hard 6-letter word deduction with 1 hint", DifficultyTag::Hard, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::WordGuess6, item_count: 6, difficulty: DifficultyTag::Hard, time_limit_sec: 0, hint_budget: 1, dictionary_or_range: 3500 }),
    entry(57, "Anagram Scramble", "Unscramble 10 jumbled words in 90s", DifficultyTag::Standard, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::AnagramUnscramble, item_count: 10, difficulty: DifficultyTag::Standard, time_limit_sec: 90, hint_budget: 2, dictionary_or_range: 2000 }),
    entry(58, "Speed Anagram 60s", "Rapid-fire 20-word scramble in 60s", DifficultyTag::Hard, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::AnagramUnscramble, item_count: 20, difficulty: DifficultyTag::Hard, time_limit_sec: 60, hint_budget: 0, dictionary_or_range: 3000 }),
    entry(59, "Classic Hangman", "Reveal the secret word within 6 misses", DifficultyTag::Casual, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::Hangman, item_count: 6, difficulty: DifficultyTag::Standard, time_limit_sec: 0, hint_budget: 1, dictionary_or_range: 3000 }),
    entry(60, "Word Ladder 4-Letter", "Morph one letter per step across 8 hops", DifficultyTag::Standard, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::WordLadder, item_count: 8, difficulty: DifficultyTag::Standard, time_limit_sec: 0, hint_budget: 2, dictionary_or_range: 1500 }),
    entry(61, "4x4 Letter Hunt", "Trace 15 connected words in 2 minutes", DifficultyTag::Standard, InputProfile::GridDrag, WordMathConfig { domain: WordMathDomain::BoggleGrid, item_count: 15, difficulty: DifficultyTag::Standard, time_limit_sec: 120, hint_budget: 1, dictionary_or_range: 5000 }),
    entry(62, "Mental Math 60s", "Solve 30 quick arithmetic problems", DifficultyTag::Standard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::ArithmeticSprint, item_count: 30, difficulty: DifficultyTag::Standard, time_limit_sec: 60, hint_budget: 0, dictionary_or_range: 50 }),
    entry(63, "Rapid Multiplication", "25 high-speed times-table challenges", DifficultyTag::Hard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::ArithmeticSprint, item_count: 25, difficulty: DifficultyTag::Hard, time_limit_sec: 45, hint_budget: 0, dictionary_or_range: 19 }),
    entry(64, "Missing Operator", "Pick the right operator to balance 15 equations", DifficultyTag::Standard, InputProfile::Lane4Tap, WordMathConfig { domain: WordMathDomain::EquationBalance, item_count: 15, difficulty: DifficultyTag::Standard, time_limit_sec: 90, hint_budget: 1, dictionary_or_range: 100 }),
    entry(65, "Target 24 Solver", "Combine four numbers to reach 24", DifficultyTag::Hard, InputProfile::ChoiceButtons, WordMathConfig { domain: WordMathDomain::EquationBalance, item_count: 8, difficulty: DifficultyTag::Hard, time_limit_sec: 0, hint_budget: 2, dictionary_or_range: 13 }),
    entry(66, "Prime or Composite", "Classify 25 numbers in 45 seconds", DifficultyTag::Standard, InputProfile::DualAction, WordMathConfig { domain: WordMathDomain::PrimeHunt, item_count: 25, difficulty: DifficultyTag::Standard, time_limit_sec: 45, hint_budget: 0, dictionary_or_range: 200 }),
    entry(67, "Factor Pair Finder", "Identify factor pairs up to 144", DifficultyTag::Hard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::PrimeHunt, item_count: 15, difficulty: DifficultyTag::Hard, time_limit_sec: 60, hint_budget: 1, dictionary_or_range: 144 }),
    entry(68, "Fraction Showdown", "Pick the larger fraction across 20 duels", DifficultyTag::Standard, InputProfile::DualAction, WordMathConfig { domain: WordMathDomain::FractionCompare, item_count: 20, difficulty: DifficultyTag::Standard, time_limit_sec: 60, hint_budget: 0, dictionary_or_range: 16 }),
    entry(69, "Binary-to-Decimal Sprint", "Convert 15 8-bit binary bytes fast", DifficultyTag::Standard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::BinaryConvert, item_count: 15, difficulty: DifficultyTag::Standard, time_limit_sec: 75, hint_budget: 1, dictionary_or_range: 255 }),
    entry(70, "Hex & Roman Decoder", "Decode 15 Roman & hex numerals", DifficultyTag::Hard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::RomanNumerals, item_count: 15, difficulty: DifficultyTag::Hard, time_limit_sec: 90, hint_budget: 1, dictionary_or_range: 3999 }),
    entry(71, "Number Pattern Next", "Predict the next term in 12 series", DifficultyTag::Standard, InputProfile::Numpad, WordMathConfig { domain: WordMathDomain::SequenceNext, item_count: 12, difficulty: DifficultyTag::Standard, time_limit_sec: 0, hint_budget: 2, dictionary_or_range: 500 }),
    entry(72, "Typing Speed Burst", "Type 15 rapid word prompts in 60s", DifficultyTag::Casual, InputProfile::Qwerty, WordMathConfig { domain: WordMathDomain::TypingBurst, item_count: 15, difficulty: DifficultyTag::Standard, time_limit_sec: 60, hint_budget: 0, dictionary_or_range: 2500 }),
];
