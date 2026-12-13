use std::f32::consts::{FRAC_PI_4, FRAC_PI_2, TAU};

use mini_games_core::{
    ArcadeGameEngine, BackdropUniforms, FloatingLabel, GameFrameSnapshot, GameId, GameInputState,
    GameMeta, GameModeOption, HudMetric, Locale, LocalizedText, MetricTone, OwnedLocalizedText,
    ParticleBurst, RenderInstance, RenderScene, RngSource, RoundSummary, ScoreEvent, SdfShapeKind,
    Seed64, SoundCue, SplitMix64, WorldMetrics, MAX_INSTANCES,
};

const WORLD_W: f32 = 2000.0;
const WORLD_H: f32 = 1400.0;
const SURGE_DURATION_SEC: f32 = 90.0;
const PLAYER_RADIUS: f32 = 20.0;
const PLAYER_MAX_SPEED: f32 = 410.0;
const PLAYER_ACCEL: f32 = 2200.0;
const PLAYER_DRAG: f32 = 6.2;
const DASH_COOLDOWN_SEC: f32 = 1.6;
const DASH_ACTIVE_SEC: f32 = 0.55;
const DASH_IMPULSE: f32 = 640.0;
const MAGNET_RADIUS: f32 = 320.0;
const MAGNET_PULL_SPEED: f32 = 620.0;
const SHIELD_DURATION_SEC: f32 = 1.0;
const STREAK_DECAY_SEC: f32 = 4.2;
const DEFAULT_SEED: u64 = 0x5052_4953;

type Rgba = [f32; 4];

pub static NEON_PRISM_MODES: [GameModeOption; 2] = [
    GameModeOption {
        id: "endless",
        label: LocalizedText::new("Endless Synth", "अनंत सिंथ"),
        description: LocalizedText::new(
            "Unlimited non-lethal neon arena with respawning prism waves.",
            "अनंत नियोन एरीना — बिना रुके खेलें, लगातार नए प्रिज्म तरंगें।",
        ),
    },
    GameModeOption {
        id: "surge",
        label: LocalizedText::new("Surge (90s)", "सर्ज (90 सेकंड)"),
        description: LocalizedText::new(
            "90-second high-energy showcase to maximize your +/- prism score.",
            "90 सेकंड की तेज़ चुनौती — अपना उच्चतम +/- स्कोर बनाएं।",
        ),
    },
];

static NEON_PRISM_RULES: [LocalizedText; 3] = [
    LocalizedText::new(
        "Collect Cyan Orbs (+15), Magenta Pulse Gems (+35), and Golden Star Prisms (+75) to build up to a x4 streak.",
        "नीले ऑर्ब (+15), मैजेंटा जेम (+35) और सुनहरे स्टार प्रिज्म (+75) बटोरकर x4 स्ट्रीक गुणक बनाएं।",
    ),
    LocalizedText::new(
        "Crimson Glitch Barriers & Void Mines subtract -20 to -35 points (score can drop below 0), reset your streak, and grant a 1.0s phase shield.",
        "लाल ग्लिच बैरियर और वॉइड माइन से टकराने पर -20 से -35 अंक घटते हैं (स्कोर शून्य से नीचे भी जा सकता है) और 1.0 सेकंड शील्ड मिलती है।",
    ),
    LocalizedText::new(
        "You never die! Press Space or Phase Dash to burst forward and magnet-pull nearby prisms.",
        "आप कभी नहीं हारते! Space या फेज़ डैश दबाकर तेज़ छलांग लगाएं और पास के प्रिज्म खींचें।",
    ),
];

pub static NEON_PRISM_META: GameMeta = GameMeta {
    id: GameId::NeonPrism,
    title: LocalizedText::new("Neon Prism", "नियोन प्रिज्म"),
    subtitle: LocalizedText::new(
        "WebGPU compute particle trails & cyber prism arena",
        "वेबजीपीयू कण प्रवाह और चमकता प्रिज्म एरीना",
    ),
    tagline: LocalizedText::new(
        "Ride synth-grid trails, chain x4 prism streaks, and phase-dash past crimson glitch hazards.",
        "नियोन ग्रिड पर उड़ें, x4 प्रिज्म स्ट्रीक बनाएं, और लाल ग्लिच बाधाओं से बचें।",
    ),
    badge: LocalizedText::new("GPU Particles", "जीपीयू कण"),
    rules: &NEON_PRISM_RULES,
    controls_hint: LocalizedText::new(
        "WASD / Arrows / Drag • Space = Phase Dash",
        "WASD / तीर / ड्रैग • Space = फेज़ डैश",
    ),
    accent_color: "#22d3ee",
    icon: "💎",
    action_button_label: Some(LocalizedText::new("Phase Dash", "फेज़ डैश")),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Endless,
    Surge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CollectibleKind {
    Orb,
    Pulse,
    Star,
}

#[derive(Debug, Clone)]
struct CollectibleEntity {
    kind: CollectibleKind,
    x: f32,
    y: f32,
    base_x: f32,
    base_y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
    points: i32,
    orbit_radius: f32,
    orbit_speed: f32,
    phase: f32,
    pulled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HazardKind {
    Barrier,
    Mine,
}

#[derive(Debug, Clone)]
struct HazardEntity {
    kind: HazardKind,
    x: f32,
    y: f32,
    base_x: f32,
    base_y: f32,
    half_w: f32,
    half_h: f32,
    radius: f32,
    penalty: i32,
    rotation: f32,
    rot_speed: f32,
    patrol_amp_x: f32,
    patrol_amp_y: f32,
    patrol_freq: f32,
    phase: f32,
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
    text: String,
    color: &'static str,
    alpha: f32,
    scale: f32,
}

pub struct NeonPrismEngine {
    locale: Locale,
    mode: Mode,
    rng: SplitMix64,

    player_x: f32,
    player_y: f32,
    player_vx: f32,
    player_vy: f32,
    player_angle: f32,

    cam_x: f32,
    cam_y: f32,
    cam_zoom: f32,
    viewport_w: f32,
    viewport_h: f32,

    time: f32,
    time_remaining: f32,
    score: i32,
    best_score: i32,
    streak_count: u32,
    multiplier: i32,
    peak_multiplier: i32,
    streak_timer: f32,
    collected_count: u32,
    hazard_hits: u32,

    dash_cooldown: f32,
    dash_timer: f32,
    shield_timer: f32,
    trail_timer: f32,
    flash_positive: f32,
    flash_negative: f32,
    last_reduced_motion: bool,
    round_complete: bool,

    toast_text: Option<OwnedLocalizedText>,
    toast_tone: MetricTone,
    toast_timer: f32,

    collectibles: Vec<CollectibleEntity>,
    hazards: Vec<HazardEntity>,
    shockwaves: Vec<ShockwaveRing>,
    floating_texts: Vec<FloatingPopup>,
    particle_bursts: Vec<ParticleBurst>,
}

impl Default for NeonPrismEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl NeonPrismEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            locale: Locale::En,
            mode: Mode::Endless,
            rng: SplitMix64::from_seed(Seed64::new(DEFAULT_SEED)),
            player_x: WORLD_W * 0.5,
            player_y: WORLD_H * 0.5,
            player_vx: 0.0,
            player_vy: 0.0,
            player_angle: -FRAC_PI_2,
            cam_x: WORLD_W * 0.5,
            cam_y: WORLD_H * 0.5,
            cam_zoom: 1.0,
            viewport_w: 1280.0,
            viewport_h: 720.0,
            time: 0.0,
            time_remaining: SURGE_DURATION_SEC,
            score: 0,
            best_score: 0,
            streak_count: 0,
            multiplier: 1,
            peak_multiplier: 1,
            streak_timer: 0.0,
            collected_count: 0,
            hazard_hits: 0,
            dash_cooldown: 0.0,
            dash_timer: 0.0,
            shield_timer: 0.0,
            trail_timer: 0.0,
            flash_positive: 0.0,
            flash_negative: 0.0,
            last_reduced_motion: false,
            round_complete: false,
            toast_text: None,
            toast_tone: MetricTone::Neutral,
            toast_timer: 0.0,
            collectibles: Vec::new(),
            hazards: Vec::new(),
            shockwaves: Vec::new(),
            floating_texts: Vec::new(),
            particle_bursts: Vec::new(),
        };
        engine.reset(Some("endless"), Some(DEFAULT_SEED));
        engine
    }

    fn trigger_phase_dash(&mut self, steer_x: f32, steer_y: f32, reduced_motion: bool) {
        self.dash_cooldown = DASH_COOLDOWN_SEC;
        self.dash_timer = DASH_ACTIVE_SEC;

        let mut dir_x = steer_x;
        let mut dir_y = steer_y;
        let steer_mag = dir_x.hypot(dir_y);
        if steer_mag > 0.05 {
            dir_x /= steer_mag;
            dir_y /= steer_mag;
        } else {
            dir_x = self.player_angle.cos();
            dir_y = self.player_angle.sin();
        }

        self.player_vx += dir_x * DASH_IMPULSE;
        self.player_vy += dir_y * DASH_IMPULSE;
        self.player_angle = dir_y.atan2(dir_x);

        self.emit_burst(
            self.player_x,
            self.player_y,
            if reduced_motion { 8 } else { 22 },
            [0.45, 0.85, 1.0, 1.0],
            220.0,
            6.0,
        );
        self.shockwaves.push(ShockwaveRing {
            x: self.player_x,
            y: self.player_y,
            radius: 16.0,
            max_radius: 120.0,
            alpha: 0.95,
            color: [0.35, 0.92, 1.0, 1.0],
            thickness: 0.18,
        });
    }

    fn check_hazard_hit(&self, h: &HazardEntity) -> bool {
        if h.kind == HazardKind::Mine {
            let dist = (self.player_x - h.x).hypot(self.player_y - h.y);
            return dist <= PLAYER_RADIUS + h.radius - 3.0;
        }
        let dx = self.player_x - h.x;
        let dy = self.player_y - h.y;
        let cos = (-h.rotation).cos();
        let sin = (-h.rotation).sin();
        let local_x = dx * cos - dy * sin;
        let local_y = dx * sin + dy * cos;

        let closest_x = local_x.clamp(-h.half_w, h.half_w);
        let closest_y = local_y.clamp(-h.half_h, h.half_h);
        let dist_x = local_x - closest_x;
        let dist_y = local_y - closest_y;
        dist_x * dist_x + dist_y * dist_y <= (PLAYER_RADIUS - 2.0) * (PLAYER_RADIUS - 2.0)
    }

    fn emit_burst(&mut self, x: f32, y: f32, count: u32, color: Rgba, speed: f32, radius: f32) {
        let scale = if self.last_reduced_motion { 0.35 } else { 1.0 };
        self.particle_bursts.push(ParticleBurst {
            x,
            y,
            count: ((count as f32 * scale).round() as u32).max(1),
            color,
            speed: speed * if self.last_reduced_motion { 0.45 } else { 1.0 },
            radius,
        });
    }

    fn spawn_floating_text(&mut self, x: f32, y: f32, text: String, color: &'static str, scale: f32) {
        self.floating_texts.push(FloatingPopup {
            x,
            y,
            text,
            color,
            alpha: 1.0,
            scale,
        });
        if self.floating_texts.len() > 24 {
            self.floating_texts.remove(0);
        }
    }

    fn set_toast(&mut self, en: impl Into<String>, hi: impl Into<String>, tone: MetricTone) {
        self.toast_text = Some(OwnedLocalizedText::new(en, hi));
        self.toast_tone = tone;
        self.toast_timer = 1.6;
    }

    fn build_snapshot(
        &self,
        sound_cue: Option<SoundCue>,
        last_score_event: Option<ScoreEvent>,
    ) -> GameFrameSnapshot {
        let dash_ready = self.dash_cooldown <= 0.0;
        let dash_ready01 = if dash_ready {
            1.0
        } else {
            (1.0 - self.dash_cooldown / DASH_COOLDOWN_SEC).clamp(0.0, 1.0)
        };
        let ready_label = LocalizedText::new("Ready", "तैयार");

        let mut metrics = vec![
            HudMetric {
                id: "streak",
                label: LocalizedText::new("Streak", "स्ट्रीक"),
                value: format!("x{}", self.multiplier),
                localized_value: None,
                tone: if self.multiplier > 1 {
                    MetricTone::Positive
                } else {
                    MetricTone::Neutral
                },
                progress01: Some(if self.streak_timer > 0.0 {
                    (self.streak_timer / STREAK_DECAY_SEC).clamp(0.0, 1.0)
                } else {
                    0.0
                }),
            },
            HudMetric {
                id: "dash",
                label: LocalizedText::new("Dash", "डैश"),
                value: if dash_ready {
                    ready_label.pick(self.locale).to_string()
                } else {
                    format!("{:.1}s", self.dash_cooldown)
                },
                localized_value: if dash_ready { Some(ready_label) } else { None },
                tone: if dash_ready {
                    MetricTone::Positive
                } else {
                    MetricTone::Warning
                },
                progress01: Some(dash_ready01),
            },
        ];

        match self.mode {
            Mode::Surge => {
                let secs = self.time_remaining.ceil() as i32;
                metrics.push(HudMetric {
                    id: "time",
                    label: LocalizedText::new("Time", "समय"),
                    value: format!("{}s", secs),
                    localized_value: None,
                    tone: if secs <= 10 {
                        MetricTone::Warning
                    } else {
                        MetricTone::Neutral
                    },
                    progress01: Some((self.time_remaining / SURGE_DURATION_SEC).clamp(0.0, 1.0)),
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
                title: LocalizedText::new("Surge Complete!", "सर्ज पूरा हुआ!"),
                subtitle: LocalizedText::new(
                    "Non-lethal 90-second Neon Prism showcase finished.",
                    "90 सेकंड का नियोन प्रिज्म राउंड सफलतापूर्वक पूरा हुआ।",
                ),
                summary_stats: vec![
                    (
                        LocalizedText::new("Final Score", "अंतिम स्कोर"),
                        format_signed_score(self.score),
                    ),
                    (
                        LocalizedText::new("Prisms Collected", "बटोरे गए प्रिज्म"),
                        self.collected_count.to_string(),
                    ),
                    (
                        LocalizedText::new("Peak Streak", "सर्वोच्च स्ट्रीक"),
                        format!("x{}", self.peak_multiplier),
                    ),
                    (
                        LocalizedText::new("Glitch Hits", "ग्लिच टक्करें"),
                        self.hazard_hits.to_string(),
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

impl ArcadeGameEngine for NeonPrismEngine {
    fn id(&self) -> GameId {
        GameId::NeonPrism
    }

    fn meta(&self) -> &'static GameMeta {
        &NEON_PRISM_META
    }

    fn modes(&self) -> &'static [GameModeOption] {
        &NEON_PRISM_MODES
    }

    fn default_mode(&self) -> &'static str {
        "endless"
    }

    fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    fn reset(&mut self, mode: Option<&str>, seed: Option<u64>) {
        if let Some(m) = mode {
            self.mode = if m == "surge" {
                Mode::Surge
            } else {
                Mode::Endless
            };
        }
        let eff_seed = seed.unwrap_or(DEFAULT_SEED);
        self.rng = SplitMix64::from_seed(Seed64::new(eff_seed));

        self.player_x = WORLD_W * 0.5;
        self.player_y = WORLD_H * 0.5;
        self.player_vx = 0.0;
        self.player_vy = 0.0;
        self.player_angle = -FRAC_PI_2;

        self.cam_x = self.player_x;
        self.cam_y = self.player_y;

        self.time = 0.0;
        self.time_remaining = SURGE_DURATION_SEC;
        self.score = 0;
        self.streak_count = 0;
        self.multiplier = 1;
        self.peak_multiplier = 1;
        self.streak_timer = 0.0;
        self.collected_count = 0;
        self.hazard_hits = 0;

        self.dash_cooldown = 0.0;
        self.dash_timer = 0.0;
        self.shield_timer = 0.0;
        self.trail_timer = 0.0;
        self.flash_positive = 0.0;
        self.flash_negative = 0.0;
        self.round_complete = false;

        self.toast_text = None;
        self.toast_timer = 0.0;

        let (collectibles, hazards) = spawn_initial_arena(
            &mut self.rng,
            WORLD_W,
            WORLD_H,
            self.player_x,
            self.player_y,
        );
        self.collectibles = collectibles;
        self.hazards = hazards;
        self.shockwaves.clear();
        self.floating_texts.clear();
        self.particle_bursts.clear();
    }

    fn update(&mut self, dt: f32, input: &GameInputState, reduced_motion: bool) -> GameFrameSnapshot {
        let safe_dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.016
        };
        self.last_reduced_motion = reduced_motion;
        self.particle_bursts.clear();

        if input.viewport_w.is_finite() && input.viewport_w > 1.0 {
            self.viewport_w = input.viewport_w;
        }
        if input.viewport_h.is_finite() && input.viewport_h > 1.0 {
            self.viewport_h = input.viewport_h;
        }
        self.cam_zoom = (self.viewport_w / 900.0)
            .min(self.viewport_h / 660.0)
            .clamp(0.72, 1.2);

        if self.round_complete {
            return self.build_snapshot(None, None);
        }

        self.time += safe_dt;
        if self.mode == Mode::Surge {
            self.time_remaining = (self.time_remaining - safe_dt).max(0.0);
        }

        self.dash_cooldown = (self.dash_cooldown - safe_dt).max(0.0);
        self.dash_timer = (self.dash_timer - safe_dt).max(0.0);
        self.shield_timer = (self.shield_timer - safe_dt).max(0.0);
        self.flash_positive = (self.flash_positive - safe_dt * 2.2).max(0.0);
        self.flash_negative = (self.flash_negative - safe_dt * 2.0).max(0.0);
        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - safe_dt).max(0.0);
            if self.toast_timer == 0.0 {
                self.toast_text = None;
            }
        }

        if self.streak_timer > 0.0 {
            self.streak_timer = (self.streak_timer - safe_dt).max(0.0);
            if self.streak_timer == 0.0 && self.streak_count > 0 {
                self.streak_count = 0;
                self.multiplier = 1;
            }
        }

        let mut steer_x = if input.move_x.is_finite() {
            input.move_x
        } else {
            0.0
        };
        let mut steer_y = if input.move_y.is_finite() {
            input.move_y
        } else {
            0.0
        };
        let key_mag = steer_x.hypot(steer_y);
        if key_mag > 1.0 {
            steer_x /= key_mag;
            steer_y /= key_mag;
        }

        if key_mag < 0.05 && (input.pointer_active || input.pointer_down) {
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
            let dx = target_world_x - self.player_x;
            let dy = target_world_y - self.player_y;
            let dist = dx.hypot(dy);
            if dist > 6.0 {
                let gain = (dist / 70.0).clamp(0.25, 1.0);
                steer_x = (dx / dist) * gain;
                steer_y = (dy / dist) * gain;
            }
        }

        let mut sound_cue: Option<SoundCue> = None;
        let mut last_score_event: Option<ScoreEvent> = None;

        if (input.action_just_pressed || input.action_pressed) && self.dash_cooldown <= 0.0 {
            self.trigger_phase_dash(steer_x, steer_y, reduced_motion);
            sound_cue = Some(SoundCue::Dash);
        }

        let speed_factor = if self.dash_timer > 0.0 { 1.45 } else { 1.0 };
        self.player_vx += steer_x * PLAYER_ACCEL * speed_factor * safe_dt;
        self.player_vy += steer_y * PLAYER_ACCEL * speed_factor * safe_dt;

        let damping = (-PLAYER_DRAG * safe_dt).exp();
        self.player_vx *= damping;
        self.player_vy *= damping;

        let max_speed = PLAYER_MAX_SPEED * if self.dash_timer > 0.0 { 1.55 } else { 1.0 };
        let speed = self.player_vx.hypot(self.player_vy);
        if speed > max_speed {
            self.player_vx = (self.player_vx / speed) * max_speed;
            self.player_vy = (self.player_vy / speed) * max_speed;
        }

        self.player_x += self.player_vx * safe_dt;
        self.player_y += self.player_vy * safe_dt;

        let pad = PLAYER_RADIUS + 26.0;
        if self.player_x < pad {
            self.player_x = pad;
            self.player_vx = self.player_vx.abs() * 0.4;
        } else if self.player_x > WORLD_W - pad {
            self.player_x = WORLD_W - pad;
            self.player_vx = -self.player_vx.abs() * 0.4;
        }
        if self.player_y < pad {
            self.player_y = pad;
            self.player_vy = self.player_vy.abs() * 0.4;
        } else if self.player_y > WORLD_H - pad {
            self.player_y = WORLD_H - pad;
            self.player_vy = -self.player_vy.abs() * 0.4;
        }

        if speed > 24.0 {
            self.player_angle = self.player_vy.atan2(self.player_vx);
        } else if steer_x.hypot(steer_y) > 0.1 {
            self.player_angle = steer_y.atan2(steer_x);
        }

        self.trail_timer -= safe_dt;
        if (speed > 75.0 || self.dash_timer > 0.0) && self.trail_timer <= 0.0 {
            self.trail_timer = if self.dash_timer > 0.0 { 0.035 } else { 0.075 };
            let back_x = self.player_x - self.player_angle.cos() * 18.0;
            let back_y = self.player_y - self.player_angle.sin() * 18.0;
            let count = if self.dash_timer > 0.0 {
                if reduced_motion { 4 } else { 12 }
            } else if reduced_motion {
                2
            } else {
                5
            };
            let color = if self.dash_timer > 0.0 {
                [0.65, 0.45, 1.0, 1.0]
            } else {
                [0.10, 0.90, 1.0, 1.0]
            };
            self.emit_burst(
                back_x,
                back_y,
                count,
                color,
                if self.dash_timer > 0.0 { 150.0 } else { 75.0 },
                if self.dash_timer > 0.0 { 5.5 } else { 4.0 },
            );
        }

        // Update collectibles & magnet attraction + pickups
        let motion_scale = if reduced_motion { 0.25 } else { 1.0 };
        let magnet_active = self.dash_timer > 0.0;
        let len_c = self.collectibles.len();
        for i in 0..len_c {
            let (cx, cy, c_radius, c_points, c_kind) = {
                let c = &mut self.collectibles[i];
                let dx = self.player_x - c.x;
                let dy = self.player_y - c.y;
                let dist = dx.hypot(dy);

                if magnet_active && dist < MAGNET_RADIUS && dist > 1.0 {
                    c.pulled = true;
                    let pull = MAGNET_PULL_SPEED * (1.25 - (dist / MAGNET_RADIUS).clamp(0.0, 0.8));
                    c.vx = (dx / dist) * pull;
                    c.vy = (dy / dist) * pull;
                    c.x += c.vx * safe_dt;
                    c.y += c.vy * safe_dt;
                } else if c.pulled {
                    let damp = (-5.0 * safe_dt).exp();
                    c.vx *= damp;
                    c.vy *= damp;
                    c.x = (c.x + c.vx * safe_dt).clamp(70.0, WORLD_W - 70.0);
                    c.y = (c.y + c.vy * safe_dt).clamp(70.0, WORLD_H - 70.0);
                    if c.vx.hypot(c.vy) < 20.0 {
                        c.pulled = false;
                        c.base_x = c.x;
                        c.base_y = c.y;
                    }
                } else {
                    let orbit_angle = self.time * c.orbit_speed * motion_scale + c.phase;
                    c.x = c.base_x + orbit_angle.cos() * c.orbit_radius * motion_scale;
                    c.y = c.base_y + orbit_angle.sin() * c.orbit_radius * motion_scale;
                }
                (c.x, c.y, c.radius, c.points, c.kind)
            };

            let pickup_range = PLAYER_RADIUS + c_radius + 4.0;
            if (self.player_x - cx).hypot(self.player_y - cy) <= pickup_range {
                let prev_mult = self.multiplier;
                self.streak_count += 1;
                self.streak_timer = STREAK_DECAY_SEC;
                self.multiplier = streak_multiplier_for_count(self.streak_count);
                self.peak_multiplier = self.peak_multiplier.max(self.multiplier);
                self.collected_count += 1;

                let gained = c_points * self.multiplier;
                self.score = self.score.saturating_add(gained);
                if self.score > self.best_score {
                    self.best_score = self.score;
                }
                self.flash_positive = (self.flash_positive + 0.65).min(1.0);

                let burst_color = collectible_color(c_kind);
                self.emit_burst(
                    cx,
                    cy,
                    match c_kind {
                        CollectibleKind::Star => 28,
                        CollectibleKind::Pulse => 20,
                        CollectibleKind::Orb => 14,
                    },
                    burst_color,
                    if c_kind == CollectibleKind::Star { 240.0 } else { 180.0 },
                    if c_kind == CollectibleKind::Star { 6.5 } else { 5.0 },
                );

                self.shockwaves.push(ShockwaveRing {
                    x: cx,
                    y: cy,
                    radius: c_radius * 0.8,
                    max_radius: if c_kind == CollectibleKind::Star { 92.0 } else { 64.0 },
                    alpha: 0.9,
                    color: burst_color,
                    thickness: 0.16,
                });

                self.spawn_floating_text(
                    cx,
                    cy - 12.0,
                    format!("+{}", gained),
                    match c_kind {
                        CollectibleKind::Star => "#fde047",
                        CollectibleKind::Pulse => "#f472b6",
                        CollectibleKind::Orb => "#67e8f9",
                    },
                    if c_kind == CollectibleKind::Star { 1.25 } else { 1.05 },
                );

                last_score_event = Some(ScoreEvent {
                    delta: gained,
                    total_score: self.score,
                    world_x: cx,
                    world_y: cy,
                    label: None,
                });

                if c_kind == CollectibleKind::Star {
                    sound_cue = Some(SoundCue::Special);
                    self.set_toast(
                        format!("Star Prism! +{} (x{})", gained, self.multiplier),
                        format!("सुनहरा स्टार प्रिज्म! +{} (x{})", gained, self.multiplier),
                        MetricTone::Positive,
                    );
                } else if self.multiplier > prev_mult {
                    sound_cue = Some(SoundCue::TierUp);
                    self.set_toast(
                        format!("Streak x{}!", self.multiplier),
                        format!("स्ट्रीक x{}!", self.multiplier),
                        MetricTone::Positive,
                    );
                } else if sound_cue.is_none() {
                    sound_cue = Some(SoundCue::Positive);
                }

                let (rx, ry) = find_safe_respawn_position(
                    &mut self.rng,
                    WORLD_W,
                    WORLD_H,
                    self.player_x,
                    self.player_y,
                    260.0,
                    100.0,
                );
                let roll = self.rng.next_f32();
                let next_kind = if roll > 0.84 {
                    CollectibleKind::Star
                } else if roll > 0.54 {
                    CollectibleKind::Pulse
                } else {
                    CollectibleKind::Orb
                };
                self.collectibles[i] = make_collectible(next_kind, rx, ry, &mut self.rng);
            }
        }

        // Update hazards & non-lethal crimson collisions
        let len_h = self.hazards.len();
        for i in 0..len_h {
            {
                let h = &mut self.hazards[i];
                let pat_phase = self.time * h.patrol_freq * motion_scale + h.phase;
                h.x = (h.base_x + pat_phase.sin() * h.patrol_amp_x * motion_scale)
                    .clamp(100.0, WORLD_W - 100.0);
                h.y = (h.base_y + (pat_phase * 0.85).cos() * h.patrol_amp_y * motion_scale)
                    .clamp(100.0, WORLD_H - 100.0);
                h.rotation += h.rot_speed * motion_scale * safe_dt;
            }

            if self.shield_timer <= 0.0 && self.check_hazard_hit(&self.hazards[i]) {
                let (hx, hy, penalty, kind) = {
                    let h = &self.hazards[i];
                    (h.x, h.y, h.penalty, h.kind)
                };

                self.score = self.score.saturating_sub(penalty);
                self.hazard_hits += 1;
                self.streak_count = 0;
                self.multiplier = 1;
                self.streak_timer = 0.0;
                self.shield_timer = SHIELD_DURATION_SEC;
                self.flash_negative = 1.0;

                let mut kx = self.player_x - hx;
                let mut ky = self.player_y - hy;
                let k_dist = kx.hypot(ky);
                if k_dist < 0.001 {
                    kx = 1.0;
                    ky = 0.0;
                } else {
                    kx /= k_dist;
                    ky /= k_dist;
                }
                self.player_vx = kx * 420.0;
                self.player_vy = ky * 420.0;

                self.emit_burst(hx, hy, 26, [0.98, 0.16, 0.24, 1.0], 240.0, 6.0);
                self.shockwaves.push(ShockwaveRing {
                    x: self.player_x,
                    y: self.player_y,
                    radius: 18.0,
                    max_radius: 118.0,
                    alpha: 1.0,
                    color: [0.98, 0.18, 0.28, 1.0],
                    thickness: 0.22,
                });

                self.spawn_floating_text(
                    self.player_x,
                    self.player_y - 18.0,
                    format!("-{}", penalty),
                    "#fca5a5",
                    1.25,
                );

                self.set_toast(
                    format!("Glitch hit! -{} pts", penalty),
                    format!("ग्लिच टक्कर! -{} अंक", penalty),
                    MetricTone::Negative,
                );

                sound_cue = Some(SoundCue::Negative);
                last_score_event = Some(ScoreEvent {
                    delta: -penalty,
                    total_score: self.score,
                    world_x: self.player_x,
                    world_y: self.player_y,
                    label: None,
                });

                if kind == HazardKind::Mine {
                    let (rx, ry) = find_safe_respawn_position(
                        &mut self.rng,
                        WORLD_W,
                        WORLD_H,
                        self.player_x,
                        self.player_y,
                        300.0,
                        130.0,
                    );
                    self.hazards[i] =
                        make_hazard(HazardKind::Mine, rx, ry, &mut self.rng, penalty >= 35);
                }
            }
        }

        // Update shockwave rings (bounded)
        let ring_t = (safe_dt * 7.5).min(1.0);
        for ring in &mut self.shockwaves {
            ring.radius += (ring.max_radius - ring.radius) * ring_t + 45.0 * safe_dt;
            ring.alpha -= safe_dt * 1.9;
        }
        self.shockwaves
            .retain(|r| r.alpha > 0.02 && r.radius < r.max_radius);
        if self.shockwaves.len() > 48 {
            let drain = self.shockwaves.len() - 48;
            self.shockwaves.drain(0..drain);
        }

        // Update floating texts
        for ft in &mut self.floating_texts {
            ft.y -= 42.0 * safe_dt;
            ft.alpha -= safe_dt * 1.05;
        }
        self.floating_texts.retain(|ft| ft.alpha > 0.02);

        // Smooth camera follow
        let half_view_w = (self.viewport_w * 0.5) / self.cam_zoom;
        let half_view_h = (self.viewport_h * 0.5) / self.cam_zoom;
        let target_cam_x = if half_view_w * 2.0 >= WORLD_W {
            WORLD_W * 0.5
        } else {
            self.player_x.clamp(half_view_w, WORLD_W - half_view_w)
        };
        let target_cam_y = if half_view_h * 2.0 >= WORLD_H {
            WORLD_H * 0.5
        } else {
            self.player_y.clamp(half_view_h, WORLD_H - half_view_h)
        };
        let cam_lerp = 1.0 - (-8.5 * safe_dt).exp();
        self.cam_x += (target_cam_x - self.cam_x) * cam_lerp;
        self.cam_y += (target_cam_y - self.cam_y) * cam_lerp;

        if self.mode == Mode::Surge && self.time_remaining <= 0.0 {
            self.round_complete = true;
        }

        self.build_snapshot(sound_cue, last_score_event)
    }

    fn snapshot(&self) -> GameFrameSnapshot {
        self.build_snapshot(None, None)
    }

    fn render_scene(&self) -> RenderScene {
        let mut instances = Vec::with_capacity(200);
        let reduced = self.last_reduced_motion;

        // Arena edge rails
        let rail_color: Rgba = [0.14, 0.45, 0.72, 0.55];
        let rail_accent: Rgba = [0.22, 0.85, 0.98, 0.75];
        let rail_thick = 8.0;
        instances.push(RenderInstance::new(
            WORLD_W * 0.5,
            16.0,
            WORLD_W * 0.5 - 24.0,
            rail_thick,
            0.0,
            SdfShapeKind::RoundRect,
            0.4,
            0.0,
            rail_color,
            rail_accent,
        ));
        instances.push(RenderInstance::new(
            WORLD_W * 0.5,
            WORLD_H - 16.0,
            WORLD_W * 0.5 - 24.0,
            rail_thick,
            0.0,
            SdfShapeKind::RoundRect,
            0.4,
            0.0,
            rail_color,
            rail_accent,
        ));
        instances.push(RenderInstance::new(
            16.0,
            WORLD_H * 0.5,
            rail_thick,
            WORLD_H * 0.5 - 24.0,
            0.0,
            SdfShapeKind::RoundRect,
            0.4,
            0.0,
            rail_color,
            rail_accent,
        ));
        instances.push(RenderInstance::new(
            WORLD_W - 16.0,
            WORLD_H * 0.5,
            rail_thick,
            WORLD_H * 0.5 - 24.0,
            0.0,
            SdfShapeKind::RoundRect,
            0.4,
            0.0,
            rail_color,
            rail_accent,
        ));

        for ring in &self.shockwaves {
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
                [1.0, 1.0, 1.0, ring.alpha],
            ));
        }

        for item in &self.collectibles {
            push_collectible_instances(&mut instances, item, self.time, reduced);
        }

        for hazard in &self.hazards {
            push_hazard_instances(&mut instances, hazard, self.time, reduced);
        }

        if self.dash_timer > 0.0 {
            let r = 46.0 + if reduced { 0.0 } else { (self.time * 16.0).sin() * 4.0 };
            instances.push(RenderInstance::new(
                self.player_x,
                self.player_y,
                r,
                r,
                self.time * 2.0,
                SdfShapeKind::Ring,
                0.14,
                self.time,
                [0.35, 0.85, 1.0, 0.72],
                [0.85, 0.55, 1.0, 0.9],
            ));
        }

        if self.shield_timer > 0.0 {
            let shimmer_alpha = 0.45 + 0.35 * (self.time * 22.0).sin();
            instances.push(RenderInstance::new(
                self.player_x,
                self.player_y,
                34.0,
                34.0,
                0.0,
                SdfShapeKind::Ring,
                0.18,
                self.time,
                [0.98, 0.45, 0.55, shimmer_alpha],
                [1.0, 0.88, 0.88, shimmer_alpha],
            ));
        }

        // Player Prism Craft
        let craft_scale = if self.dash_timer > 0.0 { 1.18 } else { 1.0 };
        let shield_tint = self.shield_timer > 0.0 && (self.time * 28.0).sin() > 0.0;
        instances.push(RenderInstance::new(
            self.player_x,
            self.player_y,
            (PLAYER_RADIUS + 6.0) * craft_scale,
            (PLAYER_RADIUS + 6.0) * craft_scale,
            self.player_angle + FRAC_PI_4,
            SdfShapeKind::Star4,
            0.95,
            self.time,
            if shield_tint {
                [0.95, 0.72, 0.98, 1.0]
            } else {
                [0.14, 0.92, 0.98, 1.0]
            },
            [0.92, 0.98, 1.0, 1.0],
        ));
        instances.push(RenderInstance::new(
            self.player_x + self.player_angle.cos() * 10.0,
            self.player_y + self.player_angle.sin() * 10.0,
            11.0 * craft_scale,
            8.0 * craft_scale,
            self.player_angle,
            SdfShapeKind::Triangle,
            0.8,
            0.0,
            [0.92, 0.98, 1.0, 1.0],
            [0.35, 0.90, 1.0, 1.0],
        ));

        if instances.len() > MAX_INSTANCES {
            instances.truncate(MAX_INSTANCES);
        }

        let floating_labels = self
            .floating_texts
            .iter()
            .map(|ft| FloatingLabel {
                world_x: ft.x,
                world_y: ft.y,
                text: ft.text.clone(),
                color: ft.color,
                alpha: ft.alpha,
                scale: ft.scale,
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
                2.0,
                self.time,
                self.cam_x,
                self.cam_y,
                self.cam_zoom,
                WORLD_W,
                WORLD_H,
                self.viewport_w,
                self.viewport_h,
                self.player_x,
                self.player_y,
                PLAYER_RADIUS,
                self.flash_negative,
                self.flash_positive,
                if reduced { 1.0 } else { 0.0 },
            ),
            instances,
            particle_bursts: self.particle_bursts.clone(),
            floating_labels,
        }
    }

    fn world_metrics(&self) -> WorldMetrics {
        let mut nearest_positive: Option<(f32, f32)> = None;
        let mut best_pos_dist = f32::INFINITY;
        for c in &self.collectibles {
            let d = (c.x - self.player_x).hypot(c.y - self.player_y);
            if d < best_pos_dist {
                best_pos_dist = d;
                nearest_positive = Some((c.x, c.y));
            }
        }

        let mut nearest_negative: Option<(f32, f32)> = None;
        let mut best_neg_dist = f32::INFINITY;
        for h in &self.hazards {
            let d = (h.x - self.player_x).hypot(h.y - self.player_y);
            if d < best_neg_dist {
                best_neg_dist = d;
                nearest_negative = Some((h.x, h.y));
            }
        }

        WorldMetrics {
            player_x: self.player_x,
            player_y: self.player_y,
            nearest_positive,
            nearest_negative,
        }
    }
}

fn streak_multiplier_for_count(streak_count: u32) -> i32 {
    if streak_count >= 10 {
        4
    } else if streak_count >= 6 {
        3
    } else if streak_count >= 3 {
        2
    } else {
        1
    }
}

fn format_signed_score(score: i32) -> String {
    if score == 0 {
        "0".to_string()
    } else if score > 0 {
        format!("+{}", score)
    } else {
        score.to_string()
    }
}

fn make_collectible(
    kind: CollectibleKind,
    x: f32,
    y: f32,
    rng: &mut SplitMix64,
) -> CollectibleEntity {
    let (radius, points, orbit_radius) = match kind {
        CollectibleKind::Star => (21.0, 75, rng.gen_range_f32(10.0, 22.0)),
        CollectibleKind::Pulse => (17.0, 35, rng.gen_range_f32(4.0, 16.0)),
        CollectibleKind::Orb => (13.0, 15, rng.gen_range_f32(4.0, 16.0)),
    };
    let dir = if rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
    let orbit_speed = rng.gen_range_f32(0.8, 1.9) * dir;

    CollectibleEntity {
        kind,
        x,
        y,
        base_x: x,
        base_y: y,
        vx: 0.0,
        vy: 0.0,
        radius,
        points,
        orbit_radius,
        orbit_speed,
        phase: rng.gen_range_f32(0.0, TAU),
        pulled: false,
    }
}

fn make_hazard(
    kind: HazardKind,
    x: f32,
    y: f32,
    rng: &mut SplitMix64,
    heavy: bool,
) -> HazardEntity {
    if kind == HazardKind::Barrier {
        let half_w = rng.gen_range_f32(42.0, 62.0);
        let half_h = rng.gen_range_f32(14.0, 18.0);
        let dir = if rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
        return HazardEntity {
            kind,
            x,
            y,
            base_x: x,
            base_y: y,
            half_w,
            half_h,
            radius: half_w.max(half_h),
            penalty: 25,
            rotation: rng.gen_range_f32(0.0, TAU),
            rot_speed: rng.gen_range_f32(0.35, 0.75) * dir,
            patrol_amp_x: rng.gen_range_f32(14.0, 34.0),
            patrol_amp_y: rng.gen_range_f32(10.0, 28.0),
            patrol_freq: rng.gen_range_f32(0.5, 0.95),
            phase: rng.gen_range_f32(0.0, TAU),
        };
    }

    let radius = if heavy { 28.0 } else { 22.0 };
    let penalty = if heavy { 35 } else { 20 };
    let dir = if rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
    HazardEntity {
        kind: HazardKind::Mine,
        x,
        y,
        base_x: x,
        base_y: y,
        half_w: radius,
        half_h: radius,
        radius,
        penalty,
        rotation: rng.gen_range_f32(0.0, TAU),
        rot_speed: rng.gen_range_f32(0.8, 1.5) * dir,
        patrol_amp_x: rng.gen_range_f32(12.0, 32.0),
        patrol_amp_y: rng.gen_range_f32(12.0, 32.0),
        patrol_freq: rng.gen_range_f32(0.65, 1.25),
        phase: rng.gen_range_f32(0.0, TAU),
    }
}

fn spawn_initial_arena(
    rng: &mut SplitMix64,
    world_w: f32,
    world_h: f32,
    spawn_x: f32,
    spawn_y: f32,
) -> (Vec<CollectibleEntity>, Vec<HazardEntity>) {
    let mut collectibles = Vec::with_capacity(56);
    let mut hazards = Vec::with_capacity(20);
    let margin = 90.0;

    let near_positive = [
        (130.0, -35.0, CollectibleKind::Orb),
        (175.0, 20.0, CollectibleKind::Pulse),
        (120.0, 95.0, CollectibleKind::Orb),
        (-145.0, -75.0, CollectibleKind::Orb),
        (0.0, -165.0, CollectibleKind::Star),
    ];
    for &(dx, dy, kind) in &near_positive {
        collectibles.push(make_collectible(
            kind,
            (spawn_x + dx).clamp(margin, world_w - margin),
            (spawn_y + dy).clamp(margin, world_h - margin),
            rng,
        ));
    }

    let near_hazards = [
        (-195.0, 85.0, HazardKind::Mine, false),
        (245.0, -135.0, HazardKind::Barrier, false),
        (-115.0, 215.0, HazardKind::Mine, true),
    ];
    for &(dx, dy, kind, heavy) in &near_hazards {
        hazards.push(make_hazard(
            kind,
            (spawn_x + dx).clamp(margin + 40.0, world_w - margin - 40.0),
            (spawn_y + dy).clamp(margin + 40.0, world_h - margin - 40.0),
            rng,
            heavy,
        ));
    }

    for c in 0..7 {
        let cx = rng.gen_range_f32(180.0, world_w - 180.0);
        let cy = rng.gen_range_f32(160.0, world_h - 160.0);
        if (cx - spawn_x).hypot(cy - spawn_y) < 220.0 {
            continue;
        }
        let ring_count = 5;
        let ring_radius = rng.gen_range_f32(68.0, 105.0);
        let base_angle = rng.gen_range_f32(0.0, TAU);

        collectibles.push(make_collectible(
            if c % 2 == 0 {
                CollectibleKind::Star
            } else {
                CollectibleKind::Pulse
            },
            cx,
            cy,
            rng,
        ));

        for i in 0..ring_count {
            let angle = base_angle + (i as f32 / ring_count as f32) * TAU;
            let px = (cx + angle.cos() * ring_radius).clamp(margin, world_w - margin);
            let py = (cy + angle.sin() * ring_radius).clamp(margin, world_h - margin);
            let kind = if i % 3 == 0 {
                CollectibleKind::Pulse
            } else {
                CollectibleKind::Orb
            };
            collectibles.push(make_collectible(kind, px, py, rng));
        }
    }

    while collectibles.len() < 48 {
        let x = rng.gen_range_f32(margin, world_w - margin);
        let y = rng.gen_range_f32(margin, world_h - margin);
        if (x - spawn_x).hypot(y - spawn_y) < 110.0 {
            continue;
        }
        let roll = rng.next_f32();
        let kind = if roll > 0.86 {
            CollectibleKind::Star
        } else if roll > 0.56 {
            CollectibleKind::Pulse
        } else {
            CollectibleKind::Orb
        };
        collectibles.push(make_collectible(kind, x, y, rng));
    }

    while hazards.len() < 16 {
        let x = rng.gen_range_f32(margin + 40.0, world_w - margin - 40.0);
        let y = rng.gen_range_f32(margin + 40.0, world_h - margin - 40.0);
        if (x - spawn_x).hypot(y - spawn_y) < 220.0 {
            continue;
        }
        if hazards
            .iter()
            .any(|existing| (x - existing.base_x).hypot(y - existing.base_y) < 150.0)
        {
            continue;
        }
        let kind = if hazards.len() % 2 == 0 {
            HazardKind::Barrier
        } else {
            HazardKind::Mine
        };
        let heavy = kind == HazardKind::Mine && rng.next_f32() > 0.65;
        hazards.push(make_hazard(kind, x, y, rng, heavy));
    }

    (collectibles, hazards)
}

fn find_safe_respawn_position(
    rng: &mut SplitMix64,
    world_w: f32,
    world_h: f32,
    player_x: f32,
    player_y: f32,
    min_player_dist: f32,
    margin: f32,
) -> (f32, f32) {
    for _ in 0..24 {
        let x = rng.gen_range_f32(margin, world_w - margin);
        let y = rng.gen_range_f32(margin, world_h - margin);
        if (x - player_x).hypot(y - player_y) >= min_player_dist {
            return (x, y);
        }
    }
    let fx = if player_x < world_w * 0.5 { 320.0 } else { -320.0 };
    let fy = if player_y < world_h * 0.5 { 240.0 } else { -240.0 };
    (
        (player_x + fx).clamp(margin, world_w - margin),
        (player_y + fy).clamp(margin, world_h - margin),
    )
}

fn collectible_color(kind: CollectibleKind) -> Rgba {
    match kind {
        CollectibleKind::Orb => [0.06, 0.88, 0.98, 1.0],
        CollectibleKind::Pulse => [0.96, 0.24, 0.84, 1.0],
        CollectibleKind::Star => [1.0, 0.82, 0.16, 1.0],
    }
}

fn push_collectible_instances(
    out: &mut Vec<RenderInstance>,
    item: &CollectibleEntity,
    time: f32,
    reduced_motion: bool,
) {
    let pulse = if reduced_motion {
        1.0
    } else {
        1.0 + 0.09 * (time * 4.2 + item.phase).sin()
    };

    match item.kind {
        CollectibleKind::Orb => {
            out.push(RenderInstance::new(
                item.x,
                item.y,
                item.radius * pulse,
                item.radius * pulse,
                time * 0.8 + item.phase,
                SdfShapeKind::Circle,
                0.72,
                item.phase,
                [0.06, 0.90, 0.98, 1.0],
                [0.80, 0.99, 1.0, 1.0],
            ));
        }
        CollectibleKind::Pulse => {
            out.push(RenderInstance::new(
                item.x,
                item.y,
                item.radius * 1.15 * pulse,
                item.radius * 1.15 * pulse,
                time * 1.4 + item.phase,
                SdfShapeKind::Star4,
                0.85,
                item.phase,
                [0.96, 0.24, 0.84, 1.0],
                [1.0, 0.82, 0.98, 1.0],
            ));
        }
        CollectibleKind::Star => {
            out.push(RenderInstance::new(
                item.x,
                item.y,
                item.radius * 1.3 * pulse,
                item.radius * 1.3 * pulse,
                time * 1.8 + item.phase,
                SdfShapeKind::Star4,
                0.95,
                item.phase,
                [1.0, 0.82, 0.16, 1.0],
                [1.0, 0.98, 0.78, 1.0],
            ));
        }
    }
}

fn push_hazard_instances(
    out: &mut Vec<RenderInstance>,
    hazard: &HazardEntity,
    time: f32,
    reduced_motion: bool,
) {
    let pulse = if reduced_motion {
        1.0
    } else {
        1.0 + 0.08 * (time * 5.2 + hazard.phase).sin()
    };

    if hazard.kind == HazardKind::Barrier {
        out.push(RenderInstance::new(
            hazard.x,
            hazard.y,
            hazard.half_w,
            hazard.half_h,
            hazard.rotation,
            SdfShapeKind::RoundRect,
            0.35,
            hazard.phase,
            [0.92, 0.12, 0.22, 1.0],
            [1.0, 0.28, 0.34, 1.0],
        ));
        out.push(RenderInstance::new(
            hazard.x,
            hazard.y,
            hazard.half_w * 0.62 * pulse,
            hazard.half_h * 0.34,
            hazard.rotation,
            SdfShapeKind::RoundRect,
            0.4,
            hazard.phase,
            [0.98, 0.22, 0.28, 1.0],
            [1.0, 0.72, 0.72, 1.0],
        ));
        return;
    }

    out.push(RenderInstance::new(
        hazard.x,
        hazard.y,
        hazard.radius * 1.18 * pulse,
        hazard.radius * 1.18 * pulse,
        hazard.rotation,
        SdfShapeKind::Star4,
        0.88,
        hazard.phase,
        [0.90, 0.11, 0.21, 1.0],
        [1.0, 0.26, 0.32, 1.0],
    ));
    out.push(RenderInstance::new(
        hazard.x,
        hazard.y,
        hazard.radius * 0.76 * pulse,
        hazard.radius * 0.76 * pulse,
        -hazard.rotation * 1.3,
        SdfShapeKind::Triangle,
        0.7,
        hazard.phase,
        [0.96, 0.18, 0.26, 1.0],
        [1.0, 0.65, 0.65, 1.0],
    ));
}
