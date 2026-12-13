use crate::registry::{all_games, GameEntry};
use mini_games_core::{EngineKind, Seed64};
use mini_games_storage::RandomizerHistory;

#[derive(Debug, Clone, Copy)]
pub struct RandomDraw {
    pub entry: GameEntry,
    pub seed: Seed64,
    pub cycle_reset_occurred: bool,
    pub remaining_in_pool: usize,
}

#[derive(Debug, Clone, Default)]
pub struct RandomizerState {
    pub history: RandomizerHistory,
}

impl RandomizerState {
    pub fn from_history(history: RandomizerHistory) -> Self {
        Self { history }
    }

    /// Draw an unbiased 64-bit value using cross-platform `getrandom` CSPRNG.
    /// (Web enables `getrandom/js` strictly in `apps/web`; macOS/Android use OS CSPRNG.)
    pub fn os_random_u64() -> u64 {
        let mut buf = [0u8; 8];
        if getrandom::getrandom(&mut buf).is_ok() {
            u64::from_le_bytes(buf)
        } else {
            // Defensive fallback only if entropy source fails unexpectedly
            0x9E37_79B9_7F4A_7C15
        }
    }

    /// Unbiased rejection-sampled index in `[0, upper)`.
    fn unbiased_index(upper: usize, mut next_u64: impl FnMut() -> u64) -> usize {
        if upper <= 1 {
            return 0;
        }
        let bound = upper as u64;
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = next_u64();
            if r >= threshold {
                return (r % bound) as usize;
            }
        }
    }

    pub fn draw_next(&mut self, filter_engine: Option<EngineKind>) -> Option<RandomDraw> {
        self.draw_next_with_rng(filter_engine, Self::os_random_u64)
    }

    pub fn draw_next_with_rng(
        &mut self,
        filter_engine: Option<EngineKind>,
        mut next_u64: impl FnMut() -> u64,
    ) -> Option<RandomDraw> {
        let pool: Vec<GameEntry> = all_games()
            .into_iter()
            .filter(|g| filter_engine.map_or(true, |e| g.meta.engine == e))
            .collect();
        if pool.is_empty() {
            return None;
        }

        let last_id = self.history.last_played_id;
        let mut candidates: Vec<GameEntry> = pool
            .iter()
            .copied()
            .filter(|g| {
                !self.history.played_ids.contains(&g.meta.id.0)
                    && (pool.len() < 2 || Some(g.meta.id.0) != last_id)
            })
            .collect();

        let mut cycle_reset_occurred = false;
        if candidates.is_empty() {
            // CycleReset: clear played_ids belonging to this pool, increment cycle_count,
            // and keep last_played_id excluded if pool has >= 2 entries.
            let pool_ids: Vec<u16> = pool.iter().map(|g| g.meta.id.0).collect();
            self.history.played_ids.retain(|id| !pool_ids.contains(id));
            self.history.cycle_count = self.history.cycle_count.saturating_add(1);
            cycle_reset_occurred = true;
            candidates = pool
                .iter()
                .copied()
                .filter(|g| pool.len() < 2 || Some(g.meta.id.0) != last_id)
                .collect();
            if candidates.is_empty() {
                candidates = pool.clone();
            }
        }

        let idx = Self::unbiased_index(candidates.len(), &mut next_u64);
        let chosen = candidates[idx];
        let seed = Seed64::new(next_u64());
        self.history.record_played(chosen.meta.id.0);

        let remaining_in_pool = pool
            .iter()
            .filter(|g| !self.history.played_ids.contains(&g.meta.id.0))
            .count();

        Some(RandomDraw {
            entry: chosen,
            seed,
            cycle_reset_occurred,
            remaining_in_pool,
        })
    }

    pub fn reset_history(&mut self) {
        self.history.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mini_games_core::{RngSource, SplitMix64};

    #[test]
    fn randomizer_500_draws_never_repeat_back_to_back_and_tracks_cycles() {
        let mut rng = SplitMix64::from_seed(Seed64::new(2026));
        let mut r = RandomizerState::default();
        let mut prev: Option<u16> = None;
        for _ in 0..500 {
            let draw = r
                .draw_next_with_rng(None, || rng.next_u64())
                .expect("draw succeeds");
            assert_ne!(prev, Some(draw.entry.meta.id.0), "Back-to-back repeat detected!");
            prev = Some(draw.entry.meta.id.0);
        }
        assert!(r.history.cycle_count >= 4);
    }

    #[test]
    fn randomizer_category_pool_never_repeats_across_cycle_boundary() {
        let mut rng = SplitMix64::from_seed(Seed64::new(99));
        let mut r = RandomizerState::default();
        let mut prev: Option<u16> = None;
        for _ in 0..100 {
            let draw = r
                .draw_next_with_rng(Some(EngineKind::Tabletop), || rng.next_u64())
                .expect("draw succeeds");
            assert_eq!(draw.entry.meta.engine, EngineKind::Tabletop);
            assert_ne!(prev, Some(draw.entry.meta.id.0));
            prev = Some(draw.entry.meta.id.0);
        }
        assert!(r.history.cycle_count >= 9);
    }
}
