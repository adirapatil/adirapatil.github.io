import type { RenderScene } from '../contracts';
import instancedShaderCode from './shaders/instanced2d.wgsl?raw';
import {
  INSTANCE_BYTE_STRIDE,
  INSTANCE_FLOAT_STRIDE,
  MAX_INSTANCES,
  SCENE_UNIFORM_BYTE_SIZE,
  SCENE_UNIFORM_FLOAT_COUNT,
  type ViewportSize,
} from './types';

export class InstancedPipeline {
  private readonly device: GPUDevice;
  private readonly uniformBuffer: GPUBuffer;
  private readonly instanceBuffer: GPUBuffer;
  private readonly pipeline: GPURenderPipeline;
  private readonly bindGroup: GPUBindGroup;
  private readonly uniformStaging = new Float32Array(SCENE_UNIFORM_FLOAT_COUNT);
  private readonly instanceStaging = new Float32Array(MAX_INSTANCES * INSTANCE_FLOAT_STRIDE);
  private instanceCount = 0;

  constructor(device: GPUDevice, format: GPUTextureFormat) {
    this.device = device;

    const module = device.createShaderModule({
      label: 'instanced2d-wgsl',
      code: instancedShaderCode,
    });

    this.uniformBuffer = device.createBuffer({
      label: 'instanced2d-uniforms',
      size: SCENE_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });

    this.instanceBuffer = device.createBuffer({
      label: 'instanced2d-instances',
      size: MAX_INSTANCES * INSTANCE_BYTE_STRIDE,
      usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
    });

    this.pipeline = device.createRenderPipeline({
      label: 'instanced2d-pipeline',
      layout: 'auto',
      vertex: {
        module,
        entryPoint: 'vs_main',
        buffers: [
          {
            arrayStride: INSTANCE_BYTE_STRIDE,
            stepMode: 'instance',
            attributes: [
              { shaderLocation: 0, offset: 0, format: 'float32x4' },
              { shaderLocation: 1, offset: 16, format: 'float32x4' },
              { shaderLocation: 2, offset: 32, format: 'float32x4' },
              { shaderLocation: 3, offset: 48, format: 'float32x4' },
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
                dstFactor: 'one-minus-src-alpha',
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

    this.bindGroup = device.createBindGroup({
      label: 'instanced2d-bind-group',
      layout: this.pipeline.getBindGroupLayout(0),
      entries: [
        {
          binding: 0,
          resource: { buffer: this.uniformBuffer },
        },
      ],
    });
  }

  public uploadScene(scene: RenderScene, viewport: ViewportSize): void {
    const u = this.uniformStaging;
    const vw = viewport.cssWidth > 1 ? viewport.cssWidth : scene.backdrop.viewportW;
    const vh = viewport.cssHeight > 1 ? viewport.cssHeight : scene.backdrop.viewportH;

    u[0] = scene.camX;
    u[1] = scene.camY;
    u[2] = Math.max(0.0001, scene.camZoom);
    u[3] = Math.max(1, vw);
    u[4] = Math.max(1, vh);
    u[5] = scene.backdrop.time;
    u[6] = scene.backdrop.reducedMotion;
    u[7] = 0;

    this.device.queue.writeBuffer(this.uniformBuffer, 0, u);

    const instances = scene.instances;
    const count = Math.min(instances.length, MAX_INSTANCES);
    this.instanceCount = count;

    if (count === 0) {
      return;
    }

    const buf = this.instanceStaging;
    for (let i = 0; i < count; i++) {
      const inst = instances[i];
      const base = i * INSTANCE_FLOAT_STRIDE;

      // @location(0) posScale: x, y, scaleX, scaleY
      buf[base + 0] = inst.x;
      buf[base + 1] = inst.y;
      buf[base + 2] = inst.scaleX;
      buf[base + 3] = inst.scaleY;

      // @location(1) meta: rotation, shape, param0, param1
      buf[base + 4] = inst.rotation;
      buf[base + 5] = inst.shape;
      buf[base + 6] = inst.param0;
      buf[base + 7] = inst.param1;

      // @location(2) color: r, g, b, a
      buf[base + 8] = inst.color[0];
      buf[base + 9] = inst.color[1];
      buf[base + 10] = inst.color[2];
      buf[base + 11] = inst.color[3];

      // @location(3) accent: r, g, b, a
      buf[base + 12] = inst.accentColor[0];
      buf[base + 13] = inst.accentColor[1];
      buf[base + 14] = inst.accentColor[2];
      buf[base + 15] = inst.accentColor[3];
    }

    this.device.queue.writeBuffer(
      this.instanceBuffer,
      0,
      buf.buffer,
      buf.byteOffset,
      count * INSTANCE_BYTE_STRIDE,
    );
  }

  public encodePass(pass: GPURenderPassEncoder): void {
    if (this.instanceCount <= 0) {
      return;
    }
    pass.setPipeline(this.pipeline);
    pass.setBindGroup(0, this.bindGroup);
    pass.setVertexBuffer(0, this.instanceBuffer);
    pass.draw(6, this.instanceCount, 0, 0);
  }

  public destroy(): void {
    this.uniformBuffer.destroy();
    this.instanceBuffer.destroy();
  }
}
