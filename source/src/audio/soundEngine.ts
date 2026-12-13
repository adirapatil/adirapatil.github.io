export type SoundCue = 'positive' | 'negative' | 'tierUp' | 'dash' | 'special';

export const MUTED_STORAGE_KEY = 'webgpu_arcade_muted';

function readStoredMuted(): boolean {
  try {
    return window.localStorage.getItem(MUTED_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

function writeStoredMuted(muted: boolean): void {
  try {
    window.localStorage.setItem(MUTED_STORAGE_KEY, muted ? '1' : '0');
  } catch {
    // Ignore storage errors
  }
}

export class SoundEngine {
  private ctx: AudioContext | null = null;
  private muted: boolean;

  constructor() {
    this.muted = typeof window !== 'undefined' ? readStoredMuted() : false;
  }

  public isMuted(): boolean {
    return this.muted;
  }

  public setMuted(muted: boolean): void {
    this.muted = muted;
    writeStoredMuted(muted);
  }

  public toggleMuted(): boolean {
    this.setMuted(!this.muted);
    if (!this.muted) {
      this.unlock();
    }
    return this.muted;
  }

  public unlock(): void {
    const ctx = this.ensureContext();
    if (ctx && ctx.state === 'suspended') {
      void ctx.resume().catch(() => {
        // Ignore autoplay restriction errors until next user gesture
      });
    }
  }

  public play(cue: SoundCue): void {
    if (this.muted) {
      return;
    }
    const ctx = this.ensureContext();
    if (!ctx) {
      return;
    }
    if (ctx.state === 'suspended') {
      void ctx.resume().catch(() => {});
    }

    const now = ctx.currentTime;
    switch (cue) {
      case 'positive':
        this.playTone(ctx, now, 520, 780, 0.09, 'sine', 0.12);
        break;
      case 'negative':
        this.playTone(ctx, now, 220, 110, 0.18, 'sawtooth', 0.11);
        break;
      case 'tierUp':
        this.playTone(ctx, now, 440, 554, 0.1, 'triangle', 0.13);
        this.playTone(ctx, now + 0.08, 554, 659, 0.1, 'triangle', 0.13);
        this.playTone(ctx, now + 0.16, 659, 880, 0.16, 'triangle', 0.14);
        break;
      case 'dash':
        this.playTone(ctx, now, 320, 640, 0.12, 'sine', 0.1);
        break;
      case 'special':
        this.playTone(ctx, now, 587, 880, 0.11, 'triangle', 0.12);
        this.playTone(ctx, now + 0.09, 880, 1174, 0.15, 'sine', 0.12);
        break;
    }
  }

  public destroy(): void {
    if (this.ctx) {
      void this.ctx.close().catch(() => {});
      this.ctx = null;
    }
  }

  private ensureContext(): AudioContext | null {
    if (this.ctx) {
      return this.ctx;
    }
    if (typeof window === 'undefined') {
      return null;
    }
    const AudioCtx =
      window.AudioContext ??
      (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) {
      return null;
    }
    try {
      this.ctx = new AudioCtx();
      return this.ctx;
    } catch {
      return null;
    }
  }

  private playTone(
    ctx: AudioContext,
    startTime: number,
    startFreq: number,
    endFreq: number,
    duration: number,
    type: OscillatorType,
    peakGain: number,
  ): void {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(startFreq, startTime);
    osc.frequency.exponentialRampToValueAtTime(Math.max(40, endFreq), startTime + duration);

    gain.gain.setValueAtTime(0.0001, startTime);
    gain.gain.linearRampToValueAtTime(peakGain, startTime + Math.min(0.015, duration * 0.2));
    gain.gain.exponentialRampToValueAtTime(0.0001, startTime + duration);

    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(startTime);
    osc.stop(startTime + duration + 0.01);
  }
}
