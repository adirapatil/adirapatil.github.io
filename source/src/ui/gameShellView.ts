import type {
  GameFrameSnapshot,
  IGameModule,
  Locale,
  RendererMode,
} from '../contracts';
import { formatSignedScore, formatTemplate, pickLocalized, t } from '../i18n';

export type ActiveDialogKind = 'pause' | 'rules' | 'summary' | null;

export interface GameShellCallbacks {
  onBack: () => void;
  onToggleLocale: () => void;
  onToggleMute: () => boolean;
  onRestart: (mode?: string) => void;
  onPauseChange: (paused: boolean) => void;
  onOptionChange: (optionId: string, value: string) => void;
  onModeChange: (modeId: string) => void;
  onActionPress: (pressed: boolean) => void;
  onActionPulse: () => void;
}

export class GameShellView {
  public readonly root: HTMLDivElement;

  private readonly game: IGameModule;
  private readonly callbacks: GameShellCallbacks;

  private locale: Locale;
  private muted: boolean;
  private rendererMode: RendererMode;
  private currentMode: string;
  private lastSnapshot: GameFrameSnapshot | null = null;
  private activeDialog: ActiveDialogKind = null;

  // HUD elements
  private hudHeader!: HTMLElement;
  private skipLink!: HTMLAnchorElement;
  private backBtn!: HTMLButtonElement;
  private backBtnText!: HTMLSpanElement;
  private titleEl!: HTMLHeadingElement;
  private soundBtn!: HTMLButtonElement;
  private soundBtnIcon!: HTMLSpanElement;
  private soundBtnText!: HTMLSpanElement;
  private rulesBtn!: HTMLButtonElement;
  private rulesBtnText!: HTMLSpanElement;
  private restartBtn!: HTMLButtonElement;
  private restartBtnText!: HTMLSpanElement;
  private langBtn!: HTMLButtonElement;
  private pauseBtn!: HTMLButtonElement;
  private pauseBtnText!: HTMLSpanElement;
  private metricsRow!: HTMLDivElement;
  private desktopHintEl!: HTMLSpanElement;

  // Stage elements
  private mainEl!: HTMLElement;
  private stageEl!: HTMLDivElement;
  private canvasEl!: HTMLCanvasElement;
  private overlayCanvasEl!: HTMLCanvasElement;
  private toastEl!: HTMLDivElement;
  private actionBtn!: HTMLButtonElement;

  // Native <dialog>
  private dialogEl!: HTMLDialogElement;
  private dialogBodyEl!: HTMLDivElement;
  private dialogTitleEl!: HTMLHeadingElement;
  private dialogSubtitleEl!: HTMLParagraphElement;
  private dialogContentEl!: HTMLDivElement;
  private dialogRendererBadgeEl!: HTMLSpanElement;

  // Light-dismiss Safari fallback state
  private pressedOutsideDialog = false;

  constructor(
    game: IGameModule,
    locale: Locale,
    muted: boolean,
    rendererMode: RendererMode,
    currentMode: string,
    callbacks: GameShellCallbacks,
  ) {
    this.game = game;
    this.locale = locale;
    this.muted = muted;
    this.rendererMode = rendererMode;
    this.currentMode = currentMode;
    this.callbacks = callbacks;

    this.root = document.createElement('div');
    this.root.className = 'game-shell';

    this.buildDom();
    this.renderStaticTexts();
  }

  public getCanvas(): HTMLCanvasElement {
    return this.canvasEl;
  }

  public getOverlayCanvas(): HTMLCanvasElement {
    return this.overlayCanvasEl;
  }

  public getStageElement(): HTMLDivElement {
    return this.stageEl;
  }

  public syncCanvasRef(newCanvas: HTMLCanvasElement): void {
    this.canvasEl = newCanvas;
    this.canvasEl.className = 'game-canvas';
    this.canvasEl.tabIndex = 0;
    this.updateCanvasAriaLabel();
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
    this.renderStaticTexts();
    if (this.lastSnapshot) {
      this.renderSnapshot(this.lastSnapshot);
    }
    if (this.activeDialog && this.dialogEl.open) {
      this.renderDialogBody(this.activeDialog, false);
    }
  }

  public setMuted(muted: boolean): void {
    this.muted = muted;
    this.renderSoundButton();
    if (this.activeDialog === 'pause' && this.dialogEl.open) {
      const dialogSoundBtn = this.dialogContentEl.querySelector<HTMLButtonElement>(
        '[data-dialog-sound-btn="true"]',
      );
      if (dialogSoundBtn) {
        const soundText = this.muted ? t('soundOff', this.locale) : t('soundOn', this.locale);
        dialogSoundBtn.textContent = `${this.muted ? '🔇' : '🔊'} ${soundText}`;
        dialogSoundBtn.setAttribute('aria-pressed', this.muted ? 'true' : 'false');
        dialogSoundBtn.setAttribute(
          'aria-label',
          `${soundText} — ${t('soundToggleAriaLabel', this.locale)}`,
        );
      }
    }
  }

  public setRendererMode(mode: RendererMode): void {
    this.rendererMode = mode;
    this.renderDialogRendererBadge();
  }

  public setCurrentMode(mode: string): void {
    this.currentMode = mode;
  }

  public renderSnapshot(snapshot: GameFrameSnapshot): void {
    this.lastSnapshot = snapshot;
    this.metricsRow.replaceChildren();

    // Score pill
    const scoreTone =
      snapshot.score > 0 ? 'positive' : snapshot.score < 0 ? 'negative' : 'neutral';
    this.metricsRow.appendChild(
      this.createMetricPill(
        t('scoreLabel', this.locale),
        formatSignedScore(snapshot.score, this.locale),
        scoreTone,
        'hud-score',
      ),
    );

    // Best pill
    this.metricsRow.appendChild(
      this.createMetricPill(
        t('bestLabel', this.locale),
        formatSignedScore(snapshot.bestScore, this.locale),
        snapshot.bestScore > 0 ? 'positive' : 'neutral',
        'hud-best',
      ),
    );

    // Game-defined metrics (keep compact on mobile)
    for (const metric of snapshot.metrics) {
      const displayValue = metric.localizedValue
        ? pickLocalized(metric.localizedValue, this.locale)
        : metric.value;
      this.metricsRow.appendChild(
        this.createMetricPill(
          pickLocalized(metric.label, this.locale),
          displayValue,
          metric.tone ?? 'neutral',
          `metric-${metric.id}`,
          metric.progress01,
        ),
      );
    }

    this.metricsRow.appendChild(this.desktopHintEl);

    if (snapshot.toastMessage && snapshot.toastMessage.text.trim() !== '') {
      this.toastEl.hidden = false;
      this.toastEl.dataset.tone = snapshot.toastMessage.tone;
      this.toastEl.textContent = snapshot.toastMessage.text;
    } else {
      this.toastEl.hidden = true;
      this.toastEl.textContent = '';
    }

    this.updateCanvasAriaLabel();
  }

  public openDialog(kind: Exclude<ActiveDialogKind, null>): void {
    this.activeDialog = kind;
    this.callbacks.onPauseChange(true);

    if (kind === 'summary') {
      this.dialogEl.removeAttribute('closedby');
    } else {
      this.dialogEl.setAttribute('closedby', 'any');
    }

    const wasAlreadyOpen = this.dialogEl.open;
    this.renderDialogBody(kind, true);

    if (!wasAlreadyOpen) {
      this.dialogEl.showModal();
    } else {
      const autoTarget = this.dialogContentEl.querySelector<HTMLElement>('[autofocus]');
      autoTarget?.focus();
    }
  }

  public closeDialog(resumeGameplay = true): void {
    this.activeDialog = null;
    if (this.dialogEl.open) {
      this.dialogEl.close();
    }
    if (resumeGameplay) {
      this.callbacks.onPauseChange(false);
    }
  }

  public isDialogOpen(): boolean {
    return this.dialogEl.open;
  }

  public togglePauseDialog(): void {
    if (this.dialogEl.open && this.activeDialog === 'pause') {
      this.closeDialog(true);
    } else if (!this.dialogEl.open) {
      this.openDialog('pause');
    }
  }

  public destroy(): void {
    if (this.dialogEl.open) {
      this.dialogEl.close();
    }
    this.root.remove();
  }

  private buildDom(): void {
    // Header / HUD
    this.hudHeader = document.createElement('header');
    this.hudHeader.className = 'game-hud-header';

    this.skipLink = document.createElement('a');
    this.skipLink.href = '#main-content';
    this.skipLink.className = 'skip-link visually-hidden';
    this.hudHeader.appendChild(this.skipLink);

    const rowPrimary = document.createElement('div');
    rowPrimary.className = 'hud-row-primary';

    const navCluster = document.createElement('div');
    navCluster.className = 'hud-nav-cluster';

    this.backBtn = document.createElement('button');
    this.backBtn.type = 'button';
    this.backBtn.className = 'hud-btn';
    this.backBtn.dataset.testid = 'hud-back-btn';
    const backIcon = document.createElement('span');
    backIcon.setAttribute('aria-hidden', 'true');
    backIcon.textContent = '←';
    this.backBtnText = document.createElement('span');
    this.backBtnText.className = 'hud-btn-label-mobile-hide';
    this.backBtn.append(backIcon, this.backBtnText);
    this.backBtn.addEventListener('click', () => {
      this.callbacks.onBack();
    });

    this.titleEl = document.createElement('h1');
    this.titleEl.className = 'hud-title';

    navCluster.append(this.backBtn, this.titleEl);

    const controlsCluster = document.createElement('div');
    controlsCluster.className = 'hud-controls-cluster';

    // Desktop-only inline secondary actions (hidden < 640px)
    const desktopActions = document.createElement('div');
    desktopActions.className = 'hud-desktop-actions';

    this.soundBtn = document.createElement('button');
    this.soundBtn.type = 'button';
    this.soundBtn.className = 'hud-btn';
    this.soundBtn.dataset.testid = 'hud-sound-btn';
    this.soundBtnIcon = document.createElement('span');
    this.soundBtnIcon.setAttribute('aria-hidden', 'true');
    this.soundBtnText = document.createElement('span');
    this.soundBtnText.className = 'visually-hidden';
    this.soundBtn.append(this.soundBtnIcon, this.soundBtnText);
    this.soundBtn.addEventListener('click', () => {
      const nextMuted = this.callbacks.onToggleMute();
      this.setMuted(nextMuted);
    });

    this.rulesBtn = document.createElement('button');
    this.rulesBtn.type = 'button';
    this.rulesBtn.className = 'hud-btn';
    this.rulesBtn.dataset.testid = 'hud-rules-btn';
    const rulesIcon = document.createElement('span');
    rulesIcon.setAttribute('aria-hidden', 'true');
    rulesIcon.textContent = '?';
    this.rulesBtnText = document.createElement('span');
    this.rulesBtnText.className = 'visually-hidden';
    this.rulesBtn.append(rulesIcon, this.rulesBtnText);
    this.rulesBtn.addEventListener('click', () => {
      this.openDialog('rules');
    });

    this.restartBtn = document.createElement('button');
    this.restartBtn.type = 'button';
    this.restartBtn.className = 'hud-btn';
    this.restartBtn.dataset.testid = 'hud-restart-btn';
    const restartIcon = document.createElement('span');
    restartIcon.setAttribute('aria-hidden', 'true');
    restartIcon.textContent = '↻';
    this.restartBtnText = document.createElement('span');
    this.restartBtnText.className = 'visually-hidden';
    this.restartBtn.append(restartIcon, this.restartBtnText);
    this.restartBtn.addEventListener('click', () => {
      this.callbacks.onRestart(this.currentMode);
    });

    desktopActions.append(this.soundBtn, this.rulesBtn, this.restartBtn);

    // Language toggle (always visible in Row 1)
    this.langBtn = document.createElement('button');
    this.langBtn.type = 'button';
    this.langBtn.className = 'hud-btn';
    this.langBtn.dataset.testid = 'game-lang-toggle';
    this.langBtn.addEventListener('click', () => {
      this.callbacks.onToggleLocale();
    });

    // Pause / Menu button (always visible in Row 1)
    this.pauseBtn = document.createElement('button');
    this.pauseBtn.type = 'button';
    this.pauseBtn.className = 'hud-btn';
    this.pauseBtn.dataset.testid = 'hud-pause-btn';
    const pauseIcon = document.createElement('span');
    pauseIcon.setAttribute('aria-hidden', 'true');
    pauseIcon.textContent = '☰';
    this.pauseBtnText = document.createElement('span');
    this.pauseBtnText.className = 'hud-btn-label-mobile-hide';
    this.pauseBtn.append(pauseIcon, this.pauseBtnText);
    this.pauseBtn.addEventListener('click', () => {
      this.openDialog('pause');
    });

    controlsCluster.append(desktopActions, this.langBtn, this.pauseBtn);
    rowPrimary.append(navCluster, controlsCluster);

    // Row 2: Compact metrics strip
    this.metricsRow = document.createElement('div');
    this.metricsRow.className = 'hud-row-metrics';
    this.metricsRow.tabIndex = 0;
    this.metricsRow.setAttribute('role', 'region');

    this.desktopHintEl = document.createElement('span');
    this.desktopHintEl.className = 'hud-desktop-hint';

    this.hudHeader.append(rowPrimary, this.metricsRow);

    // Main stage landmark
    this.mainEl = document.createElement('main');
    this.mainEl.id = 'main-content';
    this.mainEl.className = 'game-stage-main';
    this.mainEl.tabIndex = -1;

    this.stageEl = document.createElement('div');
    this.stageEl.className = 'canvas-stage';

    this.canvasEl = document.createElement('canvas');
    this.canvasEl.className = 'game-canvas';
    this.canvasEl.tabIndex = 0;

    this.overlayCanvasEl = document.createElement('canvas');
    this.overlayCanvasEl.className = 'overlay-canvas';
    this.overlayCanvasEl.setAttribute('aria-hidden', 'true');

    this.toastEl = document.createElement('div');
    this.toastEl.className = 'game-toast';
    this.toastEl.setAttribute('role', 'status');
    this.toastEl.hidden = true;

    this.actionBtn = document.createElement('button');
    this.actionBtn.type = 'button';
    this.actionBtn.className = 'floating-action-btn';
    this.actionBtn.dataset.testid = 'floating-action-btn';
    this.actionBtn.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      this.callbacks.onActionPress(true);
    });
    this.actionBtn.addEventListener('pointerup', () => {
      this.callbacks.onActionPress(false);
    });
    this.actionBtn.addEventListener('pointercancel', () => {
      this.callbacks.onActionPress(false);
    });
    this.actionBtn.addEventListener('click', (e) => {
      // Keyboard Enter/Space activation fallback
      if (e.detail === 0) {
        this.callbacks.onActionPulse();
      }
    });

    this.stageEl.append(
      this.canvasEl,
      this.overlayCanvasEl,
      this.toastEl,
      this.actionBtn,
    );

    // Native <dialog> (per Modern Web Guidance: no role="dialog", no aria-modal, no custom focus trap)
    this.dialogEl = document.createElement('dialog');
    this.dialogEl.className = 'arcade-dialog';
    this.dialogEl.setAttribute('aria-labelledby', 'arcade-dialog-title');

    this.dialogBodyEl = document.createElement('div');
    this.dialogBodyEl.className = 'dialog-body';

    const dialogHeader = document.createElement('div');
    dialogHeader.className = 'dialog-header';

    const dialogHeadText = document.createElement('div');
    this.dialogTitleEl = document.createElement('h1');
    this.dialogTitleEl.id = 'arcade-dialog-title';
    this.dialogTitleEl.className = 'dialog-title';

    this.dialogSubtitleEl = document.createElement('p');
    this.dialogSubtitleEl.className = 'dialog-subtitle';

    dialogHeadText.append(this.dialogTitleEl, this.dialogSubtitleEl);

    this.dialogRendererBadgeEl = document.createElement('span');
    this.dialogRendererBadgeEl.className = 'renderer-chip';

    dialogHeader.append(dialogHeadText, this.dialogRendererBadgeEl);

    this.dialogContentEl = document.createElement('div');
    this.dialogContentEl.className = 'dialog-section';

    this.dialogBodyEl.append(dialogHeader, this.dialogContentEl);
    this.dialogEl.appendChild(this.dialogBodyEl);

    this.dialogEl.addEventListener('close', () => {
      const rv = this.dialogEl.returnValue;
      this.dialogEl.returnValue = '';
      const wasActive = this.activeDialog;
      this.activeDialog = null;

      if (rv === 'back') {
        this.callbacks.onBack();
        return;
      }
      if (rv === 'restart' || rv === 'play-again') {
        this.callbacks.onRestart(this.currentMode);
        this.callbacks.onPauseChange(false);
        return;
      }
      if (wasActive !== null) {
        this.callbacks.onPauseChange(false);
      }
    });

    // Safari fallback for closedby="any"
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const isOutside = (e: PointerEvent): boolean => {
        const r = this.dialogEl.getBoundingClientRect();
        return (
          e.clientX < r.left ||
          e.clientX > r.right ||
          e.clientY < r.top ||
          e.clientY > r.bottom
        );
      };
      this.dialogEl.addEventListener('pointerdown', (e) => {
        this.pressedOutsideDialog =
          this.dialogEl.getAttribute('closedby') === 'any' && isOutside(e);
      });
      this.dialogEl.addEventListener('pointerup', (e) => {
        if (
          this.pressedOutsideDialog &&
          this.dialogEl.getAttribute('closedby') === 'any' &&
          isOutside(e)
        ) {
          this.dialogEl.close();
        }
        this.pressedOutsideDialog = false;
      });
    }

    this.mainEl.append(this.stageEl, this.dialogEl);
    this.root.append(this.hudHeader, this.mainEl);
  }

  private renderStaticTexts(): void {
    const loc = this.locale;

    this.skipLink.textContent = t('skipToContent', loc);
    this.hudHeader.setAttribute('aria-label', t('hudLandmarkAriaLabel', loc));
    this.metricsRow.setAttribute('aria-label', t('hudMetricsRegionLabel', loc));
    this.mainEl.setAttribute('aria-label', t('gameStageAriaLabel', loc));

    this.backBtnText.textContent = t('backToDashboard', loc);
    this.backBtn.setAttribute('aria-label', t('backButtonAriaLabel', loc));

    this.titleEl.textContent = pickLocalized(this.game.meta.title, loc);

    this.renderSoundButton();

    this.rulesBtnText.textContent = t('helpRules', loc);
    this.rulesBtn.setAttribute('aria-label', t('helpButtonAriaLabel', loc));

    this.restartBtnText.textContent = t('restartRound', loc);
    this.restartBtn.setAttribute('aria-label', t('restartRound', loc));

    this.langBtn.textContent = t('langToggleLabel', loc);
    this.langBtn.setAttribute('aria-label', t('langToggleAriaLabel', loc));
    this.langBtn.setAttribute('aria-pressed', loc === 'hi' ? 'true' : 'false');

    this.pauseBtnText.textContent = t('pauseMenuButton', loc);
    this.pauseBtn.setAttribute('aria-label', t('pauseMenuAriaLabel', loc));

    this.desktopHintEl.textContent = pickLocalized(this.game.meta.controlsHint, loc);

    if (this.game.meta.actionButtonLabel) {
      const label = pickLocalized(this.game.meta.actionButtonLabel, loc);
      this.actionBtn.hidden = false;
      this.actionBtn.textContent = label;
      this.actionBtn.setAttribute('aria-label', label);
    } else {
      this.actionBtn.hidden = true;
    }

    this.renderDialogRendererBadge();
    this.updateCanvasAriaLabel();
  }

  private renderSoundButton(): void {
    const loc = this.locale;
    this.soundBtnIcon.textContent = this.muted ? '🔇' : '🔊';
    const label = this.muted ? t('soundOff', loc) : t('soundOn', loc);
    this.soundBtnText.textContent = label;
    this.soundBtn.setAttribute('aria-label', `${t('soundToggleAriaLabel', loc)} (${label})`);
    this.soundBtn.setAttribute('aria-pressed', this.muted ? 'true' : 'false');
  }

  private renderDialogRendererBadge(): void {
    this.dialogRendererBadgeEl.dataset.mode = this.rendererMode;
    this.dialogRendererBadgeEl.textContent =
      this.rendererMode === 'webgpu'
        ? t('rendererWebgpu', this.locale)
        : t('rendererCanvas2d', this.locale);
  }

  private updateCanvasAriaLabel(): void {
    const loc = this.locale;
    const gameTitle = pickLocalized(this.game.meta.title, loc);
    const scoreStr = formatSignedScore(this.lastSnapshot?.score ?? 0, loc);
    this.canvasEl.setAttribute(
      'aria-label',
      formatTemplate('canvasAriaLabelTemplate', { game: gameTitle, score: scoreStr }, loc),
    );
  }

  private createMetricPill(
    label: string,
    value: string,
    tone: 'neutral' | 'positive' | 'negative' | 'warning',
    testId: string,
    progress01?: number,
  ): HTMLDivElement {
    const pill = document.createElement('div');
    pill.className = 'metric-pill';
    pill.dataset.tone = tone;
    pill.dataset.testid = testId;

    const labelSpan = document.createElement('span');
    labelSpan.className = 'metric-pill-label';
    labelSpan.textContent = `${label}:`;

    const valueSpan = document.createElement('span');
    valueSpan.className = 'metric-pill-value';
    valueSpan.textContent = value;

    pill.append(labelSpan, valueSpan);

    if (typeof progress01 === 'number' && Number.isFinite(progress01)) {
      const clamped = Math.max(0, Math.min(1, progress01));
      const bar = document.createElement('span');
      bar.className = 'metric-progress';
      bar.setAttribute('aria-hidden', 'true');
      const fill = document.createElement('span');
      fill.className = 'metric-progress-fill';
      fill.style.inlineSize = `${Math.round(clamped * 100)}%`;
      bar.appendChild(fill);
      pill.appendChild(bar);
    }

    return pill;
  }

  private renderDialogBody(kind: Exclude<ActiveDialogKind, null>, applyAutofocus: boolean): void {
    const loc = this.locale;
    this.renderDialogRendererBadge();
    this.dialogContentEl.replaceChildren();

    if (kind === 'pause') {
      this.dialogTitleEl.textContent = t('pausedDialogTitle', loc);
      this.dialogSubtitleEl.textContent = t('pausedDialogSubtitle', loc);

      // Quick actions (Sound, Language, Rules) — vital on mobile where they live in Menu
      const quickGrid = document.createElement('div');
      quickGrid.className = 'dialog-actions-grid';

      const soundToggle = document.createElement('button');
      soundToggle.type = 'button';
      soundToggle.className = 'btn btn-ghost';
      soundToggle.dataset.dialogSoundBtn = 'true';
      const soundText = this.muted ? t('soundOff', loc) : t('soundOn', loc);
      soundToggle.textContent = `${this.muted ? '🔇' : '🔊'} ${soundText}`;
      soundToggle.setAttribute('aria-pressed', this.muted ? 'true' : 'false');
      soundToggle.setAttribute('aria-label', `${soundText} — ${t('soundToggleAriaLabel', loc)}`);
      soundToggle.addEventListener('click', () => {
        const nextMuted = this.callbacks.onToggleMute();
        this.setMuted(nextMuted);
      });

      const langToggle = document.createElement('button');
      langToggle.type = 'button';
      langToggle.className = 'btn btn-ghost';
      langToggle.dataset.testid = 'dialog-lang-toggle';
      langToggle.textContent = t('langToggleLabel', loc);
      langToggle.setAttribute('aria-label', t('langToggleAriaLabel', loc));
      langToggle.setAttribute('aria-pressed', loc === 'hi' ? 'true' : 'false');
      langToggle.addEventListener('click', () => {
        this.callbacks.onToggleLocale();
        // Keep focus on language toggle after re-render
        const updated = this.dialogContentEl.querySelector<HTMLButtonElement>(
          '[data-testid="dialog-lang-toggle"]',
        );
        updated?.focus();
      });

      const rulesBtn = document.createElement('button');
      rulesBtn.type = 'button';
      rulesBtn.className = 'btn btn-ghost';
      rulesBtn.textContent = `? ${t('helpRules', loc)}`;
      rulesBtn.addEventListener('click', () => {
        this.openDialog('rules');
      });

      quickGrid.append(soundToggle, langToggle, rulesBtn);
      this.dialogContentEl.appendChild(quickGrid);

      // Mode switcher
      if (this.game.modes.length > 0) {
        this.dialogContentEl.appendChild(this.buildModeSelector());
      }

      // Game-specific options (e.g. Fish speed)
      if (this.game.options && this.game.options.length > 0) {
        this.dialogContentEl.appendChild(this.buildOptionsSection());
      }

      // Dialog form buttons
      const form = document.createElement('form');
      form.method = 'dialog';
      form.className = 'dialog-footer-form';

      const backBtn = document.createElement('button');
      backBtn.type = 'submit';
      backBtn.value = 'back';
      backBtn.className = 'btn btn-ghost';
      backBtn.textContent = t('backToDashboard', loc);

      const restartBtn = document.createElement('button');
      restartBtn.type = 'submit';
      restartBtn.value = 'restart';
      restartBtn.className = 'btn btn-ghost';
      restartBtn.textContent = t('restartRound', loc);

      const resumeBtn = document.createElement('button');
      resumeBtn.type = 'submit';
      resumeBtn.value = 'resume';
      resumeBtn.className = 'btn btn-primary';
      resumeBtn.textContent = t('resumeGame', loc);
      if (applyAutofocus) {
        resumeBtn.autofocus = true;
      }

      form.append(backBtn, restartBtn, resumeBtn);
      this.dialogContentEl.appendChild(form);
      return;
    }

    if (kind === 'rules') {
      this.dialogTitleEl.textContent = `${pickLocalized(this.game.meta.title, loc)} — ${t('rulesDialogTitle', loc)}`;
      this.dialogSubtitleEl.textContent = pickLocalized(this.game.meta.subtitle, loc);

      const rulesHeading = document.createElement('h2');
      rulesHeading.className = 'dialog-section-title';
      rulesHeading.textContent = t('rulesDialogTitle', loc);

      const ul = document.createElement('ul');
      ul.className = 'rules-list';
      for (const rule of this.game.meta.rules) {
        const li = document.createElement('li');
        li.textContent = pickLocalized(rule, loc);
        ul.appendChild(li);
      }

      const controlsHeading = document.createElement('h2');
      controlsHeading.className = 'dialog-section-title';
      controlsHeading.textContent = t('controlsHintTitle', loc);

      const controlsP = document.createElement('p');
      controlsP.className = 'dialog-subtitle';
      controlsP.textContent = pickLocalized(this.game.meta.controlsHint, loc);

      this.dialogContentEl.append(rulesHeading, ul, controlsHeading, controlsP);

      const form = document.createElement('form');
      form.method = 'dialog';
      form.className = 'dialog-footer-form';

      const closeBtn = document.createElement('button');
      closeBtn.type = 'submit';
      closeBtn.value = 'close';
      closeBtn.className = 'btn btn-primary';
      closeBtn.textContent = t('resumeGame', loc);
      if (applyAutofocus) {
        closeBtn.autofocus = true;
      }

      form.appendChild(closeBtn);
      this.dialogContentEl.appendChild(form);
      return;
    }

    // Round Summary dialog (positive completion for timed modes, never death)
    const summary = this.lastSnapshot?.roundFinished;
    this.dialogTitleEl.textContent = summary
      ? pickLocalized(summary.title, loc)
      : t('roundSummaryTitle', loc);
    this.dialogSubtitleEl.textContent = summary
      ? pickLocalized(summary.subtitle, loc)
      : pickLocalized(this.game.meta.title, loc);

    if (summary && summary.summaryStats.length > 0) {
      const statsList = document.createElement('ul');
      statsList.className = 'summary-stats-list';
      for (const stat of summary.summaryStats) {
        const item = document.createElement('li');
        item.className = 'summary-stat-item';
        const label = document.createElement('span');
        label.className = 'summary-stat-label';
        label.textContent = pickLocalized(stat.label, loc);
        const value = document.createElement('strong');
        value.className = 'summary-stat-value';
        value.textContent = stat.value;
        item.append(label, value);
        statsList.appendChild(item);
      }
      this.dialogContentEl.appendChild(statsList);
    }

    const form = document.createElement('form');
    form.method = 'dialog';
    form.className = 'dialog-footer-form';

    const backBtn = document.createElement('button');
    backBtn.type = 'submit';
    backBtn.value = 'back';
    backBtn.className = 'btn btn-ghost';
    backBtn.textContent = t('backToDashboard', loc);

    const againBtn = document.createElement('button');
    againBtn.type = 'submit';
    againBtn.value = 'play-again';
    againBtn.className = 'btn btn-primary';
    againBtn.textContent = t('playAgain', loc);
    if (applyAutofocus) {
      againBtn.autofocus = true;
    }

    form.append(backBtn, againBtn);
    this.dialogContentEl.appendChild(form);
  }

  private buildModeSelector(): HTMLElement {
    const loc = this.locale;
    const fieldset = document.createElement('fieldset');
    fieldset.className = 'mode-group';

    const legend = document.createElement('legend');
    legend.className = 'dialog-section-title';
    legend.textContent = t('selectModeTitle', loc);
    fieldset.appendChild(legend);

    for (const mode of this.game.modes) {
      const label = document.createElement('label');
      label.className = 'mode-radio-card';

      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'arcade-game-mode';
      radio.value = mode.id;
      radio.checked = mode.id === this.currentMode;
      radio.className = 'visually-hidden';
      radio.addEventListener('change', () => {
        if (radio.checked) {
          this.currentMode = mode.id;
          this.callbacks.onModeChange(mode.id);
        }
      });

      const title = document.createElement('span');
      title.className = 'mode-radio-title';
      title.textContent = pickLocalized(mode.label, loc);

      const desc = document.createElement('span');
      desc.className = 'mode-radio-desc';
      desc.textContent = pickLocalized(mode.description, loc);

      label.append(radio, title, desc);
      fieldset.appendChild(label);
    }

    return fieldset;
  }

  private buildOptionsSection(): HTMLElement {
    const loc = this.locale;
    const container = document.createElement('div');
    container.className = 'dialog-section';

    const heading = document.createElement('h2');
    heading.className = 'dialog-section-title';
    heading.textContent = t('gameOptionsTitle', loc);
    container.appendChild(heading);

    for (const opt of this.game.options ?? []) {
      const optLabel = document.createElement('div');
      optLabel.className = 'mode-radio-title';
      optLabel.textContent = pickLocalized(opt.label, loc);
      container.appendChild(optLabel);

      const row = document.createElement('div');
      row.className = 'option-choices-row';
      const activeValue = this.game.getOption?.(opt.id) ?? opt.defaultValue;

      for (const choice of opt.choices) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'btn btn-ghost option-choice-btn';
        btn.textContent = pickLocalized(choice.label, loc);
        btn.setAttribute('aria-pressed', choice.value === activeValue ? 'true' : 'false');
        btn.addEventListener('click', () => {
          this.callbacks.onOptionChange(opt.id, choice.value);
          for (const sibling of row.querySelectorAll('button')) {
            sibling.setAttribute('aria-pressed', sibling === btn ? 'true' : 'false');
          }
        });
        row.appendChild(btn);
      }

      container.appendChild(row);
    }

    return container;
  }
}
