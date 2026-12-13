use mini_games_core::{
    ArcadeSnapshot, Dir4, GameInput, GameMeta, GameOutcome, GameStateSnapshot, HudStat,
    InputOutcome, MicroGameEngine, RngSource, Seed64, SplitMix64, SvgRect,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcadeArchetype {
    SnakeWrap,
    BrickBreaker,
    PaddlePong,
    SpaceShooter,
    FlappyHop,
    AsteroidDodge,
    FallingBlocks,
    EndlessRunner,
    CatchFall,
    LabyrinthChomp,
    OrbitalSlingshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryRule {
    SolidKill,
    WrapWalls,
    BounceWalls,
}

#[derive(Debug, Clone, Copy)]
pub struct ArcadeConfig {
    pub archetype: ArcadeArchetype,
    pub arena_w: u16,
    pub arena_h: u16,
    pub tick_hz: u8,
    pub entity_speed: u16,
    pub lives: u8,
    pub hazard_density: u8,
    pub wrap_or_bounce: BoundaryRule,
}

#[derive(Debug, Clone, Copy)]
struct Obstacle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    good: bool,
}

pub struct ArcadeEngine {
    meta: GameMeta,
    cfg: ArcadeConfig,
    rng: SplitMix64,
    px: f32,
    py: f32,
    pvx: f32,
    pvy: f32,
    lives: u8,
    score: u32,
    elapsed_ms: u32,
    obstacles: Vec<Obstacle>,
    outcome: GameOutcome,
    status_line: String,
}

impl ArcadeEngine {
    pub fn new(meta: GameMeta, cfg: ArcadeConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            px: cfg.arena_w as f32 * 0.5,
            py: cfg.arena_h as f32 * 0.8,
            pvx: 0.0,
            pvy: 0.0,
            lives: cfg.lives,
            score: 0,
            elapsed_ms: 0,
            obstacles: Vec::new(),
            outcome: GameOutcome::InProgress,
            status_line: String::new(),
        }
    }

    fn spawn_entity(&mut self, good: bool) -> Obstacle {
        let w = self.cfg.arena_w as f32;
        let h = self.cfg.arena_h as f32;
        let spd = (self.cfg.entity_speed as f32 * 0.55).max(55.0);
        Obstacle {
            x: 20.0 + self.rng.gen_range_usize((w as usize).saturating_sub(40).max(1)) as f32,
            y: if good {
                24.0 + self.rng.gen_range_usize((h as usize / 2).max(1)) as f32
            } else {
                12.0
            },
            vx: if self.rng.gen_range_usize(2) == 0 { spd * 0.35 } else { -spd * 0.35 },
            vy: if good { spd * 0.35 } else { spd * 0.75 },
            size: if good { 16.0 } else { 18.0 },
            good,
        }
    }
}

impl MicroGameEngine for ArcadeEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        self.px = self.cfg.arena_w as f32 * 0.5;
        self.py = self.cfg.arena_h as f32 * 0.78;
        self.pvx = 0.0;
        self.pvy = 0.0;
        self.lives = self.cfg.lives.max(1);
        self.score = 0;
        self.elapsed_ms = 0;
        self.outcome = GameOutcome::InProgress;
        self.obstacles.clear();
        let hazards = (self.cfg.hazard_density as usize).clamp(2, 8);
        for _ in 0..hazards {
            let ob = self.spawn_entity(false);
            self.obstacles.push(ob);
        }
        for _ in 0..3 {
            let orb = self.spawn_entity(true);
            self.obstacles.push(orb);
        }
        self.status_line = format!("Collect green targets, dodge red hazards ({}).", self.meta.title);
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        let spd = (self.cfg.entity_speed as f32).max(120.0);
        match input {
            GameInput::Direction(dir) => {
                match dir {
                    Dir4::Left => { self.pvx = -spd; self.pvy = 0.0; }
                    Dir4::Right => { self.pvx = spd; self.pvy = 0.0; }
                    Dir4::Up => { self.pvy = -spd; self.pvx = 0.0; }
                    Dir4::Down => { self.pvy = spd; self.pvx = 0.0; }
                }
                InputOutcome::Updated
            }
            GameInput::PrimaryAction | GameInput::PrimaryHold(true) => {
                self.pvy = -spd * 0.85;
                self.score = self.score.saturating_add(10);
                InputOutcome::ActionCue("action")
            }
            GameInput::SecondaryAction => {
                self.pvy = spd * 0.65;
                InputOutcome::Updated
            }
            GameInput::PointerNormalized { x, y, .. } => {
                self.px = (x.clamp(0.05, 0.95)) * self.cfg.arena_w as f32;
                self.py = (y.clamp(0.05, 0.95)) * self.cfg.arena_h as f32;
                InputOutcome::Updated
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, dt_ms: u32) {
        if self.outcome != GameOutcome::InProgress {
            return;
        }
        let dt = (dt_ms.min(50) as f32) / 1000.0;
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
        let w = self.cfg.arena_w as f32;
        let h = self.cfg.arena_h as f32;

        self.px += self.pvx * dt;
        self.py += self.pvy * dt;
        self.pvx *= 0.92;
        self.pvy *= 0.92;

        match self.cfg.wrap_or_bounce {
            BoundaryRule::WrapWalls => {
                if self.px < 0.0 { self.px = w; } else if self.px > w { self.px = 0.0; }
                if self.py < 0.0 { self.py = h; } else if self.py > h { self.py = 0.0; }
            }
            BoundaryRule::BounceWalls | BoundaryRule::SolidKill => {
                self.px = self.px.clamp(14.0, w - 14.0);
                self.py = self.py.clamp(14.0, h - 14.0);
            }
        }

        let mut respawn_indices = Vec::new();
        for (i, ob) in self.obstacles.iter_mut().enumerate() {
            ob.x += ob.vx * dt;
            ob.y += ob.vy * dt;
            if ob.x < 10.0 || ob.x > w - 10.0 {
                ob.vx = -ob.vx;
            }
            if ob.y > h + 12.0 {
                respawn_indices.push((i, ob.good));
                continue;
            }
            let dist = ((ob.x - self.px).powi(2) + (ob.y - self.py).powi(2)).sqrt();
            if dist < ob.size + 12.0 {
                if ob.good {
                    self.score = self.score.saturating_add(100);
                    respawn_indices.push((i, true));
                } else {
                    self.lives = self.lives.saturating_sub(1);
                    respawn_indices.push((i, false));
                    if self.lives == 0 {
                        self.outcome = GameOutcome::Lost { score: self.score };
                    }
                }
            }
        }

        for (i, good) in respawn_indices {
            self.obstacles[i] = self.spawn_entity(good);
        }

        if self.score >= 1500 && self.outcome == GameOutcome::InProgress {
            self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
        }
    }

    fn snapshot(&self) -> GameStateSnapshot {
        let mut entities = Vec::with_capacity(self.obstacles.len() + 1);
        entities.push(SvgRect {
            x: self.px - 14.0,
            y: self.py - 14.0,
            w: 28.0,
            h: 28.0,
            fill: "#38bdf8",
            rounded: true,
        });
        for ob in &self.obstacles {
            entities.push(SvgRect {
                x: ob.x - ob.size * 0.5,
                y: ob.y - ob.size * 0.5,
                w: ob.size,
                h: ob.size,
                fill: if ob.good { "#4ade80" } else { "#ef4444" },
                rounded: ob.good,
            });
        }
        GameStateSnapshot::Arcade(ArcadeSnapshot {
            arena_w: self.cfg.arena_w,
            arena_h: self.cfg.arena_h,
            entities,
            lives: self.lives,
            status_line: self.status_line.clone(),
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
            HudStat { label: "Lives", value: "♥".repeat(self.lives as usize) },
        ]
    }
}
