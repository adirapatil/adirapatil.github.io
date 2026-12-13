import type { RenderScene, RendererMode } from '../contracts';

export const MAX_INSTANCES = 4096;
export const INSTANCE_FLOAT_STRIDE = 16; // 4 x vec4<f32>
export const INSTANCE_BYTE_STRIDE = INSTANCE_FLOAT_STRIDE * 4; // 64 bytes

export const BACKDROP_UNIFORM_FLOAT_COUNT = 16; // 4 x vec4<f32>
export const BACKDROP_UNIFORM_BYTE_SIZE = BACKDROP_UNIFORM_FLOAT_COUNT * 4; // 64 bytes

export const SCENE_UNIFORM_FLOAT_COUNT = 8; // 2 x vec4<f32>
export const SCENE_UNIFORM_BYTE_SIZE = SCENE_UNIFORM_FLOAT_COUNT * 4; // 32 bytes

export const MAX_GPU_PARTICLES = 2048;
export const PARTICLE_FLOAT_STRIDE = 12; // 3 x vec4<f32>: posVel, lifeSize, color
export const PARTICLE_BYTE_STRIDE = PARTICLE_FLOAT_STRIDE * 4; // 48 bytes
export const PARTICLE_WORKGROUP_SIZE = 64;

export const MAX_CPU_PARTICLES = 512;

export interface ViewportSize {
  cssWidth: number;
  cssHeight: number;
  pixelWidth: number;
  pixelHeight: number;
}

export interface WebGpuContextHandle {
  adapter: GPUAdapter;
  device: GPUDevice;
  context: GPUCanvasContext;
  format: GPUTextureFormat;
  maxTextureDimension2D: number;
}

export interface RenderBackend {
  readonly mode: RendererMode;
  resize(viewport: ViewportSize): void;
  render(scene: RenderScene, dt: number, viewport: ViewportSize): void;
  destroy(): void;
}
