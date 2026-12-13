import type { IRenderer, RendererMode, RenderScene } from '../contracts';
import { BackdropPipeline } from './backdropPipeline';
import { Canvas2DFallback } from './canvas2dFallback';
import { ComputeParticlesPipeline } from './computeParticles';
import { InstancedPipeline } from './instancedPipeline';
import type { RenderBackend, ViewportSize, WebGpuContextHandle } from './types';
import {
  configureWebGpuCanvas,
  initWebGpuContext,
  replaceLockedCanvas,
} from './webgpuContext';

class WebGpuBackend implements RenderBackend {
  public readonly mode: RendererMode = 'webgpu';

  private readonly handle: WebGpuContextHandle;
  private readonly canvas: HTMLCanvasElement;
  private readonly backdropPipeline: BackdropPipeline;
  private readonly instancedPipeline: InstancedPipeline;
  private readonly particlesPipeline: ComputeParticlesPipeline;
  private configuredW = 0;
  private configuredH = 0;

  constructor(handle: WebGpuContextHandle, canvas: HTMLCanvasElement) {
    this.handle = handle;
    this.canvas = canvas;
    this.backdropPipeline = new BackdropPipeline(handle.device, handle.format);
    this.instancedPipeline = new InstancedPipeline(handle.device, handle.format);
    this.particlesPipeline = new ComputeParticlesPipeline(handle.device, handle.format);
  }

  public resize(viewport: ViewportSize): void {
    const sized = configureWebGpuCanvas(
      this.handle,
      this.canvas,
      viewport.pixelWidth,
      viewport.pixelHeight,
    );
    if (sized) {
      this.configuredW = sized.width;
      this.configuredH = sized.height;
    }
  }

  public render(scene: RenderScene, dt: number, viewport: ViewportSize): void {
    const maxDim = Math.max(1, this.handle.maxTextureDimension2D);
    const targetW = Math.max(1, Math.min(maxDim, Math.round(viewport.pixelWidth)));
    const targetH = Math.max(1, Math.min(maxDim, Math.round(viewport.pixelHeight)));

    if (
      this.canvas.width !== targetW ||
      this.canvas.height !== targetH ||
      this.configuredW !== targetW ||
      this.configuredH !== targetH
    ) {
      this.resize(viewport);
    }

    let currentTexture: GPUTexture;
    try {
      currentTexture = this.handle.context.getCurrentTexture();
    } catch {
      return;
    }

    this.backdropPipeline.updateUniforms(scene.backdrop, viewport);
    this.instancedPipeline.uploadScene(scene, viewport);
    this.particlesPipeline.uploadAndIngest(scene, dt, viewport);

    const view = currentTexture.createView();
    const encoder = this.handle.device.createCommandEncoder({
      label: 'arcade-frame-encoder',
    });

    this.particlesPipeline.encodeCompute(encoder);

    const pass = encoder.beginRenderPass({
      label: 'arcade-main-render-pass',
      colorAttachments: [
        {
          view,
          clearValue: { r: 0.04, g: 0.06, b: 0.11, a: 1.0 },
          loadOp: 'clear',
          storeOp: 'store',
        },
      ],
    });

    this.backdropPipeline.encodePass(pass);
    this.instancedPipeline.encodePass(pass);
    this.particlesPipeline.encodeRenderPass(pass);
    pass.end();

    this.handle.device.queue.submit([encoder.finish()]);
  }

  public destroy(): void {
    this.backdropPipeline.destroy();
    this.instancedPipeline.destroy();
    this.particlesPipeline.destroy();
    try {
      this.handle.device.destroy();
    } catch {
      // Ignore device destroy errors
    }
  }
}

class ArcadeRenderer implements IRenderer {
  private activeCanvas: HTMLCanvasElement;
  private readonly overlayCanvas: HTMLCanvasElement;
  private readonly overlayCtx: CanvasRenderingContext2D | null;
  private backend: RenderBackend;
  private viewport: ViewportSize;
  private readonly modeListeners = new Set<(mode: RendererMode, canvas: HTMLCanvasElement) => void>();
  private destroyed = false;

  constructor(
    canvas: HTMLCanvasElement,
    overlayCanvas: HTMLCanvasElement,
    backend: RenderBackend,
    initialViewport: ViewportSize,
  ) {
    this.activeCanvas = canvas;
    this.overlayCanvas = overlayCanvas;
    this.overlayCtx = overlayCanvas.getContext('2d');
    this.backend = backend;
    this.viewport = { ...initialViewport };
    this.resize(
      initialViewport.cssWidth,
      initialViewport.cssHeight,
      initialViewport.pixelWidth,
      initialViewport.pixelHeight,
    );
  }

  public getMode(): RendererMode {
    return this.backend.mode;
  }

  public getCanvas(): HTMLCanvasElement {
    return this.activeCanvas;
  }

  public resize(
    cssWidth: number,
    cssHeight: number,
    pixelWidth: number,
    pixelHeight: number,
  ): void {
    if (this.destroyed) {
      return;
    }

    const safeCssW = Math.max(1, Math.round(cssWidth));
    const safeCssH = Math.max(1, Math.round(cssHeight));
    const safePxW = Math.max(1, Math.round(pixelWidth));
    const safePxH = Math.max(1, Math.round(pixelHeight));

    this.viewport = {
      cssWidth: safeCssW,
      cssHeight: safeCssH,
      pixelWidth: safePxW,
      pixelHeight: safePxH,
    };

    if (this.overlayCanvas.width !== safePxW) {
      this.overlayCanvas.width = safePxW;
    }
    if (this.overlayCanvas.height !== safePxH) {
      this.overlayCanvas.height = safePxH;
    }

    this.backend.resize(this.viewport);
  }

  public render(scene: RenderScene, dt: number): void {
    if (this.destroyed) {
      return;
    }

    this.backend.render(scene, dt, this.viewport);
    this.renderFloatingTextOverlay(scene);
  }

  public onModeChange(
    cb: (mode: RendererMode, canvas: HTMLCanvasElement) => void,
  ): () => void {
    this.modeListeners.add(cb);
    return () => {
      this.modeListeners.delete(cb);
    };
  }

  public handleDeviceLost(info: GPUDeviceLostInfo): void {
    if (this.destroyed || info.reason === 'destroyed') {
      return;
    }
    if (this.backend.mode === 'canvas2d') {
      return;
    }

    console.warn('[WebGPU device lost] Swapping to Canvas2D fallback:', info.message);
    this.backend.destroy();

    const freshCanvas = replaceLockedCanvas(this.activeCanvas);
    this.activeCanvas = freshCanvas;

    const fallback = new Canvas2DFallback(freshCanvas);
    fallback.resize(this.viewport);
    this.backend = fallback;

    for (const listener of this.modeListeners) {
      listener('canvas2d', freshCanvas);
    }
  }

  public destroy(): void {
    if (this.destroyed) {
      return;
    }
    this.destroyed = true;
    this.modeListeners.clear();
    this.backend.destroy();
    if (this.overlayCtx) {
      if (typeof this.overlayCtx.setTransform === 'function') {
        this.overlayCtx.setTransform(1, 0, 0, 1, 0, 0);
      }
      if (typeof this.overlayCtx.clearRect === 'function') {
        this.overlayCtx.clearRect(0, 0, this.overlayCanvas.width, this.overlayCanvas.height);
      }
    }
  }

  private renderFloatingTextOverlay(scene: RenderScene): void {
    const ctx = this.overlayCtx;
    if (!ctx || typeof ctx.clearRect !== 'function' || typeof ctx.setTransform !== 'function') {
      return;
    }

    const cssW = this.viewport.cssWidth;
    const cssH = this.viewport.cssHeight;
    const pxW = this.viewport.pixelWidth;
    const pxH = this.viewport.pixelHeight;

    if (this.overlayCanvas.width !== pxW) this.overlayCanvas.width = pxW;
    if (this.overlayCanvas.height !== pxH) this.overlayCanvas.height = pxH;

    const dprX = pxW / Math.max(1, cssW);
    const dprY = pxH / Math.max(1, cssH);

    ctx.save();
    ctx.setTransform(dprX, 0, 0, dprY, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);

    const texts = scene.floatingTexts;
    if (texts.length === 0) {
      ctx.restore();
      return;
    }

    const zoom = Math.max(0.0001, scene.camZoom);
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.lineJoin = 'round';

    for (let i = 0; i < texts.length; i++) {
      const ft = texts[i];
      if (!ft.text || ft.alpha <= 0.01) {
        continue;
      }

      // Canonical World -> Screen CSS px projection
      const screenX = (ft.x - scene.camX) * zoom + cssW * 0.5;
      const screenY = (ft.y - scene.camY) * zoom + cssH * 0.5;

      if (
        screenX < -200 ||
        screenX > cssW + 200 ||
        screenY < -100 ||
        screenY > cssH + 100
      ) {
        continue;
      }

      const fontSize = Math.max(11, Math.round(15 * (ft.scale || 1)));
      ctx.globalAlpha = Math.max(0, Math.min(1, ft.alpha));
      ctx.font = `700 ${fontSize}px system-ui, -apple-system, "Noto Sans Devanagari", "Segoe UI", sans-serif`;
      ctx.lineWidth = Math.max(3, fontSize * 0.22);
      ctx.strokeStyle = 'rgba(7, 11, 22, 0.88)';
      ctx.strokeText(ft.text, screenX, screenY);
      ctx.fillStyle = ft.color || '#f8fafc';
      ctx.fillText(ft.text, screenX, screenY);
    }

    ctx.restore();
  }
}

function measureInitialViewport(canvas: HTMLCanvasElement): ViewportSize {
  const rect = canvas.getBoundingClientRect();
  const dpr = typeof window !== 'undefined' ? Math.min(window.devicePixelRatio || 1, 2) : 1;
  const cssWidth = Math.max(1, Math.round(rect.width || canvas.clientWidth || 800));
  const cssHeight = Math.max(1, Math.round(rect.height || canvas.clientHeight || 600));
  return {
    cssWidth,
    cssHeight,
    pixelWidth: Math.max(1, Math.round(cssWidth * dpr)),
    pixelHeight: Math.max(1, Math.round(cssHeight * dpr)),
  };
}

export async function createArcadeRenderer(
  canvas: HTMLCanvasElement,
  overlayCanvas: HTMLCanvasElement,
): Promise<IRenderer> {
  const initialViewport = measureInitialViewport(canvas);
  let rendererRef: ArcadeRenderer | null = null;
  let earlyLostInfo: GPUDeviceLostInfo | null = null;

  const gpuHandle = await initWebGpuContext(canvas, {
    onUncapturedError: (error) => {
      console.warn('[WebGPU uncapturederror]', error?.message ?? error);
    },
    onDeviceLost: (info) => {
      if (rendererRef) {
        rendererRef.handleDeviceLost(info);
      } else {
        earlyLostInfo = info;
      }
    },
  });

  if (gpuHandle) {
    if (earlyLostInfo !== null && (earlyLostInfo as GPUDeviceLostInfo).reason !== 'destroyed') {
      try {
        gpuHandle.device.destroy();
      } catch {
        // Ignore
      }
      const freshCanvas = replaceLockedCanvas(canvas);
      const fallback = new Canvas2DFallback(freshCanvas);
      rendererRef = new ArcadeRenderer(freshCanvas, overlayCanvas, fallback, initialViewport);
      return rendererRef;
    }

    try {
      const gpuBackend = new WebGpuBackend(gpuHandle, canvas);
      rendererRef = new ArcadeRenderer(canvas, overlayCanvas, gpuBackend, initialViewport);
      if (earlyLostInfo !== null) {
        rendererRef.handleDeviceLost(earlyLostInfo);
      }
      return rendererRef;
    } catch (err) {
      console.warn('[WebGPU pipeline init failed] Falling back to Canvas2D:', err);
      try {
        gpuHandle.device.destroy();
      } catch {
        // Ignore
      }
      const freshCanvas = replaceLockedCanvas(canvas);
      const fallback = new Canvas2DFallback(freshCanvas);
      rendererRef = new ArcadeRenderer(freshCanvas, overlayCanvas, fallback, initialViewport);
      return rendererRef;
    }
  }

  const fallback = new Canvas2DFallback(canvas);
  rendererRef = new ArcadeRenderer(canvas, overlayCanvas, fallback, initialViewport);
  return rendererRef;
}
