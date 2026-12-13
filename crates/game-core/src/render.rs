use serde::{Deserialize, Serialize};

pub const MAX_INSTANCES: usize = 4096;
pub const INSTANCE_FLOAT_STRIDE: usize = 16;
pub const INSTANCE_BYTE_STRIDE: usize = INSTANCE_FLOAT_STRIDE * 4;

pub const BACKDROP_UNIFORM_FLOAT_COUNT: usize = 16;
pub const BACKDROP_UNIFORM_BYTE_SIZE: usize = BACKDROP_UNIFORM_FLOAT_COUNT * 4;

pub const SCENE_UNIFORM_FLOAT_COUNT: usize = 8;
pub const SCENE_UNIFORM_BYTE_SIZE: usize = SCENE_UNIFORM_FLOAT_COUNT * 4;

pub const MAX_GPU_PARTICLES: usize = 2048;
pub const PARTICLE_FLOAT_STRIDE: usize = 12;
pub const PARTICLE_BYTE_STRIDE: usize = PARTICLE_FLOAT_STRIDE * 4;
pub const PARTICLE_WORKGROUP_SIZE: u32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SdfShapeKind {
    Circle = 0,
    Ellipse = 1,
    RoundRect = 2,
    Ring = 3,
    Star4 = 4,
    Triangle = 5,
}

impl SdfShapeKind {
    pub const fn as_f32(self) -> f32 {
        (self as u8) as f32
    }
}

/// GPU-friendly instanced primitive matching `assets/shaders/instanced2d.wgsl` (64 bytes = 4 x vec4<f32>).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RenderInstance {
    /// `(x, y, scale_x, scale_y)`
    pub pos_scale: [f32; 4],
    /// `(rotation, shape as f32, param0, param1)`
    pub meta: [f32; 4],
    /// `(r, g, b, a)`
    pub color: [f32; 4],
    /// `(r, g, b, a)`
    pub accent: [f32; 4],
}

const _: () = assert!(std::mem::size_of::<RenderInstance>() == INSTANCE_BYTE_STRIDE);
const _: () = assert!(std::mem::align_of::<RenderInstance>() == std::mem::align_of::<f32>());

impl RenderInstance {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        x: f32,
        y: f32,
        scale_x: f32,
        scale_y: f32,
        rotation: f32,
        shape: SdfShapeKind,
        param0: f32,
        param1: f32,
        color: [f32; 4],
        accent: [f32; 4],
    ) -> Self {
        Self {
            pos_scale: [x, y, scale_x, scale_y],
            meta: [rotation, shape.as_f32(), param0, param1],
            color,
            accent,
        }
    }

    pub const fn to_f32_array(self) -> [f32; INSTANCE_FLOAT_STRIDE] {
        [
            self.pos_scale[0],
            self.pos_scale[1],
            self.pos_scale[2],
            self.pos_scale[3],
            self.meta[0],
            self.meta[1],
            self.meta[2],
            self.meta[3],
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3],
            self.accent[0],
            self.accent[1],
            self.accent[2],
            self.accent[3],
        ]
    }

    pub fn as_f32_slice(&self) -> &[f32; INSTANCE_FLOAT_STRIDE] {
        // SAFETY: `RenderInstance` is `#[repr(C)]` composed solely of four `[f32; 4]` fields
        // with compile-time verified size == 64 bytes and alignment == align_of::<f32>().
        unsafe { &*(self as *const Self as *const [f32; INSTANCE_FLOAT_STRIDE]) }
    }

    pub fn slice_as_f32(instances: &[Self]) -> &[f32] {
        if instances.is_empty() {
            return &[];
        }
        // SAFETY: Contiguous `#[repr(C)]` structs of 16 `f32`s with no padding and `align_of::<f32>()`.
        unsafe {
            std::slice::from_raw_parts(
                instances.as_ptr() as *const f32,
                instances.len() * INSTANCE_FLOAT_STRIDE,
            )
        }
    }

    pub fn as_bytes(&self) -> &[u8; INSTANCE_BYTE_STRIDE] {
        // SAFETY: `RenderInstance` has no padding bytes and exact size 64 bytes.
        unsafe { &*(self as *const Self as *const [u8; INSTANCE_BYTE_STRIDE]) }
    }

    pub fn slice_as_bytes(instances: &[Self]) -> &[u8] {
        if instances.is_empty() {
            return &[];
        }
        // SAFETY: Contiguous `#[repr(C)]` structs with no padding and size 64 bytes each.
        unsafe {
            std::slice::from_raw_parts(
                instances.as_ptr() as *const u8,
                instances.len() * INSTANCE_BYTE_STRIDE,
            )
        }
    }
}

impl Default for RenderInstance {
    fn default() -> Self {
        Self {
            pos_scale: [0.0, 0.0, 1.0, 1.0],
            meta: [0.0, SdfShapeKind::Circle.as_f32(), 0.0, 0.0],
            color: [1.0, 1.0, 1.0, 1.0],
            accent: [0.0, 0.0, 0.0, 0.0],
        }
    }
}

/// 16 floats = 64 bytes (4 x vec4<f32>) matching `assets/shaders/backdrop.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct BackdropUniforms {
    /// `(theme, time, cam_x, cam_y)`
    pub u0: [f32; 4],
    /// `(cam_zoom, world_w, world_h, viewport_w)`
    pub u1: [f32; 4],
    /// `(viewport_h, hole_x, hole_y, hole_radius)`
    pub u2: [f32; 4],
    /// `(flash_negative, flash_positive, reduced_motion, 0.0)`
    pub u3: [f32; 4],
}

const _: () = assert!(std::mem::size_of::<BackdropUniforms>() == BACKDROP_UNIFORM_BYTE_SIZE);
const _: () = assert!(std::mem::align_of::<BackdropUniforms>() == std::mem::align_of::<f32>());

impl BackdropUniforms {
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        theme: f32,
        time: f32,
        cam_x: f32,
        cam_y: f32,
        cam_zoom: f32,
        world_w: f32,
        world_h: f32,
        viewport_w: f32,
        viewport_h: f32,
        hole_x: f32,
        hole_y: f32,
        hole_radius: f32,
        flash_negative: f32,
        flash_positive: f32,
        reduced_motion: f32,
    ) -> Self {
        Self {
            u0: [theme, time, cam_x, cam_y],
            u1: [cam_zoom, world_w, world_h, viewport_w],
            u2: [viewport_h, hole_x, hole_y, hole_radius],
            u3: [flash_negative, flash_positive, reduced_motion, 0.0],
        }
    }

    pub const fn to_f32_array(self) -> [f32; BACKDROP_UNIFORM_FLOAT_COUNT] {
        [
            self.u0[0], self.u0[1], self.u0[2], self.u0[3], self.u1[0], self.u1[1], self.u1[2],
            self.u1[3], self.u2[0], self.u2[1], self.u2[2], self.u2[3], self.u3[0], self.u3[1],
            self.u3[2], self.u3[3],
        ]
    }

    pub fn as_f32_slice(&self) -> &[f32; BACKDROP_UNIFORM_FLOAT_COUNT] {
        // SAFETY: `BackdropUniforms` is `#[repr(C)]` composed solely of four `[f32; 4]` fields
        // with compile-time verified size == 64 bytes and alignment == align_of::<f32>().
        unsafe { &*(self as *const Self as *const [f32; BACKDROP_UNIFORM_FLOAT_COUNT]) }
    }

    pub fn as_bytes(&self) -> &[u8; BACKDROP_UNIFORM_BYTE_SIZE] {
        // SAFETY: `BackdropUniforms` has no padding bytes and exact size 64 bytes.
        unsafe { &*(self as *const Self as *const [u8; BACKDROP_UNIFORM_BYTE_SIZE]) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleBurst {
    pub x: f32,
    pub y: f32,
    pub count: u32,
    pub color: [f32; 4],
    pub speed: f32,
    pub radius: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FloatingLabel {
    pub world_x: f32,
    pub world_y: f32,
    pub text: String,
    pub color: &'static str,
    pub alpha: f32,
    pub scale: f32,
    pub pill_bg: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RenderScene {
    pub world_w: f32,
    pub world_h: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub cam_zoom: f32,
    pub backdrop: BackdropUniforms,
    pub instances: Vec<RenderInstance>,
    pub particle_bursts: Vec<ParticleBurst>,
    pub floating_labels: Vec<FloatingLabel>,
}
