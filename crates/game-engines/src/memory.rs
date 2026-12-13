use mini_games_core::{
    GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat, InputOutcome, MemorySnapshot,
    MicroGameEngine, RngSource, Seed64, SplitMix64,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPatternMode {
    PairFlip,
    TripletFlip,
    SimonSequence,
    MatrixRecall,
    OrderTap,
    SymbolStreamNBack,
    PathTrace,
    DifferenceSpot,
    RotationMatch,
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryConfig {
    pub pattern_mode: MemoryPatternMode,
    pub grid_rows: u8,
    pub grid_cols: u8,
    pub item_pool: u8,
    pub preview_ms: u16,
    pub start_length: u8,
    pub max_mistakes: u8,
}

const SYMBOLS: &[&str] = &[
    "★", "♦", "♣", "♠", "▲", "●", "◆", "☀", "☾", "⚡", "❄", "🔥", "🍀", "🎵", "🚀", "💎", "🎯", "🎲",
];

pub struct MemoryEngine {
    meta: GameMeta,
    cfg: MemoryConfig,
    rng: SplitMix64,
    cards: Vec<u8>,
    matched: Vec<bool>,
    open: Vec<usize>,
    sequence: Vec<u8>,
    seq_cursor: usize,
    preview_remaining_ms: u32,
    round: u16,
    mistakes: u8,
    score: u32,
    outcome: GameOutcome,
}

impl MemoryEngine {
    pub fn new(meta: GameMeta, cfg: MemoryConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            cards: Vec::new(),
            matched: Vec::new(),
            open: Vec::new(),
            sequence: Vec::new(),
            seq_cursor: 0,
            preview_remaining_ms: 0,
            round: 1,
            mistakes: 0,
            score: 0,
            outcome: GameOutcome::InProgress,
        }
    }

    fn record_mistake(&mut self) {
        self.mistakes = self.mistakes.saturating_add(1);
        if self.mistakes > self.cfg.max_mistakes {
            self.outcome = GameOutcome::Lost { score: self.score };
        }
    }
}

impl MicroGameEngine for MemoryEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        let len = (self.cfg.grid_rows as usize) * (self.cfg.grid_cols as usize);
        self.cards = Vec::with_capacity(len);
        let pool = (self.cfg.item_pool.max(2) as usize).min(SYMBOLS.len());
        let group = if self.cfg.pattern_mode == MemoryPatternMode::TripletFlip { 3 } else { 2 };
        for i in 0..len {
            self.cards.push(((i / group) % pool) as u8);
        }
        self.rng.shuffle(&mut self.cards);
        self.matched = vec![false; len];
        self.open.clear();
        self.sequence.clear();
        for _ in 0..self.cfg.start_length.max(3) {
            self.sequence.push(self.rng.gen_range_usize(pool) as u8);
        }
        self.seq_cursor = 0;
        self.preview_remaining_ms = self.cfg.preview_ms as u32;
        self.round = 1;
        self.mistakes = 0;
        self.score = 0;
        self.outcome = GameOutcome::InProgress;
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        if self.preview_remaining_ms > 0 {
            self.preview_remaining_ms = 0;
        }
        match input {
            GameInput::LaneTrigger(_) | GameInput::PrimaryAction | GameInput::SecondaryAction => {
                let pick = match input {
                    GameInput::LaneTrigger(l) => l,
                    GameInput::PrimaryAction => 0,
                    GameInput::SecondaryAction => 1,
                    _ => 0,
                };
                if let Some(&expected) = self.sequence.get(self.seq_cursor) {
                    if pick % self.cfg.item_pool.max(2) == expected % self.cfg.item_pool.max(2) {
                        self.seq_cursor += 1;
                        self.score = self.score.saturating_add(80);
                        if self.seq_cursor >= self.sequence.len() {
                            self.round = self.round.saturating_add(1);
                            if self.round > 5 {
                                self.outcome = GameOutcome::Won { score: self.score + 300, stars: 3 };
                            } else {
                                let next = self.rng.gen_range_usize(self.cfg.item_pool.max(2) as usize) as u8;
                                self.sequence.push(next);
                                self.seq_cursor = 0;
                            }
                        }
                        return InputOutcome::ActionCue("match");
                    } else {
                        self.record_mistake();
                        return InputOutcome::ActionCue("miss");
                    }
                }
                InputOutcome::Ignored
            }
            GameInput::GridCellTap { row, col, .. } => {
                if row >= self.cfg.grid_rows || col >= self.cfg.grid_cols {
                    return InputOutcome::Ignored;
                }
                let idx = (row as usize) * (self.cfg.grid_cols as usize) + (col as usize);
                if self.matched[idx] || self.open.contains(&idx) {
                    return InputOutcome::Ignored;
                }
                self.open.push(idx);
                let needed = if self.cfg.pattern_mode == MemoryPatternMode::TripletFlip { 3 } else { 2 };
                if self.open.len() >= needed {
                    let first = self.cards[self.open[0]];
                    if self.open.iter().all(|&i| self.cards[i] == first) {
                        for &i in &self.open {
                            self.matched[i] = true;
                        }
                        self.score = self.score.saturating_add(120);
                        self.open.clear();
                        if self.matched.iter().all(|&m| m) {
                            self.outcome = GameOutcome::Won { score: self.score + 300, stars: 3 };
                        }
                        return InputOutcome::ActionCue("match");
                    } else {
                        self.open.clear();
                        self.record_mistake();
                        return InputOutcome::ActionCue("miss");
                    }
                }
                InputOutcome::Updated
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, dt_ms: u32) {
        if self.preview_remaining_ms > 0 {
            self.preview_remaining_ms = self.preview_remaining_ms.saturating_sub(dt_ms);
        }
    }

    fn snapshot(&self) -> GameStateSnapshot {
        let cards = self
            .cards
            .iter()
            .map(|&v| SYMBOLS[(v as usize) % SYMBOLS.len()].to_string())
            .collect();
        let revealed = (0..self.cards.len())
            .map(|i| self.preview_remaining_ms > 0 || self.matched[i] || self.open.contains(&i))
            .collect();
        let highlighted = if matches!(self.cfg.pattern_mode, MemoryPatternMode::SimonSequence) {
            self.sequence.get(self.seq_cursor).map(|&v| v as usize)
        } else {
            None
        };
        GameStateSnapshot::Memory(MemorySnapshot {
            rows: self.cfg.grid_rows,
            cols: self.cfg.grid_cols,
            cards,
            revealed,
            highlighted,
            phase_label: if self.preview_remaining_ms > 0 {
                "Memorize Pattern...".into()
            } else {
                format!("Recall Round {}", self.round)
            },
            round: self.round,
            mistakes: self.mistakes,
            max_mistakes: self.cfg.max_mistakes,
        })
    }

    fn outcome(&self) -> GameOutcome {
        self.outcome
    }

    fn score(&self) -> u32 {
        self.score
    }

    fn hud_stats(&self) -> Vec<HudStat> {
        vec![
            HudStat { label: "Score", value: self.score.to_string() },
            HudStat { label: "Round", value: self.round.to_string() },
            HudStat { label: "Mistakes", value: format!("{}/{}", self.mistakes, self.cfg.max_mistakes) },
        ]
    }
}
