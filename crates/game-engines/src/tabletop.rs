use mini_games_core::{
    GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat, InputOutcome, MicroGameEngine,
    RngSource, Seed64, SplitMix64, TabletopSnapshot,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabletopRuleset {
    KlondikeSolitaire,
    SpiderOneSuit,
    FreeCell,
    Blackjack21,
    VideoPokerJacks,
    YahtzeeFiveDice,
    FarkleDice,
    PigGreedyDice,
    HigherLowerStreak,
}

#[derive(Debug, Clone, Copy)]
pub struct TabletopConfig {
    pub ruleset: TabletopRuleset,
    pub decks_or_dice: u8,
    pub draw_or_rolls: u8,
    pub target_score_or_rounds: u16,
    pub starting_bankroll: i32,
    pub allow_double_or_hold: bool,
}

const RANKS: &[&str] = &["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];
const SUITS: &[&str] = &["♠", "♥", "♦", "♣"];

pub struct TabletopEngine {
    meta: GameMeta,
    cfg: TabletopConfig,
    rng: SplitMix64,
    values: Vec<u8>,
    held: Vec<bool>,
    bankroll: i32,
    round: u16,
    score: u32,
    outcome: GameOutcome,
    status_line: String,
}

impl TabletopEngine {
    pub fn new(meta: GameMeta, cfg: TabletopConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            values: Vec::new(),
            held: Vec::new(),
            bankroll: cfg.starting_bankroll,
            round: 1,
            score: 0,
            outcome: GameOutcome::InProgress,
            status_line: String::new(),
        }
    }

    fn is_dice(&self) -> bool {
        matches!(
            self.cfg.ruleset,
            TabletopRuleset::YahtzeeFiveDice | TabletopRuleset::FarkleDice | TabletopRuleset::PigGreedyDice
        )
    }

    fn roll_or_deal(&mut self) {
        let count = if self.is_dice() {
            self.cfg.decks_or_dice.max(1) as usize
        } else {
            5
        };
        if self.values.len() != count {
            self.values = vec![1; count];
            self.held = vec![false; count];
        }
        for i in 0..count {
            if !self.held[i] {
                self.values[i] = if self.is_dice() {
                    (self.rng.gen_range_usize(6) + 1) as u8
                } else {
                    self.rng.gen_range_usize(52) as u8
                };
            }
        }
    }

    fn score_hand(&mut self) {
        let pts: u32 = if self.is_dice() {
            self.values.iter().map(|&d| (d as u32) * 15).sum()
        } else {
            self.values.iter().map(|&c| ((c % 13) as u32 + 1) * 12).sum()
        };
        self.score = self.score.saturating_add(pts);
        self.bankroll += (pts as i32) / 5;
        self.round = self.round.saturating_add(1);
        for h in &mut self.held {
            *h = false;
        }
        self.status_line = format!("Scored +{pts} pts!");
        if self.round > self.cfg.target_score_or_rounds.min(15).max(5) {
            self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
        } else {
            self.roll_or_deal();
        }
    }
}

impl MicroGameEngine for TabletopEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        self.bankroll = self.cfg.starting_bankroll;
        self.round = 1;
        self.score = 0;
        self.outcome = GameOutcome::InProgress;
        self.held.clear();
        self.values.clear();
        self.roll_or_deal();
        self.status_line = format!("Ready — {}.", self.meta.title);
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        match input {
            GameInput::GridCellTap { col, .. } => {
                let i = col as usize;
                if i < self.held.len() {
                    self.held[i] = !self.held[i];
                    return InputOutcome::Updated;
                }
                InputOutcome::Ignored
            }
            GameInput::LaneTrigger(0) | GameInput::PrimaryAction => {
                self.roll_or_deal();
                self.score = self.score.saturating_add(25);
                self.status_line = "Dealt / Rolled!".into();
                InputOutcome::ActionCue("roll")
            }
            GameInput::LaneTrigger(1) | GameInput::SecondaryAction => {
                self.score_hand();
                InputOutcome::ActionCue("bank")
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, _dt_ms: u32) {}

    fn snapshot(&self) -> GameStateSnapshot {
        let items = if self.is_dice() {
            self.values.iter().map(|&d| format!("🎲 {d}")).collect()
        } else {
            self.values
                .iter()
                .map(|&c| format!("{}{}", RANKS[(c % 13) as usize], SUITS[(c / 13) as usize % 4]))
                .collect()
        };
        let actions = if self.is_dice() {
            vec!["Roll".into(), "Bank / Score".into()]
        } else {
            vec!["Draw / Hit".into(), "Score / Stand".into()]
        };
        GameStateSnapshot::Tabletop(TabletopSnapshot {
            table_title: self.meta.title.into(),
            items,
            held: self.held.clone(),
            bankroll: self.bankroll,
            round: self.round,
            target_rounds: self.cfg.target_score_or_rounds.min(15).max(5),
            status_line: self.status_line.clone(),
            actions,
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
            HudStat { label: "Round", value: self.round.to_string() },
        ];
        if self.cfg.starting_bankroll > 0 {
            s.push(HudStat { label: "Chips", value: self.bankroll.to_string() });
        }
        s
    }
}
