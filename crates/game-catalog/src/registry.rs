use crate::definitions::{
    arcade::ARCADE_GAMES, grid::GRID_GAMES, memory::MEMORY_GAMES, reflex::REFLEX_GAMES,
    strategy::STRATEGY_GAMES, tabletop::TABLETOP_GAMES, word_math::WORD_MATH_GAMES,
};
use mini_games_core::{EngineKind, GameId, GameMeta, MicroGameEngine, Seed64};
use mini_games_engines::{build_engine, StaticGameConfig};

#[derive(Debug, Clone, Copy)]
pub struct GameEntry {
    pub meta: GameMeta,
    pub config: StaticGameConfig,
}

impl GameEntry {
    pub fn instantiate(&self, seed: Seed64) -> Box<dyn MicroGameEngine> {
        build_engine(self.meta, self.config, seed)
    }
}

pub fn all_games() -> Vec<GameEntry> {
    let mut list = Vec::with_capacity(112);
    list.extend_from_slice(GRID_GAMES);
    list.extend_from_slice(REFLEX_GAMES);
    list.extend_from_slice(ARCADE_GAMES);
    list.extend_from_slice(WORD_MATH_GAMES);
    list.extend_from_slice(STRATEGY_GAMES);
    list.extend_from_slice(MEMORY_GAMES);
    list.extend_from_slice(TABLETOP_GAMES);
    list
}

pub fn find_game(id: GameId) -> Option<GameEntry> {
    all_games().into_iter().find(|g| g.meta.id == id)
}

pub fn filter_games(engine: Option<EngineKind>, query: &str) -> Vec<GameEntry> {
    let q = query.trim().to_lowercase();
    all_games()
        .into_iter()
        .filter(|g| engine.map_or(true, |e| g.meta.engine == e))
        .filter(|g| {
            q.is_empty()
                || g.meta.title.to_lowercase().contains(&q)
                || g.meta.subtitle.to_lowercase().contains(&q)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_contains_exactly_112_unique_contiguous_playable_games() {
        let games = all_games();
        assert_eq!(games.len(), 112);

        let mut titles = HashSet::new();
        for (idx, entry) in games.iter().enumerate() {
            let expected_id = (idx + 1) as u16;
            assert_eq!(entry.meta.id.0, expected_id, "Non-contiguous ID at index {idx}");
            assert!(
                titles.insert(entry.meta.title),
                "Duplicate title: {}",
                entry.meta.title
            );

            // Verify deterministic instantiation, snapshot, and tick
            let mut eng_a = entry.instantiate(Seed64::new(12345));
            let mut eng_b = entry.instantiate(Seed64::new(12345));
            assert_eq!(eng_a.metadata().id.0, expected_id);
            eng_a.tick(16);
            eng_b.tick(16);
            assert_eq!(eng_a.snapshot(), eng_b.snapshot());
        }
    }
}
