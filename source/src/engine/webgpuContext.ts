import type { WebGpuContextHandle } from './types';

export interface WebGpuInitCallbacks {
  onUncapturedError?: (error: GPUError) => void;
  onDeviceLost?: (info: GPUDeviceLostInfo) => void;
}

export interface AcquiredWebGpuDevice {
  adapter: GPUAdapter;
  device: GPUDevice;
  format: GPUTextureFormat;
  maxTextureDimension2D: number;
}

/**
 * Step 1: Acquire GPUAdapter & GPUDevice BEFORE touching canvas.getContext('webgpu').
 * Calling getContext('webgpu') permanently locks a <canvas> so getContext('2d') returns null.
 */
export async function acquireWebGpuDevice(): Promise<AcquiredWebGpuDevice | null> {
  if (typeof navigator === 'undefined' || !('gpu' in navigator) || !navigator.gpu) {
    return null;
  }

  try {
    const adapter = await navigator.gpu.requestAdapter({
      powerPreference: 'high-performance',
    });
    if (!adapter) {
      return null;
    }

    const device = await adapter.requestDevice();
    if (!device) {
      return null;
    }

    const format = navigator.gpu.getPreferredCanvasFormat();
    const maxTextureDimension2D =
      device.limits?.maxTextureDimension2D ??
      adapter.limits?.maxTextureDimension2D ??
      8192;

    return {
      adapter,
      device,
      format,
      maxTextureDimension2D,
    };
  } catch {
    return null;
  }
}

/**
 * Step 2: Configure the WebGPU canvas context only after adapter + device succeeded.
 */
export async function initWebGpuContext(
  canvas: HTMLCanvasElement,
  callbacks: WebGpuInitCallbacks = {},
): Promise<WebGpuContextHandle | null> {
  const acquired = await acquireWebGpuDevice();
  if (!acquired) {
    return null;
  }

  const { adapter, device, format, maxTextureDimension2D } = acquired;

  device.addEventListener('uncapturederror', (event) => {
    const gpuEvent = event as GPUUncapturedErrorEvent;
    callbacks.onUncapturedError?.(gpuEvent.error);
  });

  let preLostInfo: GPUDeviceLostInfo | null = null;
  void device.lost.then((info) => {
    preLostInfo = info;
    callbacks.onDeviceLost?.(info);
  });

  // Yield one microtask before locking <canvas> via getContext('webgpu')
  // so an already-settled device.lost fails over cleanly without locking the canvas.
  await Promise.resolve();
  if (preLostInfo !== null && (preLostInfo as GPUDeviceLostInfo).reason !== 'destroyed') {
    try {
      device.destroy();
    } catch {
      // Ignore destroy errors during failed init
    }
    return null;
  }

  let context: GPUCanvasContext | null = null;
  try {
    context = canvas.getContext('webgpu');
  } catch {
    context = null;
  }

  if (!context) {
    try {
      device.destroy();
    } catch {
      // Ignore destroy errors during failed init
    }
    return null;
  }

  try {
    context.configure({
      device,
      format,
      alphaMode: 'premultiplied',
    });
  } catch {
    try {
      device.destroy();
    } catch {
      // Ignore
    }
    return null;
  }

  return {
    adapter,
    device,
    context,
    format,
    maxTextureDimension2D,
  };
}

export function configureWebGpuCanvas(
  handle: WebGpuContextHandle,
  canvas: HTMLCanvasElement,
  pixelWidth: number,
  pixelHeight: number,
): { width: number; height: number } | null {
  const maxDim = Math.max(1, handle.maxTextureDimension2D);
  const clampedW = Math.max(1, Math.min(maxDim, Math.round(pixelWidth)));
  const clampedH = Math.max(1, Math.min(maxDim, Math.round(pixelHeight)));

  if (clampedW <= 0 || clampedH <= 0) {
    return null;
  }

  if (canvas.width !== clampedW) {
    canvas.width = clampedW;
  }
  if (canvas.height !== clampedH) {
    canvas.height = clampedH;
  }

  handle.context.configure({
    device: handle.device,
    format: handle.format,
    alphaMode: 'premultiplied',
  });

  return { width: clampedW, height: clampedH };
}

/**
 * Replaces a WebGPU-locked <canvas> DOM node inside its parent with a fresh <canvas>
 * so Canvas2DFallback can call getContext('2d') cleanly on device.lost.
 */
export function replaceLockedCanvas(oldCanvas: HTMLCanvasElement): HTMLCanvasElement {
  const fresh = oldCanvas.ownerDocument.createElement('canvas');
  if (oldCanvas.id) {
    fresh.id = oldCanvas.id;
  }
  fresh.className = oldCanvas.className;
  fresh.tabIndex = oldCanvas.tabIndex;

  const preservedAttrs = ['aria-label', 'aria-labelledby', 'aria-describedby', 'role', 'title'];
  for (const attr of preservedAttrs) {
    const val = oldCanvas.getAttribute(attr);
    if (val !== null) {
      fresh.setAttribute(attr, val);
    }
  }

  for (const [key, val] of Object.entries(oldCanvas.dataset)) {
    if (val !== undefined) {
      fresh.dataset[key] = val;
    }
  }

  if (oldCanvas.style.cssText) {
    fresh.style.cssText = oldCanvas.style.cssText;
  }

  fresh.width = Math.max(1, oldCanvas.width || 1);
  fresh.height = Math.max(1, oldCanvas.height || 1);

  if (oldCanvas.parentNode) {
    oldCanvas.parentNode.replaceChild(fresh, oldCanvas);
  }

  return fresh;
}
