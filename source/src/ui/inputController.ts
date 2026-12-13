import type { InputState } from '../contracts';

export interface InputControllerOptions {
  onPauseToggle?: () => void;
  onUserGesture?: () => void;
}

const DIRECTIONAL_CODES = new Set([
  'ArrowUp',
  'ArrowDown',
  'ArrowLeft',
  'ArrowRight',
  'KeyW',
  'KeyA',
  'KeyS',
  'KeyD',
]);

const ACTION_CODES = new Set(['Space', 'ShiftLeft', 'ShiftRight']);

function clamp01(value: number): number {
  if (value <= 0) return 0;
  if (value >= 1) return 1;
  return value;
}

export class InputController {
  private canvas: HTMLCanvasElement;
  private options: InputControllerOptions;
  private heldKeys = new Set<string>();
  private pointerActive = false;
  private pointerDown = false;
  private activePointerId: number | null = null;
  private pointerNormX = 0.5;
  private pointerNormY = 0.5;
  private viewportW = 1;
  private viewportH = 1;
  private virtualActionPressed = false;
  private actionJustPressed = false;
  private prevActionCombined = false;
  private destroyed = false;

  constructor(canvas: HTMLCanvasElement, options: InputControllerOptions = {}) {
    this.canvas = canvas;
    this.options = options;
    this.syncViewportFromCanvas();
    this.attachWindowListeners();
    this.attachCanvasListeners(this.canvas);
  }

  public setViewportSize(cssWidth: number, cssHeight: number): void {
    this.viewportW = Math.max(1, cssWidth);
    this.viewportH = Math.max(1, cssHeight);
  }

  public setVirtualAction(pressed: boolean): void {
    if (pressed && !this.virtualActionPressed) {
      this.actionJustPressed = true;
      this.options.onUserGesture?.();
    }
    this.virtualActionPressed = pressed;
  }

  public pulseVirtualAction(): void {
    this.actionJustPressed = true;
    this.options.onUserGesture?.();
  }

  public rebindCanvas(newCanvas: HTMLCanvasElement): void {
    if (this.canvas === newCanvas || this.destroyed) {
      return;
    }
    this.detachCanvasListeners(this.canvas);
    this.canvas = newCanvas;
    this.pointerActive = false;
    this.pointerDown = false;
    this.activePointerId = null;
    this.syncViewportFromCanvas();
    this.attachCanvasListeners(this.canvas);
  }

  public resetState(): void {
    this.heldKeys.clear();
    this.pointerActive = false;
    this.pointerDown = false;
    this.activePointerId = null;
    this.virtualActionPressed = false;
    this.actionJustPressed = false;
    this.prevActionCombined = false;
  }

  public consumeFrameInput(): InputState {
    let moveX = 0;
    let moveY = 0;

    if (this.heldKeys.has('ArrowLeft') || this.heldKeys.has('KeyA')) moveX -= 1;
    if (this.heldKeys.has('ArrowRight') || this.heldKeys.has('KeyD')) moveX += 1;
    if (this.heldKeys.has('ArrowUp') || this.heldKeys.has('KeyW')) moveY -= 1;
    if (this.heldKeys.has('ArrowDown') || this.heldKeys.has('KeyS')) moveY += 1;

    if (moveX !== 0 && moveY !== 0) {
      const inv = 1 / Math.SQRT2;
      moveX *= inv;
      moveY *= inv;
    }

    const keyActionPressed =
      this.heldKeys.has('Space') ||
      this.heldKeys.has('ShiftLeft') ||
      this.heldKeys.has('ShiftRight');
    const actionPressed = keyActionPressed || this.virtualActionPressed;
    const justPressed = this.actionJustPressed || (actionPressed && !this.prevActionCombined);

    this.prevActionCombined = actionPressed;
    this.actionJustPressed = false;

    return {
      moveX,
      moveY,
      pointerActive: this.pointerActive,
      pointerDown: this.pointerDown,
      pointerNormX: this.pointerNormX,
      pointerNormY: this.pointerNormY,
      viewportW: this.viewportW,
      viewportH: this.viewportH,
      actionPressed,
      actionJustPressed: justPressed,
    };
  }

  public destroy(): void {
    if (this.destroyed) {
      return;
    }
    this.destroyed = true;
    this.detachWindowListeners();
    this.detachCanvasListeners(this.canvas);
    this.resetState();
  }

  private syncViewportFromCanvas(): void {
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      this.viewportW = rect.width;
      this.viewportH = rect.height;
    }
  }

  private updatePointerCoords(e: PointerEvent): void {
    const rect = this.canvas.getBoundingClientRect();
    const w = Math.max(1, rect.width || this.viewportW);
    const h = Math.max(1, rect.height || this.viewportH);
    this.viewportW = w;
    this.viewportH = h;
    this.pointerNormX = clamp01((e.clientX - rect.left) / w);
    this.pointerNormY = clamp01((e.clientY - rect.top) / h);
  }

  private isDialogOpen(): boolean {
    return typeof document !== 'undefined' && document.querySelector('dialog[open]') !== null;
  }

  private handleKeyDown = (e: KeyboardEvent): void => {
    if (this.isDialogOpen()) {
      return;
    }

    if (e.code === 'Escape' || e.code === 'KeyP') {
      if (!e.repeat) {
        e.preventDefault();
        this.options.onPauseToggle?.();
      }
      return;
    }

    const activeEl = document.activeElement;
    const isInteractiveHudFocused =
      activeEl instanceof HTMLElement &&
      activeEl !== this.canvas &&
      activeEl !== document.body &&
      (activeEl.tagName === 'BUTTON' ||
        activeEl.tagName === 'A' ||
        activeEl.tagName === 'INPUT' ||
        activeEl.tagName === 'SELECT');

    if (isInteractiveHudFocused && e.code === 'Space') {
      return;
    }

    if (DIRECTIONAL_CODES.has(e.code)) {
      e.preventDefault();
      this.heldKeys.add(e.code);
      this.pointerActive = false;
      this.options.onUserGesture?.();
      return;
    }

    if (ACTION_CODES.has(e.code)) {
      e.preventDefault();
      if (!this.heldKeys.has(e.code)) {
        this.actionJustPressed = true;
      }
      this.heldKeys.add(e.code);
      this.options.onUserGesture?.();
    }
  };

  private handleKeyUp = (e: KeyboardEvent): void => {
    this.heldKeys.delete(e.code);
  };

  private handleWindowBlur = (): void => {
    this.resetState();
  };

  private handlePointerDown = (e: PointerEvent): void => {
    if (e.button !== 0 && e.pointerType === 'mouse') {
      return;
    }
    this.options.onUserGesture?.();
    this.activePointerId = e.pointerId;
    this.pointerDown = true;
    this.pointerActive = true;
    this.updatePointerCoords(e);
    try {
      this.canvas.setPointerCapture(e.pointerId);
    } catch {
      // Ignore if pointer capture is unsupported
    }
  };

  private handlePointerMove = (e: PointerEvent): void => {
    if (!this.pointerDown) {
      return;
    }
    if (this.activePointerId !== null && e.pointerId !== this.activePointerId) {
      return;
    }
    this.pointerActive = true;
    this.updatePointerCoords(e);
  };

  private handlePointerUpOrCancel = (e: PointerEvent): void => {
    if (this.activePointerId !== null && e.pointerId !== this.activePointerId) {
      return;
    }
    this.pointerDown = false;
    this.pointerActive = false;
    this.activePointerId = null;
    try {
      if (this.canvas.hasPointerCapture(e.pointerId)) {
        this.canvas.releasePointerCapture(e.pointerId);
      }
    } catch {
      // Ignore
    }
  };

  private attachWindowListeners(): void {
    window.addEventListener('keydown', this.handleKeyDown);
    window.addEventListener('keyup', this.handleKeyUp);
    window.addEventListener('blur', this.handleWindowBlur);
  }

  private detachWindowListeners(): void {
    window.removeEventListener('keydown', this.handleKeyDown);
    window.removeEventListener('keyup', this.handleKeyUp);
    window.removeEventListener('blur', this.handleWindowBlur);
  }

  private attachCanvasListeners(canvas: HTMLCanvasElement): void {
    canvas.addEventListener('pointerdown', this.handlePointerDown);
    canvas.addEventListener('pointermove', this.handlePointerMove);
    canvas.addEventListener('pointerup', this.handlePointerUpOrCancel);
    canvas.addEventListener('pointercancel', this.handlePointerUpOrCancel);
  }

  private detachCanvasListeners(canvas: HTMLCanvasElement): void {
    canvas.removeEventListener('pointerdown', this.handlePointerDown);
    canvas.removeEventListener('pointermove', this.handlePointerMove);
    canvas.removeEventListener('pointerup', this.handlePointerUpOrCancel);
    canvas.removeEventListener('pointercancel', this.handlePointerUpOrCancel);
  }
}
