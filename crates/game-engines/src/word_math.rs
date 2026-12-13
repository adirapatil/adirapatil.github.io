use mini_games_core::{
    DifficultyTag, GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat, InputOutcome,
    MicroGameEngine, RngSource, Seed64, SplitMix64, WordMathSnapshot,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordMathDomain {
    WordGuess5,
    WordGuess6,
    AnagramUnscramble,
    Hangman,
    WordLadder,
    BoggleGrid,
    ArithmeticSprint,
    EquationBalance,
    PrimeHunt,
    FractionCompare,
    BinaryConvert,
    RomanNumerals,
    SequenceNext,
    TypingBurst,
}

#[derive(Debug, Clone, Copy)]
pub struct WordMathConfig {
    pub domain: WordMathDomain,
    pub item_count: u16,
    pub difficulty: DifficultyTag,
    pub time_limit_sec: u16,
    pub hint_budget: u8,
    pub dictionary_or_range: u16,
}

const WORDS_5: &[&str] = &[
    "CRANE", "SLATE", "SPARK", "ORBIT", "QUEST", "PIXEL", "STORM", "FLAME", "BLAZE", "PRISM",
    "DRIFT", "GLOBE", "SWIFT", "TRACK", "VAULT", "CHESS", "LOGIC", "PRIME", "LASER", "COMET",
];

const WORDS_6: &[&str] = &[
    "PLANET", "CIPHER", "PUZZLE", "MATRIX", "BINARY", "VECTOR", "GALAXY", "QUARTZ", "ROCKET",
    "ARCADE", "MEMORY", "SWITCH", "PYTHON", "SYSTEM", "SIGNAL", "WIDGET",
];

pub struct WordMathEngine {
    meta: GameMeta,
    cfg: WordMathConfig,
    rng: SplitMix64,
    target_answer: String,
    prompt_body: String,
    choices: Vec<String>,
    input_buf: String,
    history: Vec<String>,
    solved: u16,
    attempts: u16,
    hints_left: u8,
    time_left_ms: u32,
    score: u32,
    outcome: GameOutcome,
}

impl WordMathEngine {
    pub fn new(meta: GameMeta, cfg: WordMathConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            target_answer: String::new(),
            prompt_body: String::new(),
            choices: Vec::new(),
            input_buf: String::new(),
            history: Vec::new(),
            solved: 0,
            attempts: 0,
            hints_left: cfg.hint_budget,
            time_left_ms: (cfg.time_limit_sec as u32) * 1000,
            score: 0,
            outcome: GameOutcome::InProgress,
        }
    }

    fn next_problem(&mut self) {
        self.input_buf.clear();
        self.choices.clear();
        let max_v = self.cfg.dictionary_or_range.max(12) as usize;
        match self.cfg.domain {
            WordMathDomain::WordGuess5 | WordMathDomain::Hangman | WordMathDomain::WordLadder | WordMathDomain::TypingBurst | WordMathDomain::BoggleGrid => {
                let word = WORDS_5[self.rng.gen_range_usize(WORDS_5.len())];
                self.target_answer = word.to_string();
                self.prompt_body = match self.cfg.domain {
                    WordMathDomain::TypingBurst => format!("Type quickly: {word}"),
                    WordMathDomain::Hangman => format!("Guess the {}-letter word ({} misses left)", word.len(), 6u16.saturating_sub(self.attempts)),
                    _ => format!("Deduce the {}-letter secret word", word.len()),
                };
            }
            WordMathDomain::WordGuess6 => {
                let word = WORDS_6[self.rng.gen_range_usize(WORDS_6.len())];
                self.target_answer = word.to_string();
                self.prompt_body = "Deduce the 6-letter secret word".into();
            }
            WordMathDomain::AnagramUnscramble => {
                let word = WORDS_5[self.rng.gen_range_usize(WORDS_5.len())];
                let mut chars: Vec<char> = word.chars().collect();
                self.rng.shuffle(&mut chars);
                let scrambled: String = chars.into_iter().collect();
                self.target_answer = word.to_string();
                self.prompt_body = format!("Unscramble: {scrambled}");
            }
            WordMathDomain::ArithmeticSprint => {
                let a = (self.rng.gen_range_usize(max_v.min(50)) + 2) as u32;
                let b = (self.rng.gen_range_usize(max_v.min(19)) + 2) as u32;
                if self.cfg.difficulty == DifficultyTag::Hard {
                    self.target_answer = (a * b).to_string();
                    self.prompt_body = format!("{a} × {b} = ?");
                } else {
                    self.target_answer = (a + b).to_string();
                    self.prompt_body = format!("{a} + {b} = ?");
                }
            }
            WordMathDomain::EquationBalance => {
                let a = (self.rng.gen_range_usize(15) + 3) as u32;
                let b = (self.rng.gen_range_usize(9) + 2) as u32;
                let res = a + b;
                self.target_answer = "+".into();
                self.prompt_body = format!("{a} [ ? ] {b} = {res}");
                self.choices = vec!["+".into(), "-".into(), "×".into(), "÷".into()];
            }
            WordMathDomain::PrimeHunt => {
                let n = (self.rng.gen_range_usize(max_v.min(180)) + 5) as u32;
                let is_prime = (2..n).all(|d| n % d != 0);
                self.target_answer = if is_prime { "Prime".into() } else { "Composite".into() };
                self.prompt_body = format!("Is {n} Prime or Composite?");
                self.choices = vec!["Prime".into(), "Composite".into()];
            }
            WordMathDomain::FractionCompare => {
                let a = (self.rng.gen_range_usize(8) + 1) as u32;
                let b = (self.rng.gen_range_usize(8) + 2) as u32;
                let c = (self.rng.gen_range_usize(8) + 1) as u32;
                let d = (self.rng.gen_range_usize(8) + 2) as u32;
                self.target_answer = if a * d >= c * b { "Left".into() } else { "Right".into() };
                self.prompt_body = format!("Which is larger: {a}/{b} or {c}/{d}?");
                self.choices = vec!["Left".into(), "Right".into()];
            }
            WordMathDomain::BinaryConvert => {
                let val = (self.rng.gen_range_usize(63) + 1) as u32;
                self.target_answer = val.to_string();
                self.prompt_body = format!("Convert binary {:06b} to decimal:", val);
            }
            WordMathDomain::RomanNumerals => {
                let pairs = [("XIV", "14"), ("XXVII", "27"), ("XLII", "42"), ("LXIV", "64"), ("XCIX", "99")];
                let (rom, dec) = pairs[self.rng.gen_range_usize(pairs.len())];
                self.target_answer = dec.into();
                self.prompt_body = format!("Decode Roman numeral: {rom}");
            }
            WordMathDomain::SequenceNext => {
                let start = (self.rng.gen_range_usize(12) + 2) as u32;
                let step = (self.rng.gen_range_usize(7) + 2) as u32;
                self.target_answer = (start + step * 4).to_string();
                self.prompt_body = format!(
                    "Next number: {}, {}, {}, {}, ?",
                    start,
                    start + step,
                    start + step * 2,
                    start + step * 3
                );
            }
        }
    }

    fn evaluate_submission(&mut self, answer: &str) -> InputOutcome {
        let normalized = answer.trim().to_uppercase();
        let target = self.target_answer.trim().to_uppercase();
        self.attempts = self.attempts.saturating_add(1);
        if normalized == target {
            self.solved = self.solved.saturating_add(1);
            self.score = self.score.saturating_add(120);
            self.history.push(format!("✓ {normalized}"));
            let goal = if matches!(self.cfg.domain, WordMathDomain::WordGuess5 | WordMathDomain::WordGuess6 | WordMathDomain::Hangman) {
                1
            } else {
                self.cfg.item_count.min(8).max(1)
            };
            if self.solved >= goal {
                self.outcome = GameOutcome::Won { score: self.score + 200, stars: 3 };
            } else {
                self.next_problem();
            }
            InputOutcome::ActionCue("correct")
        } else {
            self.history.push(format!("✗ {normalized}"));
            if matches!(self.cfg.domain, WordMathDomain::WordGuess5 | WordMathDomain::WordGuess6 | WordMathDomain::Hangman)
                && self.attempts >= self.cfg.item_count.max(6)
            {
                self.outcome = GameOutcome::Lost { score: self.score };
            }
            self.input_buf.clear();
            InputOutcome::ActionCue("wrong")
        }
    }
}

impl MicroGameEngine for WordMathEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        self.solved = 0;
        self.attempts = 0;
        self.hints_left = self.cfg.hint_budget;
        self.time_left_ms = (self.cfg.time_limit_sec as u32) * 1000;
        self.score = 0;
        self.history.clear();
        self.outcome = GameOutcome::InProgress;
        self.next_problem();
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        match input {
            GameInput::CharKey(ch) if ch.is_ascii_alphabetic() => {
                if self.input_buf.len() < 12 {
                    self.input_buf.push(ch.to_ascii_uppercase());
                    return InputOutcome::Updated;
                }
                InputOutcome::Ignored
            }
            GameInput::DigitKey(d) if d <= 9 => {
                if self.input_buf.len() < 8 {
                    self.input_buf.push((b'0' + d) as char);
                    return InputOutcome::Updated;
                }
                InputOutcome::Ignored
            }
            GameInput::Backspace => {
                if self.input_buf.pop().is_some() {
                    InputOutcome::Updated
                } else {
                    InputOutcome::Ignored
                }
            }
            GameInput::Submit => {
                if self.input_buf.is_empty() {
                    return InputOutcome::Ignored;
                }
                let ans = self.input_buf.clone();
                self.evaluate_submission(&ans)
            }
            GameInput::LaneTrigger(i) => {
                if let Some(choice) = self.choices.get(i as usize).cloned() {
                    return self.evaluate_submission(&choice);
                }
                InputOutcome::Ignored
            }
            GameInput::PrimaryAction => {
                if let Some(first) = self.choices.first().cloned() {
                    self.evaluate_submission(&first)
                } else {
                    let ans = self.input_buf.clone();
                    if ans.is_empty() { InputOutcome::Ignored } else { self.evaluate_submission(&ans) }
                }
            }
            GameInput::SecondaryAction => {
                if let Some(second) = self.choices.get(1).cloned() {
                    self.evaluate_submission(&second)
                } else {
                    InputOutcome::Ignored
                }
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, dt_ms: u32) {
        if self.outcome != GameOutcome::InProgress || self.cfg.time_limit_sec == 0 {
            return;
        }
        self.time_left_ms = self.time_left_ms.saturating_sub(dt_ms);
        if self.time_left_ms == 0 {
            self.outcome = if self.solved > 0 {
                GameOutcome::Won { score: self.score, stars: 2 }
            } else {
                GameOutcome::Lost { score: self.score }
            };
        }
    }

    fn snapshot(&self) -> GameStateSnapshot {
        GameStateSnapshot::WordMath(WordMathSnapshot {
            prompt_title: self.meta.title.into(),
            prompt_body: self.prompt_body.clone(),
            history_rows: self.history.iter().rev().take(6).cloned().collect(),
            current_input: self.input_buf.clone(),
            choices: self.choices.clone(),
            solved: self.solved,
            target_count: self.cfg.item_count,
            hints_left: self.hints_left,
        })
    }

    fn outcome(&self) -> GameOutcome {
        self.outcome
    }

    fn score(&self) -> u32 {
        self.score
    }

    fn hud_stats(&self) -> Vec<HudStat> {
        let mut s = vec![
            HudStat { label: "Score", value: self.score.to_string() },
            HudStat { label: "Solved", value: format!("{}/{}", self.solved, self.cfg.item_count) },
        ];
        if self.cfg.time_limit_sec > 0 {
            s.push(HudStat { label: "Time", value: format!("{}s", (self.time_left_ms + 999) / 1000) });
        }
        s
    }
}
