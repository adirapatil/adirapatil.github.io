import type { ParticleBurst, RenderScene } from '../contracts';
import particlesShaderCode from './shaders/particles.wgsl?raw';
import {
  MAX_GPU_PARTICLES,
  PARTICLE_BYTE_STRIDE,
  PARTICLE_FLOAT_STRIDE,
  PARTICLE_WORKGROUP_SIZE,
  type ViewportSize,
} from './types';

const PARTICLE_UNIFORM_FLOAT_COUNT = 12; // 3 x vec4<f32>
const PARTICLE_UNIFORM_BYTE_SIZE = PARTICLE_UNIFORM_FLOAT_COUNT * 4;

export class ComputeParticlesPipeline {
  private readonly device: GPUDevice;
  private readonly uniformBuffer: GPUBuffer;
  private readonly particleBuffer: GPUBuffer;
  private readonly computePipeline: GPUComputePipeline;
  private readonly renderPipeline: GPURenderPipeline;
  private readonly computeBindGroup: GPUBindGroup;
  private readonly renderBindGroup: GPUBindGroup;

  private readonly uniformStaging = new Float32Array(PARTICLE_UNIFORM_FLOAT_COUNT);
  private readonly emitStaging = new Float32Array(MAX_GPU_PARTICLES * PARTICLE_FLOAT_STRIDE);

  private writeCursor = 0;
  private rngState = 0x9e3779b9;
  private hasEmitted = false;

  constructor(device: GPUDevice, format: GPUTextureFormat) {
    this.device = device;

    const module = device.createShaderModule({
      label: 'particles-wgsl',
      code: particlesShaderCode,
    });

    this.uniformBuffer = device.createBuffer({
      label: 'particles-uniforms',
      size: PARTICLE_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });

    this.particleBuffer = device.createBuffer({
      label: 'particles-storage-vertex',
      size: MAX_GPU_PARTICLES * PARTICLE_BYTE_STRIDE,
      usage: GPUBufferUsage.STORAGE | GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });

    this.computePipeline = device.createComputePipeline({
      label: 'particles-compute-pipeline',
      layout: 'auto',
      compute: {
        module,
        entryPoint: 'cs_main',
      },
    });

    this.renderPipeline = device.createRenderPipeline({
      label: 'particles-render-pipeline',
      layout: 'auto',
      vertex: {
        module,
        entryPoint: 'vs_main',
        buffers: [
          {
            arrayStride: PARTICLE_BYTE_STRIDE,
            stepMode: 'instance',
            attributes: [
              { shaderLocation: 0, offset: 0, format: 'float32x4' },
              { shaderLocation: 1, offset: 16, format: 'float32x4' },
              { shaderLocation: 2, offset: 32, format: 'float32x4' },
            ],
          },
        ],
      },
      fragment: {
        module,
        entryPoint: 'fs_main',
        targets: [
          {
            format,
            blend: {
              color: {
                srcFactor: 'one',
                dstFactor: 'one',
                operation: 'add',
              },
              alpha: {
                srcFactor: 'one',
                dstFactor: 'one-minus-src-alpha',
                operation: 'add',
              },
            },
          },
        ],
      },
      primitive: {
        topology: 'triangle-list',
      },
    });

    this.computeBindGroup = device.createBindGroup({
      label: 'particles-compute-bind-group',
      layout: this.computePipeline.getBindGroupLayout(0),
      entries: [
        { binding: 0, resource: { buffer: this.uniformBuffer } },
        { binding: 1, resource: { buffer: this.particleBuffer } },
      ],
    });

    this.renderBindGroup = device.createBindGroup({
      label: 'particles-render-bind-group',
      layout: this.renderPipeline.getBindGroupLayout(0),
      entries: [
        { binding: 0, resource: { buffer: this.uniformBuffer } },
      ],
    });
  }

  private nextRand(): number {
    let x = this.rngState;
    x ^= x << 13;
    x ^= x >>> 17;
    x ^= x << 5;
    this.rngState = x >>> 0;
    return (this.rngState & 0xffffff) / 0x1000000;
  }

  public uploadAndIngest(scene: RenderScene, dt: number, viewport: ViewportSize): void {
    const reduced = scene.backdrop.reducedMotion >= 0.5;
    const vw = viewport.cssWidth > 1 ? viewport.cssWidth : scene.backdrop.viewportW;
    const vh = viewport.cssHeight > 1 ? viewport.cssHeight : scene.backdrop.viewportH;

    const u = this.uniformStaging;
    u[0] = scene.camX;
    u[1] = scene.camY;
    u[2] = Math.max(0.0001, scene.camZoom);
    u[3] = Math.max(1, vw);
    u[4] = Math.max(1, vh);
    u[5] = scene.backdrop.time;
    u[6] = scene.backdrop.reducedMotion;
    u[7] = Math.max(0, Math.min(0.05, dt));
    u[8] = reduced ? 4.8 : 2.6; // velocity damping
    u[9] = MAX_GPU_PARTICLES;
    u[10] = 0;
    u[11] = 0;

    this.device.queue.writeBuffer(this.uniformBuffer, 0, u);

    if (scene.particleBursts.length > 0) {
      this.ingestBursts(scene.particleBursts, reduced);
    }
  }

  private ingestBursts(bursts: ParticleBurst[], reducedMotion: boolean): void {
    const countScale = reducedMotion ? 0.25 : 1.0;
    const speedScale = reducedMotion ? 0.25 : 1.0;

    let totalToWrite = 0;
    const startCursor = this.writeCursor;

    for (let b = 0; b < bursts.length; b++) {
      const burst = bursts[b];
      if (burst.count <= 0) continue;

      const count = Math.max(1, Math.min(256, Math.round(burst.count * countScale)));
      for (let i = 0; i < count; i++) {
        if (totalToWrite >= MAX_GPU_PARTICLES) break;

        const slot = (startCursor + totalToWrite) % MAX_GPU_PARTICLES;
        const base = slot * PARTICLE_FLOAT_STRIDE;

        const angle = (i / count) * Math.PI * 2 + (this.nextRand() - 0.5) * 0.7;
        const speed = burst.speed * speedScale * (0.45 + this.nextRand() * 0.85);
        const maxLife = reducedMotion
          ? 0.28 + this.nextRand() * 0.2
          : 0.42 + this.nextRand() * 0.48;
        const size = Math.max(1.5, burst.radius * (0.65 + this.nextRand() * 0.7));

        // posVel: x, y, vx, vy
        this.emitStaging[base + 0] = burst.x + Math.cos(angle) * 2.0;
        this.emitStaging[base + 1] = burst.y + Math.sin(angle) * 2.0;
        this.emitStaging[base + 2] = Math.cos(angle) * speed;
        this.emitStaging[base + 3] = Math.sin(angle) * speed;

        // lifeSize: life, maxLife, size, _pad
        this.emitStaging[base + 4] = maxLife;
        this.emitStaging[base + 5] = maxLife;
        this.emitStaging[base + 6] = size;
        this.emitStaging[base + 7] = 0;

        // color: r, g, b, a
        this.emitStaging[base + 8] = burst.color[0];
        this.emitStaging[base + 9] = burst.color[1];
        this.emitStaging[base + 10] = burst.color[2];
        this.emitStaging[base + 11] = burst.color[3];

        totalToWrite++;
      }
      if (totalToWrite >= MAX_GPU_PARTICLES) break;
    }

    if (totalToWrite === 0) {
      return;
    }

    this.hasEmitted = true;
    const endCursor = (startCursor + totalToWrite) % MAX_GPU_PARTICLES;

    if (startCursor + totalToWrite <= MAX_GPU_PARTICLES) {
      this.device.queue.writeBuffer(
        this.particleBuffer,
        startCursor * PARTICLE_BYTE_STRIDE,
        this.emitStaging.buffer,
        this.emitStaging.byteOffset + startCursor * PARTICLE_BYTE_STRIDE,
        totalToWrite * PARTICLE_BYTE_STRIDE,
      );
    } else {
      const firstChunk = MAX_GPU_PARTICLES - startCursor;
      const secondChunk = totalToWrite - firstChunk;
      this.device.queue.writeBuffer(
        this.particleBuffer,
        startCursor * PARTICLE_BYTE_STRIDE,
        this.emitStaging.buffer,
        this.emitStaging.byteOffset + startCursor * PARTICLE_BYTE_STRIDE,
        firstChunk * PARTICLE_BYTE_STRIDE,
      );
      if (secondChunk > 0) {
        this.device.queue.writeBuffer(
          this.particleBuffer,
          0,
          this.emitStaging.buffer,
          this.emitStaging.byteOffset,
          secondChunk * PARTICLE_BYTE_STRIDE,
        );
      }
    }

    this.writeCursor = endCursor;
  }

  public encodeCompute(encoder: GPUCommandEncoder): void {
    if (!this.hasEmitted) {
      return;
    }
    const pass = encoder.beginComputePass({ label: 'particles-compute-pass' });
    pass.setPipeline(this.computePipeline);
    pass.setBindGroup(0, this.computeBindGroup);
    pass.dispatchWorkgroups(Math.ceil(MAX_GPU_PARTICLES / PARTICLE_WORKGROUP_SIZE));
    pass.end();
  }

  public encodeRenderPass(pass: GPURenderPassEncoder): void {
    if (!this.hasEmitted) {
      return;
    }
    pass.setPipeline(this.renderPipeline);
    pass.setBindGroup(0, this.renderBindGroup);
    pass.setVertexBuffer(0, this.particleBuffer);
    pass.draw(6, MAX_GPU_PARTICLES, 0, 0);
  }

  public destroy(): void {
    this.uniformBuffer.destroy();
    this.particleBuffer.destroy();
  }
}
