use std::f32::consts::{PI, TAU};

use mini_games_core::{
    ArcadeGameEngine, BackdropUniforms, FloatingLabel, GameFrameSnapshot, GameId, GameInputState,
    GameMeta, GameModeOption, GameOptionChoice, GameOptionDef, HudMetric, Locale, LocalizedText,
    MetricTone, OwnedLocalizedText, ParticleBurst, RenderInstance, RenderScene, RngSource,
    RoundSummary, ScoreEvent, SdfShapeKind, Seed64, SoundCue, SplitMix64, WorldMetrics,
    MAX_INSTANCES,
};

const WORLD_W: f32 = 2400.0;
const WORLD_H: f32 = 1560.0;
const TARGET_FISH_COUNT: usize = 34;
const TARGET_URCHIN_COUNT: usize = 10;
const TIMED_ROUND_SECONDS: f32 = 90.0;
const MAX_FISH_LEVEL: u8 = 10;
const DEFAULT_SEED: u64 = 0x4649_5348_0000_0539;

type Rgba = [f32; 4];

const PLAYER_RADII: [f32; 10] = [26.0, 32.0, 39.0, 47.0, 56.0, 66.0, 77.0, 89.0, 102.0, 116.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FishStyle {
    Minnow,
    Tang,
    Puffer,
    Snapper,
    Sword,
    Barracuda,
    Shark,
    Orca,
    Dragon,
    Whale,
    Player,
}

#[derive(Debug, Clone, Copy)]
struct FishSpeciesDef {
    name: LocalizedText,
    radius: f32,
    body_color: Rgba,
    fin_color: Rgba,
    accent_color: Rgba,
    style: FishStyle,
    speed: f32,
    points: i32,
}

const FISH_SPECIES: [FishSpeciesDef; 10] = [
    FishSpeciesDef {
        name: LocalizedText::new("Golden Minnow", "सुनहरी मीनो"),
        radius: 15.0,
        body_color: [0.99, 0.88, 0.28, 1.0],
        fin_color: [0.96, 0.62, 0.04, 1.0],
        accent_color: [1.0, 0.98, 0.92, 1.0],
        style: FishStyle::Minnow,
        speed: 68.0,
        points: 25,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Blue Tang", "नीली तितली मछली"),
        radius: 21.0,
        body_color: [0.22, 0.74, 0.97, 1.0],
        fin_color: [0.01, 0.52, 0.78, 1.0],
        accent_color: [0.08, 0.15, 0.3, 1.0],
        style: FishStyle::Tang,
        speed: 76.0,
        points: 50,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Pufferfish", "पफ़र मछली"),
        radius: 27.0,
        body_color: [0.98, 0.57, 0.24, 1.0],
        fin_color: [0.92, 0.35, 0.05, 1.0],
        accent_color: [1.0, 0.95, 0.78, 1.0],
        style: FishStyle::Puffer,
        speed: 70.0,
        points: 85,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Coral Snapper", "मूंगा स्नैपर"),
        radius: 34.0,
        body_color: [0.85, 0.27, 0.94, 1.0],
        fin_color: [0.64, 0.11, 0.69, 1.0],
        accent_color: [0.98, 0.81, 0.91, 1.0],
        style: FishStyle::Snapper,
        speed: 84.0,
        points: 130,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Swordfish", "तलवार मछली"),
        radius: 42.0,
        body_color: [0.05, 0.65, 0.91, 1.0],
        fin_color: [0.01, 0.41, 0.63, 1.0],
        accent_color: [0.88, 0.95, 1.0, 1.0],
        style: FishStyle::Sword,
        speed: 96.0,
        points: 190,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Crimson Barracuda", "लाल बैराकुडा"),
        radius: 51.0,
        body_color: [0.94, 0.27, 0.27, 1.0],
        fin_color: [0.6, 0.11, 0.11, 1.0],
        accent_color: [0.99, 0.79, 0.79, 1.0],
        style: FishStyle::Barracuda,
        speed: 94.0,
        points: 260,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Great Shark", "ग्रेट शार्क"),
        radius: 62.0,
        body_color: [0.39, 0.45, 0.55, 1.0],
        fin_color: [0.2, 0.25, 0.33, 1.0],
        accent_color: [0.89, 0.91, 0.94, 1.0],
        style: FishStyle::Shark,
        speed: 98.0,
        points: 360,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Orca Whale", "ओर्का व्हेल"),
        radius: 74.0,
        body_color: [0.1, 0.14, 0.23, 1.0],
        fin_color: [0.18, 0.24, 0.36, 1.0],
        accent_color: [0.97, 0.98, 1.0, 1.0],
        style: FishStyle::Orca,
        speed: 94.0,
        points: 500,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Sea Dragon", "सी ड्रैगन"),
        radius: 87.0,
        body_color: [0.06, 0.73, 0.51, 1.0],
        fin_color: [0.02, 0.47, 0.34, 1.0],
        accent_color: [0.99, 0.88, 0.28, 1.0],
        style: FishStyle::Dragon,
        speed: 98.0,
        points: 680,
    },
    FishSpeciesDef {
        name: LocalizedText::new("Leviathan Boss", "महा-व्हेल बॉस"),
        radius: 102.0,
        body_color: [0.31, 0.27, 0.9, 1.0],
        fin_color: [0.19, 0.18, 0.51, 1.0],
        accent_color: [0.98, 0.75, 0.14, 1.0],
        style: FishStyle::Whale,
        speed: 90.0,
        points: 1000,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpeedOption {
    Slow,
    Medium,
    Fast,
}

impl SpeedOption {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "slow" => Some(Self::Slow),
            "medium" => Some(Self::Medium),
            "fast" => Some(Self::Fast),
            _ => None,
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Medium => "medium",
            Self::Fast => "fast",
        }
    }

    const fn label(self) -> LocalizedText {
        match self {
            Self::Slow => LocalizedText::new("🐢 Slow", "🐢 धीमी"),
            Self::Medium => LocalizedText::new("🐠 Medium", "🐠 मध्यम"),
            Self::Fast => LocalizedText::new("🚀 Fast", "🚀 तेज़"),
        }
    }

    const fn player_base(self) -> f32 {
        match self {
            Self::Slow => 130.0,
            Self::Medium => 175.0,
            Self::Fast => 230.0,
        }
    }

    const fn fish_mult(self) -> f32 {
        match self {
            Self::Slow => 0.72,
            Self::Medium => 0.92,
            Self::Fast => 1.18,
        }
    }

    const fn boost_mult(self) -> f32 {
        match self {
            Self::Slow => 1.45,
            Self::Medium => 1.50,
            Self::Fast => 1.55,
        }
    }
}

pub static FISH_EVOLUTION_MODES: [GameModeOption; 2] = [
    GameModeOption {
        id: "endless",
        label: LocalizedText::new("Endless Ocean", "असीमित सागर"),
        description: LocalizedText::new(
            "Evolve freely from Lv.1 to Lv.10 — never die!",
            "लेवल 1 से 10 तक आज़ादी से बढ़ें — कभी न मरें!",
        ),
    },
    GameModeOption {
        id: "timed",
        label: LocalizedText::new("90s Showcase", "90 सेकंड शोकेस"),
        description: LocalizedText::new(
            "Score as high as you can in 90 seconds!",
            "90 सेकंड में ज़्यादा से ज़्यादा स्कोर बनाएं!",
        ),
    },
];

static SPEED_OPTION_CHOICES: [GameOptionChoice; 3] = [
    GameOptionChoice {
        value: "slow",
        label: LocalizedText::new("🐢 Slow", "🐢 धीमी"),
    },
    GameOptionChoice {
        value: "medium",
        label: LocalizedText::new("🐠 Medium", "🐠 मध्यम"),
    },
    GameOptionChoice {
        value: "fast",
        label: LocalizedText::new("🚀 Fast", "🚀 तेज़"),
    },
];

static FISH_OPTIONS: [GameOptionDef; 1] = [GameOptionDef {
    id: "speed",
    label: LocalizedText::new("Swim Speed", "तैरने की स्पीड"),
    choices: &SPEED_OPTION_CHOICES,
    default_value: "medium",
}];

static FISH_RULES: [LocalizedText; 4] = [
    LocalizedText::new(
        "Eat fish at or below your level (Lv. <= Yours) to gain +25 to +1,000 points, XP, and ⚡ Power.",
        "अपने बराबर या छोटी मछली (Lv. <= आप) खाएं और +25 से +1,000 स्कोर, XP व ⚡ पावर पाएं।",
    ),
    LocalizedText::new(
        "Bumping larger predators (⚠️) or crimson Spiky Sea Urchins deducts -25 to -45 points (score can go below 0) and drains power — you NEVER die!",
        "बड़ी मछली (⚠️) या लाल कांटेदार समुद्री अर्चिन से टकराने पर -25 से -45 स्कोर कटता है (0 से नीचे भी जा सकता है) और पावर घटती है — आप कभी नहीं मरते!",
    ),
    LocalizedText::new(
        "Evolve across Levels 1 to 10 and unlock the Royal Ocean Crown at Level 5+.",
        "लेवल 1 से 10 तक विकसित हों और लेवल 5+ पर शाही समुद्री ताज पहनें।",
    ),
    LocalizedText::new(
        "Hold Space or tap Boost to surge forward using ⚡ Power.",
        "⚡ पावर से तेज़ तैरने के लिए Space दबाएं या बूस्ट बटन टैप करें।",
    ),
];

pub static FISH_EVOLUTION_META: GameMeta = GameMeta {
    id: GameId::FishEvolution,
    title: LocalizedText::new("Fish Evolution", "बड़ी मछली खाओ"),
    subtitle: LocalizedText::new(
        "Eat Smaller Fish, Dodge Predators & Sea Urchins",
        "छोटी मछली खाओ, बड़ी मछली व समुद्री अर्चिन से बचो",
    ),
    tagline: LocalizedText::new(
        "Grow from a tiny minnow to a crowned ocean king across 10 levels.",
        "नन्ही मीनो से बढ़कर 10 लेवल में समुद्र के ताजदार राजा बनें।",
    ),
    badge: LocalizedText::new("10 Levels", "10 लेवल"),
    rules: &FISH_RULES,
    controls_hint: LocalizedText::new(
        "WASD / Arrows or Drag • Space = Boost",
        "WASD / तीर या ड्रैग • Space = बूस्ट",
    ),
    accent_color: "#0ea5e9",
    icon: "🐠",
    action_button_label: Some(LocalizedText::new("Boost", "बूस्ट")),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Endless,
    Timed,
}

#[derive(Debug, Clone)]
struct PlayerFish {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    facing: i8,
    tilt: f32,
    level: u8,
    xp: f32,
    xp_next: f32,
    radius: f32,
    target_radius: f32,
    power: f32,
    invuln: f32,
    swim_phase: f32,
    mouth_open: f32,
    chomp_anim: f32,
    boost_tap_timer: f32,
}

#[derive(Debug, Clone)]
struct OceanFish {
    level: u8,
    spec: &'static FishSpeciesDef,
    radius: f32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    facing: i8,
    tilt: f32,
    swim_phase: f32,
    turn_timer: f32,
    mouth_open: f32,
}

#[derive(Debug, Clone)]
struct SeaUrchin {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
    spin: f32,
    bob_phase: f32,
}

#[derive(Debug, Clone)]
struct ShockwaveRing {
    x: f32,
    y: f32,
    start_radius: f32,
    end_radius: f32,
    color: Rgba,
    life: f32,
    max_life: f32,
}

#[derive(Debug, Clone)]
struct TransientPopup {
    x: f32,
    y: f32,
    text: OwnedLocalizedText,
    color: &'static str,
    big: bool,
    life: f32,
    max_life: f32,
}

#[derive(Debug, Clone)]
struct AmbientBubble {
    x: f32,
    y: f32,
    r: f32,
    vy: f32,
    wobble: f32,
}

#[derive(Debug, Clone)]
struct CoralProp {
    x: f32,
    r: f32,
    color: Rgba,
    accent: Rgba,
}

pub struct FishEvolutionEngine {
    locale: Locale,
    mode: Mode,
    speed_option: SpeedOption,
    rng: SplitMix64,

    player: PlayerFish,
    fishes: Vec<OceanFish>,
    urchins: Vec<SeaUrchin>,
    rings: Vec<ShockwaveRing>,
    popups: Vec<TransientPopup>,
    ambient_bubbles: Vec<AmbientBubble>,
    corals: Vec<CoralProp>,

    pending_bursts: Vec<ParticleBurst>,
    last_score_event: Option<ScoreEvent>,
    pending_sound_cue: Option<SoundCue>,

    toast_text: Option<OwnedLocalizedText>,
    toast_tone: MetricTone,
    toast_timer: f32,

    score: i32,
    best_score: i32,
    best_level: u8,
    eaten_count: u32,
    time_elapsed: f32,
    time_remaining: f32,
    round_complete: bool,

    cam_x: f32,
    cam_y: f32,
    cam_zoom: f32,
    viewport_w: f32,
    viewport_h: f32,
    has_applied_first_viewport: bool,
    flash_positive: f32,
    flash_negative: f32,
    reduced_motion: bool,
}

impl Default for FishEvolutionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FishEvolutionEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            locale: Locale::En,
            mode: Mode::Endless,
            speed_option: SpeedOption::Medium,
            rng: SplitMix64::from_seed(Seed64::new(DEFAULT_SEED)),
            player: PlayerFish {
                x: WORLD_W * 0.5,
                y: WORLD_H * 0.48,
                vx: 0.0,
                vy: 0.0,
                facing: 1,
                tilt: 0.0,
                level: 1,
                xp: 0.0,
                xp_next: xp_required_for_level(1),
                radius: player_radius_for_level(1),
                target_radius: player_radius_for_level(1),
                power: 80.0,
                invuln: 0.0,
                swim_phase: 0.0,
                mouth_open: 0.14,
                chomp_anim: 0.0,
                boost_tap_timer: 0.0,
            },
            fishes: Vec::new(),
            urchins: Vec::new(),
            rings: Vec::new(),
            popups: Vec::new(),
            ambient_bubbles: Vec::new(),
            corals: Vec::new(),
            pending_bursts: Vec::new(),
            last_score_event: None,
            pending_sound_cue: None,
            toast_text: None,
            toast_tone: MetricTone::Neutral,
            toast_timer: 0.0,
            score: 0,
            best_score: 0,
            best_level: 1,
            eaten_count: 0,
            time_elapsed: 0.0,
            time_remaining: TIMED_ROUND_SECONDS,
            round_complete: false,
            cam_x: WORLD_W * 0.5,
            cam_y: WORLD_H * 0.48,
            cam_zoom: 0.9,
            viewport_w: 900.0,
            viewport_h: 600.0,
            has_applied_first_viewport: false,
            flash_positive: 0.0,
            flash_negative: 0.0,
            reduced_motion: false,
        };
        engine.reset(Some("endless"), Some(DEFAULT_SEED));
        engine
    }

    fn show_toast(
        &mut self,
        en: impl Into<String>,
        hi: impl Into<String>,
        tone: MetricTone,
        duration: f32,
    ) {
        self.toast_text = Some(OwnedLocalizedText::new(en, hi));
        self.toast_tone = tone;
        self.toast_timer = duration;
    }

    fn spawn_ocean_fish(&mut self, initial_scatter: bool) -> OceanFish {
        let p_lvl = self.player.level as i32;
        let roll = self.rng.next_f32();
        let lvl_i32 = if roll < 0.36 {
            p_lvl.clamp(1, MAX_FISH_LEVEL as i32)
        } else if roll < 0.64 {
            let delta = if self.rng.next_f32() < 0.65 { 1 } else { 2 };
            (p_lvl - delta).clamp(1, MAX_FISH_LEVEL as i32)
        } else if roll < 0.88 {
            let delta = if self.rng.next_f32() < 0.65 { 1 } else { 2 };
            (p_lvl + delta).clamp(2, MAX_FISH_LEVEL as i32)
        } else {
            (p_lvl + 3).clamp(4, MAX_FISH_LEVEL as i32)
        };
        let lvl = lvl_i32 as u8;
        let spec = get_species(lvl);
        let px = self.player.x;
        let py = self.player.y;
        let min_safe_dist = if lvl > self.player.level { 310.0 } else { 145.0 };

        let mut x = WORLD_W * 0.5;
        let mut y = WORLD_H * 0.5;
        for _ in 0..22 {
            if initial_scatter {
                x = self.rng.gen_range_f32(100.0, WORLD_W - 100.0);
                y = self.rng.gen_range_f32(105.0, WORLD_H - 145.0);
            } else {
                let from_left = self.rng.next_f32() < 0.5;
                let half_w = self.viewport_w / (2.0 * self.cam_zoom.max(0.45)) + 140.0;
                x = (self.cam_x
                    + (if from_left { -half_w } else { half_w })
                    + self.rng.gen_range_f32(-160.0, 160.0))
                .clamp(90.0, WORLD_W - 90.0);
                y = self.rng.gen_range_f32(105.0, WORLD_H - 145.0);
            }
            if (x - px).hypot(y - py) >= min_safe_dist {
                break;
            }
        }

        let dir: i8 = if x < px { 1 } else { -1 };
        OceanFish {
            level: lvl,
            spec,
            radius: spec.radius,
            x,
            y,
            vx: dir as f32 * spec.speed * self.rng.gen_range_f32(0.72, 1.1),
            vy: self.rng.gen_range_f32(-20.0, 20.0),
            facing: dir,
            tilt: 0.0,
            swim_phase: self.rng.gen_range_f32(0.0, TAU),
            turn_timer: self.rng.gen_range_f32(1.6, 4.2),
            mouth_open: 0.1,
        }
    }

    fn spawn_sea_urchin(&mut self) -> SeaUrchin {
        let px = self.player.x;
        let py = self.player.y;
        let mut x = 240.0;
        let mut y = 240.0;
        for _ in 0..25 {
            x = self.rng.gen_range_f32(120.0, WORLD_W - 120.0);
            y = self.rng.gen_range_f32(130.0, WORLD_H - 150.0);
            if (x - px).hypot(y - py) >= 320.0 {
                break;
            }
        }
        SeaUrchin {
            x,
            y,
            vx: self.rng.gen_range_f32(-18.0, 18.0),
            vy: self.rng.gen_range_f32(-12.0, 12.0),
            radius: 24.0,
            spin: self.rng.gen_range_f32(0.0, TAU),
            bob_phase: self.rng.gen_range_f32(0.0, TAU),
        }
    }

    fn apply_hazard_penalty(
        &mut self,
        penalty: i32,
        hazard_x: f32,
        hazard_y: f32,
        dx: f32,
        dy: f32,
        dist: f32,
        toast_en: String,
        toast_hi: String,
    ) {
        self.score = self.score.saturating_sub(penalty);
        self.player.power = (self.player.power - 22.0).clamp(0.0, 100.0);
        self.player.invuln = 1.4;
        self.flash_negative = 0.92;
        self.pending_sound_cue = Some(SoundCue::Negative);

        let nx = if dist > 0.001 {
            dx / dist
        } else {
            -self.player.facing as f32
        };
        let ny = if dist > 0.001 { dy / dist } else { -0.35 };
        self.player.vx = nx * 215.0;
        self.player.vy = ny * 215.0;

        self.last_score_event = Some(ScoreEvent {
            delta: -penalty,
            total_score: self.score,
            world_x: self.player.x,
            world_y: self.player.y,
            label: Some(format_signed_delta(-penalty)),
        });

        self.pending_bursts.push(ParticleBurst {
            x: (self.player.x + hazard_x) * 0.5,
            y: (self.player.y + hazard_y) * 0.5,
            count: if self.reduced_motion { 5 } else { 14 },
            color: [0.96, 0.25, 0.32, 1.0],
            speed: 145.0,
            radius: 5.5,
        });

        self.rings.push(ShockwaveRing {
            x: self.player.x,
            y: self.player.y,
            start_radius: self.player.radius * 0.85,
            end_radius: self.player.radius * 2.4,
            color: [0.96, 0.26, 0.26, 0.95],
            life: 0.0,
            max_life: 0.48,
        });

        self.popups.push(TransientPopup {
            x: self.player.x,
            y: self.player.y - self.player.radius - 8.0,
            text: OwnedLocalizedText::new(format!("-{}", penalty), format!("-{}", penalty)),
            color: "#fca5a5",
            big: true,
            life: 0.0,
            max_life: 0.95,
        });

        self.show_toast(toast_en, toast_hi, MetricTone::Negative, 2.2);
    }

    fn trigger_level_up(&mut self) {
        self.player.level = (self.player.level + 1).min(MAX_FISH_LEVEL);
        self.player.xp = (self.player.xp - self.player.xp_next).max(0.0);
        self.player.xp_next = xp_required_for_level(self.player.level);
        self.player.target_radius = player_radius_for_level(self.player.level);
        self.player.invuln = self.player.invuln.max(1.4);
        self.player.power = 100.0;

        if self.player.level > self.best_level {
            self.best_level = self.player.level;
        }

        self.pending_sound_cue = Some(SoundCue::TierUp);
        self.flash_positive = 0.95;

        self.rings.push(ShockwaveRing {
            x: self.player.x,
            y: self.player.y,
            start_radius: self.player.radius * 0.8,
            end_radius: self.player.radius * 3.0,
            color: [0.99, 0.88, 0.28, 1.0],
            life: 0.0,
            max_life: 0.62,
        });

        self.pending_bursts.push(ParticleBurst {
            x: self.player.x,
            y: self.player.y,
            count: if self.reduced_motion { 8 } else { 20 },
            color: [0.99, 0.88, 0.28, 1.0],
            speed: 175.0,
            radius: 6.5,
        });

        self.popups.push(TransientPopup {
            x: self.player.x,
            y: self.player.y - self.player.radius * 1.4,
            text: OwnedLocalizedText::new(
                format!("LEVEL UP! Lv.{}", self.player.level),
                format!("लेवल अप! Lv.{}", self.player.level),
            ),
            color: "#fde047",
            big: true,
            life: 0.0,
            max_life: 1.15,
        });

        let unlocked = get_species(self.player.level);
        let (en, hi) = if self.player.level >= MAX_FISH_LEVEL {
            (
                format!("👑 Ocean King Lv.{}! You rule the sea!", self.player.level),
                format!("👑 महा-लेवल {}! अब आप समुद्र के राजा हैं!", self.player.level),
            )
        } else {
            (
                format!(
                    "🎉 Level {}! Now eat {} (Lv.{})!",
                    self.player.level, unlocked.name.en, self.player.level
                ),
                format!(
                    "🎉 लेवल {}! अब {} (Lv.{}) भी खाएं!",
                    self.player.level, unlocked.name.hi, self.player.level
                ),
            )
        };
        self.show_toast(en, hi, MetricTone::Positive, 2.8);
    }

    fn build_snapshot(
        &self,
        sound_cue: Option<SoundCue>,
        last_score_event: Option<ScoreEvent>,
    ) -> GameFrameSnapshot {
        let p = &self.player;
        let progress01 = if p.level >= MAX_FISH_LEVEL {
            1.0
        } else {
            (p.xp / p.xp_next.max(1.0)).clamp(0.0, 1.0)
        };
        let power_pct = p.power.round() as i32;

        let mut metrics = vec![
            HudMetric {
                id: "level",
                label: LocalizedText::new("Level", "लेवल"),
                value: format!("Lv.{}", p.level),
                localized_value: None,
                tone: MetricTone::Positive,
                progress01: Some(progress01),
            },
            HudMetric {
                id: "power",
                label: LocalizedText::new("⚡ Power", "⚡ पावर"),
                value: format!("{}%", power_pct),
                localized_value: None,
                tone: if p.power <= 25.0 {
                    MetricTone::Warning
                } else {
                    MetricTone::Neutral
                },
                progress01: Some((p.power / 100.0).clamp(0.0, 1.0)),
            },
        ];

        match self.mode {
            Mode::Timed => {
                let secs = self.time_remaining.ceil() as i32;
                metrics.push(HudMetric {
                    id: "time",
                    label: LocalizedText::new("Time", "समय"),
                    value: format!("{}s", secs),
                    localized_value: None,
                    tone: if secs <= 15 {
                        MetricTone::Warning
                    } else {
                        MetricTone::Neutral
                    },
                    progress01: None,
                });
            }
            Mode::Endless => {
                metrics.push(HudMetric {
                    id: "time",
                    label: LocalizedText::new("Time", "समय"),
                    value: "∞".to_string(),
                    localized_value: None,
                    tone: MetricTone::Neutral,
                    progress01: None,
                });
                metrics.push(HudMetric {
                    id: "eaten",
                    label: LocalizedText::new("Eaten", "खाईं"),
                    value: self.eaten_count.to_string(),
                    localized_value: None,
                    tone: MetricTone::Neutral,
                    progress01: None,
                });
            }
        }

        let toast = if self.toast_timer > 0.0 {
            self.toast_text
                .as_ref()
                .map(|t| (t.pick(self.locale).to_string(), self.toast_tone))
        } else {
            None
        };

        let round_finished = if self.round_complete {
            Some(RoundSummary {
                title: LocalizedText::new("Ocean Showcase Complete!", "समुद्री शोकेस पूरा!"),
                subtitle: LocalizedText::new(
                    "Great swim! Ready for another dive?",
                    "शानदार तैराकी! क्या एक और गोता लगाएं?",
                ),
                summary_stats: vec![
                    (
                        LocalizedText::new("Final Score", "अंतिम स्कोर"),
                        format_signed_delta(self.score),
                    ),
                    (
                        LocalizedText::new("Level Reached", "प्राप्त लेवल"),
                        format!("Lv.{}", p.level),
                    ),
                    (
                        LocalizedText::new("Fish Eaten", "मछलियां खाईं"),
                        self.eaten_count.to_string(),
                    ),
                ],
            })
        } else {
            None
        };

        GameFrameSnapshot {
            score: self.score,
            best_score: self.best_score,
            metrics,
            toast,
            sound_cue,
            last_score_event,
            round_finished,
        }
    }
}

impl ArcadeGameEngine for FishEvolutionEngine {
    fn id(&self) -> GameId {
        GameId::FishEvolution
    }

    fn meta(&self) -> &'static GameMeta {
        &FISH_EVOLUTION_META
    }

    fn modes(&self) -> &'static [GameModeOption] {
        &FISH_EVOLUTION_MODES
    }

    fn default_mode(&self) -> &'static str {
        "endless"
    }

    fn options(&self) -> &'static [GameOptionDef] {
        &FISH_OPTIONS
    }

    fn get_option(&self, id: &str) -> Option<String> {
        if id == "speed" {
            Some(self.speed_option.as_str().to_string())
        } else {
            None
        }
    }

    fn set_option(&mut self, id: &str, value: &str) {
        if id == "speed" {
            if let Some(opt) = SpeedOption::from_str(value) {
                self.speed_option = opt;
                let lbl = opt.label();
                self.show_toast(
                    format!("Swim speed: {}", lbl.en),
                    format!("स्पीड: {}", lbl.hi),
                    MetricTone::Neutral,
                    1.8,
                );
            }
        }
    }

    fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    fn reset(&mut self, mode: Option<&str>, seed: Option<u64>) {
        if let Some(m) = mode {
            self.mode = if m == "timed" { Mode::Timed } else { Mode::Endless };
        }
        let eff_seed = seed.unwrap_or(DEFAULT_SEED);
        self.rng = SplitMix64::from_seed(Seed64::new(eff_seed));

        self.score = 0;
        self.eaten_count = 0;
        self.best_level = self.best_level.max(1);
        self.time_elapsed = 0.0;
        self.time_remaining = TIMED_ROUND_SECONDS;
        self.round_complete = false;
        self.has_applied_first_viewport = false;
        self.flash_positive = 0.0;
        self.flash_negative = 0.0;
        self.pending_bursts.clear();
        self.last_score_event = None;
        self.pending_sound_cue = None;
        self.toast_text = None;
        self.toast_timer = 0.0;
        self.rings.clear();
        self.popups.clear();

        self.player = PlayerFish {
            x: WORLD_W * 0.5,
            y: WORLD_H * 0.48,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            tilt: 0.0,
            level: 1,
            xp: 0.0,
            xp_next: xp_required_for_level(1),
            radius: player_radius_for_level(1),
            target_radius: player_radius_for_level(1),
            power: 80.0,
            invuln: 0.0,
            swim_phase: 0.0,
            mouth_open: 0.14,
            chomp_anim: 0.0,
            boost_tap_timer: 0.0,
        };

        self.cam_x = self.player.x;
        self.cam_y = self.player.y;
        self.cam_zoom = compute_target_zoom(self.player.radius, self.viewport_w, self.viewport_h);

        let coral_palette: [(Rgba, Rgba); 4] = [
            ([0.98, 0.44, 0.52, 0.78], [1.0, 0.72, 0.78, 0.9]),
            ([0.96, 0.58, 0.22, 0.78], [1.0, 0.82, 0.48, 0.9]),
            ([0.75, 0.52, 0.99, 0.78], [0.91, 0.78, 1.0, 0.9]),
            ([0.18, 0.82, 0.72, 0.78], [0.6, 0.96, 0.88, 0.9]),
        ];
        self.corals = (0..18)
            .map(|i| {
                let (color, accent) = coral_palette[i % coral_palette.len()];
                CoralProp {
                    x: 90.0 + (i as f32 / 18.0) * (WORLD_W - 180.0) + self.rng.gen_range_f32(-35.0, 35.0),
                    r: self.rng.gen_range_f32(24.0, 52.0),
                    color,
                    accent,
                }
            })
            .collect();

        self.ambient_bubbles = (0..34)
            .map(|_| AmbientBubble {
                x: self.rng.gen_range_f32(40.0, WORLD_W - 40.0),
                y: self.rng.gen_range_f32(40.0, WORLD_H - 90.0),
                r: self.rng.gen_range_f32(2.5, 7.0),
                vy: self.rng.gen_range_f32(20.0, 52.0),
                wobble: self.rng.gen_range_f32(0.0, TAU),
            })
            .collect();

        self.fishes.clear();
        let spec1 = get_species(1);
        let starter_offsets = [(135.0, 0.0), (95.0, -125.0), (95.0, 125.0), (-115.0, -120.0)];
        for &(ox, oy) in &starter_offsets {
            let dir: i8 = if ox >= 0.0 { 1 } else { -1 };
            self.fishes.push(OceanFish {
                level: 1,
                spec: spec1,
                radius: spec1.radius,
                x: self.player.x + ox,
                y: self.player.y + oy,
                vx: dir as f32 * spec1.speed * 0.45,
                vy: self.rng.gen_range_f32(-10.0, 10.0),
                facing: dir,
                tilt: 0.0,
                swim_phase: self.rng.gen_range_f32(0.0, TAU),
                turn_timer: self.rng.gen_range_f32(1.8, 3.8),
                mouth_open: 0.1,
            });
        }
        while self.fishes.len() < TARGET_FISH_COUNT {
            let f = self.spawn_ocean_fish(true);
            self.fishes.push(f);
        }

        self.urchins.clear();
        self.urchins.push(SeaUrchin {
            x: self.player.x - 185.0,
            y: self.player.y + 35.0,
            vx: 0.0,
            vy: 0.0,
            radius: 24.0,
            spin: 0.0,
            bob_phase: 0.4,
        });
        while self.urchins.len() < TARGET_URCHIN_COUNT {
            let u = self.spawn_sea_urchin();
            self.urchins.push(u);
        }
    }

    fn update(&mut self, dt: f32, input: &GameInputState, reduced_motion: bool) -> GameFrameSnapshot {
        let safe_dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.016
        };
        self.reduced_motion = reduced_motion;
        if input.viewport_w.is_finite() && input.viewport_w > 1.0 {
            self.viewport_w = input.viewport_w;
        }
        if input.viewport_h.is_finite() && input.viewport_h > 1.0 {
            self.viewport_h = input.viewport_h;
        }

        self.pending_bursts.clear();
        self.last_score_event = None;
        self.pending_sound_cue = None;

        self.time_elapsed += safe_dt;
        self.flash_positive = (self.flash_positive - safe_dt * 2.4).max(0.0);
        self.flash_negative = (self.flash_negative - safe_dt * 2.4).max(0.0);
        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - safe_dt).max(0.0);
            if self.toast_timer == 0.0 {
                self.toast_text = None;
            }
        }

        let motion_scale = if reduced_motion { 0.25 } else { 1.0 };
        for b in &mut self.ambient_bubbles {
            b.y -= b.vy * safe_dt * motion_scale;
            b.x += (self.time_elapsed * 1.6 + b.wobble).sin() * 9.0 * safe_dt * motion_scale;
            if b.y < 16.0 {
                b.y = WORLD_H - 70.0;
                b.x = self.rng.gen_range_f32(40.0, WORLD_W - 40.0);
            }
        }

        if self.mode == Mode::Timed && !self.round_complete {
            self.time_remaining = (self.time_remaining - safe_dt).max(0.0);
            if self.time_remaining <= 0.0 {
                self.round_complete = true;
                return self.build_snapshot(None, None);
            }
        }

        if self.round_complete {
            return self.build_snapshot(None, None);
        }

        if !self.has_applied_first_viewport {
            self.has_applied_first_viewport = true;
            self.cam_zoom = compute_target_zoom(self.player.radius, self.viewport_w, self.viewport_h);
        }

        self.player.invuln = (self.player.invuln - safe_dt).max(0.0);
        self.player.chomp_anim = (self.player.chomp_anim - safe_dt * 5.2).max(0.0);
        self.player.boost_tap_timer = (self.player.boost_tap_timer - safe_dt).max(0.0);

        self.player.radius = lerp(
            self.player.radius,
            self.player.target_radius,
            1.0 - (-6.5 * safe_dt).exp(),
        );

        if input.action_just_pressed && self.player.power > 4.0 {
            self.player.boost_tap_timer = 0.36;
            self.pending_sound_cue = Some(SoundCue::Dash);
        }

        let in_mx = if input.move_x.is_finite() { input.move_x } else { 0.0 };
        let in_my = if input.move_y.is_finite() { input.move_y } else { 0.0 };
        let has_key_move = in_mx.abs() > 0.01 || in_my.abs() > 0.01;
        let has_pointer = input.pointer_active || input.pointer_down;
        let active_swim = has_key_move || has_pointer;

        let wants_boost = input.action_pressed || self.player.boost_tap_timer > 0.0;
        let boosting = wants_boost && self.player.power > 3.0;
        if boosting {
            self.player.power = (self.player.power - safe_dt * 22.0).max(0.0);
        } else if active_swim {
            if self.player.power > 15.0 {
                self.player.power = (self.player.power - safe_dt * 2.0).max(15.0);
            }
        } else if self.player.power < 45.0 {
            self.player.power = (self.player.power + safe_dt * 4.5).min(45.0);
        }

        let power_factor = 0.88 + (self.player.power / 100.0) * 0.22;
        let base_speed = (self.speed_option.player_base() + self.player.level as f32 * 5.5)
            * power_factor
            * if boosting {
                self.speed_option.boost_mult()
            } else {
                1.0
            };

        let steer_t = 1.0 - (-10.0 * safe_dt).exp();
        if has_key_move {
            let mag = in_mx.hypot(in_my);
            let nx = if mag > 1.0 { in_mx / mag } else { in_mx };
            let ny = if mag > 1.0 { in_my / mag } else { in_my };
            self.player.vx = lerp(self.player.vx, nx * base_speed, steer_t);
            self.player.vy = lerp(self.player.vy, ny * base_speed, steer_t);
        } else if has_pointer {
            let pnx = if input.pointer_norm_x.is_finite() {
                input.pointer_norm_x.clamp(0.0, 1.0)
            } else {
                0.5
            };
            let pny = if input.pointer_norm_y.is_finite() {
                input.pointer_norm_y.clamp(0.0, 1.0)
            } else {
                0.5
            };
            let screen_x = pnx * self.viewport_w;
            let screen_y = pny * self.viewport_h;
            let world_x = (screen_x - self.viewport_w * 0.5) / self.cam_zoom + self.cam_x;
            let world_y = (screen_y - self.viewport_h * 0.5) / self.cam_zoom + self.cam_y;
            let rx = world_x - self.player.x;
            let ry = world_y - self.player.y;
            let dist = rx.hypot(ry);
            if dist > 8.0 {
                let throttle = (dist / 76.0).clamp(0.2, 1.0);
                self.player.vx = lerp(self.player.vx, (rx / dist) * base_speed * throttle, steer_t);
                self.player.vy = lerp(self.player.vy, (ry / dist) * base_speed * throttle, steer_t);
            } else {
                let damp = (-12.0 * safe_dt).exp();
                self.player.vx *= damp;
                self.player.vy *= damp;
            }
        } else {
            let damp = (-6.5 * safe_dt).exp();
            self.player.vx *= damp;
            self.player.vy *= damp;
        }

        self.player.x = (self.player.x + self.player.vx * safe_dt)
            .clamp(self.player.radius + 18.0, WORLD_W - self.player.radius - 18.0);
        self.player.y = (self.player.y + self.player.vy * safe_dt)
            .clamp(self.player.radius + 26.0, WORLD_H - self.player.radius - 76.0);

        let p_speed = self.player.vx.hypot(self.player.vy);
        if self.player.vx.abs() > 6.0 {
            self.player.facing = if self.player.vx >= 0.0 { 1 } else { -1 };
        }
        let target_tilt = if p_speed > 12.0 {
            ((self.player.vy / p_speed.max(1.0)) * 0.42).clamp(-0.45, 0.45)
        } else {
            0.0
        };
        self.player.tilt = lerp(self.player.tilt, target_tilt, 1.0 - (-10.0 * safe_dt).exp());
        self.player.swim_phase +=
            safe_dt * (4.5 + p_speed * 0.04) * if reduced_motion { 0.35 } else { 1.0 };

        if boosting && !reduced_motion && self.rng.next_f32() < 0.35 {
            self.pending_bursts.push(ParticleBurst {
                x: self.player.x - self.player.facing as f32 * self.player.radius * 1.15,
                y: self.player.y
                    + self.rng
                        .gen_range_f32(-self.player.radius * 0.25, self.player.radius * 0.25),
                count: 3,
                color: [0.73, 0.9, 0.99, 0.9],
                speed: 65.0,
                radius: 4.5,
            });
        }

        // Update Sea Urchins & check hazard collisions
        let mut urchin_hit: Option<(f32, f32, f32, f32, f32)> = None;
        for u in &mut self.urchins {
            u.spin += safe_dt * 0.9 * motion_scale;
            u.bob_phase += safe_dt * 1.7 * motion_scale;
            u.x = (u.x + u.vx * safe_dt).clamp(70.0, WORLD_W - 70.0);
            u.y = (u.y + (u.vy + u.bob_phase.sin() * 8.0) * safe_dt).clamp(85.0, WORLD_H - 110.0);
            if u.x <= 75.0 || u.x >= WORLD_W - 75.0 {
                u.vx = -u.vx;
            }
            if u.y <= 90.0 || u.y >= WORLD_H - 115.0 {
                u.vy = -u.vy;
            }

            let dx = self.player.x - u.x;
            let dy = self.player.y - u.y;
            let dist = dx.hypot(dy);
            if urchin_hit.is_none()
                && dist < self.player.radius * 0.8 + u.radius * 0.85
                && self.player.invuln <= 0.0
            {
                urchin_hit = Some((u.x, u.y, dx, dy, dist));
            }
        }
        if let Some((ux, uy, dx, dy, dist)) = urchin_hit {
            self.apply_hazard_penalty(
                25,
                ux,
                uy,
                dx,
                dy,
                dist,
                "Ouch! Spiky Sea Urchin (-25)".to_string(),
                "आउच! कांटेदार समुद्री अर्चिन (-25)".to_string(),
            );
        }

        // Update Ocean Fish AI, Eating & Predator Collisions
        let mut near_edible_ahead = false;
        let fish_mult = self.speed_option.fish_mult();
        let mut i = self.fishes.len();
        while i > 0 {
            i -= 1;
            let f_lvl = self.fishes[i].level;
            let f_spec = self.fishes[i].spec;
            let f_radius = self.fishes[i].radius;
            let fx = self.fishes[i].x - self.player.x;
            let fy = self.fishes[i].y - self.player.y;
            let dist = fx.hypot(fy);
            let can_eat = f_lvl <= self.player.level;
            let is_predator = f_lvl > self.player.level;

            if can_eat && dist < self.player.radius * 2.5 + f_radius {
                near_edible_ahead = true;
            }

            let f = &mut self.fishes[i];
            f.turn_timer -= safe_dt;
            let fish_base_spd = f_spec.speed * fish_mult;
            let mut chasing = false;

            if can_eat && dist < self.player.radius * 3.0 + 85.0 {
                let d = dist.max(1.0);
                let away_x = fx / d;
                let away_y = fy / d;
                let flee_spd = fish_base_spd * 0.84;
                let t = 1.0 - (-4.0 * safe_dt).exp();
                f.vx = lerp(f.vx, away_x * flee_spd, t);
                f.vy = lerp(f.vy, away_y * flee_spd, t);
            } else if is_predator && dist < f_radius * 2.6 + 135.0 && self.player.invuln <= 0.0 {
                chasing = true;
                let d = dist.max(1.0);
                let to_x = -fx / d;
                let to_y = -fy / d;
                let hunt_spd = (fish_base_spd * 1.02).min(base_speed * 0.76);
                let t = 1.0 - (-3.5 * safe_dt).exp();
                f.vx = lerp(f.vx, to_x * hunt_spd, t);
                f.vy = lerp(f.vy, to_y * hunt_spd, t);
            } else if f.turn_timer <= 0.0 {
                f.turn_timer = self.rng.gen_range_f32(2.0, 4.8);
                let flip_dir = if self.rng.next_f32() < 0.25 {
                    -f.facing
                } else {
                    f.facing
                };
                f.vx = flip_dir as f32 * fish_base_spd * self.rng.gen_range_f32(0.68, 1.0);
                f.vy = self.rng.gen_range_f32(-16.0, 16.0);
            }

            if f.x < 85.0 {
                f.vx = f.vx.abs() + 40.0;
            }
            if f.x > WORLD_W - 85.0 {
                f.vx = -f.vx.abs() - 40.0;
            }
            if f.y < 90.0 {
                f.vy = f.vy.abs() + 32.0;
            }
            if f.y > WORLD_H - 125.0 {
                f.vy = -f.vy.abs() - 32.0;
            }

            f.x += f.vx * safe_dt;
            f.y += f.vy * safe_dt;

            if f.vx.abs() > 4.0 {
                f.facing = if f.vx >= 0.0 { 1 } else { -1 };
            }
            let f_speed = f.vx.hypot(f.vy);
            f.tilt = lerp(
                f.tilt,
                ((f.vy / f_speed.max(1.0)) * 0.35).clamp(-0.35, 0.35),
                1.0 - (-8.0 * safe_dt).exp(),
            );
            f.swim_phase +=
                safe_dt * (4.0 + f_speed * 0.038) * if reduced_motion { 0.35 } else { 1.0 };
            f.mouth_open = lerp(
                f.mouth_open,
                if chasing { 0.88 } else { 0.1 },
                1.0 - (-10.0 * safe_dt).exp(),
            );

            let hit_dist = self.player.radius * 0.84 + f_radius * 0.74;
            if dist < hit_dist {
                if can_eat {
                    let eaten_fish = self.fishes.swap_remove(i);
                    self.eaten_count += 1;

                    let pts = eaten_fish.spec.points;
                    let xp_gain = (eaten_fish.level as f32 * 1.35).round().max(1.0);
                    let power_gain = (12.0 + eaten_fish.level as f32 * 3.0).min(30.0);

                    self.score = self.score.saturating_add(pts);
                    if self.score > self.best_score {
                        self.best_score = self.score;
                    }
                    self.player.xp += xp_gain;
                    self.player.power = (self.player.power + power_gain).min(100.0);
                    self.player.chomp_anim = 1.0;
                    self.flash_positive = 0.72;

                    self.last_score_event = Some(ScoreEvent {
                        delta: pts,
                        total_score: self.score,
                        world_x: eaten_fish.x,
                        world_y: eaten_fish.y,
                        label: Some(format!("+{}", pts)),
                    });

                    self.pending_sound_cue = Some(SoundCue::Positive);
                    let same_lvl = eaten_fish.level == self.player.level;
                    self.pending_bursts.push(ParticleBurst {
                        x: eaten_fish.x,
                        y: eaten_fish.y,
                        count: if reduced_motion {
                            4
                        } else {
                            10 + (eaten_fish.level as u32) * 2
                        },
                        color: if same_lvl {
                            [0.99, 0.88, 0.28, 1.0]
                        } else {
                            [0.22, 0.85, 0.96, 1.0]
                        },
                        speed: 135.0,
                        radius: 5.5,
                    });
                    self.rings.push(ShockwaveRing {
                        x: eaten_fish.x,
                        y: eaten_fish.y,
                        start_radius: eaten_fish.radius * 0.7,
                        end_radius: eaten_fish.radius * 2.2,
                        color: if same_lvl {
                            [0.99, 0.88, 0.28, 0.9]
                        } else {
                            [0.53, 0.94, 0.67, 0.9]
                        },
                        life: 0.0,
                        max_life: 0.42,
                    });
                    self.popups.push(TransientPopup {
                        x: eaten_fish.x,
                        y: eaten_fish.y - eaten_fish.radius - 32.0,
                        text: OwnedLocalizedText::new(format!("+{}", pts), format!("+{}", pts)),
                        color: if eaten_fish.level >= self.player.level {
                            "#fde047"
                        } else {
                            "#86efac"
                        },
                        big: eaten_fish.level >= self.player.level,
                        life: 0.0,
                        max_life: 0.82,
                    });

                    while self.player.xp >= self.player.xp_next && self.player.level < MAX_FISH_LEVEL
                    {
                        self.trigger_level_up();
                    }
                    if self.player.level >= MAX_FISH_LEVEL && self.player.xp >= self.player.xp_next
                    {
                        self.player.xp = self.player.xp_next;
                    }
                } else if self.player.invuln <= 0.0 {
                    let level_diff = f_lvl - self.player.level;
                    let penalty = if level_diff >= 3 {
                        45
                    } else if level_diff == 2 {
                        35
                    } else {
                        25
                    };
                    let pred_x = self.fishes[i].x;
                    let pred_y = self.fishes[i].y;
                    let dx = self.player.x - pred_x;
                    let dy = self.player.y - pred_y;
                    self.apply_hazard_penalty(
                        penalty,
                        pred_x,
                        pred_y,
                        dx,
                        dy,
                        dist,
                        format!("Bumped Lv.{} {} (-{})", f_lvl, f_spec.name.en, penalty),
                        format!("लेवल {} {} से टक्कर (-{})", f_lvl, f_spec.name.hi, penalty),
                    );
                }
            }
        }

        while self.fishes.len() < TARGET_FISH_COUNT {
            let f = self.spawn_ocean_fish(false);
            self.fishes.push(f);
        }

        let target_mouth = if self.player.chomp_anim > 0.35 {
            0.0
        } else if near_edible_ahead {
            0.92
        } else {
            0.14
        };
        self.player.mouth_open = lerp(
            self.player.mouth_open,
            target_mouth,
            1.0 - (-15.0 * safe_dt).exp(),
        );

        for ring in &mut self.rings {
            ring.life += safe_dt;
        }
        self.rings.retain(|r| r.life < r.max_life);
        if self.rings.len() > 48 {
            let drain = self.rings.len() - 48;
            self.rings.drain(0..drain);
        }

        for pop in &mut self.popups {
            pop.life += safe_dt;
            pop.y -= 36.0 * safe_dt;
        }
        self.popups.retain(|p| p.life < p.max_life);
        if self.popups.len() > 32 {
            let drain = self.popups.len() - 32;
            self.popups.drain(0..drain);
        }

        let target_zoom = compute_target_zoom(self.player.radius, self.viewport_w, self.viewport_h);
        self.cam_zoom = lerp(self.cam_zoom, target_zoom, 1.0 - (-3.6 * safe_dt).exp());
        let hw = self.viewport_w / (2.0 * self.cam_zoom);
        let hh = self.viewport_h / (2.0 * self.cam_zoom);
        let tx = if hw * 2.0 >= WORLD_W {
            WORLD_W * 0.5
        } else {
            self.player.x.clamp(hw - 24.0, WORLD_W - hw + 24.0)
        };
        let ty = if hh * 2.0 >= WORLD_H {
            WORLD_H * 0.5
        } else {
            self.player.y.clamp(hh - 24.0, WORLD_H - hh + 24.0)
        };
        let cam_t = 1.0 - (-8.5 * safe_dt).exp();
        self.cam_x = lerp(self.cam_x, tx, cam_t);
        self.cam_y = lerp(self.cam_y, ty, cam_t);

        self.build_snapshot(self.pending_sound_cue, self.last_score_event.clone())
    }

    fn snapshot(&self) -> GameFrameSnapshot {
        self.build_snapshot(None, None)
    }

    fn render_scene(&self) -> RenderScene {
        let mut instances = Vec::with_capacity(420);
        let mut floating_labels = Vec::with_capacity(64);

        // 1. Seabed corals & ambient bubbles
        for c in &self.corals {
            instances.push(RenderInstance::new(
                c.x,
                WORLD_H - 54.0,
                c.r,
                c.r * 0.72,
                0.0,
                SdfShapeKind::Circle,
                0.25,
                0.0,
                c.color,
                c.accent,
            ));
        }

        for b in &self.ambient_bubbles {
            instances.push(RenderInstance::new(
                b.x,
                b.y,
                b.r,
                b.r,
                0.0,
                SdfShapeKind::Circle,
                0.2,
                0.0,
                [0.82, 0.95, 1.0, 0.28],
                [0.95, 0.99, 1.0, 0.55],
            ));
        }

        // 2. Shockwave rings
        for ring in &self.rings {
            let progress = (ring.life / ring.max_life).clamp(0.0, 1.0);
            let rad = lerp(
                ring.start_radius,
                ring.end_radius,
                1.0 - (1.0 - progress).powi(3),
            );
            let alpha = (1.0 - progress) * ring.color[3];
            instances.push(RenderInstance::new(
                ring.x,
                ring.y,
                rad,
                rad,
                0.0,
                SdfShapeKind::Ring,
                0.14 * (1.0 - progress * 0.5),
                progress,
                [ring.color[0], ring.color[1], ring.color[2], alpha],
                [1.0, 1.0, 1.0, alpha * 0.7],
            ));
        }

        // 3. Spiky Sea Urchins
        for u in &self.urchins {
            push_urchin_instances(&mut instances, u);
            floating_labels.push(FloatingLabel {
                world_x: u.x,
                world_y: u.y - u.radius - 16.0,
                text: match self.locale {
                    Locale::Hi => "⚠️ अर्चिन -25".to_string(),
                    Locale::En => "⚠️ Urchin -25".to_string(),
                },
                color: "#fda4af",
                alpha: 0.94,
                scale: 0.9,
                pill_bg: Some("rgba(15, 23, 42, 0.72)"),
            });
        }

        // 4. Ocean Fish (sorted smaller -> larger)
        let mut indices: Vec<usize> = (0..self.fishes.len()).collect();
        indices.sort_by(|&a, &b| {
            self.fishes[a]
                .radius
                .partial_cmp(&self.fishes[b].radius)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for idx in indices {
            let f = &self.fishes[idx];
            push_fish_instances(
                &mut instances,
                FishRenderOpts {
                    x: f.x,
                    y: f.y,
                    radius: f.radius,
                    facing: f.facing,
                    tilt: f.tilt,
                    swim_phase: f.swim_phase,
                    mouth_open: f.mouth_open,
                    level: f.level,
                    style: f.spec.style,
                    body_color: f.spec.body_color,
                    fin_color: f.spec.fin_color,
                    accent_color: f.spec.accent_color,
                    alpha: 1.0,
                    is_player: false,
                },
            );

            let can_eat = f.level <= self.player.level;
            let text = if can_eat {
                if f.level == self.player.level {
                    format!("★ Lv.{}", f.level)
                } else {
                    format!("Lv.{}", f.level)
                }
            } else {
                format!("⚠️ Lv.{}", f.level)
            };
            floating_labels.push(FloatingLabel {
                world_x: f.x,
                world_y: f.y - f.radius - 15.0,
                text,
                color: if can_eat {
                    if f.level == self.player.level {
                        "#fde047"
                    } else {
                        "#86efac"
                    }
                } else {
                    "#fca5a5"
                },
                alpha: 0.95,
                scale: if can_eat { 0.88 } else { 0.96 },
                pill_bg: Some("rgba(15, 23, 42, 0.72)"),
            });
        }

        // 5. Player Fish (with invulnerability shimmer and Lv.5+ Royal Crown)
        let p = &self.player;
        let shimmer_alpha = if p.invuln > 0.0 && ((self.time_elapsed * 14.0).floor() as i32) % 2 == 0
        {
            0.56
        } else {
            1.0
        };
        push_fish_instances(
            &mut instances,
            FishRenderOpts {
                x: p.x,
                y: p.y,
                radius: p.radius,
                facing: p.facing,
                tilt: p.tilt,
                swim_phase: p.swim_phase,
                mouth_open: p.mouth_open,
                level: p.level,
                style: FishStyle::Player,
                body_color: [1.0, 0.48, 0.18, shimmer_alpha],
                fin_color: [0.98, 0.75, 0.14, shimmer_alpha],
                accent_color: [1.0, 0.97, 0.92, shimmer_alpha],
                alpha: shimmer_alpha,
                is_player: true,
            },
        );

        floating_labels.push(FloatingLabel {
            world_x: p.x,
            world_y: p.y - p.radius - if p.level >= 5 { 28.0 } else { 18.0 },
            text: match self.locale {
                Locale::Hi => format!("आप • Lv.{}", p.level),
                Locale::En => format!("You • Lv.{}", p.level),
            },
            color: if p.power <= 25.0 { "#fca5a5" } else { "#fde047" },
            alpha: 1.0,
            scale: 1.02,
            pill_bg: Some("rgba(15, 23, 42, 0.78)"),
        });

        // 6. Transient score / level-up popups
        for pop in &self.popups {
            let progress = (pop.life / pop.max_life).clamp(0.0, 1.0);
            floating_labels.push(FloatingLabel {
                world_x: pop.x,
                world_y: pop.y,
                text: pop.text.pick(self.locale).to_string(),
                color: pop.color,
                alpha: 1.0 - progress * progress,
                scale: if pop.big { 1.24 } else { 1.0 },
                pill_bg: None,
            });
        }

        if instances.len() > MAX_INSTANCES {
            instances.truncate(MAX_INSTANCES);
        }

        RenderScene {
            world_w: WORLD_W,
            world_h: WORLD_H,
            cam_x: self.cam_x,
            cam_y: self.cam_y,
            cam_zoom: self.cam_zoom,
            backdrop: BackdropUniforms::new(
                1.0,
                self.time_elapsed,
                self.cam_x,
                self.cam_y,
                self.cam_zoom,
                WORLD_W,
                WORLD_H,
                self.viewport_w,
                self.viewport_h,
                self.player.x,
                self.player.y,
                self.player.radius,
                self.flash_negative,
                self.flash_positive,
                if self.reduced_motion { 1.0 } else { 0.0 },
            ),
            instances,
            particle_bursts: self.pending_bursts.clone(),
            floating_labels,
        }
    }

    fn world_metrics(&self) -> WorldMetrics {
        let px = self.player.x;
        let py = self.player.y;
        let mut nearest_positive: Option<(f32, f32)> = None;
        let mut nearest_pos_dist = f32::INFINITY;
        let mut nearest_negative: Option<(f32, f32)> = None;
        let mut nearest_neg_dist = f32::INFINITY;

        for f in &self.fishes {
            let dist = (f.x - px).hypot(f.y - py);
            if f.level <= self.player.level {
                if dist < nearest_pos_dist {
                    nearest_pos_dist = dist;
                    nearest_positive = Some((f.x, f.y));
                }
            } else if dist < nearest_neg_dist {
                nearest_neg_dist = dist;
                nearest_negative = Some((f.x, f.y));
            }
        }

        for u in &self.urchins {
            let dist = (u.x - px).hypot(u.y - py);
            if dist < nearest_neg_dist {
                nearest_neg_dist = dist;
                nearest_negative = Some((u.x, u.y));
            }
        }

        WorldMetrics {
            player_x: px,
            player_y: py,
            nearest_positive,
            nearest_negative,
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn format_signed_delta(delta: i32) -> String {
    if delta >= 0 {
        format!("+{}", delta)
    } else {
        delta.to_string()
    }
}

fn get_species(level: u8) -> &'static FishSpeciesDef {
    let idx = (level.saturating_sub(1) as usize).min(FISH_SPECIES.len() - 1);
    &FISH_SPECIES[idx]
}

fn xp_required_for_level(level: u8) -> f32 {
    (5.0 + (level.max(1) - 1) as f32 * 3.5).round()
}

pub fn player_radius_for_level(level: u8) -> f32 {
    let clamped = level.max(1) as usize;
    if clamped <= PLAYER_RADII.len() {
        PLAYER_RADII[clamped - 1]
    } else {
        116.0 + (clamped - PLAYER_RADII.len()) as f32 * 10.0
    }
}

fn compute_target_zoom(radius: f32, vw: f32, vh: f32) -> f32 {
    let base = (vw.min(vh) / 680.0).clamp(0.72, 1.18);
    let zoom = (1.14 / (radius / 26.0).powf(0.36)) * base;
    zoom.clamp(0.46, 1.32)
}

struct FishRenderOpts {
    x: f32,
    y: f32,
    radius: f32,
    facing: i8,
    tilt: f32,
    swim_phase: f32,
    mouth_open: f32,
    level: u8,
    style: FishStyle,
    body_color: Rgba,
    fin_color: Rgba,
    accent_color: Rgba,
    alpha: f32,
    is_player: bool,
}

fn push_fish_instances(out: &mut Vec<RenderInstance>, opts: FishRenderOpts) {
    let r = opts.radius;
    let f = opts.facing as f32;
    let tilt = opts.tilt;
    let cos_t = tilt.cos();
    let sin_t = tilt.sin();
    let wag = opts.swim_phase.sin() * 0.24;

    let to_world = |lx: f32, ly: f32| -> (f32, f32) {
        let fx = lx * f;
        (
            opts.x + fx * cos_t - ly * sin_t,
            opts.y + fx * sin_t + ly * cos_t,
        )
    };

    let body_rx = match opts.style {
        FishStyle::Puffer => r * 1.02,
        FishStyle::Whale | FishStyle::Shark => r * 1.32,
        _ => r * 1.18,
    };
    let body_ry = if opts.style == FishStyle::Puffer {
        r * 0.94
    } else {
        r * 0.74
    };

    // Tail fin
    let tail_angle = (if opts.facing == 1 { tilt } else { PI + tilt }) + wag * f;
    let (tail_x, tail_y) = to_world(-body_rx * 1.12, opts.swim_phase.sin() * r * 0.14);
    out.push(RenderInstance::new(
        tail_x,
        tail_y,
        r * 0.56,
        r * 0.58,
        tail_angle,
        SdfShapeKind::Triangle,
        0.4,
        opts.swim_phase,
        [opts.fin_color[0], opts.fin_color[1], opts.fin_color[2], opts.alpha],
        [0.05, 0.14, 0.25, opts.alpha],
    ));

    // Dorsal fin
    let dorsal_height = match opts.style {
        FishStyle::Shark | FishStyle::Orca | FishStyle::Barracuda => r * 0.54,
        _ => r * 0.36,
    };
    let (dorsal_x, dorsal_y) = to_world(-r * 0.08, -body_ry * 0.88);
    out.push(RenderInstance::new(
        dorsal_x,
        dorsal_y,
        dorsal_height,
        r * 0.34,
        tilt + if opts.facing == 1 { -1.88 } else { -1.26 },
        SdfShapeKind::Triangle,
        0.35,
        0.0,
        [opts.fin_color[0], opts.fin_color[1], opts.fin_color[2], opts.alpha],
        [0.05, 0.14, 0.25, opts.alpha],
    ));

    // Swordfish bill
    if opts.style == FishStyle::Sword {
        let (bill_x, bill_y) = to_world(body_rx * 1.18, 0.0);
        out.push(RenderInstance::new(
            bill_x,
            bill_y,
            r * 0.55,
            r * 0.1,
            if opts.facing == 1 { tilt } else { PI + tilt },
            SdfShapeKind::Triangle,
            0.3,
            0.0,
            [0.73, 0.9, 0.99, opts.alpha],
            [0.05, 0.2, 0.35, opts.alpha],
        ));
    }

    // Main Ellipse Body with chomp mouth param0
    out.push(RenderInstance::new(
        opts.x,
        opts.y,
        body_rx,
        body_ry,
        if opts.facing == 1 { tilt } else { PI + tilt },
        SdfShapeKind::Ellipse,
        opts.mouth_open.clamp(0.0, 1.0),
        opts.swim_phase,
        [opts.body_color[0], opts.body_color[1], opts.body_color[2], opts.alpha],
        [opts.accent_color[0], opts.accent_color[1], opts.accent_color[2], opts.alpha],
    ));

    // Pectoral side fin
    let fin_flap = (opts.swim_phase * 1.15).sin() * 0.22;
    let (pec_x, pec_y) = to_world(-r * 0.06, body_ry * 0.26);
    out.push(RenderInstance::new(
        pec_x,
        pec_y,
        r * 0.32,
        r * 0.16,
        (if opts.facing == 1 { tilt } else { PI + tilt }) + fin_flap * f,
        SdfShapeKind::Ellipse,
        0.0,
        0.0,
        [opts.fin_color[0], opts.fin_color[1], opts.fin_color[2], opts.alpha * 0.95],
        [0.05, 0.14, 0.25, opts.alpha * 0.6],
    ));

    // Glossy Eye (sclera + pupil)
    let eye_r = (r * 0.21).clamp(4.0, 15.0);
    let (eye_x, eye_y) = to_world(body_rx * 0.48, -body_ry * 0.28);
    out.push(RenderInstance::new(
        eye_x,
        eye_y,
        eye_r,
        eye_r,
        0.0,
        SdfShapeKind::Circle,
        0.3,
        0.0,
        [1.0, 1.0, 1.0, opts.alpha],
        [0.04, 0.12, 0.24, opts.alpha],
    ));

    let (pupil_x, pupil_y) = to_world(body_rx * 0.48 + eye_r * 0.22, -body_ry * 0.28);
    out.push(RenderInstance::new(
        pupil_x,
        pupil_y,
        eye_r * 0.5,
        eye_r * 0.5,
        0.0,
        SdfShapeKind::Circle,
        0.1,
        0.0,
        [0.06, 0.09, 0.16, opts.alpha],
        [1.0, 1.0, 1.0, opts.alpha * 0.7],
    ));

    // Royal Ocean Crown for Lv.5+ player
    if opts.is_player && opts.level >= 5 {
        let (crown_base_x, crown_base_y) = to_world(body_rx * 0.2, -body_ry * 1.04);
        out.push(RenderInstance::new(
            crown_base_x,
            crown_base_y,
            r * 0.38,
            r * 0.1,
            tilt,
            SdfShapeKind::RoundRect,
            0.45,
            0.0,
            [0.99, 0.85, 0.22, opts.alpha],
            [0.55, 0.3, 0.05, opts.alpha],
        ));

        let (crown_gem_x, crown_gem_y) = to_world(body_rx * 0.2, -body_ry * 1.28);
        out.push(RenderInstance::new(
            crown_gem_x,
            crown_gem_y,
            r * 0.26,
            r * 0.26,
            tilt,
            SdfShapeKind::Star4,
            0.52,
            0.9,
            [0.99, 0.88, 0.28, opts.alpha],
            [0.22, 0.85, 0.98, opts.alpha],
        ));
    }
}

fn push_urchin_instances(out: &mut Vec<RenderInstance>, u: &SeaUrchin) {
    let spike_count = 8;
    for i in 0..spike_count {
        let angle = u.spin + (i as f32 / spike_count as f32) * TAU;
        let dist = u.radius * 0.72;
        out.push(RenderInstance::new(
            u.x + angle.cos() * dist,
            u.y + angle.sin() * dist,
            u.radius * 0.52,
            u.radius * 0.22,
            angle,
            SdfShapeKind::Triangle,
            0.5,
            u.bob_phase,
            [0.92, 0.16, 0.22, 1.0],
            [1.0, 0.62, 0.62, 0.95],
        ));
    }

    out.push(RenderInstance::new(
        u.x,
        u.y,
        u.radius * 0.64,
        u.radius * 0.64,
        0.0,
        SdfShapeKind::Circle,
        0.65,
        u.bob_phase,
        [0.84, 0.12, 0.18, 1.0],
        [1.0, 0.45, 0.48, 1.0],
    ));

    out.push(RenderInstance::new(
        u.x,
        u.y,
        u.radius * 1.32,
        u.radius * 1.32,
        0.0,
        SdfShapeKind::Ring,
        0.08,
        u.bob_phase,
        [0.96, 0.24, 0.3, 0.42],
        [1.0, 0.5, 0.5, 0.5],
    ));
}
