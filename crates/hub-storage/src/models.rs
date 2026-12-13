use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

pub const STORAGE_KEY: &str = "mini_games_hub_v1";
pub const RECENT_QUEUE_MAX: usize = 20;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RandomizerHistory {
    pub played_ids: Vec<u16>,
    pub recent_queue: VecDeque<u16>,
    pub last_played_id: Option<u16>,
    pub cycle_count: u32,
}

impl RandomizerHistory {
    pub fn clear(&mut self) {
        self.played_ids.clear();
        self.recent_queue.clear();
        self.last_played_id = None;
        self.cycle_count = 0;
    }

    pub fn record_played(&mut self, game_id: u16) {
        if !self.played_ids.contains(&game_id) {
            self.played_ids.push(game_id);
        }
        self.last_played_id = Some(game_id);
        self.recent_queue.push_front(game_id);
        while self.recent_queue.len() > RECENT_QUEUE_MAX {
            self.recent_queue.pop_back();
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedHubState {
    pub randomizer: RandomizerHistory,
    pub high_scores: BTreeMap<u16, u32>,
    pub play_counts: BTreeMap<u16, u32>,
}

impl PersistedHubState {
    pub fn record_score(&mut self, game_id: u16, score: u32) {
        let entry = self.high_scores.entry(game_id).or_insert(0);
        if score > *entry {
            *entry = score;
        }
    }

    pub fn increment_play_count(&mut self, game_id: u16) {
        *self.play_counts.entry(game_id).or_insert(0) += 1;
    }
}
