use crate::input::GameInputState;
use crate::locale::{Locale, LocalizedText};
use crate::metadata::{GameId, GameMeta, GameModeOption, GameOptionDef};
use crate::render::RenderScene;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum MetricTone {
    #[default]
    Neutral,
    Positive,
    Negative,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HudMetric {
    pub id: &'static str,
    pub label: LocalizedText,
    pub value: String,
    pub localized_value: Option<LocalizedText>,
    pub tone: MetricTone,
    pub progress01: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoundCue {
    Positive,
    Negative,
    TierUp,
    Dash,
    Special,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreEvent {
    pub delta: i32,
    pub total_score: i32,
    pub world_x: f32,
    pub world_y: f32,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoundSummary {
    pub title: LocalizedText,
    pub subtitle: LocalizedText,
    pub summary_stats: Vec<(LocalizedText, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GameFrameSnapshot {
    pub score: i32,
    pub best_score: i32,
    pub metrics: Vec<HudMetric>,
    pub toast: Option<(String, MetricTone)>,
    pub sound_cue: Option<SoundCue>,
    pub last_score_event: Option<ScoreEvent>,
    pub round_finished: Option<RoundSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldMetrics {
    pub player_x: f32,
    pub player_y: f32,
    pub nearest_positive: Option<(f32, f32)>,
    pub nearest_negative: Option<(f32, f32)>,
}

pub trait ArcadeGameEngine {
    fn id(&self) -> GameId;
    fn meta(&self) -> &'static GameMeta;
    fn modes(&self) -> &'static [GameModeOption];
    fn default_mode(&self) -> &'static str;

    fn options(&self) -> &'static [GameOptionDef] {
        &[]
    }

    fn get_option(&self, _id: &str) -> Option<String> {
        None
    }

    fn set_option(&mut self, _id: &str, _value: &str) {}

    fn set_locale(&mut self, locale: Locale);
    fn reset(&mut self, mode: Option<&str>, seed: Option<u64>);
    fn update(&mut self, dt: f32, input: &GameInputState, reduced_motion: bool) -> GameFrameSnapshot;
    fn snapshot(&self) -> GameFrameSnapshot;
    fn render_scene(&self) -> RenderScene;
    fn world_metrics(&self) -> WorldMetrics;
}
