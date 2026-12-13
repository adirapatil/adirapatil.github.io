use crate::stage_controller::{RendererStatus, StageController};
use crate::theme::{BACKDROP_WGSL, INSTANCED2D_WGSL, PARTICLES_WGSL};
use dioxus::prelude::*;
use mini_games_core::{GameInputState, Locale, RenderInstance};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct InitShadersPayload<'a> {
    #[serde(rename = "type")]
    msg_type: &'static str,
    backdrop: &'a str,
    instanced2d: &'a str,
    particles: &'a str,
}

#[derive(Debug, Serialize)]
struct FrameRenderPayload<'a> {
    #[serde(rename = "type")]
    msg_type: &'static str,
    backdrop: [f32; 16],
    instances: &'a [f32],
    bursts: Vec<f32>,
    cam: [f32; 5],
}

#[derive(Debug, Serialize)]
struct DestroyPayload {
    #[serde(rename = "type")]
    msg_type: &'static str,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum JsToRustMsg {
    Status {
        status: String,
        #[serde(default)]
        reason: String,
    },
    PauseToggle,
    Tick {
        dt: f32,
        input: GameInputState,
        #[serde(default)]
        reduced_motion: bool,
    },
}

#[derive(Debug, Deserialize)]
struct ProbeResult {
    ok: bool,
    #[serde(default)]
    reason: String,
}

pub const WEBVIEW_STAGE_JS: &str = r#"
const MAX_INSTANCES = 4096;
const INSTANCE_FLOAT_STRIDE = 16;
const INSTANCE_BYTE_STRIDE = INSTANCE_FLOAT_STRIDE * 4;
const BACKDROP_UNIFORM_FLOAT_COUNT = 16;
const BACKDROP_UNIFORM_BYTE_SIZE = BACKDROP_UNIFORM_FLOAT_COUNT * 4;
const SCENE_UNIFORM_FLOAT_COUNT = 8;
const SCENE_UNIFORM_BYTE_SIZE = SCENE_UNIFORM_FLOAT_COUNT * 4;
const MAX_GPU_PARTICLES = 2048;
const PARTICLE_FLOAT_STRIDE = 12;
const PARTICLE_BYTE_STRIDE = PARTICLE_FLOAT_STRIDE * 4;
const PARTICLE_WORKGROUP_SIZE = 64;
const PARTICLE_UNIFORM_FLOAT_COUNT = 12;
const PARTICLE_UNIFORM_BYTE_SIZE = PARTICLE_UNIFORM_FLOAT_COUNT * 4;

const initMsg = await dioxus.recv();
if (!initMsg || initMsg.type !== 'init') {
  return;
}

const canvas = document.getElementById('webgpu-stage');
const stageEl = canvas ? canvas.closest('.canvas-stage') : null;
if (!canvas || !stageEl) {
  dioxus.send({ type: 'status', status: 'unavailable', reason: 'Stage canvas element not found.' });
  return;
}

let destroyed = false;
let rafId = null;
let resizeObserver = null;
let gpu = null;

const heldKeys = new Set();
let pointerActive = false;
let pointerDown = false;
let activePointerId = null;
let pointerNormX = 0.5;
let pointerNormY = 0.5;
let viewportW = Math.max(1, stageEl.clientWidth || 800);
let viewportH = Math.max(1, stageEl.clientHeight || 600);
let pixelW = Math.max(1, Math.round(viewportW * Math.min(window.devicePixelRatio || 1, 2)));
let pixelH = Math.max(1, Math.round(viewportH * Math.min(window.devicePixelRatio || 1, 2)));
let actionJustPressed = false;
let prevActionCombined = false;
let reducedMotion =
  typeof window !== 'undefined' &&
  typeof window.matchMedia === 'function' &&
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;

const DIRECTIONAL_CODES = new Set([
  'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
  'KeyW', 'KeyA', 'KeyS', 'KeyD',
]);
const ACTION_CODES = new Set(['Space', 'ShiftLeft', 'ShiftRight']);

function clamp01(v) {
  return v <= 0 ? 0 : v >= 1 ? 1 : v;
}

function resetInputState() {
  heldKeys.clear();
  pointerActive = false;
  pointerDown = false;
  activePointerId = null;
  actionJustPressed = false;
  prevActionCombined = false;
}

function updatePointerCoords(e) {
  const rect = canvas.getBoundingClientRect();
  const w = Math.max(1, rect.width || viewportW);
  const h = Math.max(1, rect.height || viewportH);
  viewportW = w;
  viewportH = h;
  pointerNormX = clamp01((e.clientX - rect.left) / w);
  pointerNormY = clamp01((e.clientY - rect.top) / h);
}

function consumeFrameInput() {
  let moveX = 0;
  let moveY = 0;
  if (heldKeys.has('ArrowLeft') || heldKeys.has('KeyA')) moveX -= 1;
  if (heldKeys.has('ArrowRight') || heldKeys.has('KeyD')) moveX += 1;
  if (heldKeys.has('ArrowUp') || heldKeys.has('KeyW')) moveY -= 1;
  if (heldKeys.has('ArrowDown') || heldKeys.has('KeyS')) moveY += 1;
  if (moveX !== 0 && moveY !== 0) {
    const inv = 1 / Math.SQRT2;
    moveX *= inv;
    moveY *= inv;
  }
  const actionPressed =
    heldKeys.has('Space') || heldKeys.has('ShiftLeft') || heldKeys.has('ShiftRight');
  const justPressed = actionJustPressed || (actionPressed && !prevActionCombined);
  prevActionCombined = actionPressed;
  actionJustPressed = false;

  return {
    move_x: moveX,
    move_y: moveY,
    pointer_active: pointerActive,
    pointer_down: pointerDown,
    pointer_norm_x: pointerNormX,
    pointer_norm_y: pointerNormY,
    viewport_w: viewportW,
    viewport_h: viewportH,
    action_pressed: actionPressed,
    action_just_pressed: justPressed,
  };
}

function onKeyDown(e) {
  if (document.querySelector('dialog[open]')) {
    return;
  }
  if (e.code === 'Escape' || e.code === 'KeyP') {
    if (!e.repeat) {
      e.preventDefault();
      dioxus.send({ type: 'pauseToggle' });
    }
    return;
  }
  const activeEl = document.activeElement;
  const isControlFocused =
    activeEl instanceof HTMLElement &&
    activeEl !== canvas &&
    activeEl !== document.body &&
    (activeEl.tagName === 'BUTTON' ||
      activeEl.tagName === 'A' ||
      activeEl.tagName === 'INPUT' ||
      activeEl.tagName === 'SELECT');
  if (isControlFocused && e.code === 'Space') {
    return;
  }
  if (DIRECTIONAL_CODES.has(e.code)) {
    e.preventDefault();
    heldKeys.add(e.code);
    pointerActive = false;
    if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.unlock();
    return;
  }
  if (ACTION_CODES.has(e.code)) {
    e.preventDefault();
    if (!heldKeys.has(e.code)) {
      actionJustPressed = true;
    }
    heldKeys.add(e.code);
    if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.unlock();
  }
}

function onKeyUp(e) {
  heldKeys.delete(e.code);
}

function onWindowBlur() {
  resetInputState();
}

function onPointerDown(e) {
  if (e.button !== 0 && e.pointerType === 'mouse') return;
  if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.unlock();
  activePointerId = e.pointerId;
  pointerDown = true;
  pointerActive = true;
  updatePointerCoords(e);
  try {
    canvas.setPointerCapture(e.pointerId);
  } catch {}
}

function onPointerMove(e) {
  if (!pointerDown) return;
  if (activePointerId !== null && e.pointerId !== activePointerId) return;
  pointerActive = true;
  updatePointerCoords(e);
}

function onPointerUpOrCancel(e) {
  if (activePointerId !== null && e.pointerId !== activePointerId) return;
  pointerDown = false;
  pointerActive = false;
  activePointerId = null;
  try {
    if (canvas.hasPointerCapture(e.pointerId)) {
      canvas.releasePointerCapture(e.pointerId);
    }
  } catch {}
}

const motionMq =
  typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-reduced-motion: reduce)')
    : null;
function onMotionChange() {
  if (motionMq) reducedMotion = motionMq.matches;
}

function cleanupAll() {
  if (destroyed) return;
  destroyed = true;
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  if (resizeObserver) {
    resizeObserver.disconnect();
    resizeObserver = null;
  }
  window.removeEventListener('keydown', onKeyDown);
  window.removeEventListener('keyup', onKeyUp);
  window.removeEventListener('blur', onWindowBlur);
  canvas.removeEventListener('pointerdown', onPointerDown);
  canvas.removeEventListener('pointermove', onPointerMove);
  canvas.removeEventListener('pointerup', onPointerUpOrCancel);
  canvas.removeEventListener('pointercancel', onPointerUpOrCancel);
  if (motionMq && motionMq.removeEventListener) {
    motionMq.removeEventListener('change', onMotionChange);
  }
  resetInputState();
  if (gpu) {
    try { gpu.backdropUniformBuf.destroy(); } catch {}
    try { gpu.sceneUniformBuf.destroy(); } catch {}
    try { gpu.instanceBuf.destroy(); } catch {}
    try { gpu.particleUniformBuf.destroy(); } catch {}
    try { gpu.particleBuf.destroy(); } catch {}
    try { gpu.device.destroy(); } catch {}
    gpu = null;
  }
}

async function initWebGpu() {
  if (typeof navigator === 'undefined' || !('gpu' in navigator) || !navigator.gpu) {
    return { ok: false, reason: 'navigator.gpu is unavailable in this WebView/browser.' };
  }
  let adapter = null;
  try {
    adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
  } catch (e) {
    return { ok: false, reason: 'requestAdapter failed: ' + String(e && e.message ? e.message : e) };
  }
  if (!adapter) {
    return { ok: false, reason: 'navigator.gpu.requestAdapter() returned null.' };
  }
  let device = null;
  try {
    device = await adapter.requestDevice();
  } catch (e) {
    return { ok: false, reason: 'requestDevice failed: ' + String(e && e.message ? e.message : e) };
  }
  if (!device) {
    return { ok: false, reason: 'adapter.requestDevice() returned null.' };
  }

  const format = navigator.gpu.getPreferredCanvasFormat();
  const maxDim = Math.max(
    1,
    (device.limits && device.limits.maxTextureDimension2D) ||
      (adapter.limits && adapter.limits.maxTextureDimension2D) ||
      8192
  );

  let earlyLost = null;
  void device.lost.then((info) => {
    earlyLost = info;
    if (!destroyed && info && info.reason !== 'destroyed') {
      dioxus.send({
        type: 'status',
        status: 'unavailable',
        reason: 'WebGPU device lost: ' + (info.message || info.reason || 'unknown'),
      });
      cleanupAll();
    }
  });

  device.addEventListener('uncapturederror', (ev) => {
    console.warn('[WebGPU uncapturederror]', ev && ev.error ? ev.error.message : ev);
  });

  await Promise.resolve();
  if (earlyLost && earlyLost.reason !== 'destroyed') {
    try { device.destroy(); } catch {}
    return { ok: false, reason: 'WebGPU device lost during initialization.' };
  }

  let context = null;
  try {
    context = canvas.getContext('webgpu');
  } catch (e) {
    try { device.destroy(); } catch {}
    return { ok: false, reason: 'canvas.getContext("webgpu") threw: ' + String(e) };
  }
  if (!context) {
    try { device.destroy(); } catch {}
    return { ok: false, reason: 'canvas.getContext("webgpu") returned null.' };
  }

  try {
    const backdropModule = device.createShaderModule({ label: 'backdrop-wgsl', code: initMsg.backdrop });
    const instancedModule = device.createShaderModule({ label: 'instanced2d-wgsl', code: initMsg.instanced2d });
    const particlesModule = device.createShaderModule({ label: 'particles-wgsl', code: initMsg.particles });

    const backdropUniformBuf = device.createBuffer({
      label: 'backdrop-uniforms',
      size: BACKDROP_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    const backdropPipeline = device.createRenderPipeline({
      label: 'backdrop-pipeline',
      layout: 'auto',
      vertex: { module: backdropModule, entryPoint: 'vs_main' },
      fragment: { module: backdropModule, entryPoint: 'fs_main', targets: [{ format }] },
      primitive: { topology: 'triangle-list' },
    });
    const backdropBindGroup = device.createBindGroup({
      label: 'backdrop-bind-group',
      layout: backdropPipeline.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: { buffer: backdropUniformBuf } }],
    });

    const sceneUniformBuf = device.createBuffer({
      label: 'instanced2d-uniforms',
      size: SCENE_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    const instanceBuf = device.createBuffer({
      label: 'instanced2d-instances',
      size: MAX_INSTANCES * INSTANCE_BYTE_STRIDE,
      usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });
    const instancedPipeline = device.createRenderPipeline({
      label: 'instanced2d-pipeline',
      layout: 'auto',
      vertex: {
        module: instancedModule,
        entryPoint: 'vs_main',
        buffers: [{
          arrayStride: INSTANCE_BYTE_STRIDE,
          stepMode: 'instance',
          attributes: [
            { shaderLocation: 0, offset: 0, format: 'float32x4' },
            { shaderLocation: 1, offset: 16, format: 'float32x4' },
            { shaderLocation: 2, offset: 32, format: 'float32x4' },
            { shaderLocation: 3, offset: 48, format: 'float32x4' },
          ],
        }],
      },
      fragment: {
        module: instancedModule,
        entryPoint: 'fs_main',
        targets: [{
          format,
          blend: {
            color: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
            alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
          },
        }],
      },
      primitive: { topology: 'triangle-list' },
    });
    const instancedBindGroup = device.createBindGroup({
      label: 'instanced2d-bind-group',
      layout: instancedPipeline.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: { buffer: sceneUniformBuf } }],
    });

    const particleUniformBuf = device.createBuffer({
      label: 'particles-uniforms',
      size: PARTICLE_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    const particleBuf = device.createBuffer({
      label: 'particles-storage-vertex',
      size: MAX_GPU_PARTICLES * PARTICLE_BYTE_STRIDE,
      usage: GPUBufferUsage.STORAGE | GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });
    const particleComputePipeline = device.createComputePipeline({
      label: 'particles-compute-pipeline',
      layout: 'auto',
      compute: { module: particlesModule, entryPoint: 'cs_main' },
    });
    const particleRenderPipeline = device.createRenderPipeline({
      label: 'particles-render-pipeline',
      layout: 'auto',
      vertex: {
        module: particlesModule,
        entryPoint: 'vs_main',
        buffers: [{
          arrayStride: PARTICLE_BYTE_STRIDE,
          stepMode: 'instance',
          attributes: [
            { shaderLocation: 0, offset: 0, format: 'float32x4' },
            { shaderLocation: 1, offset: 16, format: 'float32x4' },
            { shaderLocation: 2, offset: 32, format: 'float32x4' },
          ],
        }],
      },
      fragment: {
        module: particlesModule,
        entryPoint: 'fs_main',
        targets: [{
          format,
          blend: {
            color: { srcFactor: 'one', dstFactor: 'one', operation: 'add' },
            alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
          },
        }],
      },
      primitive: { topology: 'triangle-list' },
    });
    const particleComputeBindGroup = device.createBindGroup({
      label: 'particles-compute-bind-group',
      layout: particleComputePipeline.getBindGroupLayout(0),
      entries: [
        { binding: 0, resource: { buffer: particleUniformBuf } },
        { binding: 1, resource: { buffer: particleBuf } },
      ],
    });
    const particleRenderBindGroup = device.createBindGroup({
      label: 'particles-render-bind-group',
      layout: particleRenderPipeline.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: { buffer: particleUniformBuf } }],
    });

    return {
      ok: true,
      gpu: {
        device,
        context,
        format,
        maxDim,
        configuredW: 0,
        configuredH: 0,
        backdropUniformBuf,
        backdropPipeline,
        backdropBindGroup,
        backdropStaging: new Float32Array(BACKDROP_UNIFORM_FLOAT_COUNT),
        sceneUniformBuf,
        instanceBuf,
        instancedPipeline,
        instancedBindGroup,
        sceneStaging: new Float32Array(SCENE_UNIFORM_FLOAT_COUNT),
        instanceStaging: new Float32Array(MAX_INSTANCES * INSTANCE_FLOAT_STRIDE),
        particleUniformBuf,
        particleBuf,
        particleComputePipeline,
        particleRenderPipeline,
        particleComputeBindGroup,
        particleRenderBindGroup,
        particleUniformStaging: new Float32Array(PARTICLE_UNIFORM_FLOAT_COUNT),
        emitStaging: new Float32Array(MAX_GPU_PARTICLES * PARTICLE_FLOAT_STRIDE),
        writeCursor: 0,
        rngState: 0x9e3779b9,
        hasEmitted: false,
      },
    };
  } catch (e) {
    try { device.destroy(); } catch {}
    return { ok: false, reason: 'Pipeline compilation failed: ' + String(e && e.message ? e.message : e) };
  }
}

function ensureCanvasConfigured(g) {
  const targetW = Math.max(1, Math.min(g.maxDim, Math.round(pixelW)));
  const targetH = Math.max(1, Math.min(g.maxDim, Math.round(pixelH)));
  if (canvas.width !== targetW) canvas.width = targetW;
  if (canvas.height !== targetH) canvas.height = targetH;
  if (g.configuredW !== targetW || g.configuredH !== targetH) {
    g.context.configure({
      device: g.device,
      format: g.format,
      alphaMode: 'premultiplied',
    });
    g.configuredW = targetW;
    g.configuredH = targetH;
  }
}

function nextRand(g) {
  let x = g.rngState;
  x ^= x << 13;
  x ^= x >>> 17;
  x ^= x << 5;
  g.rngState = x >>> 0;
  return (g.rngState & 0xffffff) / 0x1000000;
}

function ingestBursts(g, bursts, isReduced) {
  if (!bursts || bursts.length === 0) return;
  const countScale = isReduced ? 0.25 : 1.0;
  const speedScale = isReduced ? 0.25 : 1.0;
  let totalToWrite = 0;
  const startCursor = g.writeCursor;

  for (let offset = 0; offset + 8 < bursts.length; offset += 9) {
    const bx = bursts[offset + 0];
    const by = bursts[offset + 1];
    const rawCount = bursts[offset + 2];
    if (rawCount <= 0) continue;
    const cr = bursts[offset + 3];
    const cg = bursts[offset + 4];
    const cb = bursts[offset + 5];
    const ca = bursts[offset + 6];
    const bSpeed = bursts[offset + 7];
    const bRadius = bursts[offset + 8];

    const count = Math.max(1, Math.min(256, Math.round(rawCount * countScale)));
    for (let i = 0; i < count; i++) {
      if (totalToWrite >= MAX_GPU_PARTICLES) break;
      const slot = (startCursor + totalToWrite) % MAX_GPU_PARTICLES;
      const base = slot * PARTICLE_FLOAT_STRIDE;
      const angle = (i / count) * Math.PI * 2 + (nextRand(g) - 0.5) * 0.7;
      const spd = bSpeed * speedScale * (0.45 + nextRand(g) * 0.85);
      const maxLife = isReduced ? 0.28 + nextRand(g) * 0.2 : 0.42 + nextRand(g) * 0.48;
      const size = Math.max(1.5, bRadius * (0.65 + nextRand(g) * 0.7));

      g.emitStaging[base + 0] = bx + Math.cos(angle) * 2.0;
      g.emitStaging[base + 1] = by + Math.sin(angle) * 2.0;
      g.emitStaging[base + 2] = Math.cos(angle) * spd;
      g.emitStaging[base + 3] = Math.sin(angle) * spd;
      g.emitStaging[base + 4] = maxLife;
      g.emitStaging[base + 5] = maxLife;
      g.emitStaging[base + 6] = size;
      g.emitStaging[base + 7] = 0;
      g.emitStaging[base + 8] = cr;
      g.emitStaging[base + 9] = cg;
      g.emitStaging[base + 10] = cb;
      g.emitStaging[base + 11] = ca;
      totalToWrite++;
    }
    if (totalToWrite >= MAX_GPU_PARTICLES) break;
  }

  if (totalToWrite === 0) return;
  g.hasEmitted = true;
  const endCursor = (startCursor + totalToWrite) % MAX_GPU_PARTICLES;

  if (startCursor + totalToWrite <= MAX_GPU_PARTICLES) {
    g.device.queue.writeBuffer(
      g.particleBuf,
      startCursor * PARTICLE_BYTE_STRIDE,
      g.emitStaging.buffer,
      g.emitStaging.byteOffset + startCursor * PARTICLE_BYTE_STRIDE,
      totalToWrite * PARTICLE_BYTE_STRIDE,
    );
  } else {
    const firstChunk = MAX_GPU_PARTICLES - startCursor;
    const secondChunk = totalToWrite - firstChunk;
    g.device.queue.writeBuffer(
      g.particleBuf,
      startCursor * PARTICLE_BYTE_STRIDE,
      g.emitStaging.buffer,
      g.emitStaging.byteOffset + startCursor * PARTICLE_BYTE_STRIDE,
      firstChunk * PARTICLE_BYTE_STRIDE,
    );
    if (secondChunk > 0) {
      g.device.queue.writeBuffer(
        g.particleBuf,
        0,
        g.emitStaging.buffer,
        g.emitStaging.byteOffset,
        secondChunk * PARTICLE_BYTE_STRIDE,
      );
    }
  }
  g.writeCursor = endCursor;
}

function renderFrame(g, frame, dt) {
  ensureCanvasConfigured(g);

  let currentTexture = null;
  try {
    currentTexture = g.context.getCurrentTexture();
  } catch {
    return;
  }
  if (!currentTexture) return;

  const bd = frame.backdrop;
  for (let i = 0; i < 16; i++) {
    g.backdropStaging[i] = bd[i] ?? 0;
  }
  g.backdropStaging[4] = Math.max(0.0001, g.backdropStaging[4]);
  g.backdropStaging[5] = Math.max(1, g.backdropStaging[5]);
  g.backdropStaging[6] = Math.max(1, g.backdropStaging[6]);
  g.backdropStaging[7] = Math.max(1, viewportW);
  g.backdropStaging[8] = Math.max(1, viewportH);
  g.device.queue.writeBuffer(g.backdropUniformBuf, 0, g.backdropStaging);

  const cam = frame.cam;
  const camX = cam[0] ?? 0;
  const camY = cam[1] ?? 0;
  const camZoom = Math.max(0.0001, cam[2] ?? 1);
  const timeSec = bd[1] ?? 0;
  const isReduced = (bd[14] ?? 0) >= 0.5;

  g.sceneStaging[0] = camX;
  g.sceneStaging[1] = camY;
  g.sceneStaging[2] = camZoom;
  g.sceneStaging[3] = Math.max(1, viewportW);
  g.sceneStaging[4] = Math.max(1, viewportH);
  g.sceneStaging[5] = timeSec;
  g.sceneStaging[6] = bd[14] ?? 0;
  g.sceneStaging[7] = 0;
  g.device.queue.writeBuffer(g.sceneUniformBuf, 0, g.sceneStaging);

  const instFloats = frame.instances || [];
  const instanceCount = Math.min(Math.floor(instFloats.length / INSTANCE_FLOAT_STRIDE), MAX_INSTANCES);
  if (instanceCount > 0) {
    const floatCount = instanceCount * INSTANCE_FLOAT_STRIDE;
    for (let i = 0; i < floatCount; i++) {
      g.instanceStaging[i] = instFloats[i];
    }
    g.device.queue.writeBuffer(
      g.instanceBuf,
      0,
      g.instanceStaging.buffer,
      g.instanceStaging.byteOffset,
      instanceCount * INSTANCE_BYTE_STRIDE,
    );
  }

  g.particleUniformStaging[0] = camX;
  g.particleUniformStaging[1] = camY;
  g.particleUniformStaging[2] = camZoom;
  g.particleUniformStaging[3] = Math.max(1, viewportW);
  g.particleUniformStaging[4] = Math.max(1, viewportH);
  g.particleUniformStaging[5] = timeSec;
  g.particleUniformStaging[6] = bd[14] ?? 0;
  g.particleUniformStaging[7] = Math.max(0, Math.min(0.05, dt));
  g.particleUniformStaging[8] = isReduced ? 4.8 : 2.6;
  g.particleUniformStaging[9] = MAX_GPU_PARTICLES;
  g.particleUniformStaging[10] = 0;
  g.particleUniformStaging[11] = 0;
  g.device.queue.writeBuffer(g.particleUniformBuf, 0, g.particleUniformStaging);

  ingestBursts(g, frame.bursts, isReduced);

  const view = currentTexture.createView();
  const encoder = g.device.createCommandEncoder({ label: 'arcade-frame-encoder' });

  if (g.hasEmitted) {
    const cpass = encoder.beginComputePass({ label: 'particles-compute-pass' });
    cpass.setPipeline(g.particleComputePipeline);
    cpass.setBindGroup(0, g.particleComputeBindGroup);
    cpass.dispatchWorkgroups(Math.ceil(MAX_GPU_PARTICLES / PARTICLE_WORKGROUP_SIZE));
    cpass.end();
  }

  const rpass = encoder.beginRenderPass({
    label: 'arcade-main-render-pass',
    colorAttachments: [{
      view,
      clearValue: { r: 0.04, g: 0.06, b: 0.11, a: 1.0 },
      loadOp: 'clear',
      storeOp: 'store',
    }],
  });

  rpass.setPipeline(g.backdropPipeline);
  rpass.setBindGroup(0, g.backdropBindGroup);
  rpass.draw(3, 1, 0, 0);

  if (instanceCount > 0) {
    rpass.setPipeline(g.instancedPipeline);
    rpass.setBindGroup(0, g.instancedBindGroup);
    rpass.setVertexBuffer(0, g.instanceBuf);
    rpass.draw(6, instanceCount, 0, 0);
  }

  if (g.hasEmitted) {
    rpass.setPipeline(g.particleRenderPipeline);
    rpass.setBindGroup(0, g.particleRenderBindGroup);
    rpass.setVertexBuffer(0, g.particleBuf);
    rpass.draw(6, MAX_GPU_PARTICLES, 0, 0);
  }

  rpass.end();
  g.device.queue.submit([encoder.finish()]);
}

const initResult = await initWebGpu();
if (!initResult.ok) {
  dioxus.send({ type: 'status', status: 'unavailable', reason: initResult.reason });
  return;
}

gpu = initResult.gpu;
dioxus.send({ type: 'status', status: 'webgpu', reason: '' });

function updateSize(cssW, cssH, pxW, pxH) {
  const safeCssW = Math.max(1, Math.round(cssW));
  const safeCssH = Math.max(1, Math.round(cssH));
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  viewportW = safeCssW;
  viewportH = safeCssH;
  pixelW = Math.max(1, Math.round(pxW ?? safeCssW * dpr));
  pixelH = Math.max(1, Math.round(pxH ?? safeCssH * dpr));
}

const rect = stageEl.getBoundingClientRect();
if (rect.width > 0 && rect.height > 0) {
  updateSize(rect.width, rect.height);
}
ensureCanvasConfigured(gpu);

if (typeof ResizeObserver !== 'undefined') {
  resizeObserver = new ResizeObserver((entries) => {
    for (const entry of entries) {
      const cssBox = entry.contentBoxSize && entry.contentBoxSize[0];
      const cssW = cssBox ? cssBox.inlineSize : entry.contentRect.width;
      const cssH = cssBox ? cssBox.blockSize : entry.contentRect.height;
      if (cssW <= 0 || cssH <= 0) continue;
      const devBox = entry.devicePixelContentBoxSize && entry.devicePixelContentBoxSize[0];
      updateSize(cssW, cssH, devBox ? devBox.inlineSize : undefined, devBox ? devBox.blockSize : undefined);
    }
  });
  resizeObserver.observe(stageEl);
}

window.addEventListener('keydown', onKeyDown);
window.addEventListener('keyup', onKeyUp);
window.addEventListener('blur', onWindowBlur);
canvas.addEventListener('pointerdown', onPointerDown);
canvas.addEventListener('pointermove', onPointerMove);
canvas.addEventListener('pointerup', onPointerUpOrCancel);
canvas.addEventListener('pointercancel', onPointerUpOrCancel);
if (motionMq && motionMq.addEventListener) {
  motionMq.addEventListener('change', onMotionChange);
}

let lastMs = performance.now();

async function loopStep(nowMs) {
  if (destroyed || !document.body.contains(canvas)) {
    cleanupAll();
    return;
  }
  const rawDt = (nowMs - lastMs) / 1000;
  lastMs = nowMs;
  const dt = Math.min(0.05, Math.max(0.001, Number.isFinite(rawDt) ? rawDt : 0.016));

  dioxus.send({
    type: 'tick',
    dt,
    input: consumeFrameInput(),
    reduced_motion: reducedMotion,
  });

  const reply = await dioxus.recv();
  if (!reply || reply.type === 'destroy' || destroyed) {
    cleanupAll();
    return;
  }
  if (reply.type === 'frame' && gpu) {
    renderFrame(gpu, reply, dt);
  }
  if (!destroyed) {
    rafId = requestAnimationFrame((t) => { void loopStep(t); });
  }
}

rafId = requestAnimationFrame((t) => { void loopStep(t); });
"#;

pub fn start_webview_stage(controller: StageController) {
    controller.set_renderer_status(RendererStatus::Checking);
    spawn(async move {
        let mut eval = dioxus::document::eval(WEBVIEW_STAGE_JS);
        let init = InitShadersPayload {
            msg_type: "init",
            backdrop: BACKDROP_WGSL,
            instanced2d: INSTANCED2D_WGSL,
            particles: PARTICLES_WGSL,
        };
        if eval.send(init).is_err() {
            controller.set_renderer_status(RendererStatus::Unavailable(
                "Failed to initialize WebGPU stage bridge.".to_string(),
            ));
            return;
        }

        loop {
            let Ok(msg) = eval.recv::<JsToRustMsg>().await else {
                break;
            };
            if !controller.is_active() {
                let _ = eval.send(DestroyPayload {
                    msg_type: "destroy",
                });
                break;
            }
            match msg {
                JsToRustMsg::Status { status, reason } => {
                    if status == "webgpu" {
                        controller.set_renderer_status(RendererStatus::WebGpu);
                    } else {
                        controller.set_renderer_status(RendererStatus::Unavailable(reason));
                        break;
                    }
                }
                JsToRustMsg::PauseToggle => {
                    controller.toggle_pause_dialog();
                }
                JsToRustMsg::Tick {
                    dt,
                    input,
                    reduced_motion,
                } => {
                    controller.set_reduced_motion(reduced_motion);
                    let step = controller.step(dt, &input);
                    let mut bursts = Vec::with_capacity(step.scene.particle_bursts.len() * 9);
                    for b in &step.scene.particle_bursts {
                        bursts.push(b.x);
                        bursts.push(b.y);
                        bursts.push(b.count as f32);
                        bursts.push(b.color[0]);
                        bursts.push(b.color[1]);
                        bursts.push(b.color[2]);
                        bursts.push(b.color[3]);
                        bursts.push(b.speed);
                        bursts.push(b.radius);
                    }
                    let (vw, vh) = controller.viewport();
                    let payload = FrameRenderPayload {
                        msg_type: "frame",
                        backdrop: step.scene.backdrop.to_f32_array(),
                        instances: RenderInstance::slice_as_f32(&step.scene.instances),
                        bursts,
                        cam: [
                            step.scene.cam_x,
                            step.scene.cam_y,
                            step.scene.cam_zoom,
                            vw,
                            vh,
                        ],
                    };
                    if eval.send(payload).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

pub fn sync_document_locale(locale: Locale, page_title: &str) {
    let title_json = serde_json::to_string(page_title).unwrap_or_else(|_| "\"WebGPU Arcade\"".to_string());
    let script = format!(
        "document.documentElement.lang = '{}'; document.title = {};",
        locale.code(),
        title_json
    );
    let _ = dioxus::document::eval(&script);
}

pub fn announce_sr(message: &str, debounce: bool) {
    if message.is_empty() {
        return;
    }
    let msg_json = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string());
    let debounce_flag = if debounce { "true" } else { "false" };
    let script = format!(
        r#"
(() => {{
  const el = document.getElementById('sr-announcer');
  if (!el) return;
  const now = performance.now();
  const prev = window.__ARCADE_LAST_ANNOUNCE_MS || 0;
  if ({debounce_flag} && now - prev < 1000) return;
  if ({debounce_flag}) window.__ARCADE_LAST_ANNOUNCE_MS = now;
  el.textContent = '';
  queueMicrotask(() => {{
    const target = document.getElementById('sr-announcer');
    if (target) target.textContent = {msg_json};
  }});
}})();
"#
    );
    let _ = dioxus::document::eval(&script);
}

pub async fn probe_webgpu_support() -> RendererStatus {
    let script = r#"
try {
  if (typeof navigator === 'undefined' || !('gpu' in navigator) || !navigator.gpu) {
    return { ok: false, reason: 'navigator.gpu is not available' };
  }
  const adapter = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
  if (!adapter) {
    return { ok: false, reason: 'No compatible WebGPU GPUAdapter found' };
  }
  return { ok: true, reason: '' };
} catch (e) {
  return { ok: false, reason: String(e && e.message ? e.message : e) };
}
"#;
    match dioxus::document::eval(script).join::<ProbeResult>().await {
        Ok(res) if res.ok => RendererStatus::WebGpu,
        Ok(res) => RendererStatus::Unavailable(res.reason),
        Err(_) => RendererStatus::Checking,
    }
}

pub fn open_native_dialog(dialog_id: &str, closedby_any: bool) {
    let id_json = serde_json::to_string(dialog_id).unwrap_or_else(|_| "\"arcade-dialog\"".to_string());
    let closed_any = if closedby_any { "true" } else { "false" };
    let script = format!(
        r#"
(() => {{
  const dialog = document.getElementById({id_json});
  if (!dialog) return;
  if ({closed_any}) {{
    dialog.setAttribute('closedby', 'any');
  }} else {{
    dialog.removeAttribute('closedby');
  }}
  if (!('closedBy' in HTMLDialogElement.prototype) && !dialog.dataset.closedbyFallbackBound) {{
    dialog.dataset.closedbyFallbackBound = '1';
    let pressedOutside = false;
    const isOutside = (e) => {{
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    }};
    dialog.addEventListener('pointerdown', (e) => {{
      pressedOutside = dialog.getAttribute('closedby') === 'any' && isOutside(e);
    }});
    dialog.addEventListener('pointerup', (e) => {{
      if (pressedOutside && dialog.getAttribute('closedby') === 'any' && isOutside(e)) {{
        dialog.close();
      }}
      pressedOutside = false;
    }});
  }}
  if (!dialog.open && typeof dialog.showModal === 'function') {{
    dialog.showModal();
  }}
  const autoTarget = dialog.querySelector('[autofocus]');
  if (autoTarget && typeof autoTarget.focus === 'function') {{
    autoTarget.focus();
  }}
}})();
"#
    );
    let _ = dioxus::document::eval(&script);
}

pub fn close_native_dialog(dialog_id: &str) {
    let id_json = serde_json::to_string(dialog_id).unwrap_or_else(|_| "\"arcade-dialog\"".to_string());
    let script = format!(
        r#"
(() => {{
  const dialog = document.getElementById({id_json});
  if (dialog && dialog.open && typeof dialog.close === 'function') {{
    dialog.close();
  }}
}})();
"#
    );
    let _ = dioxus::document::eval(&script);
}

pub const DIALOG_CLOSE_WATCHER_JS: &str = r#"
const dialog = document.getElementById('arcade-dialog');
if (!dialog) {
  return;
}
if (!dialog.dataset.closeWatcherBound) {
  dialog.dataset.closeWatcherBound = '1';
  dialog.addEventListener('close', () => {
    dioxus.send('closed');
  });
}
await new Promise(() => {});
"#;

pub fn set_browser_hash(hash: &str) {
    let hash_json = serde_json::to_string(hash).unwrap_or_else(|_| "\"#/\"".to_string());
    let script = format!(
        r#"
(() => {{
  if (typeof window === 'undefined' || !window.location) return;
  const target = {hash_json};
  if (window.location.hash !== target) {{
    window.location.hash = target;
  }}
}})();
"#
    );
    let _ = dioxus::document::eval(&script);
}

pub const HASH_WATCHER_JS: &str = r#"
if (typeof window !== 'undefined') {
  dioxus.send(window.location.hash || '#/');
  window.addEventListener('hashchange', () => {
    dioxus.send(window.location.hash || '#/');
  });
  await new Promise(() => {});
}
"#;
