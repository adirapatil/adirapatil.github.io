use crate::input::{GameInput, InputProfile};
use crate::metadata::GameMeta;
use crate::random::Seed64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOutcome {
    InProgress,
    Won { score: u32, stars: u8 },
    Lost { score: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOutcome {
    Ignored,
    Updated,
    ActionCue(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudStat {
    pub label: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridCellView {
    pub text: String,
    pub lit: bool,
    pub flagged: bool,
    pub mine: bool,
    pub selected: bool,
    pub color_index: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridSnapshot {
    pub rows: u8,
    pub cols: u8,
    pub cells: Vec<GridCellView>,
    pub palette_size: u8,
    pub flag_mode: bool,
    pub status_line: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReflexSnapshot {
    pub prompt: String,
    pub phase_label: String,
    pub cursor_pct: f32,
    pub sweet_start_pct: f32,
    pub sweet_width_pct: f32,
    pub lanes: u8,
    pub active_target: Option<u8>,
    pub round: u16,
    pub total_rounds: u16,
    pub streak: u16,
    pub last_feedback: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SvgRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub fill: &'static str,
    pub rounded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArcadeSnapshot {
    pub arena_w: u16,
    pub arena_h: u16,
    pub entities: Vec<SvgRect>,
    pub lives: u8,
    pub status_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordMathSnapshot {
    pub prompt_title: String,
    pub prompt_body: String,
    pub history_rows: Vec<String>,
    pub current_input: String,
    pub choices: Vec<String>,
    pub solved: u16,
    pub target_count: u16,
    pub hints_left: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrategySnapshot {
    pub rows: u8,
    pub cols: u8,
    pub cells: Vec<String>,
    pub selected_cell: Option<(u8, u8)>,
    pub turn_label: String,
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemorySnapshot {
    pub rows: u8,
    pub cols: u8,
    pub cards: Vec<String>,
    pub revealed: Vec<bool>,
    pub highlighted: Option<usize>,
    pub phase_label: String,
    pub round: u16,
    pub mistakes: u8,
    pub max_mistakes: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabletopSnapshot {
    pub table_title: String,
    pub items: Vec<String>,
    pub held: Vec<bool>,
    pub bankroll: i32,
    pub round: u16,
    pub target_rounds: u16,
    pub status_line: String,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameStateSnapshot {
    Grid(GridSnapshot),
    Reflex(ReflexSnapshot),
    Arcade(ArcadeSnapshot),
    WordMath(WordMathSnapshot),
    Strategy(StrategySnapshot),
    Memory(MemorySnapshot),
    Tabletop(TabletopSnapshot),
}

pub trait MicroGameEngine {
    fn metadata(&self) -> &GameMeta;
    fn input_profile(&self) -> InputProfile {
        self.metadata().input_profile
    }
    fn reset(&mut self, seed: Seed64);
    fn handle_input(&mut self, input: GameInput) -> InputOutcome;
    fn tick(&mut self, dt_ms: u32);
    fn snapshot(&self) -> GameStateSnapshot;
    fn outcome(&self) -> GameOutcome;
    fn score(&self) -> u32;
    fn hud_stats(&self) -> Vec<HudStat>;
}
