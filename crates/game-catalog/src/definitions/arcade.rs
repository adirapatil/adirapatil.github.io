use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{ArcadeArchetype, ArcadeConfig, BoundaryRule, StaticGameConfig};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: ArcadeConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::ArcadeAction,
            engine: EngineKind::Arcade,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Arcade(cfg),
    }
}

pub const ARCADE_GAMES: &[GameEntry] = &[
    entry(37, "Classic Snake", "Collect pellets inside solid arena walls", DifficultyTag::Casual, InputProfile::DPad4, ArcadeConfig { archetype: ArcadeArchetype::SnakeWrap, arena_w: 240, arena_h: 240, tick_hz: 30, entity_speed: 120, lives: 1, hazard_density: 1, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(38, "Portal Snake", "Wrap-around walls with extra arena hazards", DifficultyTag::Standard, InputProfile::DPad4, ArcadeConfig { archetype: ArcadeArchetype::SnakeWrap, arena_w: 240, arena_h: 240, tick_hz: 30, entity_speed: 145, lives: 1, hazard_density: 3, wrap_or_bounce: BoundaryRule::WrapWalls }),
    entry(39, "Neon Brick Breaker", "3-life classic paddle brick smash", DifficultyTag::Casual, InputProfile::HorizontalPad, ArcadeConfig { archetype: ArcadeArchetype::BrickBreaker, arena_w: 360, arena_h: 480, tick_hz: 60, entity_speed: 240, lives: 3, hazard_density: 5, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(40, "Turbo Breakout", "High-velocity 2-life neon breakout", DifficultyTag::Hard, InputProfile::HorizontalPad, ArcadeConfig { archetype: ArcadeArchetype::BrickBreaker, arena_w: 360, arena_h: 480, tick_hz: 60, entity_speed: 320, lives: 2, hazard_density: 8, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(41, "Solo Wall Pong", "Deflect rapid wall rebounds", DifficultyTag::Casual, InputProfile::VerticalPad, ArcadeConfig { archetype: ArcadeArchetype::PaddlePong, arena_w: 400, arena_h: 300, tick_hz: 60, entity_speed: 260, lives: 3, hazard_density: 2, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(42, "AI Duel Pong", "5-point arcade paddle duel", DifficultyTag::Standard, InputProfile::VerticalPad, ArcadeConfig { archetype: ArcadeArchetype::PaddlePong, arena_w: 480, arena_h: 320, tick_hz: 60, entity_speed: 290, lives: 5, hazard_density: 4, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(43, "Starfield Invaders", "Defend the bottom rail against descending waves", DifficultyTag::Standard, InputProfile::HorizontalFire, ArcadeConfig { archetype: ArcadeArchetype::SpaceShooter, arena_w: 360, arena_h: 480, tick_hz: 60, entity_speed: 180, lives: 3, hazard_density: 6, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(44, "Galactic Bullet Wave", "Dense bullet-dodge space shooter", DifficultyTag::Expert, InputProfile::DPadPlusAction, ArcadeConfig { archetype: ArcadeArchetype::SpaceShooter, arena_w: 360, arena_h: 480, tick_hz: 60, entity_speed: 230, lives: 3, hazard_density: 9, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(45, "Flappy Pixel Hop", "One-tap vertical gap runner", DifficultyTag::Standard, InputProfile::SingleAction, ArcadeConfig { archetype: ArcadeArchetype::FlappyHop, arena_w: 320, arena_h: 480, tick_hz: 60, entity_speed: 160, lives: 1, hazard_density: 5, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(46, "Jetpack Cave Glide", "Hold to thrust through tight cavern gaps", DifficultyTag::Hard, InputProfile::SingleHold, ArcadeConfig { archetype: ArcadeArchetype::FlappyHop, arena_w: 400, arena_h: 300, tick_hz: 60, entity_speed: 200, lives: 1, hazard_density: 7, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(47, "Asteroid Field Dodge", "Wrap-around 360-degree asteroid evasion", DifficultyTag::Standard, InputProfile::DPadPlusAction, ArcadeConfig { archetype: ArcadeArchetype::AsteroidDodge, arena_w: 400, arena_h: 400, tick_hz: 60, entity_speed: 210, lives: 3, hazard_density: 7, wrap_or_bounce: BoundaryRule::WrapWalls }),
    entry(48, "Meteor Storm Survival", "1-life extreme meteor barrage", DifficultyTag::Expert, InputProfile::DPad4, ArcadeConfig { archetype: ArcadeArchetype::AsteroidDodge, arena_w: 400, arena_h: 400, tick_hz: 60, entity_speed: 260, lives: 1, hazard_density: 9, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(49, "Tetromino Stack", "Classic falling block line clearer", DifficultyTag::Standard, InputProfile::DPadPlusAction, ArcadeConfig { archetype: ArcadeArchetype::FallingBlocks, arena_w: 200, arena_h: 400, tick_hz: 30, entity_speed: 100, lives: 1, hazard_density: 4, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(50, "Speed Stack Blitz", "High-gravity rapid block stacking", DifficultyTag::Hard, InputProfile::DPadPlusAction, ArcadeConfig { archetype: ArcadeArchetype::FallingBlocks, arena_w: 200, arena_h: 400, tick_hz: 30, entity_speed: 175, lives: 1, hazard_density: 7, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(51, "Dino Horizon Runner", "Jump and duck across endless obstacles", DifficultyTag::Casual, InputProfile::DualAction, ArcadeConfig { archetype: ArcadeArchetype::EndlessRunner, arena_w: 480, arena_h: 240, tick_hz: 60, entity_speed: 250, lives: 1, hazard_density: 6, wrap_or_bounce: BoundaryRule::SolidKill }),
    entry(52, "Fruit Basket Catch", "Slide to catch falling fruit & avoid bombs", DifficultyTag::Casual, InputProfile::HorizontalPad, ArcadeConfig { archetype: ArcadeArchetype::CatchFall, arena_w: 360, arena_h: 420, tick_hz: 60, entity_speed: 190, lives: 3, hazard_density: 5, wrap_or_bounce: BoundaryRule::BounceWalls }),
    entry(53, "Pellet Maze Chomp", "Chomp maze orbs while dodging patrols", DifficultyTag::Standard, InputProfile::DPad4, ArcadeConfig { archetype: ArcadeArchetype::LabyrinthChomp, arena_w: 360, arena_h: 380, tick_hz: 30, entity_speed: 130, lives: 3, hazard_density: 4, wrap_or_bounce: BoundaryRule::WrapWalls }),
    entry(54, "Orbital Ring Dodge", "Switch orbital tracks to dodge cosmic debris", DifficultyTag::Hard, InputProfile::DualAction, ArcadeConfig { archetype: ArcadeArchetype::OrbitalSlingshot, arena_w: 360, arena_h: 360, tick_hz: 60, entity_speed: 200, lives: 2, hazard_density: 6, wrap_or_bounce: BoundaryRule::BounceWalls }),
];
