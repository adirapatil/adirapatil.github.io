export type Locale = 'en' | 'hi';
export type GameId = 'hungry-hole' | 'fish-evolution' | 'neon-prism';
export type RendererMode = 'webgpu' | 'canvas2d';

export interface LocalizedText {
  en: string;
  hi: string;
}

export interface InputState {
  /** Normalized keyboard directional vector (-1..1 on each axis) */
  moveX: number;
  moveY: number;
  /** Pointer steering active state */
  pointerActive: boolean;
  pointerDown: boolean;
  /** Normalized canvas-relative coordinates (0..1) */
  pointerNormX: number;
  pointerNormY: number;
  /** Current canvas viewport dimensions in CSS pixels */
  viewportW: number;
  viewportH: number;
  /** Action trigger (Space / Shift / On-screen Boost button) */
  actionPressed: boolean;
  actionJustPressed: boolean;
}

export interface HudMetric {
  id: string;
  label: LocalizedText;
  value: string;
  localizedValue?: LocalizedText;
  tone?: 'neutral' | 'positive' | 'negative' | 'warning';
  progress01?: number; // Optional progress bar 0..1
}

export interface ScoreEvent {
  delta: number; // Signed: > 0 or < 0
  totalScore: number; // Current signed total score
  worldX: number;
  worldY: number;
  label?: string; // Optional localized micro-tag
}

export interface GameFrameSnapshot {
  score: number; // Signed integer (can be < 0, 0, or > 0)
  bestScore: number;
  metrics: HudMetric[];
  toastMessage?: { text: string; tone: 'positive' | 'negative' | 'info' };
  soundCue?: 'positive' | 'negative' | 'tierUp' | 'dash' | 'special';
  lastScoreEvent?: ScoreEvent;
  /** Optional round completion (ONLY for timed Arcade showcase mode, never death) */
  roundFinished?: {
    title: LocalizedText;
    subtitle: LocalizedText;
    summaryStats: Array<{ label: LocalizedText; value: string }>;
  };
}

/**
 * GPU-friendly instanced primitive rendered by WebGPU SDF shader (or Canvas2D fallback).
 * Packed into a 64-byte (16 x f32 = 4 x vec4<f32>) instance buffer stride:
 *   @location(0) posScale: vec4<f32> = (x, y, scaleX, scaleY)          [bytes 0..15]
 *   @location(1) meta:     vec4<f32> = (rotation, shape, param0, param1) [bytes 16..31]
 *   @location(2) color:    vec4<f32> = (r, g, b, a)                     [bytes 32..47]
 *   @location(3) accent:   vec4<f32> = (r, g, b, a)                     [bytes 48..63]
 */
export type SdfShapeKind =
  | 0 // Circle / orb
  | 1 // Ellipse / fish body
  | 2 // Rounded rectangle / building / barrier
  | 3 // Ring / shockwave
  | 4 // Star / diamond / prism
  | 5; // Triangle / fin / spike

export interface RenderInstance {
  x: number; // World X
  y: number; // World Y
  scaleX: number; // Half-width / radius X in world units
  scaleY: number; // Half-height / radius Y in world units
  rotation: number; // Radians
  shape: SdfShapeKind;
  color: [number, number, number, number]; // RGBA 0..1
  accentColor: [number, number, number, number]; // RGBA 0..1 (outline/eye/stripe/glow)
  param0: number; // Corner radius (0..1), mouth gap, or glow intensity
  param1: number; // Phase / animation parameter
}

/**
 * 16 floats = 64 bytes (4 x vec4<f32>) for strict WGSL 16-byte uniform alignment:
 *   u0: (theme, time, camX, camY)
 *   u1: (camZoom, worldW, worldH, viewportW)
 *   u2: (viewportH, holeX, holeY, holeRadius)
 *   u3: (flashNegative, flashPositive, reducedMotion, _pad)
 */
export interface BackdropUniforms {
  theme: 0 | 1 | 2; // 0: Hungry Hole park, 1: Ocean caustics, 2: Neon Prism grid
  time: number;
  camX: number;
  camY: number;
  camZoom: number;
  worldW: number;
  worldH: number;
  viewportW: number;
  viewportH: number;
  holeX: number; // Used for Hungry Hole radial pull / Fish light center / Prism ship
  holeY: number;
  holeRadius: number;
  flashNegative: number; // 0..1 subtle vignette pulse on negative score
  flashPositive: number; // 0..1 subtle glow pulse on positive score
  reducedMotion: number; // 0 or 1
}

/** One-shot particle burst emitted during a single update() tick (cleared next tick). */
export interface ParticleBurst {
  x: number;
  y: number;
  count: number;
  color: [number, number, number, number];
  speed: number;
  radius: number;
}

export interface FloatingText {
  x: number;
  y: number;
  text: string;
  color: string;
  alpha: number;
  scale: number;
}

export interface RenderScene {
  worldW: number;
  worldH: number;
  camX: number;
  camY: number;
  camZoom: number;
  backdrop: BackdropUniforms;
  instances: RenderInstance[];
  particleBursts: ParticleBurst[];
  floatingTexts: FloatingText[];
}

export interface GameModeOption {
  id: string;
  label: LocalizedText;
  description: LocalizedText;
}

export interface GameOptionChoice {
  value: string;
  label: LocalizedText;
}

export interface GameOptionDef {
  id: string;
  label: LocalizedText;
  choices: GameOptionChoice[];
  defaultValue: string;
}

export interface GameMeta {
  id: GameId;
  title: LocalizedText;
  subtitle: LocalizedText;
  tagline: LocalizedText;
  badge: LocalizedText;
  rules: LocalizedText[];
  controlsHint: LocalizedText;
  accentColor: string;
  icon: string;
  actionButtonLabel?: LocalizedText;
}

export interface IGameModule {
  readonly id: GameId;
  readonly meta: GameMeta;
  readonly worldW: number;
  readonly worldH: number;
  readonly modes: GameModeOption[];
  readonly defaultMode: string;
  readonly options?: GameOptionDef[];
  init(locale: Locale): void;
  setLocale(locale: Locale): void;
  getOption?(id: string): string;
  setOption?(id: string, value: string): void;
  reset(mode?: string, seed?: number): void;
  update(dt: number, input: InputState, reducedMotion: boolean): GameFrameSnapshot;
  getRenderScene(): RenderScene;
  destroy(): void;
}

export interface IRenderer {
  getMode(): RendererMode;
  getCanvas(): HTMLCanvasElement;
  resize(cssWidth: number, cssHeight: number, pixelWidth: number, pixelHeight: number): void;
  render(scene: RenderScene, dt: number): void;
  onModeChange(cb: (mode: RendererMode, canvas: HTMLCanvasElement) => void): () => void;
  destroy(): void;
}
