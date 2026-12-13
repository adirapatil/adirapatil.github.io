use mini_games_core::{ArcadeGameEngine, GameId, GameMeta, GameModeOption, Locale};
use mini_games_engines::{create_engine, default_mode_for, meta_for, modes_for};

pub const CURATED_GAMES: [GameId; 3] = [
    GameId::HungryHole,
    GameId::FishEvolution,
    GameId::NeonPrism,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: GameId,
    pub meta: &'static GameMeta,
}

impl CatalogEntry {
    pub fn from_id(id: GameId) -> Self {
        Self {
            id,
            meta: meta_for(id),
        }
    }

    pub const fn slug(&self) -> &'static str {
        self.id.slug()
    }

    pub const fn title(&self, locale: Locale) -> &'static str {
        self.meta.title.pick(locale)
    }

    pub const fn subtitle(&self, locale: Locale) -> &'static str {
        self.meta.subtitle.pick(locale)
    }

    pub const fn tagline(&self, locale: Locale) -> &'static str {
        self.meta.tagline.pick(locale)
    }

    pub const fn badge(&self, locale: Locale) -> &'static str {
        self.meta.badge.pick(locale)
    }

    pub fn modes(&self) -> &'static [GameModeOption] {
        modes_for(self.id)
    }

    pub fn default_mode(&self) -> &'static str {
        default_mode_for(self.id)
    }

    pub fn create_engine(&self) -> Box<dyn ArcadeGameEngine> {
        create_engine(self.id)
    }

    pub fn instantiate(&self, seed: Option<u64>) -> Box<dyn ArcadeGameEngine> {
        let mut engine = create_engine(self.id);
        engine.reset(Some(self.default_mode()), seed);
        engine
    }
}

pub fn all_games() -> Vec<CatalogEntry> {
    CURATED_GAMES
        .iter()
        .copied()
        .map(CatalogEntry::from_id)
        .collect()
}

pub fn find_game(id: GameId) -> Option<CatalogEntry> {
    if CURATED_GAMES.contains(&id) {
        Some(CatalogEntry::from_id(id))
    } else {
        None
    }
}

pub fn find_by_slug(slug: &str) -> Option<CatalogEntry> {
    GameId::from_slug(slug).and_then(find_game)
}

/// Draw an unbiased 64-bit seed using cross-platform `getrandom` CSPRNG.
/// (`getrandom/js` is enabled strictly in `apps/web`; macOS/Android use OS CSPRNG.)
pub fn os_random_u64() -> u64 {
    let mut buf = [0u8; 8];
    if getrandom::getrandom(&mut buf).is_ok() {
        u64::from_le_bytes(buf)
    } else {
        0x9E37_79B9_7F4A_7C15
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mini_games_core::GameInputState;
    use std::collections::HashSet;

    #[test]
    fn catalog_contains_exactly_three_curated_games_with_localized_metadata() {
        let games = all_games();
        assert_eq!(games.len(), 3);

        let slugs: Vec<&str> = games.iter().map(CatalogEntry::slug).collect();
        assert_eq!(slugs, vec!["hungry-hole", "fish-evolution", "neon-prism"]);

        let mut seen_ids = HashSet::new();
        for entry in &games {
            assert!(seen_ids.insert(entry.id));
            assert_eq!(find_game(entry.id), Some(*entry));
            assert_eq!(find_by_slug(entry.slug()), Some(*entry));
            assert_eq!(
                find_by_slug(&format!(" {} ", entry.slug().to_ascii_uppercase())),
                Some(*entry)
            );

            // Non-empty EN & HI metadata
            assert!(!entry.title(Locale::En).trim().is_empty());
            assert!(!entry.title(Locale::Hi).trim().is_empty());
            assert_ne!(entry.title(Locale::En), entry.title(Locale::Hi));
            assert!(!entry.subtitle(Locale::En).trim().is_empty());
            assert!(!entry.subtitle(Locale::Hi).trim().is_empty());
            assert!(!entry.tagline(Locale::En).trim().is_empty());
            assert!(!entry.tagline(Locale::Hi).trim().is_empty());
            assert!(!entry.badge(Locale::En).trim().is_empty());
            assert!(!entry.badge(Locale::Hi).trim().is_empty());
            assert!(!entry.meta.rules.is_empty());
            for rule in entry.meta.rules {
                assert!(!rule.en.trim().is_empty());
                assert!(!rule.hi.trim().is_empty());
            }
            assert!(!entry.meta.controls_hint.en.trim().is_empty());
            assert!(!entry.meta.controls_hint.hi.trim().is_empty());
            assert!(!entry.modes().is_empty());

            // Deterministic engine instantiation via catalog
            let mut eng_a = entry.instantiate(Some(12345));
            let mut eng_b = entry.instantiate(Some(12345));
            assert_eq!(eng_a.id(), entry.id);
            let input = GameInputState::with_viewport(800.0, 600.0);
            let snap_a = eng_a.update(1.0 / 60.0, &input, false);
            let snap_b = eng_b.update(1.0 / 60.0, &input, false);
            assert_eq!(snap_a, snap_b);
        }

        assert_eq!(find_by_slug("unknown"), None);
    }

    #[test]
    fn os_random_u64_produces_varying_entropy() {
        let a = os_random_u64();
        let b = os_random_u64();
        let c = os_random_u64();
        assert!(a != b || b != c, "CSPRNG returned identical consecutive values");
    }
}
