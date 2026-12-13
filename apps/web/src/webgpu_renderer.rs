use dioxus::prelude::spawn;
use js_sys::{Object, Promise, Reflect, JSON};
use mini_games_core::{
    BackdropUniforms, GameInputState, ParticleBurst, RenderInstance, RenderScene,
    BACKDROP_UNIFORM_BYTE_SIZE, BACKDROP_UNIFORM_FLOAT_COUNT, INSTANCE_BYTE_STRIDE,
    MAX_GPU_PARTICLES, MAX_INSTANCES, PARTICLE_BYTE_STRIDE, PARTICLE_FLOAT_STRIDE,
    PARTICLE_WORKGROUP_SIZE, SCENE_UNIFORM_BYTE_SIZE, SCENE_UNIFORM_FLOAT_COUNT,
};
use mini_games_ui::theme::{BACKDROP_WGSL, INSTANCED2D_WGSL, PARTICLES_WGSL};
use mini_games_ui::{RendererStatus, StageController};
use serde::Serialize;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    gpu_buffer_usage, Document, Element, Event, Gpu, GpuAdapter, GpuAutoLayoutMode, GpuBindGroup,
    GpuBindGroupDescriptor, GpuBindGroupEntry, GpuBlendComponent, GpuBlendFactor,
    GpuBlendOperation, GpuBlendState, GpuBuffer, GpuBufferDescriptor, GpuCanvasAlphaMode,
    GpuCanvasConfiguration, GpuCanvasContext, GpuColorDict, GpuColorTargetState, GpuCommandEncoder,
    GpuComputePipeline, GpuComputePipelineDescriptor, GpuDevice, GpuDeviceLostReason,
    GpuFragmentState, GpuLoadOp, GpuPowerPreference, GpuPrimitiveState, GpuPrimitiveTopology,
    GpuProgrammableStage, GpuRenderPassColorAttachment, GpuRenderPassDescriptor, GpuRenderPipeline,
    GpuRenderPipelineDescriptor, GpuRequestAdapterOptions, GpuShaderModuleDescriptor, GpuStoreOp,
    GpuTextureFormat, GpuUncapturedErrorEvent, GpuVertexAttribute, GpuVertexBufferLayout,
    GpuVertexFormat, GpuVertexState, GpuVertexStepMode, HtmlCanvasElement, KeyboardEvent,
    MediaQueryList, PointerEvent, Window,
};

const PARTICLE_UNIFORM_FLOAT_COUNT: usize = 12;
const PARTICLE_UNIFORM_BYTE_SIZE: usize = PARTICLE_UNIFORM_FLOAT_COUNT * 4;

static NEXT_RENDER_TOKEN: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static CURRENT_RENDER_TOKEN: Cell<u64> = const { Cell::new(0) };
    static ACTIVE_PUMP: RefCell<Option<FramePump>> = const { RefCell::new(None) };
    static ACTIVE_DEBUG_STAGE: RefCell<Option<StageController>> = const { RefCell::new(None) };
    static LAST_RENDERER_MODE: RefCell<&'static str> = const { RefCell::new("checking") };
    static DEBUG_HOOK_INSTALLED: Cell<bool> = const { Cell::new(false) };
}

fn set_last_renderer_mode(status: &RendererStatus) {
    let mode = match status {
        RendererStatus::Checking => "checking",
        RendererStatus::WebGpu => "webgpu",
        RendererStatus::Unavailable(_) => "unavailable",
    };
    LAST_RENDERER_MODE.with(|cell| {
        *cell.borrow_mut() = mode;
    });
}

#[derive(Serialize)]
struct DebugNearest {
    x: f32,
    y: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DebugWorldMetrics {
    player_x: f32,
    player_y: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    nearest_positive: Option<DebugNearest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nearest_negative: Option<DebugNearest>,
}

fn to_js_json<T: Serialize>(value: &T) -> JsValue {
    match serde_json::to_string(value) {
        Ok(json) => JSON::parse(&json).unwrap_or(JsValue::NULL),
        Err(_) => JsValue::NULL,
    }
}

pub fn install_debug_hook() {
    let already = DEBUG_HOOK_INSTALLED.with(|cell| {
        if cell.get() {
            true
        } else {
            cell.set(true);
            false
        }
    });
    if already {
        return;
    }

    let Some(win) = web_sys::window() else {
        return;
    };

    let obj = Object::new();

    let get_renderer_mode = Closure::<dyn FnMut() -> JsValue>::new(|| {
        let mode = ACTIVE_DEBUG_STAGE.with(|cell| {
            let borrow = cell.borrow();
            if let Some(stage) = borrow.as_ref().filter(|s| s.is_active()) {
                match stage.renderer_status() {
                    RendererStatus::Checking => "checking",
                    RendererStatus::WebGpu => "webgpu",
                    RendererStatus::Unavailable(_) => "unavailable",
                }
            } else {
                if let Some(chip_mode) = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.query_selector(".renderer-chip").ok().flatten())
                    .and_then(|el| el.get_attribute("data-mode"))
                {
                    return match chip_mode.as_str() {
                        "webgpu" => "webgpu",
                        "unavailable" => "unavailable",
                        _ => "checking",
                    };
                }
                LAST_RENDERER_MODE.with(|m| *m.borrow())
            }
        });
        JsValue::from_str(mode)
    });

    let renderer_desc = Object::new();
    let _ = Reflect::set(&renderer_desc, &"get".into(), get_renderer_mode.as_ref());
    let _ = Reflect::set(&renderer_desc, &"enumerable".into(), &JsValue::TRUE);
    let _ = Reflect::set(&renderer_desc, &"configurable".into(), &JsValue::TRUE);
    Object::define_property(&obj, &"rendererMode".into(), &renderer_desc);
    get_renderer_mode.forget();

    let get_active_game_id = Closure::<dyn FnMut() -> JsValue>::new(|| {
        ACTIVE_DEBUG_STAGE.with(|cell| {
            let borrow = cell.borrow();
            match borrow.as_ref().filter(|s| s.is_active()) {
                Some(stage) => JsValue::from_str(stage.game_id().slug()),
                None => JsValue::NULL,
            }
        })
    });

    let game_id_desc = Object::new();
    let _ = Reflect::set(&game_id_desc, &"get".into(), get_active_game_id.as_ref());
    let _ = Reflect::set(&game_id_desc, &"enumerable".into(), &JsValue::TRUE);
    let _ = Reflect::set(&game_id_desc, &"configurable".into(), &JsValue::TRUE);
    Object::define_property(&obj, &"activeGameId".into(), &game_id_desc);
    get_active_game_id.forget();

    let get_snapshot = Closure::<dyn FnMut() -> JsValue>::new(|| {
        ACTIVE_DEBUG_STAGE.with(|cell| {
            let borrow = cell.borrow();
            match borrow.as_ref().filter(|s| s.is_active()) {
                Some(stage) => to_js_json(&stage.snapshot()),
                None => JsValue::NULL,
            }
        })
    });
    let _ = Reflect::set(&obj, &"getSnapshot".into(), get_snapshot.as_ref());
    get_snapshot.forget();

    let get_world_metrics = Closure::<dyn FnMut() -> JsValue>::new(|| {
        ACTIVE_DEBUG_STAGE.with(|cell| {
            let borrow = cell.borrow();
            match borrow.as_ref().filter(|s| s.is_active()) {
                Some(stage) => {
                    let wm = stage.world_metrics();
                    let payload = DebugWorldMetrics {
                        player_x: wm.player_x,
                        player_y: wm.player_y,
                        nearest_positive: wm
                            .nearest_positive
                            .map(|(x, y)| DebugNearest { x, y }),
                        nearest_negative: wm
                            .nearest_negative
                            .map(|(x, y)| DebugNearest { x, y }),
                    };
                    to_js_json(&payload)
                }
                None => JsValue::NULL,
            }
        })
    });
    let _ = Reflect::set(&obj, &"getWorldMetrics".into(), get_world_metrics.as_ref());
    get_world_metrics.forget();

    let _ = Reflect::set(win.as_ref(), &"__ARCADE_DEBUG__".into(), &obj);
}

fn is_session_current(stage: &StageController, session_id: u64, token: u64) -> bool {
    stage.is_active()
        && stage.session_id() == session_id
        && CURRENT_RENDER_TOKEN.with(|c| c.get() == token)
}

fn js_err_string(val: JsValue) -> String {
    if let Some(s) = val.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&val, &"message".into()) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    format!("{val:?}")
}

fn f32_slice_as_bytes(floats: &[f32]) -> &[u8] {
    if floats.is_empty() {
        return &[];
    }
    // SAFETY: `f32` has no padding and `size_of_val(floats) == floats.len() * 4`.
    unsafe {
        std::slice::from_raw_parts(floats.as_ptr() as *const u8, std::mem::size_of_val(floats))
    }
}

struct PumpEvent {
    device_lost_msg: Option<String>,
    pause_toggle: bool,
    frame_ms: Option<f64>,
    closed: bool,
}

struct FramePumpInner {
    device_lost_msg: Option<String>,
    pause_toggle: bool,
    frame_ms: Option<f64>,
    closed: bool,
    waker: Option<Waker>,
}

#[derive(Clone)]
struct FramePump {
    inner: Rc<RefCell<FramePumpInner>>,
}

impl FramePump {
    fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(FramePumpInner {
                device_lost_msg: None,
                pause_toggle: false,
                frame_ms: None,
                closed: false,
                waker: None,
            })),
        }
    }

    fn wake(&self, waker: Option<Waker>) {
        if let Some(w) = waker {
            w.wake();
        }
    }

    fn push_frame(&self, now_ms: f64) {
        let waker = {
            let mut inner = self.inner.borrow_mut();
            if inner.closed {
                return;
            }
            inner.frame_ms = Some(now_ms);
            inner.waker.take()
        };
        self.wake(waker);
    }

    fn push_pause_toggle(&self) {
        let waker = {
            let mut inner = self.inner.borrow_mut();
            if inner.closed {
                return;
            }
            inner.pause_toggle = true;
            inner.waker.take()
        };
        self.wake(waker);
    }

    fn push_device_lost(&self, msg: String) {
        let waker = {
            let mut inner = self.inner.borrow_mut();
            if inner.closed {
                return;
            }
            if inner.device_lost_msg.is_none() {
                inner.device_lost_msg = Some(msg);
            }
            inner.waker.take()
        };
        self.wake(waker);
    }

    fn close(&self) {
        let waker = {
            let mut inner = self.inner.borrow_mut();
            inner.closed = true;
            inner.waker.take()
        };
        self.wake(waker);
    }

    fn next(&self) -> PumpNextFuture {
        PumpNextFuture {
            inner: self.inner.clone(),
        }
    }
}

struct PumpNextFuture {
    inner: Rc<RefCell<FramePumpInner>>,
}

impl Future for PumpNextFuture {
    type Output = PumpEvent;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut inner = self.inner.borrow_mut();
        if inner.closed
            || inner.device_lost_msg.is_some()
            || inner.pause_toggle
            || inner.frame_ms.is_some()
        {
            let evt = PumpEvent {
                device_lost_msg: inner.device_lost_msg.take(),
                pause_toggle: std::mem::take(&mut inner.pause_toggle),
                frame_ms: inner.frame_ms.take(),
                closed: inner.closed,
            };
            return Poll::Ready(evt);
        }
        inner.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// Must be called from within an active Dioxus `Runtime` + `ScopeId` (e.g. `on_stage_ready`).
pub fn start_webgpu_stage(stage: StageController) {
    install_debug_hook();

    if let Some(prev) = ACTIVE_PUMP.with(|cell| cell.borrow_mut().take()) {
        prev.close();
    }

    let session_id = stage.session_id();
    let token = NEXT_RENDER_TOKEN.fetch_add(1, Ordering::Relaxed);
    CURRENT_RENDER_TOKEN.with(|c| c.set(token));
    ACTIVE_DEBUG_STAGE.with(|cell| {
        *cell.borrow_mut() = Some(stage.clone());
    });

    let pump = FramePump::new();
    ACTIVE_PUMP.with(|cell| {
        *cell.borrow_mut() = Some(pump.clone());
    });

    stage.set_renderer_status(RendererStatus::Checking);
    set_last_renderer_mode(&RendererStatus::Checking);

    // Spawn on Dioxus's runtime so every StageController/Signal/document::eval call
    // executes inside an active Dioxus Runtime + ScopeId.
    spawn(async move {
        if !is_session_current(&stage, session_id, token) {
            pump.close();
            return;
        }

        let Some(window) = web_sys::window() else {
            mark_unavailable(&stage, "Browser Window object is unavailable.");
            pump.close();
            return;
        };
        let Some(document) = window.document() else {
            mark_unavailable(&stage, "Document object is unavailable.");
            pump.close();
            return;
        };
        let Some(canvas_el) = document.get_element_by_id("webgpu-stage") else {
            mark_unavailable(&stage, "Stage canvas element #webgpu-stage not found.");
            pump.close();
            return;
        };
        let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else {
            mark_unavailable(&stage, "Element #webgpu-stage is not a canvas.");
            pump.close();
            return;
        };

        let mut gpu_ctx =
            match init_webgpu_context(&window, &canvas, &stage, session_id, token, &pump).await {
                Ok(ctx) => ctx,
                Err(reason) => {
                    if is_session_current(&stage, session_id, token) {
                        mark_unavailable(&stage, &reason);
                    }
                    pump.close();
                    return;
                }
            };

        if !is_session_current(&stage, session_id, token) {
            gpu_ctx.destroy();
            pump.close();
            return;
        }

        stage.set_renderer_status(RendererStatus::WebGpu);
        set_last_renderer_mode(&RendererStatus::WebGpu);

        run_frame_loop(
            window,
            document,
            canvas,
            stage,
            session_id,
            token,
            pump,
            gpu_ctx,
        )
        .await;
    });
}

fn mark_unavailable(stage: &StageController, reason: &str) {
    let status = RendererStatus::Unavailable(reason.to_string());
    set_last_renderer_mode(&status);
    stage.set_renderer_status(status);
}

struct WebGpuRenderer {
    device: GpuDevice,
    queue: web_sys::GpuQueue,
    context: GpuCanvasContext,
    format: GpuTextureFormat,
    max_texture_dim_2d: u32,
    configured_w: u32,
    configured_h: u32,
    device_lost: Rc<Cell<bool>>,
    uncaptured_cb: Option<Closure<dyn FnMut(GpuUncapturedErrorEvent)>>,

    // Backdrop pipeline
    backdrop_uniform_buf: GpuBuffer,
    backdrop_pipeline: GpuRenderPipeline,
    backdrop_bind_group: GpuBindGroup,
    backdrop_staging: [f32; BACKDROP_UNIFORM_FLOAT_COUNT],

    // Instanced2D pipeline
    scene_uniform_buf: GpuBuffer,
    instance_buf: GpuBuffer,
    instanced_pipeline: GpuRenderPipeline,
    instanced_bind_group: GpuBindGroup,
    scene_staging: [f32; SCENE_UNIFORM_FLOAT_COUNT],

    // GPU compute + render particles pipeline
    particle_uniform_buf: GpuBuffer,
    particle_buf: GpuBuffer,
    particle_compute_pipeline: GpuComputePipeline,
    particle_render_pipeline: GpuRenderPipeline,
    particle_compute_bind_group: GpuBindGroup,
    particle_render_bind_group: GpuBindGroup,
    particle_uniform_staging: [f32; PARTICLE_UNIFORM_FLOAT_COUNT],
    emit_staging: Vec<f32>,
    write_cursor: usize,
    rng_state: u32,
    has_emitted: bool,
}

impl WebGpuRenderer {
    fn ensure_canvas_configured(&mut self, canvas: &HtmlCanvasElement, px_w: u32, px_h: u32) {
        let max_dim = self.max_texture_dim_2d.max(1);
        let target_w = px_w.clamp(1, max_dim);
        let target_h = px_h.clamp(1, max_dim);

        if canvas.width() != target_w {
            canvas.set_width(target_w);
        }
        if canvas.height() != target_h {
            canvas.set_height(target_h);
        }

        if self.configured_w != target_w || self.configured_h != target_h {
            let cfg = GpuCanvasConfiguration::new(&self.device, self.format);
            cfg.set_alpha_mode(GpuCanvasAlphaMode::Premultiplied);
            if self.context.configure(&cfg).is_ok() {
                self.configured_w = target_w;
                self.configured_h = target_h;
            }
        }
    }

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        ((self.rng_state & 0x00ff_ffff) as f32) / 16_777_216.0
    }

    fn upload_backdrop(&mut self, backdrop: &BackdropUniforms, css_w: f32, css_h: f32) {
        let vw = if css_w > 1.0 { css_w } else { backdrop.u1[3] };
        let vh = if css_h > 1.0 { css_h } else { backdrop.u2[0] };

        let mut u = backdrop.to_f32_array();
        u[4] = u[4].max(0.0001);
        u[5] = u[5].max(1.0);
        u[6] = u[6].max(1.0);
        u[7] = vw.max(1.0);
        u[8] = vh.max(1.0);
        u[15] = 0.0;
        self.backdrop_staging = u;

        let _ = self.queue.write_buffer_with_u32_and_u8_slice(
            &self.backdrop_uniform_buf,
            0,
            f32_slice_as_bytes(&self.backdrop_staging),
        );
    }

    fn upload_instanced(&mut self, scene: &RenderScene, css_w: f32, css_h: f32) -> u32 {
        let vw = if css_w > 1.0 {
            css_w
        } else {
            scene.backdrop.u1[3]
        };
        let vh = if css_h > 1.0 {
            css_h
        } else {
            scene.backdrop.u2[0]
        };

        self.scene_staging = [
            scene.cam_x,
            scene.cam_y,
            scene.cam_zoom.max(0.0001),
            vw.max(1.0),
            vh.max(1.0),
            scene.backdrop.u0[1],
            scene.backdrop.u3[2],
            0.0,
        ];

        let _ = self.queue.write_buffer_with_u32_and_u8_slice(
            &self.scene_uniform_buf,
            0,
            f32_slice_as_bytes(&self.scene_staging),
        );

        let count = scene.instances.len().min(MAX_INSTANCES);
        if count > 0 {
            let bytes = RenderInstance::slice_as_bytes(&scene.instances[..count]);
            let _ = self
                .queue
                .write_buffer_with_u32_and_u8_slice(&self.instance_buf, 0, bytes);
        }

        count as u32
    }

    fn upload_particles(&mut self, scene: &RenderScene, dt: f32, css_w: f32, css_h: f32) {
        let reduced = scene.backdrop.u3[2] >= 0.5;
        let vw = if css_w > 1.0 {
            css_w
        } else {
            scene.backdrop.u1[3]
        };
        let vh = if css_h > 1.0 {
            css_h
        } else {
            scene.backdrop.u2[0]
        };

        self.particle_uniform_staging = [
            scene.cam_x,
            scene.cam_y,
            scene.cam_zoom.max(0.0001),
            vw.max(1.0),
            vh.max(1.0),
            scene.backdrop.u0[1],
            scene.backdrop.u3[2],
            dt.clamp(0.0, 0.05),
            if reduced { 4.8 } else { 2.6 },
            MAX_GPU_PARTICLES as f32,
            0.0,
            0.0,
        ];

        let _ = self.queue.write_buffer_with_u32_and_u8_slice(
            &self.particle_uniform_buf,
            0,
            f32_slice_as_bytes(&self.particle_uniform_staging),
        );

        if !scene.particle_bursts.is_empty() {
            self.ingest_bursts(&scene.particle_bursts, reduced);
        }
    }

    fn ingest_bursts(&mut self, bursts: &[ParticleBurst], reduced_motion: bool) {
        let count_scale = if reduced_motion { 0.25 } else { 1.0 };
        let speed_scale = if reduced_motion { 0.25 } else { 1.0 };

        let mut total_to_write = 0usize;
        let start_cursor = self.write_cursor;

        for burst in bursts {
            if burst.count == 0 {
                continue;
            }
            let count = ((burst.count as f32) * count_scale)
                .round()
                .clamp(1.0, 256.0) as usize;

            for i in 0..count {
                if total_to_write >= MAX_GPU_PARTICLES {
                    break;
                }
                let slot = (start_cursor + total_to_write) % MAX_GPU_PARTICLES;
                let base = slot * PARTICLE_FLOAT_STRIDE;

                let angle = ((i as f32) / (count as f32)) * std::f32::consts::TAU
                    + (self.next_rand() - 0.5) * 0.7;
                let speed = burst.speed * speed_scale * (0.45 + self.next_rand() * 0.85);
                let max_life = if reduced_motion {
                    0.28 + self.next_rand() * 0.2
                } else {
                    0.42 + self.next_rand() * 0.48
                };
                let size = (burst.radius * (0.65 + self.next_rand() * 0.7)).max(1.5);
                let (sin_a, cos_a) = angle.sin_cos();

                self.emit_staging[base] = burst.x + cos_a * 2.0;
                self.emit_staging[base + 1] = burst.y + sin_a * 2.0;
                self.emit_staging[base + 2] = cos_a * speed;
                self.emit_staging[base + 3] = sin_a * speed;

                self.emit_staging[base + 4] = max_life;
                self.emit_staging[base + 5] = max_life;
                self.emit_staging[base + 6] = size;
                self.emit_staging[base + 7] = 0.0;

                self.emit_staging[base + 8] = burst.color[0];
                self.emit_staging[base + 9] = burst.color[1];
                self.emit_staging[base + 10] = burst.color[2];
                self.emit_staging[base + 11] = burst.color[3];

                total_to_write += 1;
            }
            if total_to_write >= MAX_GPU_PARTICLES {
                break;
            }
        }

        if total_to_write == 0 {
            return;
        }

        self.has_emitted = true;
        let end_cursor = (start_cursor + total_to_write) % MAX_GPU_PARTICLES;
        let staging_bytes = f32_slice_as_bytes(&self.emit_staging);

        if start_cursor + total_to_write <= MAX_GPU_PARTICLES {
            let byte_off = start_cursor * PARTICLE_BYTE_STRIDE;
            let byte_len = total_to_write * PARTICLE_BYTE_STRIDE;
            let _ = self.queue.write_buffer_with_u32_and_u8_slice(
                &self.particle_buf,
                byte_off as u32,
                &staging_bytes[byte_off..byte_off + byte_len],
            );
        } else {
            let first_chunk = MAX_GPU_PARTICLES - start_cursor;
            let second_chunk = total_to_write - first_chunk;
            let byte_off = start_cursor * PARTICLE_BYTE_STRIDE;
            let first_len = first_chunk * PARTICLE_BYTE_STRIDE;
            let _ = self.queue.write_buffer_with_u32_and_u8_slice(
                &self.particle_buf,
                byte_off as u32,
                &staging_bytes[byte_off..byte_off + first_len],
            );
            if second_chunk > 0 {
                let second_len = second_chunk * PARTICLE_BYTE_STRIDE;
                let _ = self.queue.write_buffer_with_u32_and_u8_slice(
                    &self.particle_buf,
                    0,
                    &staging_bytes[..second_len],
                );
            }
        }

        self.write_cursor = end_cursor;
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        &mut self,
        canvas: &HtmlCanvasElement,
        scene: &RenderScene,
        dt: f32,
        css_w: f32,
        css_h: f32,
        px_w: u32,
        px_h: u32,
    ) {
        self.ensure_canvas_configured(canvas, px_w, px_h);

        let Ok(current_texture) = self.context.get_current_texture() else {
            return;
        };
        let Ok(view) = current_texture.create_view() else {
            return;
        };

        self.upload_backdrop(&scene.backdrop, css_w, css_h);
        let instance_count = self.upload_instanced(scene, css_w, css_h);
        self.upload_particles(scene, dt, css_w, css_h);

        let encoder: GpuCommandEncoder = self.device.create_command_encoder();

        if self.has_emitted {
            let cpass = encoder.begin_compute_pass();
            cpass.set_pipeline(&self.particle_compute_pipeline);
            cpass.set_bind_group(0, Some(&self.particle_compute_bind_group));
            let workgroups = (MAX_GPU_PARTICLES as u32).div_ceil(PARTICLE_WORKGROUP_SIZE);
            cpass.dispatch_workgroups(workgroups);
            cpass.end();
        }

        let clear = GpuColorDict::new(1.0, 0.11, 0.06, 0.04);
        let color_att = GpuRenderPassColorAttachment::new_with_gpu_texture_view(
            GpuLoadOp::Clear,
            GpuStoreOp::Store,
            &view,
        );
        color_att.set_clear_value_gpu_color_dict(&clear);

        let attachments = [js_sys::JsNullable::wrap(color_att)];
        let pass_desc = GpuRenderPassDescriptor::new(&attachments);
        pass_desc.set_label("arcade-main-render-pass");

        let Ok(rpass) = encoder.begin_render_pass(&pass_desc) else {
            return;
        };

        rpass.set_pipeline(&self.backdrop_pipeline);
        rpass.set_bind_group(0, Some(&self.backdrop_bind_group));
        rpass.draw(3);

        if instance_count > 0 {
            rpass.set_pipeline(&self.instanced_pipeline);
            rpass.set_bind_group(0, Some(&self.instanced_bind_group));
            rpass.set_vertex_buffer(0, Some(&self.instance_buf));
            rpass.draw_with_instance_count(6, instance_count);
        }

        if self.has_emitted {
            rpass.set_pipeline(&self.particle_render_pipeline);
            rpass.set_bind_group(0, Some(&self.particle_render_bind_group));
            rpass.set_vertex_buffer(0, Some(&self.particle_buf));
            rpass.draw_with_instance_count(6, MAX_GPU_PARTICLES as u32);
        }

        rpass.end();

        let cmd_buf = encoder.finish();
        let cmd_slice: &[web_sys::GpuCommandBuffer] = &[cmd_buf];
        self.queue.submit(cmd_slice);
    }

    fn destroy(&mut self) {
        self.device.set_onuncapturederror(None);
        self.uncaptured_cb.take();
        self.backdrop_uniform_buf.destroy();
        self.scene_uniform_buf.destroy();
        self.instance_buf.destroy();
        self.particle_uniform_buf.destroy();
        self.particle_buf.destroy();
        self.device.destroy();
    }
}

async fn init_webgpu_context(
    window: &Window,
    canvas: &HtmlCanvasElement,
    stage: &StageController,
    session_id: u64,
    token: u64,
    pump: &FramePump,
) -> Result<WebGpuRenderer, String> {
    let navigator = window.navigator();
    let gpu_prop = Reflect::get(navigator.as_ref(), &"gpu".into())
        .map_err(|_| "navigator.gpu is unavailable in this browser.".to_string())?;
    if gpu_prop.is_undefined() || gpu_prop.is_null() {
        return Err("navigator.gpu is unavailable in this browser.".to_string());
    }
    let gpu: Gpu = gpu_prop
        .dyn_into()
        .map_err(|_| "navigator.gpu is not a valid GPU object.".to_string())?;

    let adapter_opts = GpuRequestAdapterOptions::new();
    adapter_opts.set_power_preference(GpuPowerPreference::HighPerformance);

    let adapter_nullable = JsFuture::from(gpu.request_adapter_with_options(&adapter_opts))
        .await
        .map_err(|e| format!("requestAdapter failed: {}", js_err_string(e)))?;

    let adapter: GpuAdapter = adapter_nullable
        .into_option()
        .ok_or_else(|| "navigator.gpu.requestAdapter() returned null.".to_string())?;

    if !is_session_current(stage, session_id, token) {
        return Err("Stage session cancelled.".to_string());
    }

    let device: GpuDevice = JsFuture::from(adapter.request_device())
        .await
        .map_err(|e| format!("requestDevice failed: {}", js_err_string(e)))?;

    if !is_session_current(stage, session_id, token) {
        device.destroy();
        return Err("Stage session cancelled.".to_string());
    }

    let format = gpu.get_preferred_canvas_format();
    let max_texture_dim_2d = device.limits().max_texture_dimension_2d().max(1);

    // Await device.lost promise outside Dioxus runtime and forward ONLY via FramePump (zero Dioxus calls here).
    let device_lost = Rc::new(Cell::new(false));
    let lost_flag = device_lost.clone();
    let lost_pump = pump.clone();
    let lost_promise = device.lost();
    spawn_local(async move {
        if let Ok(info) = JsFuture::from(lost_promise).await {
            if info.reason() != GpuDeviceLostReason::Destroyed {
                lost_flag.set(true);
                let msg = info.message();
                let detail = if msg.is_empty() {
                    "WebGPU device lost.".to_string()
                } else {
                    format!("WebGPU device lost: {msg}")
                };
                lost_pump.push_device_lost(detail);
            }
        }
    });

    let uncaptured_cb = Closure::<dyn FnMut(GpuUncapturedErrorEvent)>::new(
        |ev: GpuUncapturedErrorEvent| {
            let msg = ev.error().message();
            web_sys::console::warn_1(&JsValue::from_str(&format!(
                "[WebGPU uncapturederror] {msg}"
            )));
        },
    );
    device.set_onuncapturederror(Some(uncaptured_cb.as_ref().unchecked_ref()));

    // Yield one microtask so an immediately-lost device surfaces cleanly.
    let _ = JsFuture::from(Promise::resolve(&JsValue::UNDEFINED)).await;
    if device_lost.get() || !is_session_current(stage, session_id, token) {
        device.set_onuncapturederror(None);
        device.destroy();
        return Err("WebGPU device lost during initialization.".to_string());
    }

    let ctx_obj = canvas
        .get_context("webgpu")
        .map_err(|e| format!("canvas.getContext('webgpu') threw: {}", js_err_string(e)))?
        .ok_or_else(|| "canvas.getContext('webgpu') returned null.".to_string())?;
    let context: GpuCanvasContext = ctx_obj
        .dyn_into()
        .map_err(|_| "Canvas context is not a GPUCanvasContext.".to_string())?;

    let init_cfg = GpuCanvasConfiguration::new(&device, format);
    init_cfg.set_alpha_mode(GpuCanvasAlphaMode::Premultiplied);
    context
        .configure(&init_cfg)
        .map_err(|e| format!("GPUCanvasContext.configure failed: {}", js_err_string(e)))?;

    let backdrop_module_desc = GpuShaderModuleDescriptor::new(BACKDROP_WGSL);
    backdrop_module_desc.set_label("backdrop-wgsl");
    let backdrop_module = device.create_shader_module(&backdrop_module_desc);

    let instanced_module_desc = GpuShaderModuleDescriptor::new(INSTANCED2D_WGSL);
    instanced_module_desc.set_label("instanced2d-wgsl");
    let instanced_module = device.create_shader_module(&instanced_module_desc);

    let particles_module_desc = GpuShaderModuleDescriptor::new(PARTICLES_WGSL);
    particles_module_desc.set_label("particles-wgsl");
    let particles_module = device.create_shader_module(&particles_module_desc);

    // 1. Backdrop pipeline
    let backdrop_buf_desc = GpuBufferDescriptor::new(
        BACKDROP_UNIFORM_BYTE_SIZE as u32,
        gpu_buffer_usage::UNIFORM | gpu_buffer_usage::COPY_DST,
    );
    backdrop_buf_desc.set_label("backdrop-uniforms");
    let backdrop_uniform_buf = device
        .create_buffer(&backdrop_buf_desc)
        .map_err(|e| format!("createBuffer(backdrop-uniforms) failed: {}", js_err_string(e)))?;

    let backdrop_vs = GpuVertexState::new(&backdrop_module);
    backdrop_vs.set_entry_point("vs_main");
    let backdrop_target = GpuColorTargetState::new(format);
    let backdrop_targets = [js_sys::JsNullable::wrap(backdrop_target)];
    let backdrop_fs = GpuFragmentState::new(&backdrop_module, &backdrop_targets);
    backdrop_fs.set_entry_point("fs_main");
    let backdrop_prim = GpuPrimitiveState::new();
    backdrop_prim.set_topology(GpuPrimitiveTopology::TriangleList);
    let backdrop_pipe_desc = GpuRenderPipelineDescriptor::new_with_gpu_auto_layout_mode(
        GpuAutoLayoutMode::Auto,
        &backdrop_vs,
    );
    backdrop_pipe_desc.set_label("backdrop-pipeline");
    backdrop_pipe_desc.set_fragment(&backdrop_fs);
    backdrop_pipe_desc.set_primitive(&backdrop_prim);
    let backdrop_pipeline = device
        .create_render_pipeline(&backdrop_pipe_desc)
        .map_err(|e| format!("createRenderPipeline(backdrop) failed: {}", js_err_string(e)))?;

    let backdrop_bgl = backdrop_pipeline.get_bind_group_layout(0);
    let backdrop_entries = [GpuBindGroupEntry::new_with_gpu_buffer(0, &backdrop_uniform_buf)];
    let backdrop_bg_desc = GpuBindGroupDescriptor::new(&backdrop_entries, &backdrop_bgl);
    backdrop_bg_desc.set_label("backdrop-bind-group");
    let backdrop_bind_group = device.create_bind_group(&backdrop_bg_desc);

    // 2. Instanced2D pipeline
    let scene_buf_desc = GpuBufferDescriptor::new(
        SCENE_UNIFORM_BYTE_SIZE as u32,
        gpu_buffer_usage::UNIFORM | gpu_buffer_usage::COPY_DST,
    );
    scene_buf_desc.set_label("instanced2d-uniforms");
    let scene_uniform_buf = device
        .create_buffer(&scene_buf_desc)
        .map_err(|e| format!("createBuffer(instanced2d-uniforms) failed: {}", js_err_string(e)))?;

    let instance_buf_desc = GpuBufferDescriptor::new(
        (MAX_INSTANCES * INSTANCE_BYTE_STRIDE) as u32,
        gpu_buffer_usage::VERTEX | gpu_buffer_usage::COPY_DST,
    );
    instance_buf_desc.set_label("instanced2d-instances");
    let instance_buf = device
        .create_buffer(&instance_buf_desc)
        .map_err(|e| format!("createBuffer(instanced2d-instances) failed: {}", js_err_string(e)))?;

    let inst_attrs = [
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 0, 0),
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 16, 1),
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 32, 2),
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 48, 3),
    ];
    let inst_vbl = GpuVertexBufferLayout::new(INSTANCE_BYTE_STRIDE as u32, &inst_attrs);
    inst_vbl.set_step_mode(GpuVertexStepMode::Instance);
    let inst_vbls = [js_sys::JsNullable::wrap(inst_vbl)];

    let inst_vs = GpuVertexState::new(&instanced_module);
    inst_vs.set_entry_point("vs_main");
    inst_vs.set_buffers(&inst_vbls);

    let inst_color_blend = GpuBlendComponent::new();
    inst_color_blend.set_src_factor(GpuBlendFactor::One);
    inst_color_blend.set_dst_factor(GpuBlendFactor::OneMinusSrcAlpha);
    inst_color_blend.set_operation(GpuBlendOperation::Add);

    let inst_alpha_blend = GpuBlendComponent::new();
    inst_alpha_blend.set_src_factor(GpuBlendFactor::One);
    inst_alpha_blend.set_dst_factor(GpuBlendFactor::OneMinusSrcAlpha);
    inst_alpha_blend.set_operation(GpuBlendOperation::Add);

    let inst_blend = GpuBlendState::new(&inst_alpha_blend, &inst_color_blend);
    let inst_target = GpuColorTargetState::new(format);
    inst_target.set_blend(&inst_blend);
    let inst_targets = [js_sys::JsNullable::wrap(inst_target)];
    let inst_fs = GpuFragmentState::new(&instanced_module, &inst_targets);
    inst_fs.set_entry_point("fs_main");

    let inst_prim = GpuPrimitiveState::new();
    inst_prim.set_topology(GpuPrimitiveTopology::TriangleList);

    let inst_pipe_desc = GpuRenderPipelineDescriptor::new_with_gpu_auto_layout_mode(
        GpuAutoLayoutMode::Auto,
        &inst_vs,
    );
    inst_pipe_desc.set_label("instanced2d-pipeline");
    inst_pipe_desc.set_fragment(&inst_fs);
    inst_pipe_desc.set_primitive(&inst_prim);
    let instanced_pipeline = device
        .create_render_pipeline(&inst_pipe_desc)
        .map_err(|e| format!("createRenderPipeline(instanced2d) failed: {}", js_err_string(e)))?;

    let inst_bgl = instanced_pipeline.get_bind_group_layout(0);
    let inst_entries = [GpuBindGroupEntry::new_with_gpu_buffer(0, &scene_uniform_buf)];
    let inst_bg_desc = GpuBindGroupDescriptor::new(&inst_entries, &inst_bgl);
    inst_bg_desc.set_label("instanced2d-bind-group");
    let instanced_bind_group = device.create_bind_group(&inst_bg_desc);

    // 3. Particles compute + render pipeline
    let part_uni_buf_desc = GpuBufferDescriptor::new(
        PARTICLE_UNIFORM_BYTE_SIZE as u32,
        gpu_buffer_usage::UNIFORM | gpu_buffer_usage::COPY_DST,
    );
    part_uni_buf_desc.set_label("particles-uniforms");
    let particle_uniform_buf = device
        .create_buffer(&part_uni_buf_desc)
        .map_err(|e| format!("createBuffer(particles-uniforms) failed: {}", js_err_string(e)))?;

    let part_buf_desc = GpuBufferDescriptor::new(
        (MAX_GPU_PARTICLES * PARTICLE_BYTE_STRIDE) as u32,
        gpu_buffer_usage::STORAGE | gpu_buffer_usage::VERTEX | gpu_buffer_usage::COPY_DST,
    );
    part_buf_desc.set_label("particles-storage-vertex");
    let particle_buf = device
        .create_buffer(&part_buf_desc)
        .map_err(|e| {
            format!(
                "createBuffer(particles-storage-vertex) failed: {}",
                js_err_string(e)
            )
        })?;

    let part_compute_stage = GpuProgrammableStage::new(&particles_module);
    part_compute_stage.set_entry_point("cs_main");
    let part_compute_desc = GpuComputePipelineDescriptor::new_with_gpu_auto_layout_mode(
        GpuAutoLayoutMode::Auto,
        &part_compute_stage,
    );
    part_compute_desc.set_label("particles-compute-pipeline");
    let particle_compute_pipeline = device.create_compute_pipeline(&part_compute_desc);

    let part_attrs = [
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 0, 0),
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 16, 1),
        GpuVertexAttribute::new(GpuVertexFormat::Float32x4, 32, 2),
    ];
    let part_vbl = GpuVertexBufferLayout::new(PARTICLE_BYTE_STRIDE as u32, &part_attrs);
    part_vbl.set_step_mode(GpuVertexStepMode::Instance);
    let part_vbls = [js_sys::JsNullable::wrap(part_vbl)];

    let part_vs = GpuVertexState::new(&particles_module);
    part_vs.set_entry_point("vs_main");
    part_vs.set_buffers(&part_vbls);

    let part_color_blend = GpuBlendComponent::new();
    part_color_blend.set_src_factor(GpuBlendFactor::One);
    part_color_blend.set_dst_factor(GpuBlendFactor::One);
    part_color_blend.set_operation(GpuBlendOperation::Add);

    let part_alpha_blend = GpuBlendComponent::new();
    part_alpha_blend.set_src_factor(GpuBlendFactor::One);
    part_alpha_blend.set_dst_factor(GpuBlendFactor::OneMinusSrcAlpha);
    part_alpha_blend.set_operation(GpuBlendOperation::Add);

    let part_blend = GpuBlendState::new(&part_alpha_blend, &part_color_blend);
    let part_target = GpuColorTargetState::new(format);
    part_target.set_blend(&part_blend);
    let part_targets = [js_sys::JsNullable::wrap(part_target)];
    let part_fs = GpuFragmentState::new(&particles_module, &part_targets);
    part_fs.set_entry_point("fs_main");

    let part_prim = GpuPrimitiveState::new();
    part_prim.set_topology(GpuPrimitiveTopology::TriangleList);

    let part_pipe_desc = GpuRenderPipelineDescriptor::new_with_gpu_auto_layout_mode(
        GpuAutoLayoutMode::Auto,
        &part_vs,
    );
    part_pipe_desc.set_label("particles-render-pipeline");
    part_pipe_desc.set_fragment(&part_fs);
    part_pipe_desc.set_primitive(&part_prim);
    let particle_render_pipeline = device
        .create_render_pipeline(&part_pipe_desc)
        .map_err(|e| format!("createRenderPipeline(particles) failed: {}", js_err_string(e)))?;

    let part_compute_bgl = particle_compute_pipeline.get_bind_group_layout(0);
    let part_compute_entries = [
        GpuBindGroupEntry::new_with_gpu_buffer(0, &particle_uniform_buf),
        GpuBindGroupEntry::new_with_gpu_buffer(1, &particle_buf),
    ];
    let part_compute_bg_desc =
        GpuBindGroupDescriptor::new(&part_compute_entries, &part_compute_bgl);
    part_compute_bg_desc.set_label("particles-compute-bind-group");
    let particle_compute_bind_group = device.create_bind_group(&part_compute_bg_desc);

    let part_render_bgl = particle_render_pipeline.get_bind_group_layout(0);
    let part_render_entries = [GpuBindGroupEntry::new_with_gpu_buffer(0, &particle_uniform_buf)];
    let part_render_bg_desc = GpuBindGroupDescriptor::new(&part_render_entries, &part_render_bgl);
    part_render_bg_desc.set_label("particles-render-bind-group");
    let particle_render_bind_group = device.create_bind_group(&part_render_bg_desc);

    let queue = device.queue();

    Ok(WebGpuRenderer {
        device,
        queue,
        context,
        format,
        max_texture_dim_2d,
        configured_w: 0,
        configured_h: 0,
        device_lost,
        uncaptured_cb: Some(uncaptured_cb),
        backdrop_uniform_buf,
        backdrop_pipeline,
        backdrop_bind_group,
        backdrop_staging: [0.0; BACKDROP_UNIFORM_FLOAT_COUNT],
        scene_uniform_buf,
        instance_buf,
        instanced_pipeline,
        instanced_bind_group,
        scene_staging: [0.0; SCENE_UNIFORM_FLOAT_COUNT],
        particle_uniform_buf,
        particle_buf,
        particle_compute_pipeline,
        particle_render_pipeline,
        particle_compute_bind_group,
        particle_render_bind_group,
        particle_uniform_staging: [0.0; PARTICLE_UNIFORM_FLOAT_COUNT],
        emit_staging: vec![0.0; MAX_GPU_PARTICLES * PARTICLE_FLOAT_STRIDE],
        write_cursor: 0,
        rng_state: 0x9e37_79b9,
        has_emitted: false,
    })
}

struct InputTracker {
    held_keys: HashSet<String>,
    pointer_active: bool,
    pointer_down: bool,
    active_pointer_id: Option<i32>,
    pointer_norm_x: f32,
    pointer_norm_y: f32,
    action_just_pressed: bool,
    prev_action_combined: bool,
    reduced_motion: bool,
}

impl InputTracker {
    fn new(reduced_motion: bool) -> Self {
        Self {
            held_keys: HashSet::new(),
            pointer_active: false,
            pointer_down: false,
            active_pointer_id: None,
            pointer_norm_x: 0.5,
            pointer_norm_y: 0.5,
            action_just_pressed: false,
            prev_action_combined: false,
            reduced_motion,
        }
    }

    fn reset(&mut self) {
        self.held_keys.clear();
        self.pointer_active = false;
        self.pointer_down = false;
        self.active_pointer_id = None;
        self.action_just_pressed = false;
        self.prev_action_combined = false;
    }

    fn update_pointer_coords(&mut self, canvas: &HtmlCanvasElement, client_x: f64, client_y: f64) {
        let rect = canvas.get_bounding_client_rect();
        let w = rect.width().max(1.0);
        let h = rect.height().max(1.0);
        self.pointer_norm_x = (((client_x - rect.left()) / w) as f32).clamp(0.0, 1.0);
        self.pointer_norm_y = (((client_y - rect.top()) / h) as f32).clamp(0.0, 1.0);
    }

    fn consume_frame_input(&mut self, viewport_w: f32, viewport_h: f32) -> GameInputState {
        let mut move_x = 0.0f32;
        let mut move_y = 0.0f32;
        if self.held_keys.contains("ArrowLeft") || self.held_keys.contains("KeyA") {
            move_x -= 1.0;
        }
        if self.held_keys.contains("ArrowRight") || self.held_keys.contains("KeyD") {
            move_x += 1.0;
        }
        if self.held_keys.contains("ArrowUp") || self.held_keys.contains("KeyW") {
            move_y -= 1.0;
        }
        if self.held_keys.contains("ArrowDown") || self.held_keys.contains("KeyS") {
            move_y += 1.0;
        }
        if move_x != 0.0 && move_y != 0.0 {
            let inv = std::f32::consts::FRAC_1_SQRT_2;
            move_x *= inv;
            move_y *= inv;
        }

        let action_pressed = self.held_keys.contains("Space")
            || self.held_keys.contains("ShiftLeft")
            || self.held_keys.contains("ShiftRight");
        let action_just_pressed =
            self.action_just_pressed || (action_pressed && !self.prev_action_combined);
        self.prev_action_combined = action_pressed;
        self.action_just_pressed = false;

        GameInputState {
            move_x,
            move_y,
            pointer_active: self.pointer_active,
            pointer_down: self.pointer_down,
            pointer_norm_x: self.pointer_norm_x,
            pointer_norm_y: self.pointer_norm_y,
            viewport_w,
            viewport_h,
            action_pressed,
            action_just_pressed,
        }
    }
}

fn is_directional_code(code: &str) -> bool {
    matches!(
        code,
        "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "KeyW" | "KeyA" | "KeyS" | "KeyD"
    )
}

fn is_action_code(code: &str) -> bool {
    matches!(code, "Space" | "ShiftLeft" | "ShiftRight")
}

fn measure_stage_viewport(
    window: &Window,
    canvas: &HtmlCanvasElement,
    stage_el: Option<&Element>,
) -> (f32, f32, u32, u32) {
    let target: &Element = stage_el.unwrap_or_else(|| canvas.as_ref());
    let rect = target.get_bounding_client_rect();
    let css_w = if rect.width() >= 1.0 {
        rect.width() as f32
    } else if target.client_width() >= 1 {
        target.client_width() as f32
    } else {
        800.0
    };
    let css_h = if rect.height() >= 1.0 {
        rect.height() as f32
    } else if target.client_height() >= 1 {
        target.client_height() as f32
    } else {
        600.0
    };

    let dpr = window.device_pixel_ratio();
    let safe_dpr = if dpr.is_finite() && dpr > 0.0 {
        dpr.min(2.0)
    } else {
        1.0
    };

    let px_w = ((css_w as f64) * safe_dpr).round().max(1.0) as u32;
    let px_h = ((css_h as f64) * safe_dpr).round().max(1.0) as u32;
    (css_w.max(1.0), css_h.max(1.0), px_w, px_h)
}

struct StageSessionGuard {
    session_id: u64,
    pump: FramePump,
    window: Window,
    canvas: HtmlCanvasElement,
    motion_mq: Option<MediaQueryList>,
    on_keydown: Option<Closure<dyn FnMut(KeyboardEvent)>>,
    on_keyup: Option<Closure<dyn FnMut(KeyboardEvent)>>,
    on_blur: Option<Closure<dyn FnMut(Event)>>,
    on_ptr_down: Option<Closure<dyn FnMut(PointerEvent)>>,
    on_ptr_move: Option<Closure<dyn FnMut(PointerEvent)>>,
    on_ptr_up: Option<Closure<dyn FnMut(PointerEvent)>>,
    on_ptr_cancel: Option<Closure<dyn FnMut(PointerEvent)>>,
    on_motion_change: Option<Closure<dyn FnMut(Event)>>,
    raf_id: Option<i32>,
    raf_cb: Option<Closure<dyn FnMut(f64)>>,
    renderer: Option<WebGpuRenderer>,
}

impl StageSessionGuard {
    fn schedule_next_raf(&mut self) -> bool {
        let Some(cb) = self.raf_cb.as_ref() else {
            return false;
        };
        let cb_fn: &js_sys::Function = cb.as_ref().unchecked_ref();
        match self.window.request_animation_frame(cb_fn) {
            Ok(id) => {
                self.raf_id = Some(id);
                true
            }
            Err(_) => {
                self.raf_id = None;
                false
            }
        }
    }
}

impl Drop for StageSessionGuard {
    fn drop(&mut self) {
        self.pump.close();

        if let Some(id) = self.raf_id.take() {
            let _ = self.window.cancel_animation_frame(id);
        }
        self.raf_cb.take();

        if let Some(cb) = self.on_keydown.take() {
            let _ = self
                .window
                .remove_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_keyup.take() {
            let _ = self
                .window
                .remove_event_listener_with_callback("keyup", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_blur.take() {
            let _ = self
                .window
                .remove_event_listener_with_callback("blur", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_ptr_down.take() {
            let _ = self
                .canvas
                .remove_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_ptr_move.take() {
            let _ = self
                .canvas
                .remove_event_listener_with_callback("pointermove", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_ptr_up.take() {
            let _ = self
                .canvas
                .remove_event_listener_with_callback("pointerup", cb.as_ref().unchecked_ref());
        }
        if let Some(cb) = self.on_ptr_cancel.take() {
            let _ = self
                .canvas
                .remove_event_listener_with_callback("pointercancel", cb.as_ref().unchecked_ref());
        }
        if let (Some(mq), Some(cb)) = (self.motion_mq.as_ref(), self.on_motion_change.take()) {
            let _ = mq.remove_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        }

        if let Some(mut renderer) = self.renderer.take() {
            renderer.destroy();
        }

        let session_id = self.session_id;
        ACTIVE_DEBUG_STAGE.with(|cell| {
            let mut borrow = cell.borrow_mut();
            if borrow
                .as_ref()
                .is_some_and(|s| s.session_id() == session_id || !s.is_active())
            {
                *borrow = None;
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_frame_loop(
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    stage: StageController,
    session_id: u64,
    token: u64,
    pump: FramePump,
    mut renderer: WebGpuRenderer,
) {
    let stage_el = canvas.closest(".canvas-stage").ok().flatten();

    let (init_css_w, init_css_h, init_px_w, init_px_h) =
        measure_stage_viewport(&window, &canvas, stage_el.as_ref());
    stage.set_viewport(init_css_w, init_css_h);
    renderer.ensure_canvas_configured(&canvas, init_px_w, init_px_h);

    let motion_mq = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten();
    let initial_reduced = motion_mq.as_ref().is_some_and(|mq| mq.matches());
    stage.set_reduced_motion(initial_reduced);

    let input_state = Rc::new(RefCell::new(InputTracker::new(initial_reduced)));

    // Attach keyboard listeners on Window (ZERO Dioxus/StageController calls inside callback!)
    let on_keydown = {
        let input = input_state.clone();
        let doc = document.clone();
        let canvas_cmp: Element = canvas.clone().into();
        let pump_key = pump.clone();
        Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            if doc.query_selector("dialog[open]").ok().flatten().is_some() {
                return;
            }
            let code = e.code();
            if code == "Escape" || code == "KeyP" {
                if !e.repeat() {
                    e.prevent_default();
                    pump_key.push_pause_toggle();
                }
                return;
            }

            if let Some(active) = doc.active_element() {
                if active != canvas_cmp && code == "Space" {
                    let tag = active.tag_name();
                    if matches!(tag.as_str(), "BUTTON" | "A" | "INPUT" | "SELECT") {
                        return;
                    }
                }
            }

            if is_directional_code(&code) {
                e.prevent_default();
                let mut tracker = input.borrow_mut();
                tracker.held_keys.insert(code);
                tracker.pointer_active = false;
                return;
            }

            if is_action_code(&code) {
                e.prevent_default();
                let mut tracker = input.borrow_mut();
                if !tracker.held_keys.contains(&code) {
                    tracker.action_just_pressed = true;
                }
                tracker.held_keys.insert(code);
            }
        })
    };
    let _ = window.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref());

    let on_keyup = {
        let input = input_state.clone();
        Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            input.borrow_mut().held_keys.remove(&e.code());
        })
    };
    let _ = window.add_event_listener_with_callback("keyup", on_keyup.as_ref().unchecked_ref());

    let on_blur = {
        let input = input_state.clone();
        Closure::<dyn FnMut(Event)>::new(move |_e: Event| {
            input.borrow_mut().reset();
        })
    };
    let _ = window.add_event_listener_with_callback("blur", on_blur.as_ref().unchecked_ref());

    // Attach pointer listeners on <canvas id="webgpu-stage">
    let on_ptr_down = {
        let input = input_state.clone();
        let cvs = canvas.clone();
        Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            if e.button() != 0 && e.pointer_type() == "mouse" {
                return;
            }
            let pid = e.pointer_id();
            {
                let mut tracker = input.borrow_mut();
                tracker.active_pointer_id = Some(pid);
                tracker.pointer_down = true;
                tracker.pointer_active = true;
                tracker.update_pointer_coords(&cvs, e.client_x(), e.client_y());
            }
            let _ = cvs.set_pointer_capture(pid);
        })
    };
    let _ = canvas
        .add_event_listener_with_callback("pointerdown", on_ptr_down.as_ref().unchecked_ref());

    let on_ptr_move = {
        let input = input_state.clone();
        let cvs = canvas.clone();
        Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            let mut tracker = input.borrow_mut();
            if !tracker.pointer_down {
                return;
            }
            if let Some(active_id) = tracker.active_pointer_id {
                if e.pointer_id() != active_id {
                    return;
                }
            }
            tracker.pointer_active = true;
            tracker.update_pointer_coords(&cvs, e.client_x(), e.client_y());
        })
    };
    let _ = canvas
        .add_event_listener_with_callback("pointermove", on_ptr_move.as_ref().unchecked_ref());

    let make_ptr_up = |input: Rc<RefCell<InputTracker>>, cvs: HtmlCanvasElement| {
        Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            let pid = e.pointer_id();
            {
                let mut tracker = input.borrow_mut();
                if let Some(active_id) = tracker.active_pointer_id {
                    if pid != active_id {
                        return;
                    }
                }
                tracker.pointer_down = false;
                tracker.pointer_active = false;
                tracker.active_pointer_id = None;
            }
            if cvs.has_pointer_capture(pid) {
                let _ = cvs.release_pointer_capture(pid);
            }
        })
    };

    let on_ptr_up = make_ptr_up(input_state.clone(), canvas.clone());
    let _ =
        canvas.add_event_listener_with_callback("pointerup", on_ptr_up.as_ref().unchecked_ref());

    let on_ptr_cancel = make_ptr_up(input_state.clone(), canvas.clone());
    let _ = canvas
        .add_event_listener_with_callback("pointercancel", on_ptr_cancel.as_ref().unchecked_ref());

    let on_motion_change = if let Some(mq) = motion_mq.as_ref() {
        let mq_clone = mq.clone();
        let input = input_state.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |_e: Event| {
            input.borrow_mut().reduced_motion = mq_clone.matches();
        });
        let _ = mq.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        Some(cb)
    } else {
        None
    };

    // RAF callback ONLY forwards timestamp into FramePump and wakes Dioxus task.
    let raf_cb = {
        let pump_raf = pump.clone();
        Closure::<dyn FnMut(f64)>::new(move |now_ms: f64| {
            pump_raf.push_frame(now_ms);
        })
    };

    let mut guard = StageSessionGuard {
        session_id,
        pump: pump.clone(),
        window: window.clone(),
        canvas: canvas.clone(),
        motion_mq,
        on_keydown: Some(on_keydown),
        on_keyup: Some(on_keyup),
        on_blur: Some(on_blur),
        on_ptr_down: Some(on_ptr_down),
        on_ptr_move: Some(on_ptr_move),
        on_ptr_up: Some(on_ptr_up),
        on_ptr_cancel: Some(on_ptr_cancel),
        on_motion_change,
        raf_id: None,
        raf_cb: Some(raf_cb),
        renderer: Some(renderer),
    };

    let mut last_ms = window
        .performance()
        .map(|p| p.now())
        .unwrap_or(0.0);

    if !guard.schedule_next_raf() {
        return;
    }

    loop {
        let evt = pump.next().await;

        if evt.closed || !canvas.is_connected() || !is_session_current(&stage, session_id, token) {
            break;
        }

        if let Some(reason) = evt.device_lost_msg {
            if is_session_current(&stage, session_id, token) {
                mark_unavailable(&stage, &reason);
            }
            break;
        }

        if evt.pause_toggle {
            stage.toggle_pause_dialog();
        }

        if let Some(now_ms) = evt.frame_ms {
            if !canvas.is_connected() || !is_session_current(&stage, session_id, token) {
                break;
            }
            if guard
                .renderer
                .as_ref()
                .is_some_and(|g| g.device_lost.get())
            {
                break;
            }

            let raw_dt = if last_ms > 0.0 {
                ((now_ms - last_ms) / 1000.0) as f32
            } else {
                0.016
            };
            last_ms = now_ms;
            let dt = if raw_dt.is_finite() {
                raw_dt.clamp(0.001, 0.05)
            } else {
                0.016
            };

            let current_stage_el = canvas.closest(".canvas-stage").ok().flatten();
            let (css_w, css_h, px_w, px_h) =
                measure_stage_viewport(&window, &canvas, current_stage_el.as_ref());
            stage.set_viewport(css_w, css_h);

            let (frame_input, reduced_motion) = {
                let mut tracker = input_state.borrow_mut();
                (
                    tracker.consume_frame_input(css_w, css_h),
                    tracker.reduced_motion,
                )
            };
            stage.set_reduced_motion(reduced_motion);

            let step = stage.step(dt, &frame_input);

            if let Some(gpu) = guard.renderer.as_mut() {
                gpu.render(&canvas, &step.scene, dt, css_w, css_h, px_w, px_h);
            }

            if is_session_current(&stage, session_id, token) && canvas.is_connected() {
                if !guard.schedule_next_raf() {
                    break;
                }
            } else {
                break;
            }
        }
    }
}
