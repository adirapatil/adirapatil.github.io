use mini_games_core::{
    GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat, InputOutcome, MicroGameEngine,
    ReflexSnapshot, RngSource, Seed64, SplitMix64,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReflexMechanic {
    ReactionWait,
    WhackPop,
    RhythmLane,
    MovingBarStop,
    PendulumRelease,
    ColorStroopTap,
    HoldDuration,
    QuickDraw,
    KeyComboSprint,
    TargetTap,
}

#[derive(Debug, Clone, Copy)]
pub struct ReflexConfig {
    pub mechanic: ReflexMechanic,
    pub lanes_or_targets: u8,
    pub speed_bpm_or_hz: u16,
    pub window_ms: u16,
    pub rounds_or_duration: u16,
    pub allow_false_start_penalty: bool,
    pub progressive_speedup_pct: u8,
}

pub struct ReflexEngine {
    meta: GameMeta,
    cfg: ReflexConfig,
    rng: SplitMix64,
    elapsed_ms: u32,
    cursor_pct: f32,
    cursor_dir: f32,
    sweet_start: f32,
    sweet_width: f32,
    active_target: Option<u8>,
    round: u16,
    streak: u16,
    misses: u8,
    score: u32,
    holding: bool,
    hold_ms: u32,
    outcome: GameOutcome,
    last_feedback: String,
}

impl ReflexEngine {
    pub fn new(meta: GameMeta, cfg: ReflexConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            elapsed_ms: 0,
            cursor_pct: 50.0,
            cursor_dir: 1.0,
            sweet_start: 38.0,
            sweet_width: 24.0,
            active_target: Some(0),
            round: 1,
            streak: 0,
            misses: 0,
            score: 0,
            holding: false,
            hold_ms: 0,
            outcome: GameOutcome::InProgress,
            last_feedback: String::new(),
        }
    }

    fn next_target(&mut self) {
        let n = self.cfg.lanes_or_targets.max(1) as usize;
        self.active_target = Some(self.rng.gen_range_usize(n) as u8);
        self.sweet_width = (self.cfg.window_ms as f32 / 12.0).clamp(12.0, 34.0);
        self.sweet_start = 15.0 + self.rng.gen_range_usize(50) as f32;
    }

    fn register_hit(&mut self, bonus: u32, label: &str) {
        self.streak = self.streak.saturating_add(1);
        self.score = self.score.saturating_add(bonus + (self.streak as u32) * 15);
        self.last_feedback = format!("{label} (+{bonus})");
        self.round = self.round.saturating_add(1);
        if self.round > self.cfg.rounds_or_duration.max(5) {
            self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
        } else {
            self.next_target();
        }
    }

    fn register_miss(&mut self, msg: &str) {
        self.streak = 0;
        self.misses = self.misses.saturating_add(1);
        self.last_feedback = msg.into();
        if self.cfg.allow_false_start_penalty && self.misses >= 4 {
            self.outcome = GameOutcome::Lost { score: self.score };
        }
    }
}

impl MicroGameEngine for ReflexEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        self.elapsed_ms = 0;
        self.cursor_pct = 20.0;
        self.cursor_dir = 1.0;
        self.round = 1;
        self.streak = 0;
        self.misses = 0;
        self.score = 0;
        self.holding = false;
        self.hold_ms = 0;
        self.outcome = GameOutcome::InProgress;
        self.last_feedback = "Get ready — strike inside the green zone!".into();
        self.next_target();
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        match input {
            GameInput::PrimaryHold(down) => {
                if down {
                    self.holding = true;
                    self.hold_ms = 0;
                    self.last_feedback = "Holding...".into();
                } else if self.holding {
                    self.holding = false;
                    let target = 2000i32;
                    let diff = (self.hold_ms as i32 - target).abs();
                    if diff <= (self.cfg.window_ms as i32).max(250) {
                        self.register_hit(200, "Pinpoint Release!");
                    } else {
                        self.register_miss("Released off timing");
                    }
                }
                InputOutcome::Updated
            }
            GameInput::PrimaryAction | GameInput::SecondaryAction => {
                let in_sweet = self.cursor_pct >= self.sweet_start
                    && self.cursor_pct <= self.sweet_start + self.sweet_width;
                if in_sweet || matches!(self.cfg.mechanic, ReflexMechanic::TargetTap | ReflexMechanic::ReactionWait) {
                    self.register_hit(150, "Perfect!");
                    InputOutcome::ActionCue("hit")
                } else {
                    self.register_miss("Miss! Aim for the green bar");
                    InputOutcome::ActionCue("miss")
                }
            }
            GameInput::LaneTrigger(lane) => {
                if Some(lane) == self.active_target {
                    self.register_hit(160, "On Beat!");
                    InputOutcome::ActionCue("hit")
                } else {
                    self.register_miss("Wrong lane");
                    InputOutcome::ActionCue("miss")
                }
            }
            GameInput::GridCellTap { row, col, .. } => {
                let side = if self.cfg.lanes_or_targets >= 16 { 4 } else { 3 };
                let idx = row.saturating_mul(side).saturating_add(col);
                if Some(idx) == self.active_target {
                    self.register_hit(140, "Whack!");
                    InputOutcome::ActionCue("hit")
                } else {
                    self.register_miss("Missed target");
                    InputOutcome::ActionCue("miss")
                }
            }
            GameInput::Direction(dir) => {
                let idx = dir as u8;
                if Some(idx) == self.active_target {
                    self.register_hit(130, "Fast Arrow!");
                    InputOutcome::ActionCue("hit")
                } else {
                    self.register_miss("Wrong direction");
                    InputOutcome::ActionCue("miss")
                }
            }
            GameInput::PointerNormalized { .. } => {
                self.register_hit(140, "Bullseye!");
                InputOutcome::ActionCue("hit")
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, dt_ms: u32) {
        if self.outcome != GameOutcome::InProgress {
            return;
        }
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
        if self.holding {
            self.hold_ms = self.hold_ms.saturating_add(dt_ms);
        }
        let speed_base = (self.cfg.speed_bpm_or_hz as f32).max(80.0) * 0.55;
        let boost = 1.0 + (self.round as f32 * self.cfg.progressive_speedup_pct as f32 * 0.008);
        self.cursor_pct += self.cursor_dir * speed_base * boost * (dt_ms as f32 / 1000.0);
        if self.cursor_pct >= 96.0 {
            self.cursor_pct = 96.0;
            self.cursor_dir = -1.0;
        } else if self.cursor_pct <= 2.0 {
            self.cursor_pct = 2.0;
            self.cursor_dir = 1.0;
        }
    }

    fn snapshot(&self) -> GameStateSnapshot {
        GameStateSnapshot::Reflex(ReflexSnapshot {
            prompt: format!("{} — Round {}/{}", self.meta.title, self.round, self.cfg.rounds_or_duration.max(5)),
            phase_label: if self.holding {
                format!("Holding: {} ms", self.hold_ms)
            } else {
                format!("Target #{}", self.active_target.unwrap_or(0) + 1)
            },
            cursor_pct: self.cursor_pct,
            sweet_start_pct: self.sweet_start,
            sweet_width_pct: self.sweet_width,
            lanes: self.cfg.lanes_or_targets,
            active_target: self.active_target,
            round: self.round,
            total_rounds: self.cfg.rounds_or_duration.max(5),
            streak: self.streak,
            last_feedback: self.last_feedback.clone(),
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
            HudStat { label: "Streak", value: format!("x{}", self.streak) },
            HudStat { label: "Round", value: format!("{}/{}", self.round, self.cfg.rounds_or_duration.max(5)) },
        ]
    }
}
