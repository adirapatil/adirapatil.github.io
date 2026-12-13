pub mod app;
pub mod i18n;
pub mod sound;
pub mod stage_controller;
pub mod theme;
pub mod views;
pub mod webview_stage;

pub use app::{parse_hash_route, HubRoot, HubRootProps};
pub use stage_controller::{
    ActiveDialogKind, ProjectedLabel, RendererStatus, StageController, StageStepResult,
    StageUiHooks,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{format_play_count, format_signed_score, format_template, t, TextKey};
    use crate::sound::{cue_name, AUDIO_BOOTSTRAP_JS};
    use crate::theme::{BACKDROP_WGSL, HUB_CSS, INSTANCED2D_WGSL, PARTICLES_WGSL, TOKENS_CSS};
    use crate::webview_stage::{HASH_WATCHER_JS, WEBVIEW_STAGE_JS};
    use mini_games_core::{GameId, GameInputState, Locale, SoundCue};
    use mini_games_storage::{PersistedHubState, StorageBackend};
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::rc::Rc;

    #[derive(Default)]
    struct InMemoryStorage {
        state: RefCell<PersistedHubState>,
    }

    impl StorageBackend for InMemoryStorage {
        fn load_state(&self) -> PersistedHubState {
            self.state.borrow().clone()
        }

        fn save_state(&self, state: &PersistedHubState) -> Result<(), String> {
            *self.state.borrow_mut() = state.clone();
            Ok(())
        }
    }

    fn steer_vector(from_x: f32, from_y: f32, target: Option<(f32, f32)>) -> (f32, f32) {
        let Some((tx, ty)) = target else {
            return (0.0, 0.0);
        };
        let dx = tx - from_x;
        let dy = ty - from_y;
        let len = dx.hypot(dy);
        if len < 1e-4 {
            (0.0, 0.0)
        } else {
            (dx / len, dy / len)
        }
    }

    #[test]
    fn i18n_dictionary_complete_and_signed_formatting_works() {
        let mut seen_keys = HashSet::new();
        for key in TextKey::ALL {
            assert!(seen_keys.insert(key));
            let en = t(key, Locale::En);
            let hi = t(key, Locale::Hi);
            assert!(!en.trim().is_empty(), "Empty EN text for {key:?}");
            assert!(!hi.trim().is_empty(), "Empty HI text for {key:?}");
        }

        assert_eq!(format_signed_score(0), "0");
        assert_eq!(format_signed_score(120), "+120");
        assert_eq!(format_signed_score(-25), "-25");
        assert_eq!(format_signed_score(12500), "+12,500");
        assert_eq!(format_signed_score(-1024), "-1,024");
        assert_eq!(format_play_count(0), "0");
        assert_eq!(format_play_count(1200), "1,200");

        let msg_en = format_template(
            TextKey::PositiveMilestoneAnnouncement,
            &[("score", "+120")],
            Locale::En,
        );
        assert!(msg_en.contains("+120"));

        let msg_hi = format_template(
            TextKey::NegativeScoreAnnouncement,
            &[("score", "-25")],
            Locale::Hi,
        );
        assert!(msg_hi.contains("-25"));
    }

    #[test]
    fn hash_route_parser_handles_curated_games_seed_and_invalid_routes() {
        assert_eq!(parse_hash_route(""), None);
        assert_eq!(parse_hash_route("#/"), None);
        assert_eq!(parse_hash_route("#/unknown"), None);
        assert_eq!(parse_hash_route("#/game/unknown"), None);
        assert_eq!(
            parse_hash_route("#/game/hungry-hole"),
            Some((GameId::HungryHole, None))
        );
        assert_eq!(
            parse_hash_route("#/game/fish-evolution?seed=42"),
            Some((GameId::FishEvolution, Some(42)))
        );
        assert_eq!(
            parse_hash_route("game/neon-prism?foo=bar&seed=99"),
            Some((GameId::NeonPrism, Some(99)))
        );
    }

    #[test]
    fn stage_controller_lifecycle_pause_locale_switch_and_best_score_persistence() {
        let mem = Rc::new(InMemoryStorage::default());
        let storage: Rc<Box<dyn StorageBackend>> = Rc::new(Box::new(StorageShim(mem.clone())));

        let ctrl = StageController::new(
            GameId::FishEvolution,
            None,
            Some(42),
            Locale::En,
            storage.clone(),
        );
        assert!(ctrl.is_active());
        assert_eq!(ctrl.game_id(), GameId::FishEvolution);
        assert_eq!(mem.load_state().play_counts.get("fish-evolution"), Some(&1));

        // Step toward positive target to increase score & persist best score
        let mut max_score = 0;
        for _ in 0..360 {
            let wm = ctrl.world_metrics();
            let (mx, my) = steer_vector(wm.player_x, wm.player_y, wm.nearest_positive);
            let input = GameInputState {
                move_x: mx,
                move_y: my,
                viewport_w: 800.0,
                viewport_h: 600.0,
                ..GameInputState::default()
            };
            let res = ctrl.step(1.0 / 60.0, &input);
            max_score = max_score.max(res.snapshot.score);
            if max_score > 0 {
                break;
            }
        }
        assert!(max_score > 0);
        assert_eq!(ctrl.best_score(), max_score);
        assert_eq!(
            mem.load_state().best_score("fish-evolution"),
            Some(max_score)
        );

        // Pause and verify step does NOT advance simulation
        ctrl.set_paused(true);
        assert!(ctrl.is_paused());
        let before_pause = ctrl.world_metrics();
        let paused_step = ctrl.step(
            0.05,
            &GameInputState {
                move_x: 1.0,
                move_y: 0.0,
                viewport_w: 800.0,
                viewport_h: 600.0,
                ..GameInputState::default()
            },
        );
        assert!(paused_step.paused);
        assert!(paused_step.scene.particle_bursts.is_empty());
        let after_paused_step = ctrl.world_metrics();
        assert_eq!(before_pause.player_x, after_paused_step.player_x);
        assert_eq!(before_pause.player_y, after_paused_step.player_y);

        // Locale switch while paused refreshes snapshot & floating labels WITHOUT advancing dt
        ctrl.set_locale(Locale::Hi);
        assert_eq!(ctrl.locale(), Locale::Hi);
        let after_loc_pos = ctrl.world_metrics();
        assert_eq!(before_pause.player_x, after_loc_pos.player_x);
        assert_eq!(before_pause.player_y, after_loc_pos.player_y);
        assert!(ctrl
            .projected_labels()
            .iter()
            .any(|l| l.text.contains("आप • Lv.")));

        // Resume & restart
        ctrl.set_paused(false);
        assert!(!ctrl.is_paused());
        ctrl.restart(Some("timed"), Some(42));
        assert!(!ctrl.is_paused());
        assert_eq!(ctrl.current_mode(), "timed");

        // Sound cues map cleanly
        assert_eq!(cue_name(SoundCue::Positive), "positive");
        assert_eq!(cue_name(SoundCue::Negative), "negative");
        assert_eq!(cue_name(SoundCue::TierUp), "tierUp");
        assert_eq!(cue_name(SoundCue::Dash), "dash");
        assert_eq!(cue_name(SoundCue::Special), "special");

        ctrl.deactivate();
        assert!(!ctrl.is_active());
    }

    struct StorageShim(Rc<InMemoryStorage>);
    impl StorageBackend for StorageShim {
        fn load_state(&self) -> PersistedHubState {
            self.0.load_state()
        }
        fn save_state(&self, state: &PersistedHubState) -> Result<(), String> {
            self.0.save_state(state)
        }
    }

    #[test]
    fn embedded_styles_shaders_and_scripts_have_zero_canvas2d_or_webgl_fallbacks() {
        assert!(!TOKENS_CSS.trim().is_empty());
        assert!(!HUB_CSS.trim().is_empty());
        assert!(!BACKDROP_WGSL.trim().is_empty());
        assert!(!INSTANCED2D_WGSL.trim().is_empty());
        assert!(!PARTICLES_WGSL.trim().is_empty());
        assert!(!WEBVIEW_STAGE_JS.trim().is_empty());
        assert!(!AUDIO_BOOTSTRAP_JS.trim().is_empty());
        assert!(!HASH_WATCHER_JS.trim().is_empty());

        for corpus in [
            TOKENS_CSS,
            HUB_CSS,
            WEBVIEW_STAGE_JS,
            AUDIO_BOOTSTRAP_JS,
            HASH_WATCHER_JS,
        ] {
            let lower = corpus.to_ascii_lowercase();
            assert!(!lower.contains("getcontext('2d')"));
            assert!(!lower.contains("getcontext(\"2d\")"));
            assert!(!lower.contains("getcontext('webgl')"));
            assert!(!lower.contains("getcontext(\"webgl\")"));
            assert!(!lower.contains("getcontext('webgl2')"));
            assert!(!lower.contains("getcontext(\"webgl2\")"));
        }
    }
}
