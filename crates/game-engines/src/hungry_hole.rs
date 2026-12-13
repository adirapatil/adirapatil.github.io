use std::f32::consts::{FRAC_PI_2, PI, TAU};

use mini_games_core::{
    ArcadeGameEngine, BackdropUniforms, FloatingLabel, GameFrameSnapshot, GameId, GameInputState,
    GameMeta, GameModeOption, HudMetric, Locale, LocalizedText, MetricTone, OwnedLocalizedText,
    ParticleBurst, RenderInstance, RenderScene, RngSource, RoundSummary, ScoreEvent, SdfShapeKind,
    Seed64, SoundCue, SplitMix64, WorldMetrics, MAX_INSTANCES,
};

const WORLD_W: f32 = 2000.0;
const WORLD_H: f32 = 1500.0;
const START_X: f32 = 1000.0;
const START_Y: f32 = 750.0;
const START_RADIUS: f32 = 26.0;
const MIN_SAFE_RADIUS: f32 = 22.0;
const MAX_RADIUS: f32 = 138.0;
const ARCADE_DURATION_SEC: f32 = 90.0;

const PULSE_COOLDOWN_SEC: f32 = 3.2;
const PULSE_ACTIVE_SEC: f32 = 0.75;
const RUNNER_RESPAWN_SEC: f32 = 6.5;

const DEFAULT_SEED: u64 = 0x4855_4E47_5259_484F;
const TIER_THRESHOLDS: [f32; 5] = [0.0, 34.0, 52.0, 78.0, 110.0];

type Rgba = [f32; 4];

const YUM_WORDS: [LocalizedText; 5] = [
    LocalizedText::new("Gulp!", "गप्प!"),
    LocalizedText::new("Yum!", "यम्मी!"),
    LocalizedText::new("Tasty!", "स्वादिष्ट!"),
    LocalizedText::new("Nice!", "बढ़िया!"),
    LocalizedText::new("Mega!", "ज़बरदस्त!"),
];

pub static HUNGRY_HOLE_MODES: [GameModeOption; 2] = [
    GameModeOption {
        id: "zen",
        label: LocalizedText::new("Zen (Unlimited)", "ज़ेन (असीमित)"),
        description: LocalizedText::new(
            "Endless wave respawn with zero timer pressure and non-lethal scoring.",
            "बिना समय सीमा के लगातार नई लहरें और बिना हार वाला मज़ेदार खेल।",
        ),
    },
    GameModeOption {
        id: "arcade",
        label: LocalizedText::new("Arcade (90s)", "आर्केड (90 सेकंड)"),
        description: LocalizedText::new(
            "90-second city frenzy with a signed score summary at 00:00.",
            "90 सेकंड का तेज़ दौर — समय पूरा होने पर पूरा स्कोर सारांश।",
        ),
    },
];

static HUNGRY_HOLE_RULES: [LocalizedText; 4] = [
    LocalizedText::new(
        "Swallow any park or city object smaller than your pit rim to gain +10 to +250 points (up to 3x combo) and grow across Tiers 1–5.",
        "गड्डे से छोटी चीज़ें निगलकर +10 से +250 अंक (3x कॉम्बो तक) कमाएँ और स्तर 1–5 तक बढ़ें।",
    ),
    LocalizedText::new(
        "Catch scurrying Tom (+120) and Jerry (+180) runners for special bonus points!",
        "भागते हुए टॉम (+120) और जेरी (+180) को पकड़कर विशेष बोनस अंक जीतें!",
    ),
    LocalizedText::new(
        "Crimson Spiky Mines & Toxic Drums deduct -20 or -30 points (your score can go negative below 0!) and shrink you slightly — you never die.",
        "लाल काँटेदार माइन और ड्रम -20 या -30 अंक काटते हैं (स्कोर 0 से नीचे भी जा सकता है) — पर आप कभी हारते नहीं।",
    ),
    LocalizedText::new(
        "Press Space or tap Pulse to trigger a short-cooldown magnetic pull around the pit.",
        "गड्डे के चारों ओर चुंबकीय खिंचाव लाने के लिए Space दबाएँ या पल्स बटन छुएँ।",
    ),
];

pub static HUNGRY_HOLE_META: GameMeta = GameMeta {
    id: GameId::HungryHole,
    title: LocalizedText::new("Hungry Hole", "भूखा गड्डा"),
    subtitle: LocalizedText::new(
        "Two-Eyed Park & City Vortex",
        "दो आँखों वाला पार्क और शहर भँवर",
    ),
    tagline: LocalizedText::new(
        "Swallow smaller props to grow from snacks to skyscrapers — dodge crimson mines or dip negative!",
        "छोटी चीज़ें निगलकर विशाल बनें — लाल ख़तरों से बचें वरना स्कोर घटेगा, पर खेल कभी नहीं रुकेगा!",
    ),
    badge: LocalizedText::new("Park Vortex", "पार्क भँवर"),
    rules: &HUNGRY_HOLE_RULES,
    controls_hint: LocalizedText::new(
        "WASD / Arrows / Drag • Space = Pulse Pull",
        "WASD / तीर / ड्रैग • Space = पल्स खिंचाव",
    ),
    accent_color: "#f59e0b",
    icon: "🕳️",
    action_button_label: Some(LocalizedText::new("Pulse", "पल्स")),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Zen,
    Arcade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PropKind {
    Laddoo,
    Apple,
    Flower,
    Cone,
    Duck,
    GemCup,
    Hydrant,
    Trashcan,
    Bush,
    Bike,
    Lamp,
    Bench,
    Fountain,
    Car,
    Scooter,
    Stall,
    TreeSmall,
    Cottage,
    Bus,
    Truck,
    TreeBig,
    Clocktower,
    Skyscraper,
    PlazaTower,
    Watertower,
    Mall,
    Stadium,
}

#[derive(Debug, Clone)]
struct WorldProp {
    kind: PropKind,
    tier: u8,
    size: f32,
    points: i32,
    x: f32,
    y: f32,
    rotation: f32,
    shape: SdfShapeKind,
    aspect_y: f32,
    param0: f32,
    color: Rgba,
    accent_color: Rgba,
    falling: bool,
    eaten: bool,
    fall_progress: f32,
    fall_spin: f32,
    scale: f32,
    shake: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunnerKind {
    Jerry,
    Tom,
}

#[derive(Debug, Clone)]
struct RunnerEntity {
    kind: RunnerKind,
    name: LocalizedText,
    size: f32,
    points: i32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    rotation: f32,
    run_cycle: f32,
    dodge_phase: f32,
    wander_timer: f32,
    wander_angle: f32,
    panicking: bool,
    falling: bool,
    eaten: bool,
    fall_progress: f32,
    fall_spin: f32,
    scale: f32,
    color: Rgba,
    accent_color: Rgba,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HazardKind {
    Mine,
    Drum,
}

#[derive(Debug, Clone)]
struct HazardMine {
    kind: HazardKind,
    size: f32,
    x: f32,
    y: f32,
    base_x: f32,
    base_y: f32,
    patrol_radius: f32,
    patrol_angle: f32,
    patrol_speed: f32,
    spin: f32,
    pulse_phase: f32,
    cooldown: f32,
}

#[derive(Debug, Clone)]
struct ShockwaveRing {
    x: f32,
    y: f32,
    radius: f32,
    max_radius: f32,
    alpha: f32,
    color: Rgba,
    thickness: f32,
}

#[derive(Debug, Clone)]
struct FloatingPopup {
    x: f32,
    y: f32,
    vy: f32,
    text: OwnedLocalizedText,
    color: &'static str,
    life: f32,
    max_life: f32,
    scale: f32,
}

#[derive(Debug, Clone, Copy)]
struct PropTemplate {
    kind: PropKind,
    size: f32,
    points: i32,
    shape: SdfShapeKind,
    aspect_y: f32,
    param0: f32,
    color: Rgba,
    accent_color: Rgba,
}

const TIER_1_TEMPLATES: [PropTemplate; 6] = [
    PropTemplate {
        kind: PropKind::Laddoo,
        size: 11.0,
        points: 12,
        shape: SdfShapeKind::Circle,
        aspect_y: 1.0,
        param0: 0.25,
        color: [0.96, 0.62, 0.08, 1.0],
        accent_color: [1.0, 0.94, 0.54, 1.0],
    },
    PropTemplate {
        kind: PropKind::Apple,
        size: 10.5,
        points: 10,
        shape: SdfShapeKind::Circle,
        aspect_y: 0.95,
        param0: 0.2,
        color: [0.95, 0.44, 0.16, 1.0],
        accent_color: [0.22, 0.8, 0.35, 1.0],
    },
    PropTemplate {
        kind: PropKind::Flower,
        size: 11.5,
        points: 14,
        shape: SdfShapeKind::Star4,
        aspect_y: 1.0,
        param0: 0.45,
        color: [0.94, 0.42, 0.72, 1.0],
        accent_color: [0.99, 0.88, 0.28, 1.0],
    },
    PropTemplate {
        kind: PropKind::Cone,
        size: 13.0,
        points: 16,
        shape: SdfShapeKind::Triangle,
        aspect_y: 1.15,
        param0: 0.2,
        color: [0.98, 0.48, 0.1, 1.0],
        accent_color: [0.98, 0.98, 0.98, 1.0],
    },
    PropTemplate {
        kind: PropKind::Duck,
        size: 12.0,
        points: 15,
        shape: SdfShapeKind::Ellipse,
        aspect_y: 0.82,
        param0: 0.0,
        color: [0.98, 0.82, 0.14, 1.0],
        accent_color: [0.98, 0.48, 0.1, 1.0],
    },
    PropTemplate {
        kind: PropKind::GemCup,
        size: 11.5,
        points: 14,
        shape: SdfShapeKind::RoundRect,
        aspect_y: 1.1,
        param0: 0.35,
        color: [0.16, 0.78, 0.86, 1.0],
        accent_color: [0.88, 0.98, 1.0, 1.0],
    },
];

const TIER_2_TEMPLATES: [PropTemplate; 5] = [
    PropTemplate {
        kind: PropKind::Hydrant,
        size: 20.0,
        points: 35,
        shape: SdfShapeKind::Circle,
        aspect_y: 1.08,
        param0: 0.25,
        color: [0.96, 0.46, 0.14, 1.0],
        accent_color: [1.0, 0.88, 0.6, 1.0],
    },
    PropTemplate {
        kind: PropKind::Trashcan,
        size: 21.0,
        points: 40,
        shape: SdfShapeKind::RoundRect,
        aspect_y: 1.0,
        param0: 0.3,
        color: [0.06, 0.56, 0.88, 1.0],
        accent_color: [0.76, 0.92, 0.99, 1.0],
    },
    PropTemplate {
        kind: PropKind::Bush,
        size: 23.0,
        points: 42,
        shape: SdfShapeKind::Circle,
        aspect_y: 0.95,
        param0: 0.2,
        color: [0.14, 0.58, 0.28, 1.0],
        accent_color: [0.96, 0.54, 0.74, 1.0],
    },
    PropTemplate {
        kind: PropKind::Bike,
        size: 24.0,
        points: 50,
        shape: SdfShapeKind::Ellipse,
        aspect_y: 0.68,
        param0: 0.0,
        color: [0.96, 0.52, 0.12, 1.0],
        accent_color: [0.22, 0.3, 0.42, 1.0],
    },
    PropTemplate {
        kind: PropKind::Lamp,
        size: 20.0,
        points: 38,
        shape: SdfShapeKind::Star4,
        aspect_y: 1.0,
        param0: 0.4,
        color: [0.35, 0.45, 0.56, 1.0],
        accent_color: [0.99, 0.94, 0.54, 1.0],
    },
];

pub struct HungryHoleEngine {
    locale: Locale,
    mode: Mode,
    rng: SplitMix64,

    sim_time: f32,
    time_left: f32,
    round_completed: bool,
    score: i32,
    best_score: i32,
    combo: u32,
    combo_timer: f32,
    tier: u8,
    max_tier_reached: u8,
    eaten_count: u32,
    caught_runners: u32,
    wave_count: u32,
    runner_respawn_timer: f32,

    hole_x: f32,
    hole_y: f32,
    hole_vx: f32,
    hole_vy: f32,
    hole_radius: f32,
    target_radius: f32,
    look_x: f32,
    look_y: f32,
    blink_timer: f32,
    blink_progress: f32,
    chomp_anim: f32,
    shield_timer: f32,
    pulse_cooldown: f32,
    pulse_active_timer: f32,

    cam_x: f32,
    cam_y: f32,
    cam_zoom: f32,
    viewport_w: f32,
    viewport_h: f32,
    flash_positive: f32,
    flash_negative: f32,
    last_reduced_motion: f32,

    props: Vec<WorldProp>,
    runners: Vec<RunnerEntity>,
    hazards: Vec<HazardMine>,
    rings: Vec<ShockwaveRing>,
    popups: Vec<FloatingPopup>,
    frame_bursts: Vec<ParticleBurst>,

    toast_text: Option<OwnedLocalizedText>,
    toast_tone: MetricTone,
    toast_timer: f32,
}

impl Default for HungryHoleEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl HungryHoleEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            locale: Locale::En,
            mode: Mode::Zen,
            rng: SplitMix64::from_seed(Seed64::new(DEFAULT_SEED)),
            sim_time: 0.0,
            time_left: ARCADE_DURATION_SEC,
            round_completed: false,
            score: 0,
            best_score: 0,
            combo: 0,
            combo_timer: 0.0,
            tier: 1,
            max_tier_reached: 1,
            eaten_count: 0,
            caught_runners: 0,
            wave_count: 1,
            runner_respawn_timer: 0.0,
            hole_x: START_X,
            hole_y: START_Y,
            hole_vx: 0.0,
            hole_vy: 0.0,
            hole_radius: START_RADIUS,
            target_radius: START_RADIUS,
            look_x: 0.0,
            look_y: 0.2,
            blink_timer: 2.0,
            blink_progress: 0.0,
            chomp_anim: 0.0,
            shield_timer: 0.0,
            pulse_cooldown: 0.0,
            pulse_active_timer: 0.0,
            cam_x: START_X,
            cam_y: START_Y,
            cam_zoom: 1.05,
            viewport_w: 800.0,
            viewport_h: 600.0,
            flash_positive: 0.0,
            flash_negative: 0.0,
            last_reduced_motion: 0.0,
            props: Vec::new(),
            runners: Vec::new(),
            hazards: Vec::new(),
            rings: Vec::new(),
            popups: Vec::new(),
            frame_bursts: Vec::new(),
            toast_text: None,
            toast_tone: MetricTone::Neutral,
            toast_timer: 0.0,
        };
        engine.reset(Some("zen"), Some(DEFAULT_SEED));
        engine
    }

    fn set_toast(&mut self, en: impl Into<String>, hi: impl Into<String>, tone: MetricTone, duration: f32) {
        self.toast_text = Some(OwnedLocalizedText::new(en, hi));
        self.toast_tone = tone;
        self.toast_timer = duration;
    }

    fn build_snapshot(
        &self,
        sound_cue: Option<SoundCue>,
        last_score_event: Option<ScoreEvent>,
    ) -> GameFrameSnapshot {
        let tier_progress = compute_tier_progress(self.hole_radius, self.tier);
        let pulse_ready = self.pulse_cooldown <= 0.0;
        let pulse_progress = if pulse_ready {
            1.0
        } else {
            (1.0 - self.pulse_cooldown / PULSE_COOLDOWN_SEC).clamp(0.0, 1.0)
        };
        let pulse_ready_text = LocalizedText::new("Ready", "तैयार");

        let mut metrics = vec![
            HudMetric {
                id: "tier",
                label: LocalizedText::new("Tier", "स्तर"),
                value: format!("{}/5", self.tier),
                localized_value: None,
                tone: if self.tier >= 3 {
                    MetricTone::Positive
                } else {
                    MetricTone::Neutral
                },
                progress01: Some(tier_progress),
            },
            HudMetric {
                id: "time",
                label: LocalizedText::new("Time", "समय"),
                value: match self.mode {
                    Mode::Arcade => format_timer_clock(self.time_left),
                    Mode::Zen => "∞".to_string(),
                },
                localized_value: None,
                tone: if self.mode == Mode::Arcade && self.time_left <= 15.0 {
                    MetricTone::Warning
                } else {
                    MetricTone::Neutral
                },
                progress01: None,
            },
            HudMetric {
                id: "pulse",
                label: LocalizedText::new("Pulse", "पल्स"),
                value: if pulse_ready {
                    pulse_ready_text.pick(self.locale).to_string()
                } else {
                    format!("{:.1}s", self.pulse_cooldown)
                },
                localized_value: if pulse_ready {
                    Some(pulse_ready_text)
                } else {
                    None
                },
                tone: if pulse_ready {
                    MetricTone::Positive
                } else {
                    MetricTone::Neutral
                },
                progress01: Some(pulse_progress),
            },
        ];

        if self.combo >= 2 {
            let mult = (1.0 + ((self.combo - 1) / 2) as f32 * 0.5).min(3.0);
            metrics.push(HudMetric {
                id: "combo",
                label: LocalizedText::new("Combo", "कॉम्बो"),
                value: format!("x{:.1}", mult),
                localized_value: None,
                tone: MetricTone::Positive,
                progress01: None,
            });
        }

        let toast = if self.toast_timer > 0.0 {
            self.toast_text
                .as_ref()
                .map(|t| (t.pick(self.locale).to_string(), self.toast_tone))
        } else {
            None
        };

        let round_finished = if self.round_completed {
            let growth_mult = self.hole_radius / START_RADIUS;
            Some(RoundSummary {
                title: LocalizedText::new("Arcade Showcase Complete!", "आर्केड दौर पूरा हुआ!"),
                subtitle: if self.score >= 0 {
                    LocalizedText::new(
                        "Awesome feast! The two-eyed pit devoured the town without ever stopping.",
                        "शानदार! दो आँखों वाले गड्डे ने बिना रुके पूरा शहर सफ़ाचट कर दिया।",
                    )
                } else {
                    LocalizedText::new(
                        "Time is up! Even with negative mine hits, you kept rolling strong.",
                        "समय समाप्त! लाल माइन की टक्कर के बाद भी आप लगातार खेलते रहे।",
                    )
                },
                summary_stats: vec![
                    (
                        LocalizedText::new("Final Score", "अंतिम स्कोर"),
                        if self.score > 0 {
                            format!("+{}", self.score)
                        } else {
                            self.score.to_string()
                        },
                    ),
                    (
                        LocalizedText::new("Objects Swallowed", "निगली गई चीज़ें"),
                        self.eaten_count.to_string(),
                    ),
                    (
                        LocalizedText::new("Tom & Jerry Caught", "टॉम और जेरी पकड़े"),
                        self.caught_runners.to_string(),
                    ),
                    (
                        LocalizedText::new("Peak Tier & Size", "अधिकतम स्तर व आकार"),
                        format!("T{} ({:.1}x)", self.max_tier_reached, growth_mult),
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

impl ArcadeGameEngine for HungryHoleEngine {
    fn id(&self) -> GameId {
        GameId::HungryHole
    }

    fn meta(&self) -> &'static GameMeta {
        &HUNGRY_HOLE_META
    }

    fn modes(&self) -> &'static [GameModeOption] {
        &HUNGRY_HOLE_MODES
    }

    fn default_mode(&self) -> &'static str {
        "zen"
    }

    fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    fn reset(&mut self, mode: Option<&str>, seed: Option<u64>) {
        if let Some(m) = mode {
            self.mode = if m == "arcade" { Mode::Arcade } else { Mode::Zen };
        }
        let eff_seed = seed.unwrap_or(DEFAULT_SEED);
        self.rng = SplitMix64::from_seed(Seed64::new(eff_seed));

        self.sim_time = 0.0;
        self.time_left = ARCADE_DURATION_SEC;
        self.round_completed = false;
        self.score = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.tier = 1;
        self.max_tier_reached = 1;
        self.eaten_count = 0;
        self.caught_runners = 0;
        self.wave_count = 1;
        self.runner_respawn_timer = 0.0;

        self.hole_x = START_X;
        self.hole_y = START_Y;
        self.hole_vx = 0.0;
        self.hole_vy = 0.0;
        self.hole_radius = START_RADIUS;
        self.target_radius = START_RADIUS;
        self.look_x = 0.0;
        self.look_y = 0.2;
        self.blink_timer = 2.0;
        self.blink_progress = 0.0;
        self.chomp_anim = 0.0;
        self.shield_timer = 0.0;
        self.pulse_cooldown = 0.0;
        self.pulse_active_timer = 0.0;

        self.cam_x = START_X;
        self.cam_y = START_Y;
        self.cam_zoom = 1.05;
        self.flash_positive = 0.0;
        self.flash_negative = 0.0;

        self.props = create_initial_props(&mut self.rng, None);
        self.runners = create_initial_runners(&mut self.rng, START_X, START_Y);
        self.hazards = create_initial_hazards(&mut self.rng);
        self.rings.clear();
        self.popups.clear();
        self.frame_bursts.clear();

        self.toast_text = None;
        self.toast_timer = 0.0;
    }

    fn update(&mut self, dt: f32, input: &GameInputState, reduced_motion: bool) -> GameFrameSnapshot {
        let safe_dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.016
        };
        self.last_reduced_motion = if reduced_motion { 1.0 } else { 0.0 };
        self.frame_bursts.clear();

        let vw = if input.viewport_w.is_finite() && input.viewport_w > 1.0 {
            input.viewport_w
        } else {
            self.viewport_w
        };
        let vh = if input.viewport_h.is_finite() && input.viewport_h > 1.0 {
            input.viewport_h
        } else {
            self.viewport_h
        };
        self.viewport_w = vw.max(1.0);
        self.viewport_h = vh.max(1.0);

        let min_dim = self.viewport_w.max(240.0).min(self.viewport_h.max(240.0));
        let base_scale = (min_dim / 680.0).clamp(0.72, 1.25);
        let target_zoom = ((1.36 / (self.hole_radius / START_RADIUS).powf(0.44)) * base_scale)
            .clamp(0.46, 1.55);
        self.cam_zoom = lerp(self.cam_zoom, target_zoom, (safe_dt * 6.0).min(1.0));

        self.flash_positive = (self.flash_positive - safe_dt * 2.4).max(0.0);
        self.flash_negative = (self.flash_negative - safe_dt * 2.2).max(0.0);
        self.chomp_anim = (self.chomp_anim - safe_dt * 4.5).max(0.0);
        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - safe_dt).max(0.0);
            if self.toast_timer == 0.0 {
                self.toast_text = None;
            }
        }

        if self.round_completed {
            return self.build_snapshot(None, None);
        }

        self.sim_time += safe_dt;

        if self.mode == Mode::Arcade {
            self.time_left = (self.time_left - safe_dt).max(0.0);
            if self.time_left <= 0.0 {
                self.round_completed = true;
                return self.build_snapshot(Some(SoundCue::TierUp), None);
            }
        }

        self.shield_timer = (self.shield_timer - safe_dt).max(0.0);
        self.pulse_cooldown = (self.pulse_cooldown - safe_dt).max(0.0);
        self.pulse_active_timer = (self.pulse_active_timer - safe_dt).max(0.0);
        if self.combo_timer > 0.0 {
            self.combo_timer = (self.combo_timer - safe_dt).max(0.0);
            if self.combo_timer == 0.0 {
                self.combo = 0;
            }
        }

        let mut sound_cue: Option<SoundCue> = None;
        let mut last_score_event: Option<ScoreEvent> = None;

        if input.action_just_pressed && self.pulse_cooldown <= 0.0 {
            self.pulse_cooldown = PULSE_COOLDOWN_SEC;
            self.pulse_active_timer = PULSE_ACTIVE_SEC;
            sound_cue = Some(SoundCue::Dash);
            self.rings.push(ShockwaveRing {
                x: self.hole_x,
                y: self.hole_y,
                radius: self.hole_radius * 0.9,
                max_radius: self.hole_radius * 4.1 + 85.0,
                alpha: 0.9,
                color: [0.22, 0.85, 0.96, 1.0],
                thickness: 0.14,
            });
            self.frame_bursts.push(ParticleBurst {
                x: self.hole_x,
                y: self.hole_y,
                count: if reduced_motion { 6 } else { 16 },
                color: [0.22, 0.85, 0.96, 1.0],
                speed: 190.0,
                radius: 5.0,
            });
            self.popups.push(FloatingPopup {
                x: self.hole_x,
                y: self.hole_y - self.hole_radius - 14.0,
                vy: -38.0,
                text: OwnedLocalizedText::new("Pulse!", "पल्स!"),
                color: "#67e8f9",
                life: 0.75,
                max_life: 0.75,
                scale: 1.0,
            });
        }

        let in_mx = if input.move_x.is_finite() { input.move_x } else { 0.0 };
        let in_my = if input.move_y.is_finite() { input.move_y } else { 0.0 };
        let mut move_dir_x = 0.0_f32;
        let mut move_dir_y = 0.0_f32;

        if in_mx.abs() > 0.01 || in_my.abs() > 0.01 {
            let mag = in_mx.hypot(in_my).max(1.0);
            move_dir_x = in_mx / mag;
            move_dir_y = in_my / mag;
        } else if input.pointer_active || input.pointer_down {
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
            let target_world_x = (screen_x - self.viewport_w * 0.5) / self.cam_zoom + self.cam_x;
            let target_world_y = (screen_y - self.viewport_h * 0.5) / self.cam_zoom + self.cam_y;
            let dx = target_world_x - self.hole_x;
            let dy = target_world_y - self.hole_y;
            let dist = dx.hypot(dy);
            if dist > 6.0 {
                let strength = (dist / 75.0).clamp(0.35, 1.0);
                move_dir_x = (dx / dist) * strength;
                move_dir_y = (dy / dist) * strength;
            }
        }

        let base_speed = (305.0 + ((self.hole_radius - START_RADIUS) * 0.85).min(115.0))
            * if self.pulse_active_timer > 0.0 { 1.24 } else { 1.0 };
        let target_vx = move_dir_x * base_speed;
        let target_vy = move_dir_y * base_speed;
        let accel = (safe_dt * 11.0).min(1.0);
        self.hole_vx = lerp(self.hole_vx, target_vx, accel);
        self.hole_vy = lerp(self.hole_vy, target_vy, accel);

        self.hole_x = (self.hole_x + self.hole_vx * safe_dt)
            .clamp(self.hole_radius + 16.0, WORLD_W - self.hole_radius - 16.0);
        self.hole_y = (self.hole_y + self.hole_vy * safe_dt)
            .clamp(self.hole_radius + 16.0, WORLD_H - self.hole_radius - 16.0);

        self.hole_radius = lerp(self.hole_radius, self.target_radius, (safe_dt * 7.5).min(1.0));

        let vel_mag = self.hole_vx.hypot(self.hole_vy);
        if vel_mag > 15.0 {
            let eye_t = (safe_dt * 8.0).min(1.0);
            self.look_x = lerp(self.look_x, self.hole_vx / vel_mag, eye_t);
            self.look_y = lerp(self.look_y, self.hole_vy / vel_mag, eye_t);
        }
        self.blink_timer -= safe_dt;
        if self.blink_timer <= 0.0 {
            self.blink_progress += safe_dt * 9.0;
            if self.blink_progress >= 2.0 {
                self.blink_progress = 0.0;
                self.blink_timer = 2.2 + self.rng.next_f32() * 2.4;
            }
        }

        let half_view_w = (self.viewport_w * 0.5) / self.cam_zoom;
        let half_view_h = (self.viewport_h * 0.5) / self.cam_zoom;
        let target_cam_x = if half_view_w * 2.0 >= WORLD_W {
            WORLD_W * 0.5
        } else {
            self.hole_x.clamp(half_view_w, WORLD_W - half_view_w)
        };
        let target_cam_y = if half_view_h * 2.0 >= WORLD_H {
            WORLD_H * 0.5
        } else {
            self.hole_y.clamp(half_view_h, WORLD_H - half_view_h)
        };
        let cam_t = (safe_dt * 7.0).min(1.0);
        self.cam_x = lerp(self.cam_x, target_cam_x, cam_t);
        self.cam_y = lerp(self.cam_y, target_cam_y, cam_t);

        // Update props
        let pull_range = self.hole_radius * 3.8 + 90.0;
        let mut remaining_active_props = 0usize;
        let mut pending_toast: Option<(String, String, MetricTone, f32)> = None;

        for prop in &mut self.props {
            if prop.eaten {
                continue;
            }
            if prop.shake > 0.0 {
                prop.shake = (prop.shake - safe_dt * 2.5).max(0.0);
            }
            if prop.falling {
                prop.fall_progress += safe_dt * 5.2;
                let ft = (safe_dt * 14.0).min(1.0);
                prop.x = lerp(prop.x, self.hole_x, ft);
                prop.y = lerp(prop.y, self.hole_y, ft);
                prop.rotation += prop.fall_spin * safe_dt * 3.0;
                prop.scale = (1.0 - prop.fall_progress * 0.9).max(0.05);
                if prop.fall_progress >= 1.0 {
                    prop.eaten = true;
                }
                continue;
            }

            remaining_active_props += 1;

            let dx = self.hole_x - prop.x;
            let dy = self.hole_y - prop.y;
            let dist = dx.hypot(dy);
            let is_edible = prop.size < self.hole_radius * 0.94;

            if is_edible {
                if self.pulse_active_timer > 0.0 && dist > 1.0 && dist < pull_range {
                    let pull_strength = (1.0 - dist / pull_range) * 320.0 + 95.0;
                    prop.x += (dx / dist) * pull_strength * safe_dt;
                    prop.y += (dy / dist) * pull_strength * safe_dt;
                } else if dist > 1.0 && dist < self.hole_radius * 1.15 + prop.size * 0.2 {
                    let rim_pull = 140.0;
                    prop.x += (dx / dist) * rim_pull * safe_dt;
                    prop.y += (dy / dist) * rim_pull * safe_dt;
                }

                let new_dist = (self.hole_x - prop.x).hypot(self.hole_y - prop.y);
                let swallow_dist = if self.pulse_active_timer > 0.0 {
                    self.hole_radius * 1.05
                } else {
                    (self.hole_radius * 0.94 - prop.size * 0.25).max(10.0)
                };

                if new_dist < swallow_dist {
                    prop.falling = true;
                    self.eaten_count += 1;
                    self.combo = if self.combo_timer > 0.0 {
                        (self.combo + 1).min(10)
                    } else {
                        1
                    };
                    self.combo_timer = 2.6;
                    let mult = (1.0 + ((self.combo - 1) / 2) as f32 * 0.5).min(3.0);
                    let gained = (prop.points as f32 * mult).round() as i32;

                    self.score = self.score.saturating_add(gained);
                    self.best_score = self.best_score.max(self.score);

                    let area_gain = prop.size * prop.size * 0.18;
                    self.target_radius = MAX_RADIUS
                        .min((self.target_radius * self.target_radius + area_gain).sqrt());

                    let next_tier = compute_tier(self.target_radius);
                    if next_tier > self.tier {
                        self.tier = next_tier;
                        self.max_tier_reached = self.max_tier_reached.max(next_tier);
                        sound_cue = Some(SoundCue::TierUp);
                        if let Some(t) = tier_toast(next_tier) {
                            pending_toast = Some((t.en.to_string(), t.hi.to_string(), MetricTone::Positive, 2.8));
                        }
                        self.rings.push(ShockwaveRing {
                            x: self.hole_x,
                            y: self.hole_y,
                            radius: self.hole_radius,
                            max_radius: self.hole_radius * 3.2,
                            alpha: 0.95,
                            color: [0.99, 0.82, 0.22, 1.0],
                            thickness: 0.16,
                        });
                    } else if sound_cue != Some(SoundCue::TierUp) && sound_cue != Some(SoundCue::Special) {
                        sound_cue = Some(SoundCue::Positive);
                    }

                    self.flash_positive = (self.flash_positive + 0.55).min(1.0);
                    self.chomp_anim = 1.0;

                    self.rings.push(ShockwaveRing {
                        x: prop.x,
                        y: prop.y,
                        radius: (prop.size * 0.8).max(8.0),
                        max_radius: prop.size * 2.4 + 24.0,
                        alpha: 0.85,
                        color: [0.98, 0.8, 0.24, 1.0],
                        thickness: 0.15,
                    });

                    self.frame_bursts.push(ParticleBurst {
                        x: prop.x,
                        y: prop.y,
                        count: if reduced_motion { 4 } else { 10 },
                        color: prop.color,
                        speed: 145.0,
                        radius: 4.5,
                    });

                    let yum = YUM_WORDS[((self.eaten_count - 1) as usize) % YUM_WORDS.len()];
                    let popup_text = if mult >= 2.0 {
                        OwnedLocalizedText::new(
                            format!("+{} {}", gained, yum.en),
                            format!("+{} {}", gained, yum.hi),
                        )
                    } else {
                        OwnedLocalizedText::new(format!("+{}", gained), format!("+{}", gained))
                    };
                    self.popups.push(FloatingPopup {
                        x: prop.x,
                        y: prop.y - 12.0,
                        vy: -44.0,
                        text: popup_text,
                        color: "#fde047",
                        life: 0.95,
                        max_life: 0.95,
                        scale: if mult >= 2.0 { 1.15 } else { 1.0 },
                    });

                    last_score_event = Some(ScoreEvent {
                        delta: gained,
                        total_score: self.score,
                        world_x: prop.x,
                        world_y: prop.y,
                        label: None,
                    });
                }
            } else {
                let min_sep = self.hole_radius + prop.size * 0.72;
                if dist > 0.01 && dist < min_sep {
                    let overlap = min_sep - dist;
                    self.hole_x = (self.hole_x + (dx / dist) * overlap * 0.65)
                        .clamp(self.hole_radius + 16.0, WORLD_W - self.hole_radius - 16.0);
                    self.hole_y = (self.hole_y + (dy / dist) * overlap * 0.65)
                        .clamp(self.hole_radius + 16.0, WORLD_H - self.hole_radius - 16.0);
                    prop.shake = 0.25;
                }
            }
        }

        if let Some((en, hi, tone, dur)) = pending_toast {
            self.set_toast(en, hi, tone, dur);
        }

        if remaining_active_props <= 8 {
            self.wave_count += 1;
            self.props = create_initial_props(
                &mut self.rng,
                Some((self.hole_x, self.hole_y, self.hole_radius + 24.0)),
            );
            self.set_toast(
                format!("Wave {}! Fresh city props spawned!", self.wave_count),
                format!("लहर {}! शहर की नई चीज़ें आ गई हैं!", self.wave_count),
                MetricTone::Neutral,
                2.5,
            );
        }

        // Update Tom & Jerry bonus runners
        let mut active_runner_count = 0usize;
        for r in &mut self.runners {
            if r.eaten {
                continue;
            }
            if r.falling {
                r.fall_progress += safe_dt * 4.8;
                let ft = (safe_dt * 15.0).min(1.0);
                r.x = lerp(r.x, self.hole_x, ft);
                r.y = lerp(r.y, self.hole_y, ft);
                r.rotation += r.fall_spin * safe_dt * 3.0;
                r.scale = (1.0 - r.fall_progress * 0.9).max(0.05);
                if r.fall_progress >= 1.0 {
                    r.eaten = true;
                }
                continue;
            }

            active_runner_count += 1;
            let dx = r.x - self.hole_x;
            let dy = r.y - self.hole_y;
            let dist_to_hole = dx.hypot(dy);

            r.panicking = dist_to_hole < self.hole_radius + 165.0;
            r.wander_timer -= safe_dt;
            if r.wander_timer <= 0.0 {
                r.wander_timer = 0.55 + self.rng.next_f32() * 0.9;
                r.wander_angle += (self.rng.next_f32() - 0.5) * 1.9;
            }

            let mut desired_angle = r.wander_angle;
            let mut target_speed = match r.kind {
                RunnerKind::Jerry => 145.0,
                RunnerKind::Tom => 132.0,
            };
            if r.panicking && dist_to_hole > 1.0 {
                let flee_angle = dy.atan2(dx);
                desired_angle = flee_angle + (self.sim_time * 5.0 + r.dodge_phase).sin() * 0.45;
                target_speed = match r.kind {
                    RunnerKind::Jerry => 210.0,
                    RunnerKind::Tom => 185.0,
                };
            }

            if self.pulse_active_timer > 0.0 && dist_to_hole < pull_range && dist_to_hole > 1.0 {
                let pull = 210.0;
                r.x -= (dx / dist_to_hole) * pull * safe_dt;
                r.y -= (dy / dist_to_hole) * pull * safe_dt;
            }

            let rt = (safe_dt * 6.0).min(1.0);
            r.vx = lerp(r.vx, desired_angle.cos() * target_speed, rt);
            r.vy = lerp(r.vy, desired_angle.sin() * target_speed, rt);
            r.x += r.vx * safe_dt;
            r.y += r.vy * safe_dt;

            if r.x < 80.0 || r.x > WORLD_W - 80.0 {
                r.vx = -r.vx;
                r.wander_angle = r.vy.atan2(r.vx);
                r.x = r.x.clamp(80.0, WORLD_W - 80.0);
            }
            if r.y < 80.0 || r.y > WORLD_H - 80.0 {
                r.vy = -r.vy;
                r.wander_angle = r.vy.atan2(r.vx);
                r.y = r.y.clamp(80.0, WORLD_H - 80.0);
            }

            r.rotation = r.vy.atan2(r.vx);
            r.run_cycle += safe_dt * 12.0;

            let catch_dist = (r.x - self.hole_x).hypot(r.y - self.hole_y);
            if r.size < self.hole_radius * 0.94 && catch_dist < self.hole_radius * 0.96 {
                r.falling = true;
                self.caught_runners += 1;
                self.eaten_count += 1;
                let bonus = r.points;
                self.score = self.score.saturating_add(bonus);
                self.best_score = self.best_score.max(self.score);
                self.target_radius = MAX_RADIUS
                    .min((self.target_radius * self.target_radius + r.size * r.size * 0.35).sqrt());
                let next_tier = compute_tier(self.target_radius);
                if next_tier > self.tier {
                    self.tier = next_tier;
                    self.max_tier_reached = self.max_tier_reached.max(next_tier);
                }

                sound_cue = Some(SoundCue::Special);
                self.flash_positive = (self.flash_positive + 0.85).min(1.0);
                self.chomp_anim = 1.0;

                self.rings.push(ShockwaveRing {
                    x: r.x,
                    y: r.y,
                    radius: r.size,
                    max_radius: r.size * 4.5 + 32.0,
                    alpha: 0.95,
                    color: [0.99, 0.84, 0.24, 1.0],
                    thickness: 0.16,
                });
                self.frame_bursts.push(ParticleBurst {
                    x: r.x,
                    y: r.y,
                    count: if reduced_motion { 6 } else { 18 },
                    color: [0.99, 0.84, 0.24, 1.0],
                    speed: 200.0,
                    radius: 5.0,
                });

                self.popups.push(FloatingPopup {
                    x: r.x,
                    y: r.y - 16.0,
                    vy: -48.0,
                    text: OwnedLocalizedText::new(
                        format!("{} +{}!", r.name.en, bonus),
                        format!("{} +{}!", r.name.hi, bonus),
                    ),
                    color: "#fde047",
                    life: 1.25,
                    max_life: 1.25,
                    scale: 1.22,
                });

                self.toast_text = Some(OwnedLocalizedText::new(
                    format!("Caught {}! +{} bonus points!", r.name.en, bonus),
                    format!("{} को पकड़ा! +{} बोनस अंक!", r.name.hi, bonus),
                ));
                self.toast_tone = MetricTone::Positive;
                self.toast_timer = 2.2;

                last_score_event = Some(ScoreEvent {
                    delta: bonus,
                    total_score: self.score,
                    world_x: r.x,
                    world_y: r.y,
                    label: Some(r.name.pick(self.locale).to_string()),
                });
            }
        }

        if active_runner_count == 0 {
            self.runner_respawn_timer += safe_dt;
            if self.runner_respawn_timer >= RUNNER_RESPAWN_SEC {
                self.runner_respawn_timer = 0.0;
                let spawn_x = if self.hole_x > WORLD_W * 0.5 { 480.0 } else { 1520.0 };
                let spawn_y = if self.hole_y > WORLD_H * 0.5 { 420.0 } else { 1080.0 };
                self.runners = create_initial_runners(&mut self.rng, spawn_x, spawn_y);
            }
        }

        // Update Crimson Spiky Hazard Mines & Toxic Drums (non-lethal signed -ve scoring)
        for h in &mut self.hazards {
            h.cooldown = (h.cooldown - safe_dt).max(0.0);
            h.patrol_angle += h.patrol_speed * safe_dt;
            h.spin += safe_dt * if reduced_motion { 0.6 } else { 2.3 };
            h.pulse_phase += safe_dt * 4.0;

            h.x = (h.base_x + h.patrol_angle.cos() * h.patrol_radius).clamp(60.0, WORLD_W - 60.0);
            h.y = (h.base_y + h.patrol_angle.sin() * h.patrol_radius).clamp(60.0, WORLD_H - 60.0);

            if self.shield_timer <= 0.0 && h.cooldown <= 0.0 {
                let dx = self.hole_x - h.x;
                let dy = self.hole_y - h.y;
                let dist = dx.hypot(dy);
                if dist < self.hole_radius * 0.78 + h.size * 0.78 {
                    let penalty = if self.tier >= 3 { -30 } else { -20 };
                    self.score = self.score.saturating_add(penalty);
                    self.combo = 0;
                    self.combo_timer = 0.0;

                    self.target_radius = MIN_SAFE_RADIUS.max(self.target_radius - 4.0);
                    self.hole_radius = MIN_SAFE_RADIUS.max(self.hole_radius - 2.0);
                    self.tier = compute_tier(self.target_radius);

                    let nx = if dist > 0.01 { dx / dist } else { 0.0 };
                    let ny = if dist > 0.01 { dy / dist } else { -1.0 };
                    self.hole_vx = nx * 245.0;
                    self.hole_vy = ny * 245.0;

                    self.shield_timer = 1.0;
                    h.cooldown = 1.1;
                    self.flash_negative = 1.0;
                    sound_cue = Some(SoundCue::Negative);

                    self.rings.push(ShockwaveRing {
                        x: h.x,
                        y: h.y,
                        radius: h.size,
                        max_radius: h.size * 4.2 + 28.0,
                        alpha: 0.95,
                        color: [0.95, 0.16, 0.22, 1.0],
                        thickness: 0.18,
                    });
                    self.frame_bursts.push(ParticleBurst {
                        x: h.x,
                        y: h.y,
                        count: if reduced_motion { 6 } else { 18 },
                        color: [0.95, 0.18, 0.22, 1.0],
                        speed: 195.0,
                        radius: 5.0,
                    });

                    self.popups.push(FloatingPopup {
                        x: h.x,
                        y: h.y - 16.0,
                        vy: -42.0,
                        text: OwnedLocalizedText::new(
                            format!("{}", penalty),
                            format!("{}", penalty),
                        ),
                        color: "#fca5a5",
                        life: 1.1,
                        max_life: 1.1,
                        scale: 1.2,
                    });

                    self.toast_text = Some(OwnedLocalizedText::new(
                        format!("Hazard mine hit! {} pts — keep rolling!", penalty),
                        format!("ख़तरनाक माइन से टक्कर! {} अंक — खेल जारी रखें!", penalty),
                    ));
                    self.toast_tone = MetricTone::Negative;
                    self.toast_timer = 2.2;

                    last_score_event = Some(ScoreEvent {
                        delta: penalty,
                        total_score: self.score,
                        world_x: h.x,
                        world_y: h.y,
                        label: None,
                    });
                }
            }
        }

        // Update shockwave rings (bounded)
        let ring_t = (safe_dt * 7.5).min(1.0);
        for ring in &mut self.rings {
            ring.radius = lerp(ring.radius, ring.max_radius, ring_t);
            ring.alpha -= safe_dt * 1.9;
        }
        self.rings.retain(|r| r.alpha > 0.02);
        if self.rings.len() > 48 {
            let drain = self.rings.len() - 48;
            self.rings.drain(0..drain);
        }

        // Update floating text popups (bounded)
        for p in &mut self.popups {
            p.life -= safe_dt;
            p.y += p.vy * safe_dt;
        }
        self.popups.retain(|p| p.life > 0.0);
        if self.popups.len() > 32 {
            let drain = self.popups.len() - 32;
            self.popups.drain(0..drain);
        }

        self.build_snapshot(sound_cue, last_score_event)
    }

    fn snapshot(&self) -> GameFrameSnapshot {
        self.build_snapshot(None, None)
    }

    fn render_scene(&self) -> RenderScene {
        let mut instances: Vec<RenderInstance> = Vec::with_capacity(256);

        // 1. Shockwave rings
        for ring in &self.rings {
            instances.push(RenderInstance::new(
                ring.x,
                ring.y,
                ring.radius,
                ring.radius,
                0.0,
                SdfShapeKind::Ring,
                ring.thickness,
                0.0,
                [ring.color[0], ring.color[1], ring.color[2], ring.alpha],
                [1.0, 1.0, 1.0, ring.alpha * 0.5],
            ));
        }

        // 2. World props
        for prop in &self.props {
            if prop.eaten {
                continue;
            }
            let edible = prop.size < self.hole_radius * 0.94;
            let shake_offset = if prop.shake > 0.0 {
                (self.sim_time * 55.0).sin() * prop.shake * 5.0
            } else {
                0.0
            };
            let sx = prop.size * prop.scale;
            let sy = prop.size * prop.aspect_y * prop.scale;
            let alpha = if edible { 1.0 } else { 0.86 };

            instances.push(RenderInstance::new(
                prop.x + shake_offset,
                prop.y,
                sx,
                sy,
                prop.rotation,
                prop.shape,
                prop.param0,
                if edible { 1.0 } else { 0.0 },
                [prop.color[0], prop.color[1], prop.color[2], alpha],
                [
                    prop.accent_color[0],
                    prop.accent_color[1],
                    prop.accent_color[2],
                    alpha,
                ],
            ));

            if prop.tier >= 4 && !prop.falling {
                let cap_shape = if prop.kind == PropKind::Clocktower {
                    SdfShapeKind::Circle
                } else {
                    SdfShapeKind::Star4
                };
                instances.push(RenderInstance::new(
                    prop.x + shake_offset,
                    prop.y,
                    sx * 0.52,
                    sy * 0.52,
                    prop.rotation + 0.4,
                    cap_shape,
                    0.35,
                    0.0,
                    prop.accent_color,
                    prop.color,
                ));
            }
        }

        // 3. Tom & Jerry runners
        for r in &self.runners {
            if r.eaten {
                continue;
            }
            let sc = r.size * r.scale;
            let wobble = r.run_cycle.sin() * 0.14;
            let fwd_x = r.rotation.cos();
            let fwd_y = r.rotation.sin();
            let perp_x = -fwd_y;
            let perp_y = fwd_x;

            instances.push(RenderInstance::new(
                r.x,
                r.y,
                sc * 1.15,
                sc * 0.78,
                r.rotation + wobble,
                SdfShapeKind::Ellipse,
                0.1,
                r.run_cycle,
                r.color,
                r.accent_color,
            ));

            let ear_offset_fwd = sc * 0.45;
            let ear_offset_side = sc * 0.48;
            let (ear_shape, ear_scale) = match r.kind {
                RunnerKind::Jerry => (SdfShapeKind::Circle, sc * 0.42),
                RunnerKind::Tom => (SdfShapeKind::Triangle, sc * 0.38),
            };
            for side in [-1.0_f32, 1.0_f32] {
                instances.push(RenderInstance::new(
                    r.x + fwd_x * ear_offset_fwd + perp_x * ear_offset_side * side,
                    r.y + fwd_y * ear_offset_fwd + perp_y * ear_offset_side * side,
                    ear_scale,
                    ear_scale,
                    r.rotation + side * 0.4,
                    ear_shape,
                    0.2,
                    0.0,
                    r.color,
                    r.accent_color,
                ));
            }
        }

        // 4. Crimson Spiky Hazard Mines & Toxic Drums
        for h in &self.hazards {
            let pulse = 0.85 + 0.18 * h.pulse_phase.sin();
            instances.push(RenderInstance::new(
                h.x,
                h.y,
                h.size * 1.48 * pulse,
                h.size * 1.48 * pulse,
                0.0,
                SdfShapeKind::Ring,
                0.14,
                h.pulse_phase,
                [0.94, 0.14, 0.2, 0.55],
                [1.0, 0.3, 0.28, 0.8],
            ));

            let spike_count = 6;
            for i in 0..spike_count {
                let ang = h.spin + (i as f32 / spike_count as f32) * TAU;
                let dist = h.size * 0.92;
                instances.push(RenderInstance::new(
                    h.x + ang.cos() * dist,
                    h.y + ang.sin() * dist,
                    h.size * 0.42,
                    h.size * 0.42,
                    ang + FRAC_PI_2,
                    SdfShapeKind::Triangle,
                    0.2,
                    0.0,
                    [0.92, 0.12, 0.18, 1.0],
                    [0.98, 0.26, 0.24, 1.0],
                ));
            }

            instances.push(RenderInstance::new(
                h.x,
                h.y,
                h.size,
                h.size,
                h.spin * 0.5,
                match h.kind {
                    HazardKind::Drum => SdfShapeKind::RoundRect,
                    HazardKind::Mine => SdfShapeKind::Circle,
                },
                0.35,
                h.pulse_phase,
                [0.86, 0.1, 0.16, 1.0],
                [0.99, 0.25, 0.25, 1.0],
            ));

            instances.push(RenderInstance::new(
                h.x,
                h.y,
                h.size * 0.48,
                h.size * 0.48,
                -h.spin,
                SdfShapeKind::Star4,
                0.4,
                0.0,
                [0.99, 0.8, 0.18, 1.0],
                [0.95, 0.18, 0.22, 1.0],
            ));
        }

        // 5. Player Hungry Hole (Two eyes + snapping teeth)
        let hr = self.hole_radius;
        let aura_color: Rgba = if self.shield_timer > 0.0 {
            [0.4, 0.9, 1.0, 0.78]
        } else if self.pulse_active_timer > 0.0 {
            [0.22, 0.88, 0.98, 0.85]
        } else {
            [0.96, 0.68, 0.2, 0.42]
        };
        let aura_mult = if self.pulse_active_timer > 0.0 { 1.48 } else { 1.24 };

        // Outer gravity aura ring
        instances.push(RenderInstance::new(
            self.hole_x,
            self.hole_y,
            hr * aura_mult,
            hr * aura_mult,
            0.0,
            SdfShapeKind::Ring,
            0.12,
            self.sim_time,
            aura_color,
            [1.0, 1.0, 1.0, 0.4],
        ));

        // Rim circle
        instances.push(RenderInstance::new(
            self.hole_x,
            self.hole_y,
            hr,
            hr,
            0.0,
            SdfShapeKind::Circle,
            0.2,
            0.0,
            [0.11, 0.14, 0.24, 1.0],
            if self.shield_timer > 0.0 {
                [0.45, 0.92, 1.0, 1.0]
            } else {
                [0.96, 0.68, 0.22, 1.0]
            },
        ));

        // Deep dark abyss center
        instances.push(RenderInstance::new(
            self.hole_x,
            self.hole_y,
            hr * 0.84,
            hr * 0.84,
            0.0,
            SdfShapeKind::Circle,
            0.0,
            0.0,
            [0.015, 0.02, 0.05, 1.0],
            [0.05, 0.07, 0.14, 1.0],
        ));

        // 8 snapping ivory rim teeth
        let tooth_count = 8;
        let tooth_bite = self.chomp_anim * 0.22;
        for i in 0..tooth_count {
            let ang = (i as f32 / tooth_count as f32) * TAU + self.sim_time * 0.35;
            let tooth_dist = hr * (0.8 - tooth_bite);
            instances.push(RenderInstance::new(
                self.hole_x + ang.cos() * tooth_dist,
                self.hole_y + ang.sin() * tooth_dist,
                (hr * 0.13).max(2.6),
                (hr * 0.14).max(2.6),
                ang - FRAC_PI_2,
                SdfShapeKind::Triangle,
                0.1,
                0.0,
                [0.98, 0.97, 0.92, 0.95],
                [0.85, 0.82, 0.72, 1.0],
            ));
        }

        // Two expressive tracking eyes on the upper pit rim
        let blink_scale = 1.0 - (self.blink_progress.min(1.0) * PI).sin() * 0.88;
        let eye_spread_x = hr * 0.34;
        let eye_offset_y = -hr * 0.42;
        let eye_r = (hr * 0.21).max(4.5);
        let pupil_r = (eye_r * 0.5).max(2.2);

        for side in [-1.0_f32, 1.0_f32] {
            let ex = self.hole_x + side * eye_spread_x;
            let ey = self.hole_y + eye_offset_y;
            instances.push(RenderInstance::new(
                ex,
                ey,
                eye_r,
                (eye_r * blink_scale).max(1.2),
                0.0,
                SdfShapeKind::Circle,
                0.0,
                0.0,
                [0.99, 0.99, 1.0, 1.0],
                [0.15, 0.2, 0.32, 1.0],
            ));
            if blink_scale > 0.35 {
                instances.push(RenderInstance::new(
                    ex + self.look_x * eye_r * 0.36,
                    ey + self.look_y * eye_r * 0.36,
                    pupil_r,
                    (pupil_r * blink_scale).max(1.0),
                    0.0,
                    SdfShapeKind::Circle,
                    0.0,
                    0.0,
                    [0.06, 0.08, 0.14, 1.0],
                    [1.0, 1.0, 1.0, 0.8],
                ));
            }
        }

        if instances.len() > MAX_INSTANCES {
            instances.truncate(MAX_INSTANCES);
        }

        let floating_labels = self
            .popups
            .iter()
            .map(|p| FloatingLabel {
                world_x: p.x,
                world_y: p.y,
                text: p.text.pick(self.locale).to_string(),
                color: p.color,
                alpha: (p.life / (p.max_life * 0.45).max(0.01)).clamp(0.0, 1.0),
                scale: p.scale,
                pill_bg: None,
            })
            .collect();

        RenderScene {
            world_w: WORLD_W,
            world_h: WORLD_H,
            cam_x: self.cam_x,
            cam_y: self.cam_y,
            cam_zoom: self.cam_zoom,
            backdrop: BackdropUniforms::new(
                0.0,
                self.sim_time,
                self.cam_x,
                self.cam_y,
                self.cam_zoom,
                WORLD_W,
                WORLD_H,
                self.viewport_w,
                self.viewport_h,
                self.hole_x,
                self.hole_y,
                self.hole_radius,
                self.flash_negative,
                self.flash_positive,
                self.last_reduced_motion,
            ),
            instances,
            particle_bursts: self.frame_bursts.clone(),
            floating_labels,
        }
    }

    fn world_metrics(&self) -> WorldMetrics {
        let mut nearest_positive: Option<(f32, f32)> = None;
        let mut nearest_pos_dist = f32::INFINITY;

        for prop in &self.props {
            if prop.eaten || prop.falling || prop.size >= self.hole_radius * 0.94 {
                continue;
            }
            let dist = (prop.x - self.hole_x).hypot(prop.y - self.hole_y);
            if dist < nearest_pos_dist {
                nearest_pos_dist = dist;
                nearest_positive = Some((prop.x, prop.y));
            }
        }

        for r in &self.runners {
            if r.eaten || r.falling || r.size >= self.hole_radius * 0.94 {
                continue;
            }
            let dist = (r.x - self.hole_x).hypot(r.y - self.hole_y);
            if dist < nearest_pos_dist {
                nearest_pos_dist = dist;
                nearest_positive = Some((r.x, r.y));
            }
        }

        let mut nearest_negative: Option<(f32, f32)> = None;
        let mut nearest_neg_dist = f32::INFINITY;
        for h in &self.hazards {
            let dist = (h.x - self.hole_x).hypot(h.y - self.hole_y);
            if dist < nearest_neg_dist {
                nearest_neg_dist = dist;
                nearest_negative = Some((h.x, h.y));
            }
        }

        WorldMetrics {
            player_x: self.hole_x,
            player_y: self.hole_y,
            nearest_positive,
            nearest_negative,
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn format_timer_clock(sec: f32) -> String {
    let safe = sec.max(0.0).ceil() as u32;
    let mins = safe / 60;
    let rem = safe % 60;
    format!("{:02}:{:02}", mins, rem)
}

fn compute_tier(radius: f32) -> u8 {
    for i in (0..TIER_THRESHOLDS.len()).rev() {
        if radius >= TIER_THRESHOLDS[i] {
            return (i + 1) as u8;
        }
    }
    1
}

fn compute_tier_progress(radius: f32, tier: u8) -> f32 {
    if tier >= 5 {
        return ((radius - TIER_THRESHOLDS[4]) / (MAX_RADIUS - TIER_THRESHOLDS[4])).clamp(0.0, 1.0);
    }
    let idx = (tier.saturating_sub(1) as usize).min(3);
    let cur_min = TIER_THRESHOLDS[idx];
    let next_min = TIER_THRESHOLDS[idx + 1];
    ((radius - cur_min) / (next_min - cur_min).max(1.0)).clamp(0.0, 1.0)
}

fn tier_toast(tier: u8) -> Option<LocalizedText> {
    match tier {
        2 => Some(LocalizedText::new(
            "Tier 2! Swallow benches, hydrants & bikes!",
            "स्तर 2! अब बेंच, हाइड्रेंट और साइकिल निगलें!",
        )),
        3 => Some(LocalizedText::new(
            "Tier 3! Swallow cars, stalls & trees!",
            "स्तर 3! अब कारें, स्टॉल और पेड़ निगलें!",
        )),
        4 => Some(LocalizedText::new(
            "Tier 4! Swallow buses, trucks & cottages!",
            "स्तर 4! अब बसें, ट्रक और घर निगल जाओ!",
        )),
        5 => Some(LocalizedText::new(
            "Tier 5 Mega Pit! Swallow giant skyscrapers!",
            "स्तर 5 महा-गड्डा! अब विशाल इमारतें निगल जाओ!",
        )),
        _ => None,
    }
}

fn is_on_road(x: f32, y: f32, margin: f32) -> bool {
    let in_h_loop = x >= 520.0 - margin
        && x <= 1480.0 + margin
        && ((y >= 325.0 - margin && y <= 445.0 + margin)
            || (y >= 1055.0 - margin && y <= 1175.0 + margin));
    let in_v_loop = y >= 325.0 - margin
        && y <= 1175.0 + margin
        && ((x >= 525.0 - margin && x <= 645.0 + margin)
            || (x >= 1355.0 - margin && x <= 1475.0 + margin));
    let in_ns_ave = x >= 945.0 - margin
        && x <= 1055.0 + margin
        && (y <= 340.0 + margin || y >= 1160.0 - margin);
    let in_ew_ave = y >= 695.0 - margin
        && y <= 805.0 + margin
        && (x <= 540.0 + margin || x >= 1460.0 - margin);
    in_h_loop || in_v_loop || in_ns_ave || in_ew_ave
}

fn is_in_park(x: f32, y: f32, margin: f32) -> bool {
    x >= 665.0 + margin
        && x <= 1335.0 - margin
        && y >= 465.0 + margin
        && y <= 1035.0 - margin
}

fn create_initial_props(
    rng: &mut SplitMix64,
    exclude_center: Option<(f32, f32, f32)>,
) -> Vec<WorldProp> {
    let mut objects: Vec<WorldProp> = Vec::with_capacity(140);
    let (spawn_x, spawn_y, spawn_safe_r) = exclude_center.unwrap_or((START_X, START_Y, 38.0));

    let can_place = |objs: &[WorldProp], x: f32, y: f32, r: f32, pad: f32| -> bool {
        if x < r + 40.0 || x > WORLD_W - r - 40.0 || y < r + 40.0 || y > WORLD_H - r - 40.0 {
            return false;
        }
        let dist_spawn = (x - spawn_x).hypot(y - spawn_y);
        if r > 18.0 && dist_spawn < r + spawn_safe_r + 55.0 {
            return false;
        }
        if dist_spawn < r + spawn_safe_r {
            return false;
        }
        let dist_hazard = (x - START_X).hypot(y - (START_Y + 130.0));
        if dist_hazard < r + 44.0 {
            return false;
        }
        for o in objs {
            if (x - o.x).hypot(y - o.y) < r + o.size + pad {
                return false;
            }
        }
        true
    };

    #[allow(clippy::too_many_arguments)]
    let add_obj = |objs: &mut Vec<WorldProp>,
                   rng: &mut SplitMix64,
                   kind: PropKind,
                   tier: u8,
                   size: f32,
                   points: i32,
                   x: f32,
                   y: f32,
                   shape: SdfShapeKind,
                   color: Rgba,
                   accent_color: Rgba,
                   rotation: f32,
                   aspect_y: f32,
                   param0: f32| {
        let spin_dir = if rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
        let fall_spin = spin_dir * rng.gen_range_f32(1.5, 3.2);
        objs.push(WorldProp {
            kind,
            tier,
            size,
            points,
            x,
            y,
            rotation,
            shape,
            aspect_y,
            param0,
            color,
            accent_color,
            falling: false,
            eaten: false,
            fall_progress: 0.0,
            fall_spin,
            scale: 1.0,
            shake: 0.0,
        });
    };

    // Guaranteed close starter laddoo directly right of spawn
    let first = TIER_1_TEMPLATES[0];
    add_obj(
        &mut objects,
        rng,
        first.kind,
        1,
        first.size,
        first.points,
        START_X + 78.0,
        START_Y,
        first.shape,
        first.color,
        first.accent_color,
        0.0,
        first.aspect_y,
        first.param0,
    );

    // 1. Tier 5 Giant Landmarks
    let t5_specs = [
        (PropKind::Clocktower, 90.0, 240, 250.0, 210.0, SdfShapeKind::RoundRect, 0.22, [0.85, 0.47, 0.04, 1.0], [0.99, 0.95, 0.78, 1.0]),
        (PropKind::Skyscraper, 94.0, 250, 1745.0, 215.0, SdfShapeKind::RoundRect, 0.22, [0.23, 0.51, 0.96, 1.0], [0.75, 0.86, 0.99, 1.0]),
        (PropKind::PlazaTower, 96.0, 250, 245.0, 1285.0, SdfShapeKind::RoundRect, 0.22, [0.55, 0.36, 0.96, 1.0], [0.87, 0.84, 0.99, 1.0]),
        (PropKind::Watertower, 84.0, 230, 1755.0, 1285.0, SdfShapeKind::Circle, 0.22, [0.05, 0.65, 0.91, 1.0], [0.88, 0.95, 0.99, 1.0]),
        (PropKind::Mall, 88.0, 240, 1765.0, 520.0, SdfShapeKind::RoundRect, 0.22, [0.92, 0.32, 0.62, 1.0], [0.98, 0.81, 0.91, 1.0]),
        (PropKind::Stadium, 86.0, 235, 235.0, 980.0, SdfShapeKind::Ellipse, 0.0, [0.08, 0.72, 0.65, 1.0], [0.8, 0.98, 0.95, 1.0]),
    ];
    for &(kind, size, pts, x, y, shape, param0, color, accent) in &t5_specs {
        if can_place(&objects, x, y, size, 12.0) {
            add_obj(&mut objects, rng, kind, 5, size, pts, x, y, shape, color, accent, 0.0, 1.0, param0);
        }
    }

    // 2. Tier 4 Houses, Buses, Trucks, Big Trees
    let house_palettes: [(Rgba, Rgba); 5] = [
        ([0.92, 0.38, 0.14, 1.0], [1.0, 0.93, 0.84, 1.0]),
        ([0.02, 0.52, 0.78, 1.0], [0.88, 0.95, 0.99, 1.0]),
        ([0.49, 0.23, 0.93, 1.0], [0.93, 0.91, 0.99, 1.0]),
        ([0.04, 0.59, 0.41, 1.0], [0.82, 0.98, 0.9, 1.0]),
        ([0.85, 0.47, 0.04, 1.0], [0.99, 0.95, 0.78, 1.0]),
    ];
    let house_spots = [
        (250.0, 510.0),
        (390.0, 210.0),
        (740.0, 175.0),
        (1260.0, 175.0),
        (1600.0, 175.0),
        (1745.0, 985.0),
        (1260.0, 1330.0),
        (740.0, 1330.0),
    ];
    let cardinal_rots = [0.0, FRAC_PI_2, PI, -FRAC_PI_2];
    for &(hx, hy) in &house_spots {
        let (col, acc) = house_palettes[rng.gen_range_usize(house_palettes.len())];
        let sz = rng.gen_range_f32(55.0, 64.0);
        if can_place(&objects, hx, hy, sz, 14.0) {
            let rot = cardinal_rots[rng.gen_range_usize(cardinal_rots.len())];
            add_obj(&mut objects, rng, PropKind::Cottage, 4, sz, 195, hx, hy, SdfShapeKind::RoundRect, col, acc, rot, 0.85, 0.2);
        }
    }

    let road_vehicles = [
        (PropKind::Bus, 800.0, 385.0, 0.0, [0.96, 0.62, 0.04, 1.0], [0.99, 0.95, 0.78, 1.0], 54.0),
        (PropKind::Bus, 1180.0, 1115.0, PI, [0.95, 0.42, 0.14, 1.0], [0.99, 0.92, 0.82, 1.0], 54.0),
        (PropKind::Truck, 585.0, 600.0, FRAC_PI_2, [0.15, 0.39, 0.92, 1.0], [0.97, 0.98, 0.99, 1.0], 50.0),
        (PropKind::Truck, 1415.0, 900.0, -FRAC_PI_2, [0.06, 0.72, 0.5, 1.0], [0.97, 0.98, 0.99, 1.0], 50.0),
    ];
    for &(kind, x, y, rot, col, acc, sz) in &road_vehicles {
        if can_place(&objects, x, y, sz, 12.0) {
            add_obj(&mut objects, rng, kind, 4, sz, 185, x, y, SdfShapeKind::RoundRect, col, acc, rot, 0.56, 0.25);
        }
    }

    let big_tree_cols: [Rgba; 3] = [
        [0.08, 0.5, 0.24, 1.0],
        [0.09, 0.4, 0.2, 1.0],
        [0.18, 0.52, 0.35, 1.0],
    ];
    let mut tries = 0;
    let mut big_trees = 0;
    while big_trees < 5 && tries < 220 {
        tries += 1;
        let x = rng.gen_range_f32(120.0, WORLD_W - 120.0);
        let y = rng.gen_range_f32(120.0, WORLD_H - 120.0);
        if is_on_road(x, y, 56.0) || is_in_park(x, y, -30.0) {
            continue;
        }
        let sz = rng.gen_range_f32(51.0, 58.0);
        if can_place(&objects, x, y, sz, 12.0) {
            let col = big_tree_cols[rng.gen_range_usize(big_tree_cols.len())];
            add_obj(&mut objects, rng, PropKind::TreeBig, 4, sz, 175, x, y, SdfShapeKind::Circle, col, [0.52, 0.88, 0.56, 1.0], 0.0, 1.0, 0.25);
            big_trees += 1;
        }
    }

    // 3. Tier 3 Fountain, Cars, Scooters, Market Stalls, Small Trees
    if can_place(&objects, 1000.0, 585.0, 42.0, 12.0) {
        add_obj(&mut objects, rng, PropKind::Fountain, 3, 42.0, 130, 1000.0, 585.0, SdfShapeKind::Circle, [0.58, 0.64, 0.72, 1.0], [0.22, 0.74, 0.97, 1.0], 0.0, 1.0, 0.25);
    }

    let car_colors: [Rgba; 6] = [
        [0.95, 0.42, 0.16, 1.0],
        [0.23, 0.51, 0.96, 1.0],
        [0.98, 0.8, 0.08, 1.0],
        [0.06, 0.72, 0.5, 1.0],
        [0.66, 0.33, 0.97, 1.0],
        [0.96, 0.44, 0.65, 1.0],
    ];
    let car_slots = [
        (1150.0, 385.0, 0.0),
        (1320.0, 385.0, 0.0),
        (680.0, 1115.0, PI),
        (900.0, 1115.0, PI),
        (585.0, 920.0, FRAC_PI_2),
        (1415.0, 560.0, -FRAC_PI_2),
        (330.0, 750.0, 0.0),
        (1660.0, 750.0, PI),
        (1000.0, 160.0, FRAC_PI_2),
        (1000.0, 1340.0, -FRAC_PI_2),
    ];
    for &(cx, cy, ang) in &car_slots {
        let sz = rng.gen_range_f32(33.0, 39.0);
        if can_place(&objects, cx, cy, sz, 10.0) {
            let col = car_colors[rng.gen_range_usize(car_colors.len())];
            add_obj(&mut objects, rng, PropKind::Car, 3, sz, 95, cx, cy, SdfShapeKind::RoundRect, col, [0.88, 0.95, 0.99, 1.0], ang, 0.62, 0.35);
        }
    }

    let scooter_colors: [Rgba; 3] = [
        [0.02, 0.71, 0.83, 1.0],
        [0.92, 0.7, 0.03, 1.0],
        [0.55, 0.36, 0.96, 1.0],
    ];
    let scooter_slots = [
        (690.0, 385.0, 0.0),
        (1340.0, 1115.0, PI),
        (585.0, 470.0, FRAC_PI_2),
        (1415.0, 1020.0, -FRAC_PI_2),
    ];
    for &(sx, sy, ang) in &scooter_slots {
        if can_place(&objects, sx, sy, 30.0, 10.0) {
            let col = scooter_colors[rng.gen_range_usize(scooter_colors.len())];
            add_obj(&mut objects, rng, PropKind::Scooter, 3, 30.0, 80, sx, sy, SdfShapeKind::Ellipse, col, [0.95, 0.98, 1.0, 1.0], ang, 0.6, 0.0);
        }
    }

    let stall_colors: [Rgba; 3] = [
        [0.15, 0.39, 0.92, 1.0],
        [0.96, 0.62, 0.04, 1.0],
        [0.06, 0.72, 0.5, 1.0],
    ];
    let stall_spots = [(740.0, 520.0), (1260.0, 520.0), (740.0, 975.0), (1260.0, 975.0)];
    for &(mx, my) in &stall_spots {
        if can_place(&objects, mx, my, 38.0, 10.0) {
            let col = stall_colors[rng.gen_range_usize(stall_colors.len())];
            add_obj(&mut objects, rng, PropKind::Stall, 3, 38.0, 105, mx, my, SdfShapeKind::RoundRect, col, [1.0, 1.0, 1.0, 1.0], 0.0, 0.78, 0.2);
        }
    }

    let small_tree_cols: [Rgba; 3] = [
        [0.13, 0.77, 0.37, 1.0],
        [0.09, 0.64, 0.29, 1.0],
        [0.29, 0.87, 0.5, 1.0],
    ];
    tries = 0;
    let mut small_trees = 0;
    while small_trees < 11 && tries < 320 {
        tries += 1;
        let x = rng.gen_range_f32(100.0, WORLD_W - 100.0);
        let y = rng.gen_range_f32(100.0, WORLD_H - 100.0);
        if is_on_road(x, y, 42.0) {
            continue;
        }
        let sz = rng.gen_range_f32(32.0, 39.0);
        if can_place(&objects, x, y, sz, 10.0) {
            let col = small_tree_cols[rng.gen_range_usize(small_tree_cols.len())];
            add_obj(&mut objects, rng, PropKind::TreeSmall, 3, sz, 85, x, y, SdfShapeKind::Circle, col, [0.82, 0.98, 0.86, 1.0], 0.0, 1.0, 0.25);
            small_trees += 1;
        }
    }

    // 4. Tier 2 Park Benches & Urban Props
    let park_benches = [
        (840.0, 700.0, 0.0),
        (1160.0, 700.0, 0.0),
        (840.0, 820.0, 0.0),
        (1160.0, 820.0, 0.0),
        (930.0, 910.0, 0.0),
        (1070.0, 910.0, 0.0),
    ];
    for &(bx, by, ang) in &park_benches {
        if can_place(&objects, bx, by, 24.0, 10.0) {
            add_obj(&mut objects, rng, PropKind::Bench, 2, 24.0, 45, bx, by, SdfShapeKind::RoundRect, [0.71, 0.33, 0.04, 1.0], [0.47, 0.21, 0.06, 1.0], ang, 0.52, 0.25);
        }
    }

    tries = 0;
    let mut t2_count = 0usize;
    while t2_count < 30 && tries < 600 {
        tries += 1;
        let near_park = t2_count < 16;
        let x = if near_park {
            rng.gen_range_f32(460.0, 1540.0)
        } else {
            rng.gen_range_f32(90.0, WORLD_W - 90.0)
        };
        let y = if near_park {
            rng.gen_range_f32(280.0, 1220.0)
        } else {
            rng.gen_range_f32(90.0, WORLD_H - 90.0)
        };
        if is_on_road(x, y, 22.0) {
            continue;
        }
        let spec = TIER_2_TEMPLATES[t2_count % TIER_2_TEMPLATES.len()];
        let sz = spec.size + rng.gen_range_f32(-1.2, 1.8);
        if can_place(&objects, x, y, sz, 10.0) {
            let rot = rng.gen_range_f32(0.0, TAU);
            add_obj(&mut objects, rng, spec.kind, 2, sz, spec.points, x, y, spec.shape, spec.color, spec.accent_color, rot, spec.aspect_y, spec.param0);
            t2_count += 1;
        }
    }

    // 5. Tier 1 Starter Ring & Snacks
    for i in 0..14 {
        let angle = (i as f32 / 14.0) * TAU + rng.gen_range_f32(-0.08, 0.08);
        let dist = rng.gen_range_f32(72.0, 155.0);
        let x = START_X + angle.cos() * dist;
        let y = START_Y + angle.sin() * dist;
        let spec = TIER_1_TEMPLATES[i % TIER_1_TEMPLATES.len()];
        if can_place(&objects, x, y, spec.size, 6.0) {
            let rot = rng.gen_range_f32(0.0, TAU);
            add_obj(&mut objects, rng, spec.kind, 1, spec.size, spec.points, x, y, spec.shape, spec.color, spec.accent_color, rot, spec.aspect_y, spec.param0);
        }
    }

    tries = 0;
    let mut t1_extra = 0usize;
    while t1_extra < 40 && tries < 800 {
        tries += 1;
        let in_central = t1_extra < 26;
        let x = if in_central {
            rng.gen_range_f32(650.0, 1350.0)
        } else {
            rng.gen_range_f32(120.0, WORLD_W - 120.0)
        };
        let y = if in_central {
            rng.gen_range_f32(450.0, 1050.0)
        } else {
            rng.gen_range_f32(120.0, WORLD_H - 120.0)
        };
        let spec = TIER_1_TEMPLATES[t1_extra % TIER_1_TEMPLATES.len()];
        if spec.kind != PropKind::Cone && is_on_road(x, y, 8.0) {
            continue;
        }
        let sz = spec.size + rng.gen_range_f32(-0.7, 1.3);
        if can_place(&objects, x, y, sz, 8.0) {
            let rot = rng.gen_range_f32(0.0, TAU);
            add_obj(&mut objects, rng, spec.kind, 1, sz, spec.points, x, y, spec.shape, spec.color, spec.accent_color, rot, spec.aspect_y, spec.param0);
            t1_extra += 1;
        }
    }

    objects
}

fn create_initial_runners(rng: &mut SplitMix64, hole_x: f32, hole_y: f32) -> Vec<RunnerEntity> {
    let jx = (hole_x + 150.0).clamp(160.0, WORLD_W - 160.0);
    let jy = (hole_y - 70.0).clamp(160.0, WORLD_H - 160.0);
    let tx = (hole_x - 145.0).clamp(160.0, WORLD_W - 160.0);
    let ty = (hole_y - 90.0).clamp(160.0, WORLD_H - 160.0);

    vec![
        RunnerEntity {
            kind: RunnerKind::Jerry,
            name: LocalizedText::new("Jerry", "जेरी"),
            size: 14.0,
            points: 180,
            x: jx,
            y: jy,
            vx: 112.0,
            vy: 36.0,
            rotation: 0.3,
            run_cycle: 0.0,
            dodge_phase: rng.gen_range_f32(0.0, TAU),
            wander_timer: 0.7,
            wander_angle: 0.4,
            panicking: false,
            falling: false,
            eaten: false,
            fall_progress: 0.0,
            fall_spin: 4.5,
            scale: 1.0,
            color: [0.84, 0.54, 0.24, 1.0],
            accent_color: [0.99, 0.87, 0.65, 1.0],
        },
        RunnerEntity {
            kind: RunnerKind::Tom,
            name: LocalizedText::new("Tom", "टॉम"),
            size: 20.0,
            points: 120,
            x: tx,
            y: ty,
            vx: 118.0,
            vy: 14.0,
            rotation: 0.1,
            run_cycle: 1.5,
            dodge_phase: rng.gen_range_f32(0.0, TAU),
            wander_timer: 0.9,
            wander_angle: 0.1,
            panicking: false,
            falling: false,
            eaten: false,
            fall_progress: 0.0,
            fall_spin: -3.8,
            scale: 1.0,
            color: [0.42, 0.54, 0.76, 1.0],
            accent_color: [0.88, 0.94, 1.0, 1.0],
        },
    ]
}

fn create_initial_hazards(rng: &mut SplitMix64) -> Vec<HazardMine> {
    let specs = [
        (HazardKind::Mine, START_X, START_Y + 130.0, 18.0, 0.9, 18.0),
        (HazardKind::Drum, 760.0, 385.0, 65.0, 1.15, 20.0),
        (HazardKind::Mine, 1240.0, 385.0, 70.0, -1.1, 19.0),
        (HazardKind::Drum, 585.0, 740.0, 75.0, 1.05, 20.0),
        (HazardKind::Mine, 1415.0, 740.0, 75.0, -1.2, 19.0),
        (HazardKind::Drum, 840.0, 1115.0, 70.0, 1.1, 20.0),
        (HazardKind::Mine, 1160.0, 1115.0, 70.0, -1.15, 19.0),
        (HazardKind::Mine, 780.0, 610.0, 45.0, 1.25, 18.0),
        (HazardKind::Mine, 1220.0, 880.0, 45.0, -1.25, 18.0),
        (HazardKind::Drum, 430.0, 390.0, 55.0, 0.95, 20.0),
        (HazardKind::Mine, 1570.0, 1100.0, 55.0, -0.95, 19.0),
        (HazardKind::Drum, 1000.0, 260.0, 50.0, 1.0, 20.0),
    ];

    specs
        .iter()
        .enumerate()
        .map(|(idx, &(kind, x, y, patrol_radius, patrol_speed, size))| HazardMine {
            kind,
            size,
            x,
            y,
            base_x: x,
            base_y: y,
            patrol_radius,
            patrol_angle: if idx == 0 { 0.0 } else { rng.gen_range_f32(0.0, TAU) },
            patrol_speed,
            spin: rng.gen_range_f32(0.0, TAU),
            pulse_phase: rng.gen_range_f32(0.0, TAU),
            cooldown: 0.0,
        })
        .collect()
}
