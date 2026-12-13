import { describe, expect, it } from 'vitest';
import type { GameFrameSnapshot, IGameModule, InputState, RenderScene } from '../../src/contracts';
import { createGameById, GAME_IDS } from '../../src/games/registry';

interface WorldMetrics {
  playerX: number;
  playerY: number;
  nearestPositive?: { x: number; y: number };
  nearestNegative?: { x: number; y: number };
}

type GameWithOptionalMetrics = IGameModule & {
  getWorldMetrics?: () => WorldMetrics;
};

function makeInput(moveX = 0, moveY = 0, actionJustPressed = false): InputState {
  return {
    moveX,
    moveY,
    pointerActive: false,
    pointerDown: false,
    pointerNormX: 0.5,
    pointerNormY: 0.5,
    viewportW: 800,
    viewportH: 600,
    actionPressed: actionJustPressed,
    actionJustPressed,
  };
}

function getMetrics(game: GameWithOptionalMetrics, scene: RenderScene): WorldMetrics {
  if (typeof game.getWorldMetrics === 'function') {
    return game.getWorldMetrics();
  }

  const playerX = Number.isFinite(scene.backdrop.holeX) ? scene.backdrop.holeX : scene.camX;
  const playerY = Number.isFinite(scene.backdrop.holeY) ? scene.backdrop.holeY : scene.camY;
  const playerRadius = Math.max(16, scene.backdrop.holeRadius || 24);

  let nearestPositive: { x: number; y: number } | undefined;
  let nearestPosDist = Infinity;
  let nearestNegative: { x: number; y: number } | undefined;
  let nearestNegDist = Infinity;

  for (const inst of scene.instances) {
    if (inst.shape === 3) continue;
    const dist = Math.hypot(inst.x - playerX, inst.y - playerY);
    if (dist < Math.max(20, playerRadius * 0.9)) continue;

    const isCrimsonBody =
      inst.color[0] > 0.68 && inst.color[1] < 0.36 && inst.color[2] < 0.42;
    const isCrimsonAccent =
      inst.accentColor[0] > 0.75 &&
      inst.accentColor[1] < 0.32 &&
      inst.accentColor[2] < 0.36;
    const isLargerPredator =
      scene.backdrop.theme === 1 && inst.scaleX > playerRadius * 1.05;

    if (isCrimsonBody || isCrimsonAccent || isLargerPredator) {
      if (dist < nearestNegDist) {
        nearestNegDist = dist;
        nearestNegative = { x: inst.x, y: inst.y };
      }
      continue;
    }

    if (scene.backdrop.theme === 0 && inst.scaleX > playerRadius * 0.94) {
      continue;
    }

    if (dist < nearestPosDist) {
      nearestPosDist = dist;
      nearestPositive = { x: inst.x, y: inst.y };
    }
  }

  return { playerX, playerY, nearestPositive, nearestNegative };
}

function steerVector(fromX: number, fromY: number, to?: { x: number; y: number }): [number, number] {
  if (!to) return [0, 0];
  const dx = to.x - fromX;
  const dy = to.y - fromY;
  const len = Math.hypot(dx, dy);
  if (len < 1e-4) return [0, 0];
  return [dx / len, dy / len];
}

describe.each(GAME_IDS)('IGameModule non-lethal contract: %s', (gameId) => {
  it('resets deterministically with a fixed seed', () => {
    const g1 = createGameById(gameId);
    const g2 = createGameById(gameId);

    g1.init('en');
    g2.init('en');
    g1.reset(g1.defaultMode, 42);
    g2.reset(g2.defaultMode, 42);

    let snap1!: GameFrameSnapshot;
    let snap2!: GameFrameSnapshot;
    for (let i = 0; i < 15; i++) {
      const input = makeInput(0.6, -0.4, i === 5);
      snap1 = g1.update(1 / 60, input, false);
      snap2 = g2.update(1 / 60, input, false);
    }

    const s1 = g1.getRenderScene();
    const s2 = g2.getRenderScene();

    expect(snap1.score).toBe(snap2.score);
    expect(snap1.metrics).toEqual(snap2.metrics);
    expect(s1.camX).toBeCloseTo(s2.camX, 5);
    expect(s1.camY).toBeCloseTo(s2.camY, 5);
    expect(s1.backdrop.holeX).toBeCloseTo(s2.backdrop.holeX, 5);
    expect(s1.backdrop.holeY).toBeCloseTo(s2.backdrop.holeY, 5);
    expect(s1.instances.length).toBe(s2.instances.length);

    g1.destroy();
    g2.destroy();
  });

  it('increases score > 0 when steered toward positive targets', () => {
    const game = createGameById(gameId) as GameWithOptionalMetrics;
    game.init('en');
    game.reset(game.defaultMode, 42);

    let maxScore = 0;
    let lastSnap = game.update(1 / 60, makeInput(), false);

    for (let step = 0; step < 360; step++) {
      const scene = game.getRenderScene();
      const metrics = getMetrics(game, scene);
      const [mx, my] = steerVector(metrics.playerX, metrics.playerY, metrics.nearestPositive);
      lastSnap = game.update(1 / 60, makeInput(mx, my, step % 90 === 10), false);
      if (lastSnap.score > maxScore) {
        maxScore = lastSnap.score;
      }
      if (maxScore > 0) {
        break;
      }
    }

    expect(maxScore).toBeGreaterThan(0);
    expect(lastSnap.roundFinished).toBeUndefined();
    game.destroy();
  });

  it('drops score < 0 on hazard collision without dying and continues gameplay', () => {
    const game = createGameById(gameId) as GameWithOptionalMetrics;
    game.init('en');
    game.reset(game.defaultMode, 42);

    let minScore = 0;
    let hitNegative = false;
    let lastSnap = game.update(1 / 60, makeInput(), false);

    for (let step = 0; step < 540; step++) {
      const scene = game.getRenderScene();
      const metrics = getMetrics(game, scene);
      const [mx, my] = steerVector(metrics.playerX, metrics.playerY, metrics.nearestNegative);
      lastSnap = game.update(1 / 60, makeInput(mx, my, false), false);
      if (lastSnap.score < minScore) {
        minScore = lastSnap.score;
      }
      if (lastSnap.score < 0) {
        hitNegative = true;
        break;
      }
    }

    expect(hitNegative, `${gameId} should allow score to go negative`).toBe(true);
    expect(minScore).toBeLessThan(0);
    expect(lastSnap.roundFinished).toBeUndefined();

    // Verify player can still move and collect positive targets after going negative
    const beforePos = getMetrics(game, game.getRenderScene());
    let movedDistance = 0;
    for (let step = 0; step < 120; step++) {
      const scene = game.getRenderScene();
      const metrics = getMetrics(game, scene);
      const [mx, my] = steerVector(metrics.playerX, metrics.playerY, metrics.nearestPositive);
      lastSnap = game.update(1 / 60, makeInput(mx, my, false), false);
      movedDistance = Math.hypot(
        metrics.playerX - beforePos.playerX,
        metrics.playerY - beforePos.playerY,
      );
    }

    expect(movedDistance).toBeGreaterThan(5);
    expect(lastSnap.roundFinished).toBeUndefined();
    game.destroy();
  });

  it('switches locale cleanly between en and hi and restores clean state on reset', () => {
    const game = createGameById(gameId) as GameWithOptionalMetrics;
    game.init('en');
    game.reset(game.defaultMode, 42);

    const enSnap = game.update(1 / 60, makeInput(), false);
    expect(enSnap.metrics.length).toBeGreaterThan(0);
    for (const metric of enSnap.metrics) {
      expect(metric.label.en.trim().length).toBeGreaterThan(0);
      expect(metric.label.hi.trim().length).toBeGreaterThan(0);
    }

    // Score points in Hindi locale
    game.setLocale('hi');
    let hiSnap = game.update(1 / 60, makeInput(), false);
    for (let step = 0; step < 300; step++) {
      const scene = game.getRenderScene();
      const metrics = getMetrics(game, scene);
      const [mx, my] = steerVector(metrics.playerX, metrics.playerY, metrics.nearestPositive);
      hiSnap = game.update(1 / 60, makeInput(mx, my, false), false);
      if (hiSnap.score > 0) {
        break;
      }
    }
    expect(hiSnap.score).toBeGreaterThan(0);

    // Switch back to English and verify reset restores score to 0
    game.setLocale('en');
    game.reset(game.defaultMode, 42);
    const resetSnap = game.update(1 / 60, makeInput(), false);
    expect(resetSnap.score).toBe(0);

    // Verify all modes and options work cleanly
    for (const mode of game.modes) {
      game.reset(mode.id, 42);
      const modeSnap = game.update(1 / 60, makeInput(0.5, 0), false);
      expect(modeSnap.score).toBe(0);
    }

    if (game.options && game.getOption && game.setOption) {
      for (const opt of game.options) {
        for (const choice of opt.choices) {
          game.setOption(opt.id, choice.value);
          expect(game.getOption(opt.id)).toBe(choice.value);
        }
      }
    }

    game.destroy();
  });
});
