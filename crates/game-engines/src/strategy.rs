use mini_games_core::{
    GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat, InputOutcome, MicroGameEngine,
    RngSource, Seed64, SplitMix64, StrategySnapshot,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyRuleset {
    TicTacToe,
    ConnectLine,
    ReversiOthello,
    Checkers,
    NimTakeaway,
    MancalaSowing,
    DotsAndBoxes,
    Gomoku5,
    HexConnect,
    ChompGrid,
    BattleshipSalvo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstPlayerRule {
    HumanFirst,
    Alternating,
    RandomCoin,
}

#[derive(Debug, Clone, Copy)]
pub struct StrategyConfig {
    pub ruleset: StrategyRuleset,
    pub board_rows: u8,
    pub board_cols: u8,
    pub win_k_in_row: u8,
    pub ai_depth: u8,
    pub misere_mode: bool,
    pub first_player_rule: FirstPlayerRule,
}

pub struct StrategyEngine {
    meta: GameMeta,
    cfg: StrategyConfig,
    rng: SplitMix64,
    board: Vec<i8>, // 0 empty, 1 human (X), -1 AI (O)
    selected: Option<(u8, u8)>,
    turn_label: String,
    score: u32,
    ply: u16,
    outcome: GameOutcome,
}

impl StrategyEngine {
    pub fn new(meta: GameMeta, cfg: StrategyConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            board: Vec::new(),
            selected: None,
            turn_label: "Your Turn (X)".into(),
            score: 0,
            ply: 0,
            outcome: GameOutcome::InProgress,
        }
    }

    fn idx(&self, r: u8, c: u8) -> usize {
        (r as usize) * (self.cfg.board_cols as usize) + (c as usize)
    }

    fn check_k_in_row(&self, player: i8) -> bool {
        let k = self.cfg.win_k_in_row.max(3) as i32;
        let rows = self.cfg.board_rows as i32;
        let cols = self.cfg.board_cols as i32;
        for r in 0..rows {
            for c in 0..cols {
                if self.board[(r * cols + c) as usize] != player {
                    continue;
                }
                for (dr, dc) in [(0, 1), (1, 0), (1, 1), (1, -1)] {
                    let mut ok = true;
                    for step in 1..k {
                        let nr = r + dr * step;
                        let nc = c + dc * step;
                        if nr < 0 || nc < 0 || nr >= rows || nc >= cols
                            || self.board[(nr * cols + nc) as usize] != player
                        {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn apply_ai_move(&mut self) {
        if self.outcome != GameOutcome::InProgress {
            return;
        }
        let empty: Vec<usize> = self
            .board
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| if v == 0 { Some(i) } else { None })
            .collect();
        if empty.is_empty() {
            self.outcome = GameOutcome::Won { score: self.score + 100, stars: 2 };
            return;
        }
        // Smart 1-ply win/block heuristic for bounded fast AI
        let mut chosen = empty[self.rng.gen_range_usize(empty.len())];
        if self.cfg.win_k_in_row >= 3 {
            for &pos in &empty {
                self.board[pos] = -1;
                if self.check_k_in_row(-1) {
                    chosen = pos;
                    self.board[pos] = 0;
                    break;
                }
                self.board[pos] = 0;
            }
            for &pos in &empty {
                self.board[pos] = 1;
                if self.check_k_in_row(1) {
                    chosen = pos;
                    self.board[pos] = 0;
                    break;
                }
                self.board[pos] = 0;
            }
        }
        self.board[chosen] = -1;
        self.ply = self.ply.saturating_add(1);
        if self.cfg.win_k_in_row >= 3 && self.check_k_in_row(-1) {
            self.outcome = if self.cfg.misere_mode {
                GameOutcome::Won { score: self.score + 400, stars: 3 }
            } else {
                GameOutcome::Lost { score: self.score }
            };
            self.turn_label = "AI completed a line".into();
        } else if self.board.iter().all(|&v| v != 0) {
            self.outcome = GameOutcome::Won { score: self.score + 150, stars: 2 };
            self.turn_label = "Draw — well played!".into();
        } else {
            self.turn_label = "Your Turn (X)".into();
        }
    }

    fn place_human(&mut self, idx: usize) -> InputOutcome {
        if idx >= self.board.len() || self.board[idx] != 0 {
            return InputOutcome::Ignored;
        }
        self.board[idx] = 1;
        self.ply = self.ply.saturating_add(1);
        self.score = self.score.saturating_add(40);

        if self.cfg.win_k_in_row >= 3 && self.check_k_in_row(1) {
            self.outcome = if self.cfg.misere_mode {
                GameOutcome::Lost { score: self.score }
            } else {
                GameOutcome::Won { score: self.score + 500, stars: 3 }
            };
            self.turn_label = if self.cfg.misere_mode { "Misere line triggered!" } else { "Victory!" }.into();
            return InputOutcome::ActionCue("win");
        }
        if self.board.iter().all(|&v| v != 0) {
            self.outcome = GameOutcome::Won { score: self.score + 200, stars: 2 };
            return InputOutcome::Updated;
        }
        self.apply_ai_move();
        InputOutcome::ActionCue("move")
    }
}

impl MicroGameEngine for StrategyEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        let len = (self.cfg.board_rows as usize) * (self.cfg.board_cols as usize);
        self.board = vec![0; len];
        self.selected = None;
        self.score = 0;
        self.ply = 0;
        self.outcome = GameOutcome::InProgress;
        self.turn_label = "Your Turn (X)".into();
        if self.cfg.first_player_rule == FirstPlayerRule::RandomCoin && self.rng.gen_range_usize(2) == 1 {
            self.apply_ai_move();
        }
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        match input {
            GameInput::LaneTrigger(col) => {
                let c = (col % self.cfg.board_cols.max(1)) as u8;
                // Gravity drop for ConnectLine or first empty in column
                for r in (0..self.cfg.board_rows).rev() {
                    let idx = self.idx(r, c);
                    if self.board[idx] == 0 {
                        return self.place_human(idx);
                    }
                }
                InputOutcome::Ignored
            }
            GameInput::GridCellTap { row, col, .. } => {
                if row >= self.cfg.board_rows || col >= self.cfg.board_cols {
                    return InputOutcome::Ignored;
                }
                if self.cfg.ruleset == StrategyRuleset::ConnectLine {
                    return self.handle_input(GameInput::LaneTrigger(col));
                }
                let idx = self.idx(row, col);
                self.selected = Some((row, col));
                self.place_human(idx)
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, _dt_ms: u32) {}

    fn snapshot(&self) -> GameStateSnapshot {
        let cells = self
            .board
            .iter()
            .map(|&v| match v {
                1 => "X".into(),
                -1 => "O".into(),
                _ => String::new(),
            })
            .collect();
        let choices = if matches!(self.cfg.ruleset, StrategyRuleset::ConnectLine | StrategyRuleset::NimTakeaway | StrategyRuleset::MancalaSowing) {
            (1..=self.cfg.board_cols).map(|c| format!("Col {c}")).collect()
        } else {
            Vec::new()
        };
        GameStateSnapshot::Strategy(StrategySnapshot {
            rows: self.cfg.board_rows,
            cols: self.cfg.board_cols,
            cells,
            selected_cell: self.selected,
            turn_label: self.turn_label.clone(),
            choices,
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
            HudStat { label: "Ply", value: self.ply.to_string() },
            HudStat { label: "AI", value: format!("Depth {}", self.cfg.ai_depth) },
        ]
    }
}
