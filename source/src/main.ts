import './styles/tokens.css';
import './styles/main.css';

import { SoundEngine } from './audio/soundEngine';
import type {
  GameFrameSnapshot,
  GameId,
  IGameModule,
  IRenderer,
  Locale,
  RendererMode,
  RenderScene,
} from './contracts';
import { createArcadeRenderer } from './engine/renderer';
import { createAllCatalogGames, createGameById } from './games/registry';
import {
  formatSignedScore,
  formatTemplate,
  getLocale,
  onLocaleChange,
  pickLocalized,
  syncDocumentLocale,
  t,
  toggleLocale,
} from './i18n';
import {
  navigateToDashboard,
  navigateToGame,
  onRouteChange,
  resolveCurrentRoute,
  type AppRoute,
} from './router';
import { DashboardView } from './ui/dashboardView';
import { GameShellView } from './ui/gameShellView';
import { InputController } from './ui/inputController';

export interface ArcadeDebugTelemetry {
  readonly rendererMode: RendererMode;
  readonly activeGameId: GameId | null;
  getSnapshot: () => GameFrameSnapshot | null;
  getWorldMetrics: () => {
    playerX: number;
    playerY: number;
    nearestPositive?: { x: number; y: number };
    nearestNegative?: { x: number; y: number };
  } | null;
}

declare global {
  interface Window {
    __ARCADE_DEBUG__?: ArcadeDebugTelemetry;
  }
}

const BEST_SCORE_PREFIX = 'webgpu_arcade_best_';

function readBestScore(gameId: GameId): number {
  try {
    const raw = window.localStorage.getItem(`${BEST_SCORE_PREFIX}${gameId}`);
    if (raw === null) return 0;
    const parsed = Number.parseInt(raw, 10);
    return Number.isFinite(parsed) ? parsed : 0;
  } catch {
    return 0;
  }
}

function writeBestScore(gameId: GameId, score: number): void {
  try {
    window.localStorage.setItem(`${BEST_SCORE_PREFIX}${gameId}`, String(Math.trunc(score)));
  } catch {
    // Ignore storage errors
  }
}

function getReducedMotionPreference(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false;
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

function deriveWorldMetrics(
  game: IGameModule,
  scene: RenderScene,
): {
  playerX: number;
  playerY: number;
  nearestPositive?: { x: number; y: number };
  nearestNegative?: { x: number; y: number };
} {
  const optionalProvider = game as IGameModule & {
    getWorldMetrics?: () => {
      playerX: number;
      playerY: number;
      nearestPositive?: { x: number; y: number };
      nearestNegative?: { x: number; y: number };
    };
  };
  if (typeof optionalProvider.getWorldMetrics === 'function') {
    return optionalProvider.getWorldMetrics();
  }

  const playerX = Number.isFinite(scene.backdrop.holeX) ? scene.backdrop.holeX : scene.camX;
  const playerY = Number.isFinite(scene.backdrop.holeY) ? scene.backdrop.holeY : scene.camY;
  const playerRadius = Math.max(12, scene.backdrop.holeRadius || 24);

  let nearestPositive: { x: number; y: number } | undefined;
  let nearestPosDist = Infinity;
  let nearestNegative: { x: number; y: number } | undefined;
  let nearestNegDist = Infinity;

  for (const inst of scene.instances) {
    // Skip rings/shockwaves and player-centered geometry
    if (inst.shape === 3) continue;
    const dist = Math.hypot(inst.x - playerX, inst.y - playerY);
    if (dist < 14) continue;

    const isCrimsonBody =
      inst.color[0] > 0.68 && inst.color[1] < 0.36 && inst.color[2] < 0.42;
    const isCrimsonAccent =
      inst.accentColor[0] > 0.75 &&
      inst.accentColor[1] < 0.32 &&
      inst.accentColor[2] < 0.36;
    const isLargerPredator =
      scene.backdrop.theme === 1 && inst.scaleX > playerRadius * 1.05;

    const isNegative = isCrimsonBody || isCrimsonAccent || isLargerPredator;
    if (isNegative) {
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

  return {
    playerX,
    playerY,
    nearestPositive,
    nearestNegative,
  };
}

class ArcadeApp {
  private readonly appRoot: HTMLElement;
  private readonly announcerEl: HTMLElement | null;
  private readonly soundEngine = new SoundEngine();
  private readonly catalogGames: IGameModule[];

  private probedRendererMode: RendererMode = 'canvas2d';
  private reducedMotion = getReducedMotionPreference();
  private lastScoreAnnounceMs = 0;

  private dashboardView: DashboardView | null = null;
  private gameShell: GameShellView | null = null;
  private activeGame: IGameModule | null = null;
  private activeRenderer: IRenderer | null = null;
  private inputController: InputController | null = null;
  private resizeObserver: ResizeObserver | null = null;
  private unsubscribeRendererMode: (() => void) | null = null;

  private rafId: number | null = null;
  private lastFrameMs = 0;
  private paused = false;
  private lastSnapshot: GameFrameSnapshot | null = null;
  private activeBestScore = 0;
  private currentMode = '';
  private sessionSeq = 0;

  constructor(appRoot: HTMLElement, announcerEl: HTMLElement | null) {
    this.appRoot = appRoot;
    this.announcerEl = announcerEl;
    this.catalogGames = createAllCatalogGames();
    for (const game of this.catalogGames) {
      game.init(getLocale());
    }
  }

  public async start(): Promise<void> {
    this.installDebugHook();
    this.watchReducedMotion();

    onLocaleChange((locale) => {
      this.handleLocaleChanged(locale);
    });

    onRouteChange((route) => {
      void this.handleRoute(route);
    });

    void this.probeWebGpuSupport();
    await this.handleRoute(resolveCurrentRoute());
  }

  private async probeWebGpuSupport(): Promise<void> {
    if (typeof navigator === 'undefined' || !('gpu' in navigator) || !navigator.gpu) {
      this.probedRendererMode = 'canvas2d';
      this.dashboardView?.setRendererMode('canvas2d');
      return;
    }
    try {
      const adapter = await navigator.gpu.requestAdapter({
        powerPreference: 'high-performance',
      });
      this.probedRendererMode = adapter ? 'webgpu' : 'canvas2d';
    } catch {
      this.probedRendererMode = 'canvas2d';
    }
    this.dashboardView?.setRendererMode(this.probedRendererMode);
  }

  private watchReducedMotion(): void {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
      return;
    }
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => {
      this.reducedMotion = mq.matches;
    };
    mq.addEventListener('change', update);
  }

  private announce(message: string, debounce = false): void {
    if (!this.announcerEl || !message) {
      return;
    }
    const now = performance.now();
    if (debounce && now - this.lastScoreAnnounceMs < 1000) {
      return;
    }
    if (debounce) {
      this.lastScoreAnnounceMs = now;
    }
    this.announcerEl.textContent = '';
    queueMicrotask(() => {
      if (this.announcerEl) {
        this.announcerEl.textContent = message;
      }
    });
  }

  private handleLocaleChanged(locale: Locale): void {
    for (const game of this.catalogGames) {
      game.setLocale(locale);
    }
    if (this.activeGame) {
      this.activeGame.setLocale(locale);
      syncDocumentLocale({ view: 'game', gameMeta: this.activeGame.meta }, locale);
      if (this.lastSnapshot) {
        this.gameShell?.renderSnapshot(this.lastSnapshot);
      }
      this.gameShell?.setLocale(locale);
      if (this.paused && this.activeRenderer) {
        this.activeRenderer.render(this.activeGame.getRenderScene(), 0);
      }
    } else {
      syncDocumentLocale({ view: 'dashboard' }, locale);
      this.dashboardView?.setLocale(locale);
    }
    this.announce(t('langSwitchedAnnouncement', locale));
  }

  private async handleRoute(route: AppRoute): Promise<void> {
    const seq = ++this.sessionSeq;
    this.teardownActiveGame();

    const locale = getLocale();

    if (route.view === 'dashboard') {
      syncDocumentLocale({ view: 'dashboard' }, locale);
      this.showDashboard(locale);
      return;
    }

    await this.launchGame(route.gameId, route.seed, seq);
  }

  private showDashboard(locale: Locale): void {
    this.appRoot.replaceChildren();
    const mode = this.activeRenderer?.getMode() ?? this.probedRendererMode;
    this.dashboardView = new DashboardView(this.catalogGames, locale, mode, {
      onSelectGame: (gameId) => {
        this.soundEngine.unlock();
        navigateToGame(gameId);
      },
      onToggleLocale: () => {
        toggleLocale();
      },
      getBestScore: (gameId) => readBestScore(gameId),
    });
    this.appRoot.appendChild(this.dashboardView.root);
  }

  private async launchGame(gameId: GameId, seed: number | undefined, seq: number): Promise<void> {
    this.dashboardView?.destroy();
    this.dashboardView = null;
    this.appRoot.replaceChildren();

    const locale = getLocale();
    const game = createGameById(gameId);
    game.init(locale);
    this.currentMode = game.defaultMode;
    game.reset(this.currentMode, seed);

    this.activeGame = game;
    this.activeBestScore = readBestScore(gameId);
    this.paused = false;
    syncDocumentLocale({ view: 'game', gameMeta: game.meta }, locale);

    const shell = new GameShellView(
      game,
      locale,
      this.soundEngine.isMuted(),
      this.probedRendererMode,
      this.currentMode,
      {
        onBack: () => {
          navigateToDashboard();
        },
        onToggleLocale: () => {
          toggleLocale();
        },
        onToggleMute: () => {
          const muted = this.soundEngine.toggleMuted();
          this.announce(
            muted
              ? t('soundMutedAnnouncement', getLocale())
              : t('soundUnmutedAnnouncement', getLocale()),
          );
          return muted;
        },
        onRestart: (mode) => {
          this.restartActiveGame(mode ?? this.currentMode, seed);
        },
        onPauseChange: (paused) => {
          this.setPaused(paused);
        },
        onOptionChange: (optionId, value) => {
          this.activeGame?.setOption?.(optionId, value);
        },
        onModeChange: (modeId) => {
          this.currentMode = modeId;
          this.restartActiveGame(modeId, seed);
        },
        onActionPress: (pressed) => {
          this.inputController?.setVirtualAction(pressed);
        },
        onActionPulse: () => {
          this.inputController?.pulseVirtualAction();
        },
      },
    );

    this.gameShell = shell;
    this.appRoot.appendChild(shell.root);

    const renderer: IRenderer = await createArcadeRenderer(
      shell.getCanvas(),
      shell.getOverlayCanvas(),
    );
    if (seq !== this.sessionSeq) {
      renderer.destroy();
      game.destroy();
      return;
    }

    this.activeRenderer = renderer;
    const liveMode = renderer.getMode();
    this.probedRendererMode = liveMode;
    shell.setRendererMode(liveMode);

    const inputCtrl = new InputController(renderer.getCanvas(), {
      onPauseToggle: () => {
        this.gameShell?.togglePauseDialog();
      },
      onUserGesture: () => {
        this.soundEngine.unlock();
      },
    });
    this.inputController = inputCtrl;

    this.unsubscribeRendererMode = renderer.onModeChange(
      (newMode: RendererMode, newCanvas: HTMLCanvasElement) => {
        this.probedRendererMode = newMode;
        this.gameShell?.setRendererMode(newMode);
        this.gameShell?.syncCanvasRef(newCanvas);
        this.inputController?.rebindCanvas(newCanvas);
      },
    );

    this.setupResizeObserver(shell.getStageElement(), renderer, inputCtrl);

    // Initial tick & render so HUD + Canvas are populated immediately
    const initialInput = inputCtrl.consumeFrameInput();
    const initialSnap = game.update(0.016, initialInput, this.reducedMotion);
    this.applySnapshot(initialSnap);
    renderer.render(game.getRenderScene(), 0.016);

    this.announce(
      formatTemplate(
        'gameStartedAnnouncement',
        { game: pickLocalized(game.meta.title, locale) },
        locale,
      ),
    );

    this.lastFrameMs = performance.now();
    this.startLoop();
  }

  private setupResizeObserver(
    stageEl: HTMLElement,
    renderer: IRenderer,
    inputCtrl: InputController,
  ): void {
    const applyStageSize = (cssW: number, cssH: number, pixelW?: number, pixelH?: number) => {
      const safeCssW = Math.max(1, Math.round(cssW));
      const safeCssH = Math.max(1, Math.round(cssH));
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const safePxW = Math.max(1, Math.round(pixelW ?? safeCssW * dpr));
      const safePxH = Math.max(1, Math.round(pixelH ?? safeCssH * dpr));
      inputCtrl.setViewportSize(safeCssW, safeCssH);
      renderer.resize(safeCssW, safeCssH, safePxW, safePxH);
    };

    const rect = stageEl.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      applyStageSize(rect.width, rect.height);
    }

    if (typeof ResizeObserver !== 'undefined') {
      this.resizeObserver = new ResizeObserver((entries) => {
        for (const entry of entries) {
          const cssBox = entry.contentBoxSize?.[0];
          const cssW = cssBox ? cssBox.inlineSize : entry.contentRect.width;
          const cssH = cssBox ? cssBox.blockSize : entry.contentRect.height;
          if (cssW <= 0 || cssH <= 0) {
            continue;
          }
          const devBox = entry.devicePixelContentBoxSize?.[0];
          applyStageSize(cssW, cssH, devBox?.inlineSize, devBox?.blockSize);
          if (this.paused && this.activeGame) {
            renderer.render(this.activeGame.getRenderScene(), 0);
          }
        }
      });
      this.resizeObserver.observe(stageEl);
    }
  }

  private setPaused(paused: boolean): void {
    if (this.paused === paused) {
      return;
    }
    this.paused = paused;
    this.inputController?.resetState();
    this.lastFrameMs = performance.now();
    const loc = getLocale();
    this.announce(
      paused ? t('gamePausedAnnouncement', loc) : t('gameResumedAnnouncement', loc),
    );
  }

  private restartActiveGame(mode: string, seed?: number): void {
    if (!this.activeGame || !this.gameShell) {
      return;
    }
    this.currentMode = mode;
    this.gameShell.setCurrentMode(mode);
    this.activeGame.reset(mode, seed);
    this.inputController?.resetState();
    const input = this.inputController?.consumeFrameInput() ?? {
      moveX: 0,
      moveY: 0,
      pointerActive: false,
      pointerDown: false,
      pointerNormX: 0.5,
      pointerNormY: 0.5,
      viewportW: 1,
      viewportH: 1,
      actionPressed: false,
      actionJustPressed: false,
    };
    const snap = this.activeGame.update(0.016, input, this.reducedMotion);
    this.applySnapshot(snap);
    this.activeRenderer?.render(this.activeGame.getRenderScene(), 0.016);
    const loc = getLocale();
    this.announce(
      formatTemplate(
        'gameRestartedAnnouncement',
        { game: pickLocalized(this.activeGame.meta.title, loc) },
        loc,
      ),
    );
  }

  private applySnapshot(snapshot: GameFrameSnapshot): void {
    if (!this.activeGame || !this.gameShell) {
      return;
    }
    if (snapshot.score > this.activeBestScore) {
      this.activeBestScore = snapshot.score;
      writeBestScore(this.activeGame.id, this.activeBestScore);
    }
    const merged: GameFrameSnapshot = {
      ...snapshot,
      bestScore: Math.max(this.activeBestScore, snapshot.bestScore),
    };
    this.lastSnapshot = merged;
    this.gameShell.renderSnapshot(merged);

    if (merged.soundCue) {
      this.soundEngine.play(merged.soundCue);
    }

    if (merged.lastScoreEvent) {
      const loc = getLocale();
      const formatted = formatSignedScore(merged.lastScoreEvent.totalScore, loc);
      if (merged.lastScoreEvent.delta < 0) {
        this.announce(
          formatTemplate('negativeScoreAnnouncement', { score: formatted }, loc),
          true,
        );
      } else if (merged.lastScoreEvent.delta > 0) {
        this.announce(
          formatTemplate('positiveMilestoneAnnouncement', { score: formatted }, loc),
          true,
        );
      }
    }

    if (merged.roundFinished && !this.gameShell.isDialogOpen()) {
      this.gameShell.openDialog('summary');
    }
  }

  private startLoop(): void {
    const tick = (now: number) => {
      if (!this.activeGame || !this.activeRenderer || !this.inputController) {
        this.rafId = null;
        return;
      }

      const rawDt = (now - this.lastFrameMs) / 1000;
      this.lastFrameMs = now;
      const dt = Math.min(0.05, Math.max(0.001, Number.isFinite(rawDt) ? rawDt : 0.016));

      if (!this.paused) {
        const input = this.inputController.consumeFrameInput();
        const snapshot = this.activeGame.update(dt, input, this.reducedMotion);
        this.applySnapshot(snapshot);
        this.activeRenderer.render(this.activeGame.getRenderScene(), dt);
      }

      this.rafId = window.requestAnimationFrame(tick);
    };

    this.rafId = window.requestAnimationFrame(tick);
  }

  private teardownActiveGame(): void {
    if (this.rafId !== null) {
      window.cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    this.resizeObserver?.disconnect();
    this.resizeObserver = null;

    this.unsubscribeRendererMode?.();
    this.unsubscribeRendererMode = null;

    this.inputController?.destroy();
    this.inputController = null;

    this.activeRenderer?.destroy();
    this.activeRenderer = null;

    this.activeGame?.destroy();
    this.activeGame = null;

    this.gameShell?.destroy();
    this.gameShell = null;

    this.dashboardView?.destroy();
    this.dashboardView = null;

    this.lastSnapshot = null;
    this.paused = false;
  }

  private installDebugHook(): void {
    const self = this;
    window.__ARCADE_DEBUG__ = {
      get rendererMode(): RendererMode {
        return self.activeRenderer?.getMode() ?? self.probedRendererMode;
      },
      get activeGameId(): GameId | null {
        return self.activeGame?.id ?? null;
      },
      getSnapshot: () => self.lastSnapshot,
      getWorldMetrics: () => {
        if (!self.activeGame) {
          return null;
        }
        return deriveWorldMetrics(self.activeGame, self.activeGame.getRenderScene());
      },
    };
  }
}

const appRoot = document.getElementById('app');
const announcerEl = document.getElementById('sr-announcer');

if (appRoot) {
  const app = new ArcadeApp(appRoot, announcerEl);
  void app.start();
}
