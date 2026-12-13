import type { BackdropUniforms } from '../contracts';
import backdropShaderCode from './shaders/backdrop.wgsl?raw';
import {
  BACKDROP_UNIFORM_BYTE_SIZE,
  BACKDROP_UNIFORM_FLOAT_COUNT,
  type ViewportSize,
} from './types';

export class BackdropPipeline {
  private readonly device: GPUDevice;
  private readonly uniformBuffer: GPUBuffer;
  private readonly pipeline: GPURenderPipeline;
  private readonly bindGroup: GPUBindGroup;
  private readonly uniformStaging = new Float32Array(BACKDROP_UNIFORM_FLOAT_COUNT);

  constructor(device: GPUDevice, format: GPUTextureFormat) {
    this.device = device;

    const module = device.createShaderModule({
      label: 'backdrop-wgsl',
      code: backdropShaderCode,
    });

    this.uniformBuffer = device.createBuffer({
      label: 'backdrop-uniforms',
      size: BACKDROP_UNIFORM_BYTE_SIZE,
      usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });

    this.pipeline = device.createRenderPipeline({
      label: 'backdrop-pipeline',
      layout: 'auto',
      vertex: {
        module,
        entryPoint: 'vs_main',
      },
      fragment: {
        module,
        entryPoint: 'fs_main',
        targets: [{ format }],
      },
      primitive: {
        topology: 'triangle-list',
      },
    });

    this.bindGroup = device.createBindGroup({
      label: 'backdrop-bind-group',
      layout: this.pipeline.getBindGroupLayout(0),
      entries: [
        {
          binding: 0,
          resource: { buffer: this.uniformBuffer },
        },
      ],
    });
  }

  public updateUniforms(backdrop: BackdropUniforms, viewport: ViewportSize): void {
    const u = this.uniformStaging;
    const vw = viewport.cssWidth > 1 ? viewport.cssWidth : backdrop.viewportW;
    const vh = viewport.cssHeight > 1 ? viewport.cssHeight : backdrop.viewportH;

    // u0: (theme, time, camX, camY)
    u[0] = backdrop.theme;
    u[1] = backdrop.time;
    u[2] = backdrop.camX;
    u[3] = backdrop.camY;

    // u1: (camZoom, worldW, worldH, viewportW)
    u[4] = Math.max(0.0001, backdrop.camZoom);
    u[5] = Math.max(1, backdrop.worldW);
    u[6] = Math.max(1, backdrop.worldH);
    u[7] = Math.max(1, vw);

    // u2: (viewportH, holeX, holeY, holeRadius)
    u[8] = Math.max(1, vh);
    u[9] = backdrop.holeX;
    u[10] = backdrop.holeY;
    u[11] = backdrop.holeRadius;

    // u3: (flashNegative, flashPositive, reducedMotion, _pad)
    u[12] = backdrop.flashNegative;
    u[13] = backdrop.flashPositive;
    u[14] = backdrop.reducedMotion;
    u[15] = 0;

    this.device.queue.writeBuffer(this.uniformBuffer, 0, u);
  }

  public encodePass(pass: GPURenderPassEncoder): void {
    pass.setPipeline(this.pipeline);
    pass.setBindGroup(0, this.bindGroup);
    pass.draw(3, 1, 0, 0);
  }

  public destroy(): void {
    this.uniformBuffer.destroy();
  }
}
