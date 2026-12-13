pub mod fish_evolution;
pub mod hungry_hole;
pub mod neon_prism;

pub use fish_evolution::FishEvolutionEngine;
pub use hungry_hole::HungryHoleEngine;
pub use neon_prism::NeonPrismEngine;

use mini_games_core::{ArcadeGameEngine, GameId, GameMeta, GameModeOption};

pub fn meta_for(id: GameId) -> &'static GameMeta {
    match id {
        GameId::HungryHole => &hungry_hole::HUNGRY_HOLE_META,
        GameId::FishEvolution => &fish_evolution::FISH_EVOLUTION_META,
        GameId::NeonPrism => &neon_prism::NEON_PRISM_META,
    }
}

pub fn modes_for(id: GameId) -> &'static [GameModeOption] {
    match id {
        GameId::HungryHole => &hungry_hole::HUNGRY_HOLE_MODES,
        GameId::FishEvolution => &fish_evolution::FISH_EVOLUTION_MODES,
        GameId::NeonPrism => &neon_prism::NEON_PRISM_MODES,
    }
}

pub fn default_mode_for(id: GameId) -> &'static str {
    match id {
        GameId::HungryHole => "zen",
        GameId::FishEvolution => "endless",
        GameId::NeonPrism => "endless",
    }
}

pub fn create_engine(id: GameId) -> Box<dyn ArcadeGameEngine> {
    match id {
        GameId::HungryHole => Box::new(HungryHoleEngine::new()),
        GameId::FishEvolution => Box::new(FishEvolutionEngine::new()),
        GameId::NeonPrism => Box::new(NeonPrismEngine::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mini_games_core::{
        GameInputState, Locale, RenderScene, SdfShapeKind, MAX_INSTANCES,
    };

    fn make_input(move_x: f32, move_y: f32, action_just_pressed: bool) -> GameInputState {
        GameInputState {
            move_x,
            move_y,
            pointer_active: false,
            pointer_down: false,
            pointer_norm_x: 0.5,
            pointer_norm_y: 0.5,
            viewport_w: 800.0,
            viewport_h: 600.0,
            action_pressed: action_just_pressed,
            action_just_pressed,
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

    fn assert_scene_finite(scene: &RenderScene) {
        assert!(scene.cam_x.is_finite());
        assert!(scene.cam_y.is_finite());
        assert!(scene.cam_zoom.is_finite() && scene.cam_zoom > 0.0);
        for v in scene.backdrop.to_f32_array() {
            assert!(v.is_finite(), "Non-finite backdrop uniform: {v}");
        }
        assert!(
            scene.instances.len() <= MAX_INSTANCES,
            "Exceeded MAX_INSTANCES: {}",
            scene.instances.len()
        );
        for inst in &scene.instances {
            for v in inst.to_f32_array() {
                assert!(v.is_finite(), "Non-finite instance float: {v}");
            }
        }
        for label in &scene.floating_labels {
            assert!(label.world_x.is_finite());
            assert!(label.world_y.is_finite());
            assert!(label.alpha.is_finite());
            assert!(label.scale.is_finite());
        }
    }

    #[test]
    fn all_three_engines_reset_and_step_deterministically() {
        for id in GameId::ALL {
            let mut g1 = create_engine(id);
            let mut g2 = create_engine(id);
            g1.set_locale(Locale::En);
            g2.set_locale(Locale::En);
            g1.reset(Some(g1.default_mode()), Some(42));
            g2.reset(Some(g2.default_mode()), Some(42));

            let mut snap1 = g1.snapshot();
            let mut snap2 = g2.snapshot();
            let mut bursts1 = Vec::new();
            let mut bursts2 = Vec::new();

            for step in 0..40 {
                let input = GameInputState {
                    move_x: 0.8,
                    move_y: -0.35,
                    action_pressed: id == GameId::FishEvolution || step == 5,
                    action_just_pressed: step == 5 || step == 0,
                    ..GameInputState::with_viewport(800.0, 600.0)
                };
                snap1 = g1.update(1.0 / 60.0, &input, false);
                snap2 = g2.update(1.0 / 60.0, &input, false);
                bursts1.push(g1.render_scene().particle_bursts);
                bursts2.push(g2.render_scene().particle_bursts);
            }

            assert_eq!(snap1.score, snap2.score, "{id:?} score mismatch");
            assert_eq!(snap1.metrics, snap2.metrics, "{id:?} metrics mismatch");
            assert_eq!(bursts1, bursts2, "{id:?} particle bursts mismatch");

            let s1 = g1.render_scene();
            let s2 = g2.render_scene();
            assert!((s1.cam_x - s2.cam_x).abs() < 1e-5);
            assert!((s1.cam_y - s2.cam_y).abs() < 1e-5);
            assert!((s1.backdrop.u2[1] - s2.backdrop.u2[1]).abs() < 1e-5);
            assert!((s1.backdrop.u2[2] - s2.backdrop.u2[2]).abs() < 1e-5);
            assert_eq!(s1.instances.len(), s2.instances.len());
        }
    }

    #[test]
    fn all_three_engines_score_positively_when_steered_to_targets() {
        for id in GameId::ALL {
            let mut game = create_engine(id);
            game.reset(None, Some(42));

            let mut max_score = 0;
            let mut last_snap = game.snapshot();
            for step in 0..360 {
                let m = game.world_metrics();
                let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_positive);
                last_snap = game.update(
                    1.0 / 60.0,
                    &make_input(mx, my, step % 90 == 10),
                    false,
                );
                max_score = max_score.max(last_snap.score);
                if max_score > 0 {
                    break;
                }
            }

            assert!(max_score > 0, "{id:?} failed to score positively");
            assert!(last_snap.round_finished.is_none());
        }
    }

    #[test]
    fn all_three_engines_drop_score_negative_without_dying_and_keep_moving() {
        for id in GameId::ALL {
            let mut game = create_engine(id);
            game.reset(None, Some(42));

            let mut min_score = 0;
            let mut last_snap = game.snapshot();
            for _ in 0..540 {
                let m = game.world_metrics();
                let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_negative);
                last_snap = game.update(1.0 / 60.0, &make_input(mx, my, false), false);
                min_score = min_score.min(last_snap.score);
                if last_snap.score < 0 {
                    break;
                }
            }

            assert!(min_score < 0, "{id:?} did not allow score < 0");
            assert!(
                last_snap.round_finished.is_none(),
                "{id:?} must never trigger death/round_finished"
            );

            // Continue moving & steering toward positive targets after going negative
            let start = game.world_metrics();
            let mut moved = 0.0_f32;
            for _ in 0..120 {
                let m = game.world_metrics();
                let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_positive);
                last_snap = game.update(1.0 / 60.0, &make_input(mx, my, false), false);
                moved = (m.player_x - start.player_x).hypot(m.player_y - start.player_y);
            }
            assert!(moved > 5.0, "{id:?} stuck after negative score");
            assert!(last_snap.round_finished.is_none());
        }
    }

    #[test]
    fn stress_probe_10000_plus_steps_variable_dt_no_nan_no_death_no_starvation() {
        for id in GameId::ALL {
            let mut game = create_engine(id);

            // Sustained negative hazard stress (< -500)
            game.reset(Some(game.default_mode()), Some(101));
            let mut min_score = 0;
            for step in 0..10_200 {
                let m = game.world_metrics();
                let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_negative);
                let dt = match step % 3 {
                    0 => 1.0 / 60.0,
                    1 => 0.1,
                    _ => 0.0,
                };
                let input = GameInputState {
                    move_x: mx,
                    move_y: my,
                    action_pressed: true,
                    action_just_pressed: step % 60 == 0,
                    ..GameInputState::with_viewport(800.0, 600.0)
                };
                let snap = game.update(dt, &input, true);
                assert!(snap.round_finished.is_none(), "{id:?} ended during stress");
                min_score = min_score.min(snap.score);
                if step % 100 == 0 {
                    assert_scene_finite(&game.render_scene());
                }
            }
            assert!(min_score < -500, "{id:?} min_score was {min_score}");

            // Sustained positive streak + wave respawn non-starvation (> +500)
            game.reset(Some(game.default_mode()), Some(202));
            let mut max_score = 0;
            let mut no_target_streak = 0;
            let mut max_no_target_streak = 0;
            for step in 0..10_200 {
                let m = game.world_metrics();
                if m.nearest_positive.is_none() {
                    no_target_streak += 1;
                    max_no_target_streak = max_no_target_streak.max(no_target_streak);
                } else {
                    no_target_streak = 0;
                }
                let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_positive);
                let dt = match step % 5 {
                    0 => 0.1,
                    1 => 0.0,
                    _ => 1.0 / 60.0,
                };
                let input = GameInputState {
                    move_x: mx,
                    move_y: my,
                    action_pressed: true,
                    action_just_pressed: step % 45 == 0,
                    ..GameInputState::with_viewport(800.0, 600.0)
                };
                let snap = game.update(dt, &input, true);
                assert!(snap.round_finished.is_none());
                max_score = max_score.max(snap.score);
                if step % 100 == 0 {
                    assert_scene_finite(&game.render_scene());
                }
            }
            assert!(max_score > 500, "{id:?} max_score was {max_score}");
            assert!(
                max_no_target_streak < 30,
                "{id:?} target starvation streak {max_no_target_streak}"
            );
        }
    }

    #[test]
    fn pointer_unprojection_across_mobile_ipad_desktop_viewports() {
        let viewports = [(390.0_f32, 844.0_f32), (768.0, 1024.0), (1440.0, 900.0)];

        for (vw, vh) in viewports {
            for id in GameId::ALL {
                let mut game = create_engine(id);
                game.reset(None, Some(42));
                game.update(1.0 / 60.0, &GameInputState::with_viewport(vw, vh), false);
                let start = game.world_metrics();

                let ptr_input = GameInputState {
                    pointer_active: true,
                    pointer_down: true,
                    pointer_norm_x: 0.9,
                    pointer_norm_y: 0.1,
                    viewport_w: vw,
                    viewport_h: vh,
                    ..GameInputState::default()
                };
                for _ in 0..20 {
                    game.update(1.0 / 60.0, &ptr_input, false);
                }

                let end = game.world_metrics();
                assert!(
                    end.player_x > start.player_x,
                    "{id:?} @ {vw}x{vh} failed +X steer"
                );
                assert!(
                    end.player_y < start.player_y,
                    "{id:?} @ {vw}x{vh} failed -Y steer"
                );
            }
        }
    }

    #[test]
    fn locale_switch_en_hi_updates_snapshot_and_labels_without_advancing_dt() {
        for id in GameId::ALL {
            let mut game = create_engine(id);
            game.set_locale(Locale::En);
            game.reset(None, Some(42));

            // Trigger an action / option toast so toast translation is also exercised
            if id == GameId::FishEvolution {
                game.set_option("speed", "fast");
            }
            let en_snap = game.update(1.0 / 60.0, &make_input(0.0, 0.0, false), false);
            let en_scene = game.render_scene();
            let pos_before = game.world_metrics();

            // Switch to Hindi WITHOUT calling update()
            game.set_locale(Locale::Hi);
            let hi_snap = game.snapshot();
            let hi_scene = game.render_scene();
            let pos_after = game.world_metrics();

            // Simulation state must not advance
            assert_eq!(pos_before.player_x, pos_after.player_x);
            assert_eq!(pos_before.player_y, pos_after.player_y);
            assert_eq!(en_snap.score, hi_snap.score);

            // All HudMetrics must have non-empty EN & HI labels and translate localized_value
            assert!(!hi_snap.metrics.is_empty());
            for m in &hi_snap.metrics {
                assert!(!m.label.en.trim().is_empty());
                assert!(!m.label.hi.trim().is_empty());
                if let Some(lv) = m.localized_value {
                    assert_eq!(m.value, lv.hi);
                    assert_ne!(lv.en, lv.hi);
                }
            }

            if id == GameId::HungryHole || id == GameId::NeonPrism {
                // "Ready" -> "तैयार"
                let ready_metric = hi_snap
                    .metrics
                    .iter()
                    .find(|m| m.id == "pulse" || m.id == "dash")
                    .expect("action metric");
                assert_eq!(ready_metric.value, "तैयार");
            }

            if id == GameId::FishEvolution {
                // Player floating label translates immediately
                let en_you = en_scene
                    .floating_labels
                    .iter()
                    .find(|l| l.text.contains("You • Lv."))
                    .expect("EN player label");
                let hi_you = hi_scene
                    .floating_labels
                    .iter()
                    .find(|l| l.text.contains("आप • Lv."))
                    .expect("HI player label");
                assert_ne!(en_you.text, hi_you.text);

                // Toast translated immediately
                let en_toast = en_snap.toast.as_ref().unwrap().0.as_str();
                let hi_toast = hi_snap.toast.as_ref().unwrap().0.as_str();
                assert_ne!(en_toast, hi_toast);
            }

            // Switch back to En
            game.set_locale(Locale::En);
            let back_en = game.snapshot();
            if id == GameId::HungryHole || id == GameId::NeonPrism {
                let ready_metric = back_en
                    .metrics
                    .iter()
                    .find(|m| m.id == "pulse" || m.id == "dash")
                    .expect("action metric");
                assert_eq!(ready_metric.value, "Ready");
            }
        }
    }

    #[test]
    fn hungry_hole_has_two_eyes_teeth_unlimited_zen_and_fleeing_tom_and_jerry() {
        let mut game = HungryHoleEngine::new();
        game.reset(Some("zen"), Some(42));
        game.update(1.0 / 60.0, &make_input(0.0, 0.0, false), false);

        let scene = game.render_scene();
        let px = scene.backdrop.u2[1];
        let py = scene.backdrop.u2[2];
        let hr = scene.backdrop.u2[3];
        assert!((hr - 26.0).abs() < 1e-3);

        // Two eyes on upper rim (2 white sclera circles + 2 dark pupil circles)
        let sclera_count = scene
            .instances
            .iter()
            .filter(|i| {
                (i.meta[1] - SdfShapeKind::Circle.as_f32()).abs() < 0.1
                    && i.color[0] > 0.95
                    && i.color[1] > 0.95
                    && i.color[2] > 0.95
                    && (i.pos_scale[0] - px).abs() < hr
                    && (i.pos_scale[1] - py).abs() < hr
            })
            .count();
        let pupil_count = scene
            .instances
            .iter()
            .filter(|i| {
                (i.meta[1] - SdfShapeKind::Circle.as_f32()).abs() < 0.1
                    && i.color[0] < 0.1
                    && i.color[1] < 0.1
                    && i.color[2] < 0.2
                    && i.pos_scale[2] < hr * 0.2
                    && (i.pos_scale[0] - px).abs() < hr
                    && (i.pos_scale[1] - py).abs() < hr
            })
            .count();
        assert_eq!(sclera_count, 2, "Expected 2 eye sclera circles");
        assert_eq!(pupil_count, 2, "Expected 2 eye pupil circles");

        // 8 snapping ivory rim teeth (triangles near hole rim)
        let teeth_count = scene
            .instances
            .iter()
            .filter(|i| {
                (i.meta[1] - SdfShapeKind::Triangle.as_f32()).abs() < 0.1
                    && i.color[0] > 0.95
                    && i.color[1] > 0.95
                    && i.color[2] > 0.85
                    && (i.pos_scale[0] - px).hypot(i.pos_scale[1] - py) < hr * 1.1
            })
            .count();
        assert_eq!(teeth_count, 8, "Expected 8 ivory teeth triangles");

        // Verify Tom & Jerry are present near start (Jerry around +150,-70, Tom around -145,-90)
        let runner_bodies: Vec<(f32, f32)> = scene
            .instances
            .iter()
            .filter(|i| {
                (i.meta[1] - SdfShapeKind::Ellipse.as_f32()).abs() < 0.1
                    && (i.pos_scale[0] - px).hypot(i.pos_scale[1] - py) < 250.0
                    && ((i.color[0] - 0.84).abs() < 0.05 || (i.color[0] - 0.42).abs() < 0.05)
            })
            .map(|i| (i.pos_scale[0], i.pos_scale[1]))
            .collect();
        assert_eq!(runner_bodies.len(), 2, "Expected both Tom and Jerry spawned near start");

        // Chase Jerry (+180) with Pulse pull and verify bonus points awarded
        let mut saw_special = false;
        for step in 0..420 {
            let s = game.render_scene();
            let cur_px = s.backdrop.u2[1];
            let cur_py = s.backdrop.u2[2];
            let jerry = s.instances.iter().find(|i| {
                (i.meta[1] - SdfShapeKind::Ellipse.as_f32()).abs() < 0.1
                    && (i.color[0] - 0.84).abs() < 0.05
                    && (i.color[1] - 0.54).abs() < 0.05
            });
            let (mx, my) = if let Some(j) = jerry {
                steer_vector(cur_px, cur_py, Some((j.pos_scale[0], j.pos_scale[1])))
            } else {
                (0.0, 0.0)
            };
            let snap = game.update(
                1.0 / 60.0,
                &make_input(mx, my, step == 2 || step == 200),
                false,
            );
            if snap.sound_cue == Some(mini_games_core::SoundCue::Special) {
                saw_special = true;
                assert!(snap.score >= 180 || snap.score >= 120);
                break;
            }
        }
        assert!(saw_special, "Expected to catch Tom or Jerry for special bonus");

        // Zen mode never ends even past 100s (> 90s arcade duration)
        for _ in 0..2200 {
            let snap = game.update(0.05, &make_input(0.0, 0.0, false), false);
            assert!(snap.round_finished.is_none());
            let time_metric = snap.metrics.iter().find(|m| m.id == "time").unwrap();
            assert_eq!(time_metric.value, "∞");
        }
    }

    #[test]
    fn fish_evolution_medium_size_speed_level_fluctuating_power_and_never_dies() {
        let mut game = FishEvolutionEngine::new();
        game.reset(Some("endless"), Some(42));

        // Medium speed default & medium starting radius 26.0
        assert_eq!(game.get_option("speed").as_deref(), Some("medium"));
        let start_scene = game.render_scene();
        assert!((start_scene.backdrop.u2[3] - 26.0).abs() < 1e-4);

        let snap0 = game.snapshot();
        let lvl_m = snap0.metrics.iter().find(|m| m.id == "level").unwrap();
        assert_eq!(lvl_m.value, "Lv.1");
        let pwr_m = snap0.metrics.iter().find(|m| m.id == "power").unwrap();
        assert_eq!(pwr_m.value, "80%");
        assert!(start_scene
            .floating_labels
            .iter()
            .any(|l| l.text == "You • Lv.1"));

        // 1. Power goes DOWN during boost & active swimming (steer away from starter fish)
        for _ in 0..45 {
            game.update(1.0 / 60.0, &make_input(0.0, -1.0, true), false);
        }
        let after_boost = game.snapshot();
        let pwr_after_boost: i32 = after_boost
            .metrics
            .iter()
            .find(|m| m.id == "power")
            .unwrap()
            .value
            .trim_end_matches('%')
            .parse()
            .unwrap();
        assert!(pwr_after_boost < 80, "Power should drop on boost: {pwr_after_boost}");

        // Active swimming without boost also gently drains power toward 15% floor
        for _ in 0..120 {
            game.update(1.0 / 60.0, &make_input(0.0, -1.0, false), false);
        }
        let after_swim = game.snapshot();
        let pwr_after_swim: i32 = after_swim
            .metrics
            .iter()
            .find(|m| m.id == "power")
            .unwrap()
            .value
            .trim_end_matches('%')
            .parse()
            .unwrap();
        assert!(
            pwr_after_swim < pwr_after_boost && pwr_after_swim >= 15,
            "Power should drop on active swim toward 15%: {pwr_after_swim} vs {pwr_after_boost}"
        );

        // 2. Power goes UP when eating fish & leveling up (and level reaches >= 2)
        game.reset(Some("endless"), Some(42));
        // Drain power slightly first
        for _ in 0..30 {
            game.update(1.0 / 60.0, &make_input(0.0, -1.0, true), false);
        }
        let mut leveled_up = false;
        let mut saw_power_increase = false;
        let mut prev_pwr = 100;
        for _ in 0..900 {
            let m = game.world_metrics();
            let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_positive);
            let snap = game.update(1.0 / 60.0, &make_input(mx, my, false), false);
            let pwr: i32 = snap
                .metrics
                .iter()
                .find(|m| m.id == "power")
                .unwrap()
                .value
                .trim_end_matches('%')
                .parse()
                .unwrap();
            if pwr > prev_pwr {
                saw_power_increase = true;
            }
            prev_pwr = pwr;
            let lvl_val = &snap.metrics.iter().find(|m| m.id == "level").unwrap().value;
            if lvl_val != "Lv.1" {
                leveled_up = true;
                break;
            }
        }
        assert!(saw_power_increase, "Power should increase when eating fish");
        assert!(leveled_up, "Fish should level up from Lv.1 to Lv.2+");

        // 3. Bumping predators/urchins deducts score & power, never dies
        for _ in 0..400 {
            let m = game.world_metrics();
            let (mx, my) = steer_vector(m.player_x, m.player_y, m.nearest_negative);
            let snap = game.update(1.0 / 60.0, &make_input(mx, my, false), false);
            assert!(snap.round_finished.is_none());
        }

        // Speed presets work
        for preset in ["slow", "medium", "fast"] {
            game.set_option("speed", preset);
            assert_eq!(game.get_option("speed").as_deref(), Some(preset));
        }
    }
}
