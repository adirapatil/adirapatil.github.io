import { describe, expect, it } from 'vitest';
import type { GameFrameSnapshot, IGameModule, InputState, RenderScene } from '../../src/contracts';
import { createArcadeRenderer } from '../../src/engine/renderer';
import { MAX_INSTANCES } from '../../src/engine/types';
import { createGameById, GAME_IDS } from '../../src/games/registry';
import { setLocale } from '../../src/i18n';
import { GameShellView } from '../../src/ui/gameShellView';

type GameWithMetrics = IGameModule & {
  getWorldMetrics?: () => {
    playerX: number;
    playerY: number;
    nearestPositive?: { x: number; y: number };
    nearestNegative?: { x: number; y: number };
  };
};

function makeInput(opts: Partial<InputState> = {}): InputState {
  return {
    moveX: 0,
    moveY: 0,
    pointerActive: false,
    pointerDown: false,
    pointerNormX: 0.5,
    pointerNormY: 0.5,
    viewportW: 800,
    viewportH: 600,
    actionPressed: false,
    actionJustPressed: false,
    ...opts,
  };
}

function steer(px: number, py: number, target?: { x: number; y: number }): [number, number] {
  if (!target) return [0, 0];
  const dx = target.x - px;
  const dy = target.y - py;
  const d = Math.hypot(dx, dy);
  return d < 1e-4 ? [0, 0] : [dx / d, dy / d];
}

function assertSceneFinite(scene: RenderScene): void {
  expect(Number.isFinite(scene.camX)).toBe(true);
  expect(Number.isFinite(scene.camY)).toBe(true);
  expect(Number.isFinite(scene.camZoom)).toBe(true);
  expect(scene.camZoom).toBeGreaterThan(0);
  expect(Number.isFinite(scene.backdrop.holeX)).toBe(true);
  expect(Number.isFinite(scene.backdrop.holeY)).toBe(true);
  expect(Number.isFinite(scene.backdrop.holeRadius)).toBe(true);
  expect(scene.instances.length).toBeLessThanOrEqual(MAX_INSTANCES);

  for (const inst of scene.instances) {
    expect(Number.isFinite(inst.x)).toBe(true);
    expect(Number.isFinite(inst.y)).toBe(true);
    expect(Number.isFinite(inst.scaleX)).toBe(true);
    expect(Number.isFinite(inst.scaleY)).toBe(true);
    expect(Number.isFinite(inst.rotation)).toBe(true);
  }
}

describe('Gate 2 Challenger Stress & Boundary Probes', () => {
  it.each(GAME_IDS)(
    '%s survives 10,000+ steps of negative hazard and positive streak stress without NaN, death, or starvation',
    (gameId) => {
      const game = createGameById(gameId) as GameWithMetrics;
      game.init('en');

      // Sustained negative collision stress (< -500)
      game.reset(game.defaultMode, 101);
      let minScore = 0;
      for (let step = 0; step < 10_200; step++) {
        const m = game.getWorldMetrics!();
        const [mx, my] = steer(m.playerX, m.playerY, m.nearestNegative);
        const dt = step % 3 === 0 ? 1 / 60 : step % 3 === 1 ? 0.1 : 0;
        const snap = game.update(
          dt,
          makeInput({ moveX: mx, moveY: my, actionPressed: true, actionJustPressed: step % 60 === 0 }),
          true,
        );
        expect(Number.isFinite(snap.score)).toBe(true);
        expect(snap.roundFinished).toBeUndefined();
        minScore = Math.min(minScore, snap.score);
        if (step % 100 === 0) {
          assertSceneFinite(game.getRenderScene());
        }
      }
      expect(minScore).toBeLessThan(-500);

      // Sustained positive streak + wave respawn non-starvation check
      game.reset(game.defaultMode, 202);
      let maxScore = 0;
      let noTargetStreak = 0;
      let maxNoTargetStreak = 0;
      for (let step = 0; step < 10_200; step++) {
        const m = game.getWorldMetrics!();
        if (!m.nearestPositive) {
          noTargetStreak++;
          maxNoTargetStreak = Math.max(maxNoTargetStreak, noTargetStreak);
        } else {
          noTargetStreak = 0;
        }
        const [mx, my] = steer(m.playerX, m.playerY, m.nearestPositive);
        const dt = step % 5 === 0 ? 0.1 : step % 5 === 1 ? 0 : 1 / 60;
        const snap = game.update(
          dt,
          makeInput({ moveX: mx, moveY: my, actionPressed: true, actionJustPressed: step % 45 === 0 }),
          true,
        );
        expect(Number.isFinite(snap.score)).toBe(true);
        expect(snap.roundFinished).toBeUndefined();
        maxScore = Math.max(maxScore, snap.score);
        if (step % 100 === 0) {
          assertSceneFinite(game.getRenderScene());
        }
      }
      expect(maxScore).toBeGreaterThan(500);
      expect(maxNoTargetStreak).toBeLessThan(30);

      game.destroy();
    },
  );

  it('unprojects pointer coordinates reliably across mobile, iPad, and desktop aspect ratios', () => {
    const viewports: Array<[number, number]> = [
      [320, 568],
      [390, 844],
      [820, 1180],
      [1440, 900],
      [2560, 1440],
    ];

    for (const [vw, vh] of viewports) {
      for (const gameId of GAME_IDS) {
        const game = createGameById(gameId);
        game.init('en');
        game.reset(game.defaultMode, 42);
        game.update(1 / 60, makeInput({ viewportW: vw, viewportH: vh }), false);
        const start = game.getRenderScene().backdrop;

        for (let k = 0; k < 20; k++) {
          game.update(
            1 / 60,
            makeInput({
              pointerActive: true,
              pointerDown: true,
              pointerNormX: 0.9,
              pointerNormY: 0.1,
              viewportW: vw,
              viewportH: vh,
            }),
            false,
          );
        }

        const end = game.getRenderScene().backdrop;
        expect(end.holeX, `${gameId} @ ${vw}x${vh} +X`).toBeGreaterThan(start.holeX);
        expect(end.holeY, `${gameId} @ ${vw}x${vh} -Y`).toBeLessThan(start.holeY);
        game.destroy();
      }
    }
  });

  it('handles navigator.gpu=undefined, 0x0 resize, and runtime device.lost canvas swap cleanly', async () => {
    const originalGpu = (navigator as unknown as { gpu?: unknown }).gpu;
    const originalGpuBufferUsage = (globalThis as unknown as { GPUBufferUsage?: unknown }).GPUBufferUsage;
    const origGetContext = HTMLCanvasElement.prototype.getContext;

    try {
      (globalThis as unknown as { GPUBufferUsage: Record<string, number> }).GPUBufferUsage = {
        COPY_DST: 8,
        VERTEX: 32,
        UNIFORM: 64,
        STORAGE: 128,
      };
      const locked = new WeakSet<HTMLCanvasElement>();
      const noop = () => {};
      const mockCtx2d = {
        save: noop, restore: noop, setTransform: noop, clearRect: noop,
        translate: noop, scale: noop, rotate: noop, fillRect: noop, strokeRect: noop,
        beginPath: noop, closePath: noop, moveTo: noop, lineTo: noop,
        arc: noop, arcTo: noop, rect: noop, ellipse: noop, fill: noop, stroke: noop,
        setLineDash: noop, strokeText: noop, fillText: noop,
        createLinearGradient: () => ({ addColorStop: noop }),
        createRadialGradient: () => ({ addColorStop: noop }),
      };

      let allowWebGpuCtx = false;
      (HTMLCanvasElement.prototype as unknown as { getContext: (type: string) => unknown }).getContext = function (
        this: HTMLCanvasElement,
        type: string,
      ) {
        if (type === 'webgpu') {
          if (!allowWebGpuCtx) return null;
          locked.add(this);
          return { configure: noop, getCurrentTexture: () => ({ createView: () => ({}) }) };
        }
        if (type === '2d') {
          return locked.has(this) ? null : mockCtx2d;
        }
        return null;
      };

      // 1. navigator.gpu = undefined -> canvas2d without calling getContext('webgpu')
      Object.defineProperty(navigator, 'gpu', { value: undefined, configurable: true });
      const stage = document.createElement('div');
      const canvas = document.createElement('canvas');
      canvas.id = 'c-probe';
      canvas.tabIndex = 0;
      canvas.setAttribute('aria-label', 'Game Canvas');
      const overlay = document.createElement('canvas');
      stage.append(canvas, overlay);
      document.body.appendChild(stage);

      const fallbackRenderer = await createArcadeRenderer(canvas, overlay);
      expect(fallbackRenderer.getMode()).toBe('canvas2d');
      expect(locked.has(canvas)).toBe(false);
      fallbackRenderer.resize(0, 0, 0, 0);
      expect(overlay.width).toBeGreaterThanOrEqual(1);
      fallbackRenderer.destroy();
      stage.remove();

      // 2. Runtime device.lost (reason !== 'destroyed') swaps locked canvas and preserves attributes
      let lostResolve!: (info: { reason: string; message: string }) => void;
      const lostPromise = new Promise<{ reason: string; message: string }>((res) => {
        lostResolve = res;
      });
      const mockDevice = {
        limits: { maxTextureDimension2D: 8192 },
        lost: lostPromise,
        addEventListener: noop,
        createShaderModule: () => ({}),
        createBuffer: () => ({ destroy: noop }),
        createRenderPipeline: () => ({ getBindGroupLayout: () => ({}) }),
        createComputePipeline: () => ({ getBindGroupLayout: () => ({}) }),
        createBindGroup: () => ({}),
        createCommandEncoder: () => ({
          beginComputePass: () => ({ setPipeline: noop, setBindGroup: noop, dispatchWorkgroups: noop, end: noop }),
          beginRenderPass: () => ({ setPipeline: noop, setBindGroup: noop, setVertexBuffer: noop, draw: noop, end: noop }),
          finish: () => ({}),
        }),
        queue: { writeBuffer: noop, submit: noop },
        destroy: noop,
      };
      allowWebGpuCtx = true;
      Object.defineProperty(navigator, 'gpu', {
        value: {
          requestAdapter: async () => ({
            limits: { maxTextureDimension2D: 8192 },
            requestDevice: async () => mockDevice,
          }),
          getPreferredCanvasFormat: () => 'bgra8unorm',
        },
        configurable: true,
      });

      const stage2 = document.createElement('div');
      const canvas2 = document.createElement('canvas');
      canvas2.id = 'webgpu-stage';
      canvas2.tabIndex = 0;
      canvas2.setAttribute('aria-label', 'WebGPU Stage');
      const overlay2 = document.createElement('canvas');
      stage2.append(canvas2, overlay2);
      document.body.appendChild(stage2);

      const gpuRenderer = await createArcadeRenderer(canvas2, overlay2);
      expect(gpuRenderer.getMode()).toBe('webgpu');
      gpuRenderer.resize(0, 0, 0, 0);
      expect(canvas2.width).toBe(1);
      expect(canvas2.height).toBe(1);

      const events: Array<{ mode: string; canvas: HTMLCanvasElement }> = [];
      gpuRenderer.onModeChange((mode, newCanvas) => {
        events.push({ mode, canvas: newCanvas });
      });

      lostResolve({ reason: 'unknown', message: 'Simulated loss' });
      await new Promise((r) => setTimeout(r, 10));

      expect(gpuRenderer.getMode()).toBe('canvas2d');
      expect(events).toHaveLength(1);
      expect(events[0].mode).toBe('canvas2d');
      expect(events[0].canvas).not.toBe(canvas2);
      expect(events[0].canvas.id).toBe('webgpu-stage');
      expect(events[0].canvas.tabIndex).toBe(0);
      expect(events[0].canvas.getAttribute('aria-label')).toBe('WebGPU Stage');
      expect(events[0].canvas.getContext('2d')).not.toBeNull();

      gpuRenderer.destroy();
      stage2.remove();
    } finally {
      HTMLCanvasElement.prototype.getContext = origGetContext;
      Object.defineProperty(navigator, 'gpu', { value: originalGpu, configurable: true });
      (globalThis as unknown as { GPUBufferUsage?: unknown }).GPUBufferUsage = originalGpuBufferUsage;
    }
  });
});

describe('Gate 2 Challenger Reproducible Bug Regressions', () => {
  it('REGRESSION 1: FishEvolutionGame boost particleBursts should be deterministic for identical seeds', () => {
    const g1 = createGameById('fish-evolution');
    const g2 = createGameById('fish-evolution');
    g1.init('en');
    g2.init('en');
    g1.reset('endless', 42);
    g2.reset('endless', 42);

    const bursts1: unknown[] = [];
    const bursts2: unknown[] = [];
    for (let step = 0; step < 40; step++) {
      const inp = makeInput({
        moveX: 0.8,
        moveY: 0.2,
        actionPressed: true,
        actionJustPressed: step === 0,
      });
      g1.update(1 / 60, inp, false);
      g2.update(1 / 60, inp, false);
      bursts1.push(g1.getRenderScene().particleBursts);
      bursts2.push(g2.getRenderScene().particleBursts);
    }

    expect(bursts1).toEqual(bursts2);
    g1.destroy();
    g2.destroy();
  });

  it('REGRESSION 2: createArcadeRenderer should fall back to canvas2d even if device.lost is already settled at creation', async () => {
    const originalGpu = (navigator as unknown as { gpu?: unknown }).gpu;
    const originalGpuBufferUsage = (globalThis as unknown as { GPUBufferUsage?: unknown }).GPUBufferUsage;
    const origGetContext = HTMLCanvasElement.prototype.getContext;

    try {
      (globalThis as unknown as { GPUBufferUsage: Record<string, number> }).GPUBufferUsage = {
        COPY_DST: 8,
        VERTEX: 32,
        UNIFORM: 64,
        STORAGE: 128,
      };
      const noop = () => {};
      const locked = new WeakSet<HTMLCanvasElement>();
      (HTMLCanvasElement.prototype as unknown as { getContext: (type: string) => unknown }).getContext = function (
        this: HTMLCanvasElement,
        type: string,
      ) {
        if (type === 'webgpu') {
          locked.add(this);
          return { configure: noop, getCurrentTexture: () => ({ createView: () => ({}) }) };
        }
        return type === '2d' && !locked.has(this) ? {} : null;
      };

      const mockDevice = {
        limits: { maxTextureDimension2D: 8192 },
        lost: Promise.resolve({ reason: 'unknown', message: 'Immediately lost' }),
        addEventListener: noop,
        createShaderModule: () => ({}),
        createBuffer: () => ({ destroy: noop }),
        createRenderPipeline: () => ({ getBindGroupLayout: () => ({}) }),
        createComputePipeline: () => ({ getBindGroupLayout: () => ({}) }),
        createBindGroup: () => ({}),
        createCommandEncoder: () => ({
          beginComputePass: () => ({ setPipeline: noop, setBindGroup: noop, dispatchWorkgroups: noop, end: noop }),
          beginRenderPass: () => ({ setPipeline: noop, setBindGroup: noop, setVertexBuffer: noop, draw: noop, end: noop }),
          finish: () => ({}),
        }),
        queue: { writeBuffer: noop, submit: noop },
        destroy: noop,
      };
      Object.defineProperty(navigator, 'gpu', {
        value: {
          requestAdapter: async () => ({
            limits: { maxTextureDimension2D: 8192 },
            requestDevice: async () => mockDevice,
          }),
          getPreferredCanvasFormat: () => 'bgra8unorm',
        },
        configurable: true,
      });

      const stage = document.createElement('div');
      const canvas = document.createElement('canvas');
      const overlay = document.createElement('canvas');
      stage.append(canvas, overlay);
      document.body.appendChild(stage);

      const renderer = await createArcadeRenderer(canvas, overlay);
      await new Promise((r) => setTimeout(r, 10));

      expect(renderer.getMode()).toBe('canvas2d');
      renderer.destroy();
      stage.remove();
    } finally {
      HTMLCanvasElement.prototype.getContext = origGetContext;
      Object.defineProperty(navigator, 'gpu', { value: originalGpu, configurable: true });
      (globalThis as unknown as { GPUBufferUsage?: unknown }).GPUBufferUsage = originalGpuBufferUsage;
    }
  });

  it('REGRESSION 3: Paused-state locale toggle must translate Ready metric value without advancing simulation', () => {
    if (!HTMLDialogElement.prototype.showModal) {
      HTMLDialogElement.prototype.showModal = function () {
        this.setAttribute('open', '');
      };
      HTMLDialogElement.prototype.close = function () {
        this.removeAttribute('open');
      };
    }

    for (const gameId of ['hungry-hole', 'neon-prism'] as const) {
      const game = createGameById(gameId);
      game.init('en');
      game.reset(game.defaultMode, 42);
      const snapEn: GameFrameSnapshot = game.update(1 / 60, makeInput(), false);

      const shell = new GameShellView(game, 'en', false, 'canvas2d', game.defaultMode, {
        onBack: () => {},
        onToggleLocale: () => {},
        onToggleMute: () => false,
        onRestart: () => {},
        onPauseChange: () => {},
        onOptionChange: () => {},
        onModeChange: () => {},
        onActionPress: () => {},
        onActionPulse: () => {},
      });
      shell.renderSnapshot(snapEn);
      shell.openDialog('pause');

      game.setLocale('hi');
      setLocale('hi');
      shell.renderSnapshot(snapEn);
      shell.setLocale('hi');

      const hudText = shell.root.querySelector('.hud-row-metrics')?.textContent ?? '';
      expect(hudText, `${gameId} paused Hindi HUD should not leak English "Ready"`).not.toContain('Ready');
      expect(hudText, `${gameId} paused Hindi HUD should show "तैयार"`).toContain('तैयार');

      shell.destroy();
      game.destroy();
    }
  });
});
