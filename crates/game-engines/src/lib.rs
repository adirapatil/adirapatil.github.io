pub mod arcade;
pub mod grid;
pub mod memory;
pub mod reflex;
pub mod strategy;
pub mod tabletop;
pub mod word_math;

pub use arcade::{ArcadeArchetype, ArcadeConfig, ArcadeEngine, BoundaryRule};
pub use grid::{GridConfig, GridConstraint, GridEngine, GridRuleMode, GridSeedPreset};
pub use memory::{MemoryConfig, MemoryEngine, MemoryPatternMode};
pub use reflex::{ReflexConfig, ReflexEngine, ReflexMechanic};
pub use strategy::{FirstPlayerRule, StrategyConfig, StrategyEngine, StrategyRuleset};
pub use tabletop::{TabletopConfig, TabletopEngine, TabletopRuleset};
pub use word_math::{WordMathConfig, WordMathDomain, WordMathEngine};

use mini_games_core::{GameMeta, MicroGameEngine, Seed64};

#[derive(Debug, Clone, Copy)]
pub enum StaticGameConfig {
    Grid(GridConfig),
    Reflex(ReflexConfig),
    Arcade(ArcadeConfig),
    WordMath(WordMathConfig),
    Strategy(StrategyConfig),
    Memory(MemoryConfig),
    Tabletop(TabletopConfig),
}

pub fn build_engine(meta: GameMeta, config: StaticGameConfig, seed: Seed64) -> Box<dyn MicroGameEngine> {
    let mut engine: Box<dyn MicroGameEngine> = match config {
        StaticGameConfig::Grid(cfg) => Box::new(GridEngine::new(meta, cfg)),
        StaticGameConfig::Reflex(cfg) => Box::new(ReflexEngine::new(meta, cfg)),
        StaticGameConfig::Arcade(cfg) => Box::new(ArcadeEngine::new(meta, cfg)),
        StaticGameConfig::WordMath(cfg) => Box::new(WordMathEngine::new(meta, cfg)),
        StaticGameConfig::Strategy(cfg) => Box::new(StrategyEngine::new(meta, cfg)),
        StaticGameConfig::Memory(cfg) => Box::new(MemoryEngine::new(meta, cfg)),
        StaticGameConfig::Tabletop(cfg) => Box::new(TabletopEngine::new(meta, cfg)),
    };
    engine.reset(seed);
    engine
}

#[cfg(test)]
mod tests {
    use super::*;
    use mini_games_core::{
        DifficultyTag, Dir4, EngineKind, GameCategory, GameId, GameInput, InputProfile,
    };

    fn meta(id: u16, engine: EngineKind, input_profile: InputProfile) -> GameMeta {
        GameMeta {
            id: GameId(id),
            title: "Test",
            subtitle: "Test",
            category: GameCategory::from_engine(engine),
            engine,
            difficulty: DifficultyTag::Standard,
            input_profile,
        }
    }

    #[test]
    fn all_seven_micro_engines_handle_input_tick_and_reset_deterministically() {
        let mut grid = build_engine(
            meta(1, EngineKind::Grid, InputProfile::DPad4),
            StaticGameConfig::Grid(GridConfig {
                rule_mode: GridRuleMode::Sliding2048,
                rows: 4,
                cols: 4,
                palette_or_symbols: 11,
                win_target: 2048,
                constraint_mode: GridConstraint::None,
                wrap_edges: false,
                seed_preset: GridSeedPreset::RandomSolvable,
            }),
            Seed64::new(7),
        );
        grid.handle_input(GameInput::Direction(Dir4::Left));
        grid.handle_input(GameInput::Direction(Dir4::Down));
        assert!(!grid.hud_stats().is_empty());

        let mut reflex = build_engine(
            meta(2, EngineKind::Reflex, InputProfile::SingleAction),
            StaticGameConfig::Reflex(ReflexConfig {
                mechanic: ReflexMechanic::TargetTap,
                lanes_or_targets: 1,
                speed_bpm_or_hz: 120,
                window_ms: 200,
                rounds_or_duration: 5,
                allow_false_start_penalty: false,
                progressive_speedup_pct: 5,
            }),
            Seed64::new(7),
        );
        reflex.tick(50);
        reflex.handle_input(GameInput::PrimaryAction);
        assert!(reflex.score() > 0);

        let mut arcade = build_engine(
            meta(3, EngineKind::Arcade, InputProfile::DPad4),
            StaticGameConfig::Arcade(ArcadeConfig {
                archetype: ArcadeArchetype::SnakeWrap,
                arena_w: 240,
                arena_h: 240,
                tick_hz: 30,
                entity_speed: 120,
                lives: 3,
                hazard_density: 2,
                wrap_or_bounce: BoundaryRule::WrapWalls,
            }),
            Seed64::new(7),
        );
        arcade.handle_input(GameInput::PrimaryAction);
        arcade.tick(33);
        assert!(arcade.score() >= 10);

        let mut wm = build_engine(
            meta(4, EngineKind::WordMath, InputProfile::Numpad),
            StaticGameConfig::WordMath(WordMathConfig {
                domain: WordMathDomain::ArithmeticSprint,
                item_count: 5,
                difficulty: DifficultyTag::Standard,
                time_limit_sec: 60,
                hint_budget: 1,
                dictionary_or_range: 20,
            }),
            Seed64::new(7),
        );
        wm.handle_input(GameInput::DigitKey(4));
        wm.handle_input(GameInput::Backspace);
        wm.tick(1000);
        assert!(!wm.hud_stats().is_empty());

        let mut strat = build_engine(
            meta(5, EngineKind::Strategy, InputProfile::GridTap),
            StaticGameConfig::Strategy(StrategyConfig {
                ruleset: StrategyRuleset::TicTacToe,
                board_rows: 3,
                board_cols: 3,
                win_k_in_row: 3,
                ai_depth: 4,
                misere_mode: false,
                first_player_rule: FirstPlayerRule::HumanFirst,
            }),
            Seed64::new(7),
        );
        strat.handle_input(GameInput::GridCellTap { row: 1, col: 1, secondary: false });
        assert!(strat.score() >= 40);

        let mut mem = build_engine(
            meta(6, EngineKind::Memory, InputProfile::GridTap),
            StaticGameConfig::Memory(MemoryConfig {
                pattern_mode: MemoryPatternMode::PairFlip,
                grid_rows: 2,
                grid_cols: 2,
                item_pool: 2,
                preview_ms: 0,
                start_length: 2,
                max_mistakes: 10,
            }),
            Seed64::new(7),
        );
        mem.handle_input(GameInput::GridCellTap { row: 0, col: 0, secondary: false });
        mem.tick(16);
        assert!(!mem.hud_stats().is_empty());

        let mut tt = build_engine(
            meta(7, EngineKind::Tabletop, InputProfile::ChoiceButtons),
            StaticGameConfig::Tabletop(TabletopConfig {
                ruleset: TabletopRuleset::YahtzeeFiveDice,
                decks_or_dice: 5,
                draw_or_rolls: 3,
                target_score_or_rounds: 5,
                starting_bankroll: 0,
                allow_double_or_hold: true,
            }),
            Seed64::new(7),
        );
        tt.handle_input(GameInput::LaneTrigger(0));
        tt.handle_input(GameInput::LaneTrigger(1));
        assert!(tt.score() > 25);
    }
}
