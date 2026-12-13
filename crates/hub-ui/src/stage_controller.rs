use crate::i18n::{format_signed_score, format_template, pick_localized, t, TextKey};
use mini_games_catalog::find_game;
use mini_games_core::{
    ArcadeGameEngine, GameFrameSnapshot, GameId, GameInputState, GameMeta, GameModeOption,
    GameOptionDef, Locale, RenderScene, SoundCue, WorldMetrics,
};
use mini_games_engines::create_engine;
use mini_games_storage::{PersistedHubState, StorageBackend};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererStatus {
    Checking,
    WebGpu,
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProjectedLabel {
    pub x_px: f32,
    pub y_px: f32,
    pub text: String,
    pub color: &'static str,
    pub alpha: f32,
    pub scale: f32,
    pub pill_bg: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct StageStepResult {
    pub snapshot: GameFrameSnapshot,
    pub scene: RenderScene,
    pub sound_cue: Option<SoundCue>,
    pub paused: bool,
    pub round_finished_just_now: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveDialogKind {
    Pause,
    Rules,
    Summary,
}

pub struct StageUiHooks {
    pub on_snapshot: Rc<dyn Fn(GameFrameSnapshot, Vec<ProjectedLabel>)>,
    pub on_renderer_status: Rc<dyn Fn(RendererStatus)>,
    pub on_paused_changed: Rc<dyn Fn(bool)>,
    pub on_mode_changed: Rc<dyn Fn(String)>,
    pub on_sound_cue: Rc<dyn Fn(SoundCue)>,
    pub on_announce: Rc<dyn Fn(String, bool)>,
    pub on_open_dialog: Rc<dyn Fn(ActiveDialogKind)>,
    pub on_toggle_pause_dialog: Rc<dyn Fn()>,
    pub on_persisted_updated: Rc<dyn Fn(PersistedHubState)>,
    pub on_back_requested: Rc<dyn Fn()>,
    pub on_retry_webgpu: Rc<dyn Fn()>,
}

struct StageControllerInner {
    session_id: u64,
    active: bool,
    game_id: GameId,
    engine: Box<dyn ArcadeGameEngine>,
    current_mode: String,
    seed: Option<u64>,
    locale: Locale,
    paused: bool,
    reduced_motion: bool,
    viewport_w: f32,
    viewport_h: f32,
    renderer_status: RendererStatus,
    best_score: i32,
    last_snapshot: GameFrameSnapshot,
    last_scene: RenderScene,
    projected_labels: Vec<ProjectedLabel>,
    virtual_action_pressed: bool,
    virtual_action_just_pressed: bool,
    prev_virtual_action: bool,
    summary_opened_for_run: bool,
    storage: Rc<Box<dyn StorageBackend>>,
    persisted: PersistedHubState,
    ui_hooks: Option<StageUiHooks>,
}

#[derive(Clone)]
pub struct StageController {
    inner: Rc<RefCell<StageControllerInner>>,
}

impl PartialEq for StageController {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl StageController {
    pub fn new(
        game_id: GameId,
        mode: Option<&str>,
        seed: Option<u64>,
        locale: Locale,
        storage: Rc<Box<dyn StorageBackend>>,
    ) -> Self {
        Self::create_internal(game_id, mode, seed, locale, storage, None, RendererStatus::Checking)
    }

    pub fn with_ui_hooks(
        game_id: GameId,
        mode: Option<&str>,
        seed: Option<u64>,
        locale: Locale,
        storage: Rc<Box<dyn StorageBackend>>,
        initial_status: RendererStatus,
        ui_hooks: StageUiHooks,
    ) -> Self {
        Self::create_internal(
            game_id,
            mode,
            seed,
            locale,
            storage,
            Some(ui_hooks),
            initial_status,
        )
    }

    fn create_internal(
        game_id: GameId,
        mode: Option<&str>,
        seed: Option<u64>,
        locale: Locale,
        storage: Rc<Box<dyn StorageBackend>>,
        ui_hooks: Option<StageUiHooks>,
        initial_status: RendererStatus,
    ) -> Self {
        let mut engine = create_engine(game_id);
        engine.set_locale(locale);
        let chosen_mode = mode.unwrap_or_else(|| engine.default_mode()).to_string();
        engine.reset(Some(&chosen_mode), seed);

        let mut persisted = storage.load_state();
        persisted.increment_play_count(game_id.slug());
        let _ = storage.save_state(&persisted);

        let best_score = persisted.best_score(game_id.slug()).unwrap_or(0);
        let initial_input = GameInputState::with_viewport(800.0, 600.0);
        let mut initial_snap = engine.update(0.016, &initial_input, false);
        initial_snap.best_score = initial_snap.best_score.max(best_score);
        let initial_scene = engine.render_scene();
        let projected_labels = Self::project_floating_labels(&initial_scene, 800.0, 600.0);

        let session_id = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        let persisted_clone = persisted.clone();
        let snap_clone = initial_snap.clone();
        let labels_clone = projected_labels.clone();

        let inner = StageControllerInner {
            session_id,
            active: true,
            game_id,
            engine,
            current_mode: chosen_mode,
            seed,
            locale,
            paused: false,
            reduced_motion: false,
            viewport_w: 800.0,
            viewport_h: 600.0,
            renderer_status: initial_status,
            best_score,
            last_snapshot: initial_snap,
            last_scene: initial_scene,
            projected_labels,
            virtual_action_pressed: false,
            virtual_action_just_pressed: false,
            prev_virtual_action: false,
            summary_opened_for_run: false,
            storage,
            persisted,
            ui_hooks,
        };

        let controller = Self {
            inner: Rc::new(RefCell::new(inner)),
        };

        if let Some(hooks) = controller.inner.borrow().ui_hooks.as_ref() {
            (hooks.on_persisted_updated)(persisted_clone);
            (hooks.on_snapshot)(snap_clone, labels_clone);
        }

        controller
    }

    pub fn session_id(&self) -> u64 {
        self.inner.borrow().session_id
    }

    pub fn is_active(&self) -> bool {
        self.inner.borrow().active
    }

    pub fn deactivate(&self) {
        self.inner.borrow_mut().active = false;
    }

    pub fn game_id(&self) -> GameId {
        self.inner.borrow().game_id
    }

    pub fn meta(&self) -> &'static GameMeta {
        let id = self.inner.borrow().game_id;
        find_game(id)
            .map(|e| e.meta)
            .unwrap_or_else(|| self.inner.borrow().engine.meta())
    }

    pub fn modes(&self) -> &'static [GameModeOption] {
        self.inner.borrow().engine.modes()
    }

    pub fn current_mode(&self) -> String {
        self.inner.borrow().current_mode.clone()
    }

    pub fn options(&self) -> &'static [GameOptionDef] {
        self.inner.borrow().engine.options()
    }

    pub fn get_option(&self, id: &str) -> Option<String> {
        self.inner.borrow().engine.get_option(id)
    }

    pub fn set_option(&self, id: &str, value: &str) {
        let (snap, labels, hooks_cb) = {
            let mut inner = self.inner.borrow_mut();
            inner.engine.set_option(id, value);
            let mut snap = inner.engine.snapshot();
            snap.best_score = snap.best_score.max(inner.best_score);
            let scene = inner.engine.render_scene();
            let labels =
                Self::project_floating_labels(&scene, inner.viewport_w, inner.viewport_h);
            inner.last_snapshot = snap.clone();
            inner.last_scene = scene;
            inner.projected_labels = labels.clone();
            let cb = inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_snapshot));
            (snap, labels, cb)
        };
        if let Some(cb) = hooks_cb {
            cb(snap, labels);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.inner.borrow().paused
    }

    pub fn set_paused(&self, paused: bool) {
        let (changed, announce_cb, paused_cb, locale) = {
            let mut inner = self.inner.borrow_mut();
            if inner.paused == paused {
                return;
            }
            inner.paused = paused;
            inner.virtual_action_pressed = false;
            inner.virtual_action_just_pressed = false;
            inner.prev_virtual_action = false;
            let announce_cb = inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_announce));
            let paused_cb = inner
                .ui_hooks
                .as_ref()
                .map(|h| Rc::clone(&h.on_paused_changed));
            (true, announce_cb, paused_cb, inner.locale)
        };
        if changed {
            if let Some(cb) = paused_cb {
                cb(paused);
            }
            if let Some(cb) = announce_cb {
                let msg = if paused {
                    t(TextKey::GamePausedAnnouncement, locale)
                } else {
                    t(TextKey::GameResumedAnnouncement, locale)
                };
                cb(msg.to_string(), false);
            }
        }
    }

    pub fn toggle_paused(&self) -> bool {
        let next = !self.is_paused();
        self.set_paused(next);
        next
    }

    pub fn locale(&self) -> Locale {
        self.inner.borrow().locale
    }

    /// Updates locale on the underlying engine and refreshes `snapshot()` and `render_scene()`
    /// immediately **without advancing `dt`** (even while paused).
    pub fn set_locale(&self, locale: Locale) {
        let (snap, labels, cb) = {
            let mut inner = self.inner.borrow_mut();
            inner.locale = locale;
            inner.engine.set_locale(locale);
            let mut snap = inner.engine.snapshot();
            snap.best_score = snap.best_score.max(inner.best_score);
            let mut scene = inner.engine.render_scene();
            if inner.paused {
                scene.particle_bursts.clear();
            }
            let labels =
                Self::project_floating_labels(&scene, inner.viewport_w, inner.viewport_h);
            inner.last_snapshot = snap.clone();
            inner.last_scene = scene;
            inner.projected_labels = labels.clone();
            let cb = inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_snapshot));
            (snap, labels, cb)
        };
        if let Some(cb) = cb {
            cb(snap, labels);
        }
    }

    pub fn reduced_motion(&self) -> bool {
        self.inner.borrow().reduced_motion
    }

    pub fn set_reduced_motion(&self, reduced: bool) {
        self.inner.borrow_mut().reduced_motion = reduced;
    }

    pub fn viewport(&self) -> (f32, f32) {
        let inner = self.inner.borrow();
        (inner.viewport_w, inner.viewport_h)
    }

    pub fn set_viewport(&self, width: f32, height: f32) {
        let w = width.max(1.0);
        let h = height.max(1.0);
        let (snap, labels, cb) = {
            let mut inner = self.inner.borrow_mut();
            inner.viewport_w = w;
            inner.viewport_h = h;
            let labels =
                Self::project_floating_labels(&inner.last_scene, inner.viewport_w, inner.viewport_h);
            let changed = labels != inner.projected_labels;
            inner.projected_labels = labels.clone();
            let cb = if changed {
                inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_snapshot))
            } else {
                None
            };
            (inner.last_snapshot.clone(), labels, cb)
        };
        if let Some(cb) = cb {
            cb(snap, labels);
        }
    }

    pub fn renderer_status(&self) -> RendererStatus {
        self.inner.borrow().renderer_status.clone()
    }

    pub fn set_renderer_status(&self, status: RendererStatus) {
        let cb = {
            let mut inner = self.inner.borrow_mut();
            if inner.renderer_status == status {
                return;
            }
            inner.renderer_status = status.clone();
            inner
                .ui_hooks
                .as_ref()
                .map(|h| Rc::clone(&h.on_renderer_status))
        };
        if let Some(cb) = cb {
            cb(status);
        }
    }

    pub fn best_score(&self) -> i32 {
        self.inner.borrow().best_score
    }

    pub fn snapshot(&self) -> GameFrameSnapshot {
        self.inner.borrow().last_snapshot.clone()
    }

    pub fn render_scene(&self) -> RenderScene {
        self.inner.borrow().last_scene.clone()
    }

    pub fn world_metrics(&self) -> WorldMetrics {
        self.inner.borrow().engine.world_metrics()
    }

    pub fn projected_labels(&self) -> Vec<ProjectedLabel> {
        self.inner.borrow().projected_labels.clone()
    }

    pub fn set_virtual_action(&self, pressed: bool) {
        let mut inner = self.inner.borrow_mut();
        if pressed && !inner.virtual_action_pressed {
            inner.virtual_action_just_pressed = true;
        }
        inner.virtual_action_pressed = pressed;
    }

    pub fn pulse_virtual_action(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.virtual_action_just_pressed = true;
    }

    pub fn step(&self, dt: f32, input: &GameInputState) -> StageStepResult {
        let safe_dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.016
        };

        let (
            result,
            ui_snap_cb,
            sound_cb,
            announce_cb,
            open_summary_cb,
            persisted_cb,
            announce_msg,
            updated_persisted,
        ) = {
            let mut inner = self.inner.borrow_mut();

            if input.viewport_w > 1.0 && input.viewport_h > 1.0 {
                inner.viewport_w = input.viewport_w;
                inner.viewport_h = input.viewport_h;
            }

            if inner.paused {
                let mut snap = inner.engine.snapshot();
                snap.best_score = snap.best_score.max(inner.best_score);
                let mut scene = inner.engine.render_scene();
                scene.particle_bursts.clear();
                let labels =
                    Self::project_floating_labels(&scene, inner.viewport_w, inner.viewport_h);
                let snap_changed = snap != inner.last_snapshot || labels != inner.projected_labels;
                inner.last_snapshot = snap.clone();
                inner.last_scene = scene.clone();
                inner.projected_labels = labels.clone();
                let ui_snap_cb = if snap_changed {
                    inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_snapshot))
                } else {
                    None
                };
                (
                    StageStepResult {
                        snapshot: snap,
                        scene,
                        sound_cue: None,
                        paused: true,
                        round_finished_just_now: false,
                    },
                    ui_snap_cb,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                )
            } else {
                let virt_pressed = inner.virtual_action_pressed;
                let virt_just = inner.virtual_action_just_pressed
                    || (virt_pressed && !inner.prev_virtual_action);
                inner.prev_virtual_action = virt_pressed;
                inner.virtual_action_just_pressed = false;

                let mut merged_input = *input;
                merged_input.viewport_w = inner.viewport_w;
                merged_input.viewport_h = inner.viewport_h;
                merged_input.action_pressed = input.action_pressed || virt_pressed;
                merged_input.action_just_pressed = input.action_just_pressed || virt_just;

                let reduced = inner.reduced_motion;
                let mut snap = inner.engine.update(safe_dt, &merged_input, reduced);
                let scene = inner.engine.render_scene();
                let labels =
                    Self::project_floating_labels(&scene, inner.viewport_w, inner.viewport_h);

                let slug = inner.game_id.slug();
                let prev_best = inner.best_score;
                let mut persisted_updated_opt = None;
                if snap.score > prev_best {
                    inner.best_score = snap.score;
                    inner.persisted.record_score(slug, snap.score);
                    let _ = inner.storage.save_state(&inner.persisted);
                    persisted_updated_opt = Some(inner.persisted.clone());
                } else if snap.round_finished.is_some() {
                    inner.persisted.record_score(slug, snap.score);
                    let _ = inner.storage.save_state(&inner.persisted);
                    persisted_updated_opt = Some(inner.persisted.clone());
                }
                snap.best_score = snap.best_score.max(inner.best_score);

                let mut round_finished_just_now = false;
                if snap.round_finished.is_some() && !inner.summary_opened_for_run {
                    inner.summary_opened_for_run = true;
                    inner.paused = true;
                    round_finished_just_now = true;
                }

                let announce_msg = snap.last_score_event.as_ref().and_then(|evt| {
                    let score_str = format_signed_score(evt.total_score);
                    if evt.delta < 0 {
                        Some(format_template(
                            TextKey::NegativeScoreAnnouncement,
                            &[("score", &score_str)],
                            inner.locale,
                        ))
                    } else if evt.delta > 0 {
                        Some(format_template(
                            TextKey::PositiveMilestoneAnnouncement,
                            &[("score", &score_str)],
                            inner.locale,
                        ))
                    } else {
                        None
                    }
                });

                let snap_changed = snap != inner.last_snapshot || labels != inner.projected_labels;
                inner.last_snapshot = snap.clone();
                inner.last_scene = scene.clone();
                inner.projected_labels = labels.clone();

                let sound_cue = snap.sound_cue;
                let ui_snap_cb = if snap_changed {
                    inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_snapshot))
                } else {
                    None
                };
                let sound_cb = if sound_cue.is_some() {
                    inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_sound_cue))
                } else {
                    None
                };
                let announce_cb = if announce_msg.is_some() {
                    inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_announce))
                } else {
                    None
                };
                let open_summary_cb = if round_finished_just_now {
                    inner.ui_hooks.as_ref().map(|h| Rc::clone(&h.on_open_dialog))
                } else {
                    None
                };
                let persisted_cb = if persisted_updated_opt.is_some() {
                    inner
                        .ui_hooks
                        .as_ref()
                        .map(|h| Rc::clone(&h.on_persisted_updated))
                } else {
                    None
                };

                (
                    StageStepResult {
                        snapshot: snap,
                        scene,
                        sound_cue,
                        paused: inner.paused,
                        round_finished_just_now,
                    },
                    ui_snap_cb,
                    sound_cb,
                    announce_cb,
                    open_summary_cb,
                    persisted_cb,
                    announce_msg,
                    persisted_updated_opt,
                )
            }
        };

        if let Some(cb) = persisted_cb {
            if let Some(p) = updated_persisted {
                cb(p);
            }
        }
        if let Some(cb) = ui_snap_cb {
            cb(
                result.snapshot.clone(),
                self.inner.borrow().projected_labels.clone(),
            );
        }
        if let (Some(cb), Some(cue)) = (sound_cb, result.sound_cue) {
            cb(cue);
        }
        if let (Some(cb), Some(msg)) = (announce_cb, announce_msg) {
            cb(msg, true);
        }
        if let Some(cb) = open_summary_cb {
            cb(ActiveDialogKind::Summary);
        }

        result
    }

    pub fn restart(&self, mode: Option<&str>, seed: Option<u64>) {
        let (snap, labels, mode_str, locale, meta_title, hooks_pack) = {
            let mut inner = self.inner.borrow_mut();
            let chosen_mode = mode
                .map(str::to_string)
                .unwrap_or_else(|| inner.current_mode.clone());
            let next_seed = seed.or(inner.seed);
            inner.current_mode = chosen_mode.clone();
            inner.seed = next_seed;
            inner.paused = false;
            inner.summary_opened_for_run = false;
            inner.virtual_action_pressed = false;
            inner.virtual_action_just_pressed = false;
            inner.prev_virtual_action = false;

            inner.engine.reset(Some(&chosen_mode), next_seed);
            let initial_input = GameInputState::with_viewport(inner.viewport_w, inner.viewport_h);
            let reduced = inner.reduced_motion;
            let mut snap = inner.engine.update(0.016, &initial_input, reduced);
            snap.best_score = snap.best_score.max(inner.best_score);
            let scene = inner.engine.render_scene();
            let labels =
                Self::project_floating_labels(&scene, inner.viewport_w, inner.viewport_h);

            inner.last_snapshot = snap.clone();
            inner.last_scene = scene;
            inner.projected_labels = labels.clone();

            let meta_title = pick_localized(inner.engine.meta().title, inner.locale).to_string();
            let hooks_pack = inner.ui_hooks.as_ref().map(|h| {
                (
                    Rc::clone(&h.on_snapshot),
                    Rc::clone(&h.on_paused_changed),
                    Rc::clone(&h.on_mode_changed),
                    Rc::clone(&h.on_announce),
                )
            });

            (snap, labels, chosen_mode, inner.locale, meta_title, hooks_pack)
        };

        if let Some((snap_cb, paused_cb, mode_cb, announce_cb)) = hooks_pack {
            mode_cb(mode_str);
            paused_cb(false);
            snap_cb(snap, labels);
            let msg = format_template(
                TextKey::GameRestartedAnnouncement,
                &[("game", &meta_title)],
                locale,
            );
            announce_cb(msg, false);
        }
    }

    pub fn toggle_pause_dialog(&self) {
        let cb = self
            .inner
            .borrow()
            .ui_hooks
            .as_ref()
            .map(|h| Rc::clone(&h.on_toggle_pause_dialog));
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn open_dialog(&self, kind: ActiveDialogKind) {
        let cb = self
            .inner
            .borrow()
            .ui_hooks
            .as_ref()
            .map(|h| Rc::clone(&h.on_open_dialog));
        if let Some(cb) = cb {
            cb(kind);
        }
    }

    pub fn request_back_to_dashboard(&self) {
        let cb = self
            .inner
            .borrow()
            .ui_hooks
            .as_ref()
            .map(|h| Rc::clone(&h.on_back_requested));
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn request_retry_webgpu(&self) {
        let cb = self
            .inner
            .borrow()
            .ui_hooks
            .as_ref()
            .map(|h| Rc::clone(&h.on_retry_webgpu));
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn project_floating_labels(
        scene: &RenderScene,
        viewport_w: f32,
        viewport_h: f32,
    ) -> Vec<ProjectedLabel> {
        let vw = viewport_w.max(1.0);
        let vh = viewport_h.max(1.0);
        let zoom = scene.cam_zoom.max(0.0001);
        let mut out = Vec::with_capacity(scene.floating_labels.len());

        for lbl in &scene.floating_labels {
            if lbl.text.is_empty() || lbl.alpha <= 0.01 {
                continue;
            }
            let x_px = (lbl.world_x - scene.cam_x) * zoom + vw * 0.5;
            let y_px = (lbl.world_y - scene.cam_y) * zoom + vh * 0.5;
            if x_px < -220.0 || x_px > vw + 220.0 || y_px < -120.0 || y_px > vh + 120.0 {
                continue;
            }
            out.push(ProjectedLabel {
                x_px,
                y_px,
                text: lbl.text.clone(),
                color: lbl.color,
                alpha: lbl.alpha.clamp(0.0, 1.0),
                scale: if lbl.scale.is_finite() && lbl.scale > 0.1 {
                    lbl.scale
                } else {
                    1.0
                },
                pill_bg: lbl.pill_bg,
            });
        }
        out
    }
}
