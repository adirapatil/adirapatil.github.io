use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const STORAGE_KEY: &str = "webgpu_arcade_hub_v2";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedHubState {
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub best_scores: BTreeMap<String, i32>,
    #[serde(default)]
    pub play_counts: BTreeMap<String, u32>,
}

impl PersistedHubState {
    pub fn record_score(&mut self, game_slug: &str, score: i32) {
        self.best_scores
            .entry(game_slug.to_string())
            .and_modify(|best| {
                if score > *best {
                    *best = score;
                }
            })
            .or_insert(score);
    }

    pub fn best_score(&self, game_slug: &str) -> Option<i32> {
        self.best_scores.get(game_slug).copied()
    }

    pub fn increment_play_count(&mut self, game_slug: &str) {
        *self.play_counts.entry(game_slug.to_string()).or_insert(0) += 1;
    }

    pub fn set_locale(&mut self, locale: Option<&str>) {
        self.locale = locale.map(str::to_string);
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }
}
