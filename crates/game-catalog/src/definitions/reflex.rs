use crate::registry::GameEntry;
use mini_games_core::{DifficultyTag, EngineKind, GameCategory, GameId, GameMeta, InputProfile};
use mini_games_engines::{ReflexConfig, ReflexMechanic, StaticGameConfig};

const fn entry(
    id: u16,
    title: &'static str,
    subtitle: &'static str,
    difficulty: DifficultyTag,
    input_profile: InputProfile,
    cfg: ReflexConfig,
) -> GameEntry {
    GameEntry {
        meta: GameMeta {
            id: GameId(id),
            title,
            subtitle,
            category: GameCategory::ReflexTiming,
            engine: EngineKind::Reflex,
            difficulty,
            input_profile,
        },
        config: StaticGameConfig::Reflex(cfg),
    }
}

pub const REFLEX_GAMES: &[GameEntry] = &[
    entry(21, "Green Light Flash", "5-round instant reaction benchmark", DifficultyTag::Casual, InputProfile::SingleAction, ReflexConfig { mechanic: ReflexMechanic::ReactionWait, lanes_or_targets: 1, speed_bpm_or_hz: 0, window_ms: 180, rounds_or_duration: 5, allow_false_start_penalty: true, progressive_speedup_pct: 0 }),
    entry(22, "Audio-Visual Snap", "Dual-zone 8-round cue trigger", DifficultyTag::Standard, InputProfile::DualAction, ReflexConfig { mechanic: ReflexMechanic::ReactionWait, lanes_or_targets: 2, speed_bpm_or_hz: 0, window_ms: 150, rounds_or_duration: 8, allow_false_start_penalty: true, progressive_speedup_pct: 5 }),
    entry(23, "Whack-a-Mole Classic", "3x3 pop-up mole board for 45 seconds", DifficultyTag::Casual, InputProfile::GridTap3x3, ReflexConfig { mechanic: ReflexMechanic::WhackPop, lanes_or_targets: 9, speed_bpm_or_hz: 18, window_ms: 750, rounds_or_duration: 45, allow_false_start_penalty: false, progressive_speedup_pct: 10 }),
    entry(24, "Mole Frenzy 4x4", "High-speed 4x4 mole blitz with penalties", DifficultyTag::Hard, InputProfile::GridTap4x4, ReflexConfig { mechanic: ReflexMechanic::WhackPop, lanes_or_targets: 16, speed_bpm_or_hz: 28, window_ms: 520, rounds_or_duration: 30, allow_false_start_penalty: true, progressive_speedup_pct: 15 }),
    entry(25, "4-Lane Rhythm Beat", "120 BPM 4-lane rhythm timing track", DifficultyTag::Standard, InputProfile::Lane4Tap, ReflexConfig { mechanic: ReflexMechanic::RhythmLane, lanes_or_targets: 4, speed_bpm_or_hz: 120, window_ms: 110, rounds_or_duration: 60, allow_false_start_penalty: false, progressive_speedup_pct: 5 }),
    entry(26, "Hyper Beat 160", "160 BPM expert 4-lane rhythm sprint", DifficultyTag::Expert, InputProfile::Lane4Tap, ReflexConfig { mechanic: ReflexMechanic::RhythmLane, lanes_or_targets: 4, speed_bpm_or_hz: 160, window_ms: 85, rounds_or_duration: 60, allow_false_start_penalty: true, progressive_speedup_pct: 10 }),
    entry(27, "Sweet-Spot Bar Stop", "Stop the sweeping cursor inside the green band", DifficultyTag::Casual, InputProfile::SingleAction, ReflexConfig { mechanic: ReflexMechanic::MovingBarStop, lanes_or_targets: 1, speed_bpm_or_hz: 140, window_ms: 45, rounds_or_duration: 10, allow_false_start_penalty: false, progressive_speedup_pct: 12 }),
    entry(28, "Double Pendulum Drop", "Dual-bar precision release across 12 rounds", DifficultyTag::Hard, InputProfile::DualAction, ReflexConfig { mechanic: ReflexMechanic::PendulumRelease, lanes_or_targets: 2, speed_bpm_or_hz: 110, window_ms: 60, rounds_or_duration: 12, allow_false_start_penalty: true, progressive_speedup_pct: 8 }),
    entry(29, "Stroop Color Tap", "Match ink color over word meaning (4 colors)", DifficultyTag::Standard, InputProfile::Lane4Tap, ReflexConfig { mechanic: ReflexMechanic::ColorStroopTap, lanes_or_targets: 4, speed_bpm_or_hz: 15, window_ms: 1200, rounds_or_duration: 25, allow_false_start_penalty: true, progressive_speedup_pct: 8 }),
    entry(30, "Stroop Chaos", "Fast 6-color Stroop cognitive reflex test", DifficultyTag::Hard, InputProfile::PaletteTap, ReflexConfig { mechanic: ReflexMechanic::ColorStroopTap, lanes_or_targets: 6, speed_bpm_or_hz: 22, window_ms: 850, rounds_or_duration: 30, allow_false_start_penalty: true, progressive_speedup_pct: 12 }),
    entry(31, "Precision 5-Second Hold", "Press and release with millisecond accuracy", DifficultyTag::Standard, InputProfile::SingleHold, ReflexConfig { mechanic: ReflexMechanic::HoldDuration, lanes_or_targets: 1, speed_bpm_or_hz: 0, window_ms: 90, rounds_or_duration: 5, allow_false_start_penalty: false, progressive_speedup_pct: 0 }),
    entry(32, "Metronome Blind Tap", "Keep a steady 90 BPM beat for 12 ticks", DifficultyTag::Hard, InputProfile::SingleAction, ReflexConfig { mechanic: ReflexMechanic::HoldDuration, lanes_or_targets: 1, speed_bpm_or_hz: 90, window_ms: 75, rounds_or_duration: 12, allow_false_start_penalty: false, progressive_speedup_pct: 0 }),
    entry(33, "Quick-Draw Duel", "7-round showdown reaction duel", DifficultyTag::Standard, InputProfile::SingleAction, ReflexConfig { mechanic: ReflexMechanic::QuickDraw, lanes_or_targets: 1, speed_bpm_or_hz: 0, window_ms: 220, rounds_or_duration: 7, allow_false_start_penalty: true, progressive_speedup_pct: 10 }),
    entry(34, "Directional Sprint", "Hit 40 rapid directional arrow prompts", DifficultyTag::Standard, InputProfile::DPad4, ReflexConfig { mechanic: ReflexMechanic::KeyComboSprint, lanes_or_targets: 4, speed_bpm_or_hz: 25, window_ms: 650, rounds_or_duration: 40, allow_false_start_penalty: true, progressive_speedup_pct: 10 }),
    entry(35, "Rapid Target Aim", "Click 6 popping aim targets for 30s", DifficultyTag::Standard, InputProfile::PointerTap, ReflexConfig { mechanic: ReflexMechanic::TargetTap, lanes_or_targets: 6, speed_bpm_or_hz: 20, window_ms: 700, rounds_or_duration: 30, allow_false_start_penalty: false, progressive_speedup_pct: 15 }),
    entry(36, "Micro-Tap Burst", "10-second maximum tap speed challenge", DifficultyTag::Casual, InputProfile::SingleAction, ReflexConfig { mechanic: ReflexMechanic::TargetTap, lanes_or_targets: 1, speed_bpm_or_hz: 0, window_ms: 10000, rounds_or_duration: 10, allow_false_start_penalty: false, progressive_speedup_pct: 0 }),
];
