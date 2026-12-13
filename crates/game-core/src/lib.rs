pub mod engine;
pub mod input;
pub mod locale;
pub mod metadata;
pub mod random;
pub mod render;

pub use engine::*;
pub use input::*;
pub use locale::*;
pub use metadata::*;
pub use random::*;
pub use render::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    #[test]
    fn gpu_struct_layouts_match_wgsl_strides() {
        assert_eq!(size_of::<RenderInstance>(), INSTANCE_BYTE_STRIDE);
        assert_eq!(size_of::<RenderInstance>(), 64);
        assert_eq!(align_of::<RenderInstance>(), align_of::<f32>());

        assert_eq!(size_of::<BackdropUniforms>(), BACKDROP_UNIFORM_BYTE_SIZE);
        assert_eq!(size_of::<BackdropUniforms>(), 64);
        assert_eq!(align_of::<BackdropUniforms>(), align_of::<f32>());
    }

    #[test]
    fn render_instance_and_backdrop_slice_views_match_fields() {
        let inst = RenderInstance::new(
            12.0,
            -34.0,
            20.0,
            14.0,
            1.25,
            SdfShapeKind::Ellipse,
            0.5,
            0.75,
            [0.1, 0.2, 0.3, 1.0],
            [0.9, 0.8, 0.7, 0.6],
        );
        let arr = inst.to_f32_array();
        assert_eq!(inst.as_f32_slice(), &arr);
        assert_eq!(inst.as_bytes().len(), 64);
        assert_eq!(RenderInstance::slice_as_f32(&[inst, inst]).len(), 32);
        assert_eq!(RenderInstance::slice_as_bytes(&[inst, inst]).len(), 128);
        assert_eq!(RenderInstance::slice_as_f32(&[]), &[]);
        assert_eq!(RenderInstance::slice_as_bytes(&[]), &[]);

        let uni = BackdropUniforms::new(
            1.0, 2.5, 500.0, 400.0, 1.2, 2400.0, 1560.0, 1280.0, 720.0, 510.0, 410.0, 26.0, 0.2,
            0.8, 0.0,
        );
        let u_arr = uni.to_f32_array();
        assert_eq!(uni.as_f32_slice(), &u_arr);
        assert_eq!(uni.as_bytes().len(), 64);
        assert_eq!(u_arr[15], 0.0);
    }

    #[test]
    fn game_id_slug_roundtrips() {
        assert_eq!(GameId::ALL.len(), 3);
        for id in GameId::ALL {
            let slug = id.slug();
            assert_eq!(GameId::from_slug(slug), Some(id));
            assert_eq!(
                GameId::from_slug(&format!(" {} ", slug.to_ascii_uppercase())),
                Some(id)
            );
        }
        assert_eq!(GameId::from_slug("unknown-game"), None);
    }

    #[test]
    fn locale_toggling_and_localized_text() {
        let mut loc = Locale::default();
        assert_eq!(loc, Locale::En);
        assert_eq!(loc.code(), "en");

        loc = loc.toggle();
        assert_eq!(loc, Locale::Hi);
        assert_eq!(loc.code(), "hi");

        loc = loc.toggle();
        assert_eq!(loc, Locale::En);
        assert_eq!(Locale::from_code("hi"), Some(Locale::Hi));
        assert_eq!(Locale::from_code(" EN "), Some(Locale::En));
        assert_eq!(Locale::from_code("fr"), None);

        let label = LocalizedText::new("Play Game", "अभी खेलें");
        assert_eq!(label.pick(Locale::En), "Play Game");
        assert_eq!(label.pick(Locale::Hi), "अभी खेलें");

        let owned = OwnedLocalizedText::new("Score: -25", "स्कोर: -25");
        assert_eq!(owned.pick(Locale::En), "Score: -25");
        assert_eq!(owned.pick(Locale::Hi), "स्कोर: -25");
    }

    #[test]
    fn snapshot_and_score_event_support_signed_negative_scores() {
        let evt = ScoreEvent {
            delta: -35,
            total_score: -120,
            world_x: 320.0,
            world_y: 480.0,
            label: Some("-35".to_string()),
        };
        let snap = GameFrameSnapshot {
            score: -120,
            best_score: -10,
            metrics: vec![HudMetric {
                id: "score",
                label: LocalizedText::new("Score", "स्कोर"),
                value: "-120".to_string(),
                localized_value: None,
                tone: MetricTone::Negative,
                progress01: None,
            }],
            toast: Some(("-35".to_string(), MetricTone::Negative)),
            sound_cue: Some(SoundCue::Negative),
            last_score_event: Some(evt),
            round_finished: None,
        };
        assert!(snap.score < 0);
        assert!(snap.best_score < 0);
        assert_eq!(snap.last_score_event.as_ref().unwrap().delta, -35);
    }

    #[test]
    fn splitmix64_is_deterministic_and_bounded() {
        let mut a = SplitMix64::from_seed(Seed64::new(42));
        let mut b = SplitMix64::from_seed(Seed64::new(42));
        let mut zero_a = SplitMix64::from_seed(Seed64::new(0));
        let mut zero_b = SplitMix64::from_seed(Seed64::new(0));

        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
            assert_eq!(zero_a.next_u64(), zero_b.next_u64());
            assert!(a.gen_range_usize(7) < 7);
            let _ = b.gen_range_usize(7);
            let f = a.gen_range_f32(-10.0, 10.0);
            assert!((-10.0..=10.0).contains(&f));
            let _ = b.gen_range_f32(-10.0, 10.0);
        }
    }
}
