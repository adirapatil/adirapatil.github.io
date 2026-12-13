use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GameInputState {
    pub move_x: f32,
    pub move_y: f32,
    pub pointer_active: bool,
    pub pointer_down: bool,
    pub pointer_norm_x: f32,
    pub pointer_norm_y: f32,
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub action_pressed: bool,
    pub action_just_pressed: bool,
}

impl GameInputState {
    pub fn with_viewport(viewport_w: f32, viewport_h: f32) -> Self {
        Self {
            viewport_w,
            viewport_h,
            ..Self::default()
        }
    }
}
