import type {
  GameFrameSnapshot,
  GameMeta,
  GameModeOption,
  GameOptionDef,
  HudMetric,
  IGameModule,
  InputState,
  Locale,
  LocalizedText,
  ParticleBurst,
  RenderInstance,
  RenderScene,
  ScoreEvent,
} from '../../contracts';
import {
  createMulberry32,
  getSpecies,
  getSpeedPreset,
  MAX_FISH_LEVEL,
  playerRadiusForLevel,
  SPEED_OPTION_CHOICES,
  xpRequiredForLevel,
  type FishSpeciesDef,
  type RgbaColor,
} from './species';

const WORLD_W = 2400;
const WORLD_H = 1560;
const TARGET_FISH_COUNT = 34;
const TARGET_URCHIN_COUNT = 10;
const TIMED_ROUND_SECONDS = 90;

interface PlayerFish {
  x: number;
  y: number;
  vx: number;
  vy: number;
  facing: 1 | -1;
  tilt: number;
  level: number;
  xp: number;
  xpNext: number;
  radius: number;
  targetRadius: number;
  power: number;
  invuln: number;
  swimPhase: number;
  mouthOpen: number;
  chompAnim: number;
  boostTapTimer: number;
}

interface OceanFish {
  id: number;
  level: number;
  spec: FishSpeciesDef;
  radius: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  facing: 1 | -1;
  tilt: number;
  swimPhase: number;
  turnTimer: number;
  mouthOpen: number;
}

interface SeaUrchin {
  id: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  radius: number;
  spin: number;
  bobPhase: number;
}

interface ShockwaveRing {
  x: number;
  y: number;
  startRadius: number;
  endRadius: number;
  color: RgbaColor;
  life: number;
  maxLife: number;
}

interface TransientPopup {
  x: number;
  y: number;
  text: LocalizedText;
  color: string;
  big: boolean;
  life: number;
  maxLife: number;
}

interface AmbientBubble {
  x: number;
  y: number;
  r: number;
  vy: number;
  wobble: number;
}

interface CoralProp {
  x: number;
  r: number;
  color: RgbaColor;
  accent: RgbaColor;
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function formatSignedDelta(delta: number): string {
  const n = Math.trunc(delta);
  return n >= 0 ? `+${n}` : `${n}`;
}

export class FishEvolutionGame implements IGameModule {
  public readonly id = 'fish-evolution' as const;
  public readonly worldW = WORLD_W;
  public readonly worldH = WORLD_H;
  public readonly defaultMode = 'endless';

  public readonly modes: GameModeOption[] = [
    {
      id: 'endless',
      label: { en: 'Endless Ocean', hi: 'असीमित सागर' },
      description: {
        en: 'Evolve freely from Lv.1 to Lv.10 — never die!',
        hi: 'लेवल 1 से 10 तक आज़ादी से बढ़ें — कभी न मरें!',
      },
    },
    {
      id: 'timed',
      label: { en: '90s Showcase', hi: '90 सेकंड शोकेस' },
      description: {
        en: 'Score as high as you can in 90 seconds!',
        hi: '90 सेकंड में ज़्यादा से ज़्यादा स्कोर बनाएं!',
      },
    },
  ];

  public readonly options: GameOptionDef[] = [
    {
      id: 'speed',
      label: { en: 'Swim Speed', hi: 'तैरने की स्पीड' },
      choices: SPEED_OPTION_CHOICES,
      defaultValue: 'medium',
    },
  ];

  public readonly meta: GameMeta = {
    id: 'fish-evolution',
    title: { en: 'Fish Evolution', hi: 'बड़ी मछली खाओ' },
    subtitle: {
      en: 'Eat Smaller Fish, Dodge Predators & Sea Urchins',
      hi: 'छोटी मछली खाओ, बड़ी मछली व समुद्री अर्चिन से बचो',
    },
    tagline: {
      en: 'Grow from a tiny minnow to a crowned ocean king across 10 levels.',
      hi: 'नन्ही मीनो से बढ़कर 10 लेवल में समुद्र के ताजदार राजा बनें।',
    },
    badge: { en: '10 Levels', hi: '10 लेवल' },
    rules: [
      {
        en: 'Eat fish at or below your level (Lv. <= Yours) to gain +25 to +1,000 points, XP, and ⚡ Power.',
        hi: 'अपने बराबर या छोटी मछली (Lv. <= आप) खाएं और +25 से +1,000 स्कोर, XP व ⚡ पावर पाएं।',
      },
      {
        en: 'Bumping larger predators (⚠️) or crimson Spiky Sea Urchins deducts -25 to -45 points (score can go below 0) and drains power — you NEVER die!',
        hi: 'बड़ी मछली (⚠️) या लाल कांटेदार समुद्री अर्चिन से टकराने पर -25 से -45 स्कोर कटता है (0 से नीचे भी जा सकता है) और पावर घटती है — आप कभी नहीं मरते!',
      },
      {
        en: 'Evolve across Levels 1 to 10 and unlock the Royal Ocean Crown at Level 5+.',
        hi: 'लेवल 1 से 10 तक विकसित हों और लेवल 5+ पर शाही समुद्री ताज पहनें।',
      },
      {
        en: 'Hold Space or tap Boost to surge forward using ⚡ Power.',
        hi: '⚡ पावर से तेज़ तैरने के लिए Space दबाएं या बूस्ट बटन टैप करें।',
      },
    ],
    controlsHint: {
      en: 'WASD / Arrows or Drag • Space = Boost',
      hi: 'WASD / तीर या ड्रैग • Space = बूस्ट',
    },
    accentColor: '#0ea5e9',
    icon: '🐠',
    actionButtonLabel: { en: 'Boost', hi: 'बूस्ट' },
  };

  private locale: Locale = 'en';
  private mode = this.defaultMode;
  private speedOption: 'slow' | 'medium' | 'fast' = 'medium';
  private rng: () => number = createMulberry32(0x46495348);
  private nextEntityId = 1;

  private player!: PlayerFish;
  private fishes: OceanFish[] = [];
  private urchins: SeaUrchin[] = [];
  private rings: ShockwaveRing[] = [];
  private popups: TransientPopup[] = [];
  private ambientBubbles: AmbientBubble[] = [];
  private corals: CoralProp[] = [];

  private pendingBursts: ParticleBurst[] = [];
  private lastScoreEvent: ScoreEvent | undefined;
  private pendingSoundCue: GameFrameSnapshot['soundCue'] | undefined;

  private toastText: LocalizedText | null = null;
  private toastTone: 'positive' | 'negative' | 'info' = 'info';
  private toastTimer = 0;

  private score = 0;
  private bestScore = 0;
  private bestLevel = 1;
  private eatenCount = 0;
  private timeElapsed = 0;
  private timeRemaining = TIMED_ROUND_SECONDS;
  private roundComplete = false;

  private camX = WORLD_W * 0.5;
  private camY = WORLD_H * 0.48;
  private camZoom = 0.9;
  private viewportW = 900;
  private viewportH = 600;
  private hasAppliedFirstViewport = false;
  private flashPositive = 0;
  private flashNegative = 0;
  private reducedMotion = false;

  constructor() {
    this.reset(this.defaultMode, 1337);
  }

  public init(locale: Locale): void {
    this.locale = locale;
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
  }

  public getOption(id: string): string {
    if (id === 'speed') {
      return this.speedOption;
    }
    return '';
  }

  public setOption(id: string, value: string): void {
    if (id === 'speed' && (value === 'slow' || value === 'medium' || value === 'fast')) {
      this.speedOption = value;
      const preset = getSpeedPreset(value);
      this.showToast(
        {
          en: `Swim speed: ${preset.label.en}`,
          hi: `स्पीड: ${preset.label.hi}`,
        },
        'info',
        1.8,
      );
    }
  }

  public reset(mode?: string, seed?: number): void {
    if (mode === 'endless' || mode === 'timed') {
      this.mode = mode;
    } else if (!mode) {
      this.mode = this.mode || this.defaultMode;
    } else {
      this.mode = this.defaultMode;
    }

    const effectiveSeed =
      typeof seed === 'number' && Number.isFinite(seed)
        ? Math.trunc(seed)
        : (Date.now() ^ 0x9e3779b9) >>> 0;
    this.rng = createMulberry32(effectiveSeed);
    this.nextEntityId = 1;

    this.score = 0;
    this.eatenCount = 0;
    this.bestLevel = Math.max(this.bestLevel, 1);
    this.timeElapsed = 0;
    this.timeRemaining = TIMED_ROUND_SECONDS;
    this.roundComplete = false;
    this.hasAppliedFirstViewport = false;
    this.flashPositive = 0;
    this.flashNegative = 0;
    this.pendingBursts = [];
    this.lastScoreEvent = undefined;
    this.pendingSoundCue = undefined;
    this.toastText = null;
    this.toastTimer = 0;
    this.rings = [];
    this.popups = [];

    this.player = {
      x: WORLD_W * 0.5,
      y: WORLD_H * 0.48,
      vx: 0,
      vy: 0,
      facing: 1,
      tilt: 0,
      level: 1,
      xp: 0,
      xpNext: xpRequiredForLevel(1),
      radius: playerRadiusForLevel(1),
      targetRadius: playerRadiusForLevel(1),
      power: 80,
      invuln: 0,
      swimPhase: 0,
      mouthOpen: 0.14,
      chompAnim: 0,
      boostTapTimer: 0,
    };

    this.camX = this.player.x;
    this.camY = this.player.y;
    this.camZoom = this.computeTargetZoom(this.player.radius, this.viewportW, this.viewportH);

    // Decorative seabed coral mounds & ambient bubbles
    const coralPalette: Array<{ color: RgbaColor; accent: RgbaColor }> = [
      { color: [0.98, 0.44, 0.52, 0.78], accent: [1.0, 0.72, 0.78, 0.9] },
      { color: [0.96, 0.58, 0.22, 0.78], accent: [1.0, 0.82, 0.48, 0.9] },
      { color: [0.75, 0.52, 0.99, 0.78], accent: [0.91, 0.78, 1.0, 0.9] },
      { color: [0.18, 0.82, 0.72, 0.78], accent: [0.6, 0.96, 0.88, 0.9] },
    ];
    this.corals = Array.from({ length: 18 }, (_, i) => {
      const palette = coralPalette[i % coralPalette.length];
      return {
        x: 90 + (i / 18) * (WORLD_W - 180) + this.rand(-35, 35),
        r: this.rand(24, 52),
        color: palette.color,
        accent: palette.accent,
      };
    });

    this.ambientBubbles = Array.from({ length: 34 }, () => ({
      x: this.rand(40, WORLD_W - 40),
      y: this.rand(40, WORLD_H - 90),
      r: this.rand(2.5, 7.0),
      vy: this.rand(20, 52),
      wobble: this.rand(0, Math.PI * 2),
    }));

    // Spawn guaranteed inviting Lv.1 fish within easy reach of spawn (safe, non-overlapping)
    this.fishes = [];
    const spec1 = getSpecies(1);
    const starterOffsets: Array<[number, number]> = [
      [135, 0],
      [95, -125],
      [95, 125],
      [-115, -120],
    ];
    for (const [ox, oy] of starterOffsets) {
      const dir: 1 | -1 = ox >= 0 ? 1 : -1;
      this.fishes.push({
        id: this.nextEntityId++,
        level: 1,
        spec: spec1,
        radius: spec1.radius,
        x: this.player.x + ox,
        y: this.player.y + oy,
        vx: dir * spec1.speed * 0.45,
        vy: this.rand(-10, 10),
        facing: dir,
        tilt: 0,
        swimPhase: this.rand(0, Math.PI * 2),
        turnTimer: this.rand(1.8, 3.8),
        mouthOpen: 0.1,
      });
    }

    for (let i = starterOffsets.length; i < TARGET_FISH_COUNT; i++) {
      this.fishes.push(this.spawnOceanFish(true));
    }

    // Spawn Spiky Sea Urchins: guarantee one within easy reach on the left-lower quadrant
    this.urchins = [
      {
        id: this.nextEntityId++,
        x: this.player.x - 185,
        y: this.player.y + 35,
        vx: 0,
        vy: 0,
        radius: 24,
        spin: 0,
        bobPhase: 0.4,
      },
    ];

    for (let i = 1; i < TARGET_URCHIN_COUNT; i++) {
      this.urchins.push(this.spawnSeaUrchin());
    }
  }

  public update(dt: number, input: InputState, reducedMotion: boolean): GameFrameSnapshot {
    const safeDt = clamp(Number.isFinite(dt) ? dt : 0.016, 0.001, 0.05);
    this.reducedMotion = reducedMotion;
    this.viewportW = Math.max(1, input.viewportW || this.viewportW);
    this.viewportH = Math.max(1, input.viewportH || this.viewportH);

    // Clear one-shot per-tick cues
    this.pendingBursts = [];
    this.lastScoreEvent = undefined;
    this.pendingSoundCue = undefined;

    this.timeElapsed += safeDt;
    this.flashPositive = Math.max(0, this.flashPositive - safeDt * 2.4);
    this.flashNegative = Math.max(0, this.flashNegative - safeDt * 2.4);
    if (this.toastTimer > 0) {
      this.toastTimer = Math.max(0, this.toastTimer - safeDt);
      if (this.toastTimer === 0) {
        this.toastText = null;
      }
    }

    // Animate ambient bubbles
    const motionScale = reducedMotion ? 0.25 : 1;
    for (const b of this.ambientBubbles) {
      b.y -= b.vy * safeDt * motionScale;
      b.x += Math.sin(this.timeElapsed * 1.6 + b.wobble) * 9 * safeDt * motionScale;
      if (b.y < 16) {
        b.y = WORLD_H - 70;
        b.x = this.rand(40, WORLD_W - 40);
      }
    }

    if (this.mode === 'timed' && !this.roundComplete) {
      this.timeRemaining = Math.max(0, this.timeRemaining - safeDt);
      if (this.timeRemaining <= 0) {
        this.roundComplete = true;
        return this.buildSnapshot();
      }
    }

    if (this.roundComplete) {
      return this.buildSnapshot();
    }

    const p = this.player;
    if (!this.hasAppliedFirstViewport) {
      this.hasAppliedFirstViewport = true;
      this.camZoom = this.computeTargetZoom(p.radius, this.viewportW, this.viewportH);
    }

    if (p.invuln > 0) {
      p.invuln = Math.max(0, p.invuln - safeDt);
    }
    if (p.chompAnim > 0) {
      p.chompAnim = Math.max(0, p.chompAnim - safeDt * 5.2);
    }
    if (p.boostTapTimer > 0) {
      p.boostTapTimer = Math.max(0, p.boostTapTimer - safeDt);
    }

    // Smooth size evolution
    p.radius = lerp(p.radius, p.targetRadius, 1 - Math.exp(-6.5 * safeDt));

    // Boost & Power management (never lethal)
    if (input.actionJustPressed) {
      if (p.power > 4) {
        p.boostTapTimer = 0.36;
        this.pendingSoundCue = 'dash';
      }
    }
    const wantsBoost = input.actionPressed || p.boostTapTimer > 0;
    const boosting = wantsBoost && p.power > 3;
    if (boosting) {
      p.power = Math.max(0, p.power - safeDt * 22);
    } else if (p.power < 45) {
      // Gentle passive recovery below 45% so player never gets permanently stuck
      p.power = Math.min(45, p.power + safeDt * 4.5);
    }

    const preset = getSpeedPreset(this.speedOption);
    const powerFactor = 0.88 + (p.power / 100) * 0.22;
    const baseSpeed =
      (preset.playerBase + p.level * 5.5) * powerFactor * (boosting ? preset.boostMult : 1);

    // Steering: keyboard vector OR pointer/touch unprojection
    const hasKeyMove = Math.abs(input.moveX) > 0.01 || Math.abs(input.moveY) > 0.01;
    if (hasKeyMove) {
      const mag = Math.hypot(input.moveX, input.moveY);
      const nx = mag > 1 ? input.moveX / mag : input.moveX;
      const ny = mag > 1 ? input.moveY / mag : input.moveY;
      p.vx = lerp(p.vx, nx * baseSpeed, 1 - Math.exp(-10 * safeDt));
      p.vy = lerp(p.vy, ny * baseSpeed, 1 - Math.exp(-10 * safeDt));
    } else if (input.pointerActive || input.pointerDown) {
      const screenX = input.pointerNormX * this.viewportW;
      const screenY = input.pointerNormY * this.viewportH;
      const worldX = (screenX - this.viewportW * 0.5) / this.camZoom + this.camX;
      const worldY = (screenY - this.viewportH * 0.5) / this.camZoom + this.camY;
      const rx = worldX - p.x;
      const ry = worldY - p.y;
      const dist = Math.hypot(rx, ry);
      if (dist > 8) {
        const throttle = clamp(dist / 76, 0.2, 1);
        p.vx = lerp(p.vx, (rx / dist) * baseSpeed * throttle, 1 - Math.exp(-10 * safeDt));
        p.vy = lerp(p.vy, (ry / dist) * baseSpeed * throttle, 1 - Math.exp(-10 * safeDt));
      } else {
        p.vx *= Math.exp(-12 * safeDt);
        p.vy *= Math.exp(-12 * safeDt);
      }
    } else {
      p.vx *= Math.exp(-6.5 * safeDt);
      p.vy *= Math.exp(-6.5 * safeDt);
    }

    p.x = clamp(p.x + p.vx * safeDt, p.radius + 18, WORLD_W - p.radius - 18);
    p.y = clamp(p.y + p.vy * safeDt, p.radius + 26, WORLD_H - p.radius - 76);

    const pSpeed = Math.hypot(p.vx, p.vy);
    if (Math.abs(p.vx) > 6) {
      p.facing = p.vx >= 0 ? 1 : -1;
    }
    const targetTilt =
      pSpeed > 12 ? clamp((p.vy / (pSpeed || 1)) * 0.42, -0.45, 0.45) : 0;
    p.tilt = lerp(p.tilt, targetTilt, 1 - Math.exp(-10 * safeDt));
    p.swimPhase += safeDt * (4.5 + pSpeed * 0.04) * (reducedMotion ? 0.35 : 1);

    if (boosting && !reducedMotion && this.rng() < 0.35) {
      this.pendingBursts.push({
        x: p.x - p.facing * p.radius * 1.15,
        y: p.y + this.rand(-p.radius * 0.25, p.radius * 0.25),
        count: 3,
        color: [0.73, 0.9, 0.99, 0.9],
        speed: 65,
        radius: 4.5,
      });
    }

    // Update Sea Urchins & check hazard collisions
    for (const u of this.urchins) {
      u.spin += safeDt * 0.9 * motionScale;
      u.bobPhase += safeDt * 1.7 * motionScale;
      u.x = clamp(u.x + u.vx * safeDt, 70, WORLD_W - 70);
      u.y = clamp(
        u.y + (u.vy + Math.sin(u.bobPhase) * 8) * safeDt,
        85,
        WORLD_H - 110,
      );
      if (u.x <= 75 || u.x >= WORLD_W - 75) u.vx = -u.vx;
      if (u.y <= 90 || u.y >= WORLD_H - 115) u.vy = -u.vy;

      const dx = p.x - u.x;
      const dy = p.y - u.y;
      const dist = Math.hypot(dx, dy);
      if (dist < p.radius * 0.8 + u.radius * 0.85 && p.invuln <= 0) {
        this.applyHazardPenalty(25, u.x, u.y, dx, dy, dist, {
          en: 'Ouch! Spiky Sea Urchin (-25)',
          hi: 'आउच! कांटेदार समुद्री अर्चिन (-25)',
        });
      }
    }

    // Update Ocean Fish AI, Eating & Predator Collisions
    let nearEdibleAhead = false;
    for (let i = this.fishes.length - 1; i >= 0; i--) {
      const f = this.fishes[i];
      const fx = f.x - p.x;
      const fy = f.y - p.y;
      const dist = Math.hypot(fx, fy);
      const canEat = f.level <= p.level;
      const isPredator = f.level > p.level;

      if (canEat && dist < p.radius * 2.5 + f.radius) {
        nearEdibleAhead = true;
      }

      f.turnTimer -= safeDt;
      const fishBaseSpd = f.spec.speed * preset.fishMult;
      let chasing = false;

      if (canEat && dist < p.radius * 3.0 + 85) {
        // Gentle flee so player can still chase and catch
        const awayX = fx / (dist || 1);
        const awayY = fy / (dist || 1);
        const fleeSpd = fishBaseSpd * 0.84;
        f.vx = lerp(f.vx, awayX * fleeSpd, 1 - Math.exp(-4.0 * safeDt));
        f.vy = lerp(f.vy, awayY * fleeSpd, 1 - Math.exp(-4.0 * safeDt));
      } else if (isPredator && dist < f.radius * 2.6 + 135 && p.invuln <= 0) {
        chasing = true;
        const toX = -fx / (dist || 1);
        const toY = -fy / (dist || 1);
        const huntSpd = Math.min(fishBaseSpd * 1.02, baseSpeed * 0.76);
        f.vx = lerp(f.vx, toX * huntSpd, 1 - Math.exp(-3.5 * safeDt));
        f.vy = lerp(f.vy, toY * huntSpd, 1 - Math.exp(-3.5 * safeDt));
      } else if (f.turnTimer <= 0) {
        f.turnTimer = this.rand(2.0, 4.8);
        const flipDir = this.rng() < 0.25 ? -f.facing : f.facing;
        f.vx = flipDir * fishBaseSpd * this.rand(0.68, 1.0);
        f.vy = this.rand(-16, 16);
      }

      if (f.x < 85) f.vx = Math.abs(f.vx) + 40;
      if (f.x > WORLD_W - 85) f.vx = -Math.abs(f.vx) - 40;
      if (f.y < 90) f.vy = Math.abs(f.vy) + 32;
      if (f.y > WORLD_H - 125) f.vy = -Math.abs(f.vy) - 32;

      f.x += f.vx * safeDt;
      f.y += f.vy * safeDt;

      if (Math.abs(f.vx) > 4) {
        f.facing = f.vx >= 0 ? 1 : -1;
      }
      const fSpeed = Math.hypot(f.vx, f.vy);
      f.tilt = lerp(
        f.tilt,
        clamp((f.vy / (fSpeed || 1)) * 0.35, -0.35, 0.35),
        1 - Math.exp(-8 * safeDt),
      );
      f.swimPhase += safeDt * (4.0 + fSpeed * 0.038) * (reducedMotion ? 0.35 : 1);
      f.mouthOpen = lerp(f.mouthOpen, chasing ? 0.88 : 0.1, 1 - Math.exp(-10 * safeDt));

      // Collision check
      const hitDist = p.radius * 0.84 + f.radius * 0.74;
      if (dist < hitDist) {
        if (canEat) {
          this.fishes.splice(i, 1);
          this.eatenCount++;

          const pts = f.spec.points;
          const xpGain = Math.max(1, Math.round(f.level * 1.35));
          const powerGain = Math.min(30, 12 + f.level * 3);

          this.score += pts;
          if (this.score > this.bestScore) {
            this.bestScore = this.score;
          }
          p.xp += xpGain;
          p.power = Math.min(100, p.power + powerGain);
          p.chompAnim = 1;
          this.flashPositive = 0.72;

          this.lastScoreEvent = {
            delta: pts,
            totalScore: this.score,
            worldX: f.x,
            worldY: f.y,
            label: `+${pts}`,
          };

          this.pendingSoundCue = 'positive';
          this.pendingBursts.push({
            x: f.x,
            y: f.y,
            count: 10 + f.level * 2,
            color: f.level === p.level ? [0.99, 0.88, 0.28, 1] : [0.22, 0.85, 0.96, 1],
            speed: 135,
            radius: 5.5,
          });
          this.rings.push({
            x: f.x,
            y: f.y,
            startRadius: f.radius * 0.7,
            endRadius: f.radius * 2.2,
            color: f.level === p.level ? [0.99, 0.88, 0.28, 0.9] : [0.53, 0.94, 0.67, 0.9],
            life: 0,
            maxLife: 0.42,
          });
          this.popups.push({
            x: f.x,
            y: f.y - f.radius - 32,
            text: { en: `+${pts}`, hi: `+${pts}` },
            color: f.level >= p.level ? '#fde047' : '#86efac',
            big: f.level >= p.level,
            life: 0,
            maxLife: 0.82,
          });

          while (p.xp >= p.xpNext && p.level < MAX_FISH_LEVEL) {
            this.triggerLevelUp();
          }
          if (p.level >= MAX_FISH_LEVEL && p.xp >= p.xpNext) {
            p.xp = p.xpNext;
          }
          continue;
        } else if (p.invuln <= 0) {
          const levelDiff = f.level - p.level;
          const penalty = levelDiff >= 3 ? 45 : levelDiff === 2 ? 35 : 25;
          const predName = f.spec.name;
          this.applyHazardPenalty(
            penalty,
            f.x,
            f.y,
            p.x - f.x,
            p.y - f.y,
            dist,
            {
              en: `Bumped Lv.${f.level} ${predName.en} (-${penalty})`,
              hi: `लेवल ${f.level} ${predName.hi} से टक्कर (-${penalty})`,
            },
          );
        }
      }
    }

    // Keep ocean populated
    while (this.fishes.length < TARGET_FISH_COUNT) {
      this.fishes.push(this.spawnOceanFish(false));
    }

    // Mouth animation
    const targetMouth = p.chompAnim > 0.35 ? 0 : nearEdibleAhead ? 0.92 : 0.14;
    p.mouthOpen = lerp(p.mouthOpen, targetMouth, 1 - Math.exp(-15 * safeDt));

    // Update shockwaves & transient popups
    for (let i = this.rings.length - 1; i >= 0; i--) {
      this.rings[i].life += safeDt;
      if (this.rings[i].life >= this.rings[i].maxLife) {
        this.rings.splice(i, 1);
      }
    }
    for (let i = this.popups.length - 1; i >= 0; i--) {
      const pop = this.popups[i];
      pop.life += safeDt;
      pop.y -= 36 * safeDt;
      if (pop.life >= pop.maxLife) {
        this.popups.splice(i, 1);
      }
    }

    // Smooth camera follow & zoom
    const targetZoom = this.computeTargetZoom(p.radius, this.viewportW, this.viewportH);
    this.camZoom = lerp(this.camZoom, targetZoom, 1 - Math.exp(-3.6 * safeDt));
    const hw = this.viewportW / (2 * this.camZoom);
    const hh = this.viewportH / (2 * this.camZoom);
    const tx = hw * 2 >= WORLD_W ? WORLD_W * 0.5 : clamp(p.x, hw - 24, WORLD_W - hw + 24);
    const ty = hh * 2 >= WORLD_H ? WORLD_H * 0.5 : clamp(p.y, hh - 24, WORLD_H - hh + 24);
    this.camX = lerp(this.camX, tx, 1 - Math.exp(-8.5 * safeDt));
    this.camY = lerp(this.camY, ty, 1 - Math.exp(-8.5 * safeDt));

    return this.buildSnapshot();
  }

  public getRenderScene(): RenderScene {
    const instances: RenderInstance[] = [];
    const floatingTexts: RenderScene['floatingTexts'] = [];

    // 1. Seabed corals & ambient bubbles (background instances)
    for (const c of this.corals) {
      instances.push({
        x: c.x,
        y: WORLD_H - 54,
        scaleX: c.r,
        scaleY: c.r * 0.72,
        rotation: 0,
        shape: 0,
        color: c.color,
        accentColor: c.accent,
        param0: 0.25,
        param1: 0,
      });
    }

    for (const b of this.ambientBubbles) {
      instances.push({
        x: b.x,
        y: b.y,
        scaleX: b.r,
        scaleY: b.r,
        rotation: 0,
        shape: 0,
        color: [0.82, 0.95, 1.0, 0.28],
        accentColor: [0.95, 0.99, 1.0, 0.55],
        param0: 0.2,
        param1: 0,
      });
    }

    // 2. Shockwave rings
    for (const ring of this.rings) {
      const progress = clamp(ring.life / ring.maxLife, 0, 1);
      const rad = lerp(ring.startRadius, ring.endRadius, 1 - Math.pow(1 - progress, 3));
      const alpha = (1 - progress) * ring.color[3];
      instances.push({
        x: ring.x,
        y: ring.y,
        scaleX: rad,
        scaleY: rad,
        rotation: 0,
        shape: 3,
        color: [ring.color[0], ring.color[1], ring.color[2], alpha],
        accentColor: [1, 1, 1, alpha * 0.7],
        param0: 0.14 * (1 - progress * 0.5),
        param1: progress,
      });
    }

    // 3. Spiky Sea Urchins (crimson glowing hazards)
    for (const u of this.urchins) {
      this.pushUrchinInstances(instances, u);
      floatingTexts.push({
        x: u.x,
        y: u.y - u.radius - 16,
        text: this.locale === 'hi' ? '⚠️ अर्चिन -25' : '⚠️ Urchin -25',
        color: '#fda4af',
        alpha: 0.94,
        scale: 0.9,
      });
    }

    // 4. Ocean Fish (sorted smaller -> larger so predators render above smaller prey)
    const sortedFish = this.fishes.slice().sort((a, b) => a.radius - b.radius);
    for (const f of sortedFish) {
      this.pushFishInstances(instances, {
        x: f.x,
        y: f.y,
        radius: f.radius,
        facing: f.facing,
        tilt: f.tilt,
        swimPhase: f.swimPhase,
        mouthOpen: f.mouthOpen,
        level: f.level,
        style: f.spec.style,
        bodyColor: f.spec.bodyColor,
        finColor: f.spec.finColor,
        accentColor: f.spec.accentColor,
        alpha: 1,
        isPlayer: false,
      });

      const canEat = f.level <= this.player.level;
      floatingTexts.push({
        x: f.x,
        y: f.y - f.radius - 15,
        text: canEat
          ? f.level === this.player.level
            ? `★ Lv.${f.level}`
            : `Lv.${f.level}`
          : `⚠️ Lv.${f.level}`,
        color: canEat ? (f.level === this.player.level ? '#fde047' : '#86efac') : '#fca5a5',
        alpha: 0.95,
        scale: canEat ? 0.88 : 0.96,
      });
    }

    // 5. Player Fish (with invulnerability shimmer and Lv.5+ Royal Crown)
    const p = this.player;
    const shimmerAlpha =
      p.invuln > 0 && Math.floor(this.timeElapsed * 14) % 2 === 0 ? 0.56 : 1.0;

    this.pushFishInstances(instances, {
      x: p.x,
      y: p.y,
      radius: p.radius,
      facing: p.facing,
      tilt: p.tilt,
      swimPhase: p.swimPhase,
      mouthOpen: p.mouthOpen,
      level: p.level,
      style: 'player',
      bodyColor: [1.0, 0.48, 0.18, shimmerAlpha],
      finColor: [0.98, 0.75, 0.14, shimmerAlpha],
      accentColor: [1.0, 0.97, 0.92, shimmerAlpha],
      alpha: shimmerAlpha,
      isPlayer: true,
    });

    floatingTexts.push({
      x: p.x,
      y: p.y - p.radius - (p.level >= 5 ? 28 : 18),
      text: this.locale === 'hi' ? `आप • Lv.${p.level}` : `You • Lv.${p.level}`,
      color: p.power <= 25 ? '#fca5a5' : '#fde047',
      alpha: 1,
      scale: 1.02,
    });

    // 6. Transient score / level-up popups
    for (const pop of this.popups) {
      const progress = clamp(pop.life / pop.maxLife, 0, 1);
      floatingTexts.push({
        x: pop.x,
        y: pop.y,
        text: this.locale === 'hi' ? pop.text.hi : pop.text.en,
        color: pop.color,
        alpha: 1 - progress * progress,
        scale: pop.big ? 1.24 : 1.0,
      });
    }

    return {
      worldW: WORLD_W,
      worldH: WORLD_H,
      camX: this.camX,
      camY: this.camY,
      camZoom: this.camZoom,
      backdrop: {
        theme: 1,
        time: this.timeElapsed,
        camX: this.camX,
        camY: this.camY,
        camZoom: this.camZoom,
        worldW: WORLD_W,
        worldH: WORLD_H,
        viewportW: this.viewportW,
        viewportH: this.viewportH,
        holeX: this.player.x,
        holeY: this.player.y,
        holeRadius: this.player.radius,
        flashNegative: this.flashNegative,
        flashPositive: this.flashPositive,
        reducedMotion: this.reducedMotion ? 1 : 0,
      },
      instances,
      particleBursts: this.pendingBursts,
      floatingTexts,
    };
  }

  public getWorldMetrics(): {
    playerX: number;
    playerY: number;
    nearestPositive?: { x: number; y: number };
    nearestNegative?: { x: number; y: number };
  } {
    const px = this.player.x;
    const py = this.player.y;

    let nearestPositive: { x: number; y: number } | undefined;
    let nearestPosDist = Infinity;
    let nearestNegative: { x: number; y: number } | undefined;
    let nearestNegDist = Infinity;

    for (const f of this.fishes) {
      const dist = Math.hypot(f.x - px, f.y - py);
      if (f.level <= this.player.level) {
        if (dist < nearestPosDist) {
          nearestPosDist = dist;
          nearestPositive = { x: f.x, y: f.y };
        }
      } else if (dist < nearestNegDist) {
        nearestNegDist = dist;
        nearestNegative = { x: f.x, y: f.y };
      }
    }

    for (const u of this.urchins) {
      const dist = Math.hypot(u.x - px, u.y - py);
      if (dist < nearestNegDist) {
        nearestNegDist = dist;
        nearestNegative = { x: u.x, y: u.y };
      }
    }

    return {
      playerX: px,
      playerY: py,
      nearestPositive,
      nearestNegative,
    };
  }

  public destroy(): void {
    this.fishes = [];
    this.urchins = [];
    this.rings = [];
    this.popups = [];
    this.pendingBursts = [];
  }

  private applyHazardPenalty(
    penalty: number,
    hazardX: number,
    hazardY: number,
    dx: number,
    dy: number,
    dist: number,
    toast: LocalizedText,
  ): void {
    const p = this.player;
    this.score -= penalty; // Freely goes negative below 0!
    p.power = clamp(p.power - 22, 0, 100);
    p.invuln = 1.4;
    this.flashNegative = 0.92;
    this.pendingSoundCue = 'negative';

    const nx = dist > 0.001 ? dx / dist : -p.facing;
    const ny = dist > 0.001 ? dy / dist : -0.35;
    p.vx = nx * 215;
    p.vy = ny * 215;

    this.lastScoreEvent = {
      delta: -penalty,
      totalScore: this.score,
      worldX: p.x,
      worldY: p.y,
      label: formatSignedDelta(-penalty),
    };

    this.pendingBursts.push({
      x: (p.x + hazardX) * 0.5,
      y: (p.y + hazardY) * 0.5,
      count: 14,
      color: [0.96, 0.25, 0.32, 1],
      speed: 145,
      radius: 5.5,
    });

    this.rings.push({
      x: p.x,
      y: p.y,
      startRadius: p.radius * 0.85,
      endRadius: p.radius * 2.4,
      color: [0.96, 0.26, 0.26, 0.95],
      life: 0,
      maxLife: 0.48,
    });

    this.popups.push({
      x: p.x,
      y: p.y - p.radius - 8,
      text: { en: `-${penalty}`, hi: `-${penalty}` },
      color: '#fca5a5',
      big: true,
      life: 0,
      maxLife: 0.95,
    });

    this.showToast(toast, 'negative', 2.2);
  }

  private triggerLevelUp(): void {
    const p = this.player;
    p.level = Math.min(MAX_FISH_LEVEL, p.level + 1);
    p.xp = Math.max(0, p.xp - p.xpNext);
    p.xpNext = xpRequiredForLevel(p.level);
    p.targetRadius = playerRadiusForLevel(p.level);
    p.invuln = Math.max(p.invuln, 1.4);
    p.power = 100;

    if (p.level > this.bestLevel) {
      this.bestLevel = p.level;
    }

    this.pendingSoundCue = 'tierUp';
    this.flashPositive = 0.95;

    this.rings.push({
      x: p.x,
      y: p.y,
      startRadius: p.radius * 0.8,
      endRadius: p.radius * 3.0,
      color: [0.99, 0.88, 0.28, 1],
      life: 0,
      maxLife: 0.62,
    });

    this.pendingBursts.push({
      x: p.x,
      y: p.y,
      count: 20,
      color: [0.99, 0.88, 0.28, 1],
      speed: 175,
      radius: 6.5,
    });

    this.popups.push({
      x: p.x,
      y: p.y - p.radius * 1.4,
      text: {
        en: `LEVEL UP! Lv.${p.level}`,
        hi: `लेवल अप! Lv.${p.level}`,
      },
      color: '#fde047',
      big: true,
      life: 0,
      maxLife: 1.15,
    });

    const unlocked = getSpecies(p.level);
    this.showToast(
      {
        en:
          p.level >= MAX_FISH_LEVEL
            ? `👑 Ocean King Lv.${p.level}! You rule the sea!`
            : `🎉 Level ${p.level}! Now eat ${unlocked.name.en} (Lv.${p.level})!`,
        hi:
          p.level >= MAX_FISH_LEVEL
            ? `👑 महा-लेवल ${p.level}! अब आप समुद्र के राजा हैं!`
            : `🎉 लेवल ${p.level}! अब ${unlocked.name.hi} (Lv.${p.level}) भी खाएं!`,
      },
      'positive',
      2.8,
    );
  }

  private showToast(text: LocalizedText, tone: 'positive' | 'negative' | 'info', duration = 2.4): void {
    this.toastText = text;
    this.toastTone = tone;
    this.toastTimer = duration;
  }

  private buildSnapshot(): GameFrameSnapshot {
    const p = this.player;
    const progress01 =
      p.level >= MAX_FISH_LEVEL ? 1 : clamp(p.xp / Math.max(1, p.xpNext), 0, 1);

    const metrics: HudMetric[] = [
      {
        id: 'level',
        label: { en: 'Level', hi: 'लेवल' },
        value: `Lv.${p.level}`,
        tone: 'positive',
        progress01,
      },
      {
        id: 'power',
        label: { en: '⚡ Power', hi: '⚡ पावर' },
        value: `${Math.round(p.power)}%`,
        tone: p.power <= 25 ? 'warning' : 'neutral',
        progress01: clamp(p.power / 100, 0, 1),
      },
    ];

    if (this.mode === 'timed') {
      const secs = Math.ceil(this.timeRemaining);
      metrics.push({
        id: 'time',
        label: { en: 'Time', hi: 'समय' },
        value: `${secs}s`,
        tone: secs <= 15 ? 'warning' : 'neutral',
      });
    } else {
      metrics.push({
        id: 'eaten',
        label: { en: 'Eaten', hi: 'खाईं' },
        value: String(this.eatenCount),
        tone: 'neutral',
      });
    }

    const snapshot: GameFrameSnapshot = {
      score: Math.trunc(this.score),
      bestScore: Math.trunc(this.bestScore),
      metrics,
      toastMessage:
        this.toastText && this.toastTimer > 0
          ? {
              text: this.locale === 'hi' ? this.toastText.hi : this.toastText.en,
              tone: this.toastTone,
            }
          : undefined,
      soundCue: this.pendingSoundCue,
      lastScoreEvent: this.lastScoreEvent,
    };

    if (this.roundComplete) {
      snapshot.roundFinished = {
        title: { en: 'Ocean Showcase Complete!', hi: 'समुद्री शोकेस पूरा!' },
        subtitle: {
          en: 'Great swim! Ready for another dive?',
          hi: 'शानदार तैराकी! क्या एक और गोता लगाएं?',
        },
        summaryStats: [
          {
            label: { en: 'Final Score', hi: 'अंतिम स्कोर' },
            value: formatSignedDelta(this.score),
          },
          {
            label: { en: 'Level Reached', hi: 'प्राप्त लेवल' },
            value: `Lv.${p.level}`,
          },
          {
            label: { en: 'Fish Eaten', hi: 'मछलियां खाईं' },
            value: String(this.eatenCount),
          },
        ],
      };
    }

    return snapshot;
  }

  private pushFishInstances(
    out: RenderInstance[],
    opts: {
      x: number;
      y: number;
      radius: number;
      facing: 1 | -1;
      tilt: number;
      swimPhase: number;
      mouthOpen: number;
      level: number;
      style: string;
      bodyColor: RgbaColor;
      finColor: RgbaColor;
      accentColor: RgbaColor;
      alpha: number;
      isPlayer: boolean;
    },
  ): void {
    const r = opts.radius;
    const f = opts.facing;
    const tilt = opts.tilt;
    const cosT = Math.cos(tilt);
    const sinT = Math.sin(tilt);
    const wag = Math.sin(opts.swimPhase) * 0.24;

    const toWorld = (lx: number, ly: number): [number, number] => {
      const fx = lx * f;
      return [opts.x + fx * cosT - ly * sinT, opts.y + fx * sinT + ly * cosT];
    };

    const bodyRx =
      opts.style === 'puffer'
        ? r * 1.02
        : opts.style === 'whale' || opts.style === 'shark'
          ? r * 1.32
          : r * 1.18;
    const bodyRy = opts.style === 'puffer' ? r * 0.94 : r * 0.74;

    // Tail fin (oscillating triangle pointing into the rear body joint)
    const tailAngle = (f === 1 ? tilt : Math.PI + tilt) + wag * f;
    const [tailX, tailY] = toWorld(-bodyRx * 1.12, Math.sin(opts.swimPhase) * r * 0.14);
    out.push({
      x: tailX,
      y: tailY,
      scaleX: r * 0.56,
      scaleY: r * 0.58,
      rotation: tailAngle,
      shape: 5,
      color: [opts.finColor[0], opts.finColor[1], opts.finColor[2], opts.alpha],
      accentColor: [0.05, 0.14, 0.25, opts.alpha],
      param0: 0.4,
      param1: opts.swimPhase,
    });

    // Dorsal fin (always on top -Y, angled slightly backward)
    const dorsalHeight =
      opts.style === 'shark' || opts.style === 'orca' || opts.style === 'barracuda'
        ? r * 0.54
        : r * 0.36;
    const [dorsalX, dorsalY] = toWorld(-r * 0.08, -bodyRy * 0.88);
    out.push({
      x: dorsalX,
      y: dorsalY,
      scaleX: dorsalHeight,
      scaleY: r * 0.34,
      rotation: tilt + (f === 1 ? -1.88 : -1.26),
      shape: 5,
      color: [opts.finColor[0], opts.finColor[1], opts.finColor[2], opts.alpha],
      accentColor: [0.05, 0.14, 0.25, opts.alpha],
      param0: 0.35,
      param1: 0,
    });

    // Swordfish bill
    if (opts.style === 'sword') {
      const [billX, billY] = toWorld(bodyRx * 1.18, 0);
      out.push({
        x: billX,
        y: billY,
        scaleX: r * 0.55,
        scaleY: r * 0.1,
        rotation: f === 1 ? tilt : Math.PI + tilt,
        shape: 5,
        color: [0.73, 0.9, 0.99, opts.alpha],
        accentColor: [0.05, 0.2, 0.35, opts.alpha],
        param0: 0.3,
        param1: 0,
      });
    }

    // Main Ellipse Body with chomp mouth param0
    out.push({
      x: opts.x,
      y: opts.y,
      scaleX: bodyRx,
      scaleY: bodyRy,
      rotation: f === 1 ? tilt : Math.PI + tilt,
      shape: 1,
      color: [opts.bodyColor[0], opts.bodyColor[1], opts.bodyColor[2], opts.alpha],
      accentColor: [opts.accentColor[0], opts.accentColor[1], opts.accentColor[2], opts.alpha],
      param0: clamp(opts.mouthOpen, 0, 1),
      param1: opts.swimPhase,
    });

    // Pectoral side fin (gentle flutter)
    const finFlap = Math.sin(opts.swimPhase * 1.15) * 0.22;
    const [pecX, pecY] = toWorld(-r * 0.06, bodyRy * 0.26);
    out.push({
      x: pecX,
      y: pecY,
      scaleX: r * 0.32,
      scaleY: r * 0.16,
      rotation: (f === 1 ? tilt : Math.PI + tilt) + finFlap * f,
      shape: 1,
      color: [opts.finColor[0], opts.finColor[1], opts.finColor[2], opts.alpha * 0.95],
      accentColor: [0.05, 0.14, 0.25, opts.alpha * 0.6],
      param0: 0,
      param1: 0,
    });

    // Glossy Eye (sclera + pupil)
    const eyeR = clamp(r * 0.21, 4, 15);
    const [eyeX, eyeY] = toWorld(bodyRx * 0.48, -bodyRy * 0.28);
    out.push({
      x: eyeX,
      y: eyeY,
      scaleX: eyeR,
      scaleY: eyeR,
      rotation: 0,
      shape: 0,
      color: [1, 1, 1, opts.alpha],
      accentColor: [0.04, 0.12, 0.24, opts.alpha],
      param0: 0.3,
      param1: 0,
    });

    const [pupilX, pupilY] = toWorld(bodyRx * 0.48 + eyeR * 0.22, -bodyRy * 0.28);
    out.push({
      x: pupilX,
      y: pupilY,
      scaleX: eyeR * 0.5,
      scaleY: eyeR * 0.5,
      rotation: 0,
      shape: 0,
      color: [0.06, 0.09, 0.16, opts.alpha],
      accentColor: [1, 1, 1, opts.alpha * 0.7],
      param0: 0.1,
      param1: 0,
    });

    // Royal Crown Prism for Lv.5+ player
    if (opts.isPlayer && opts.level >= 5) {
      const [crownBaseX, crownBaseY] = toWorld(bodyRx * 0.2, -bodyRy * 1.04);
      out.push({
        x: crownBaseX,
        y: crownBaseY,
        scaleX: r * 0.38,
        scaleY: r * 0.1,
        rotation: tilt,
        shape: 2,
        color: [0.99, 0.85, 0.22, opts.alpha],
        accentColor: [0.55, 0.3, 0.05, opts.alpha],
        param0: 0.45,
        param1: 0,
      });

      const [crownGemX, crownGemY] = toWorld(bodyRx * 0.2, -bodyRy * 1.28);
      out.push({
        x: crownGemX,
        y: crownGemY,
        scaleX: r * 0.26,
        scaleY: r * 0.26,
        rotation: tilt,
        shape: 4,
        color: [0.99, 0.88, 0.28, opts.alpha],
        accentColor: [0.22, 0.85, 0.98, opts.alpha],
        param0: 0.52,
        param1: 0.9,
      });
    }
  }

  private pushUrchinInstances(out: RenderInstance[], u: SeaUrchin): void {
    const spikeCount = 8;
    for (let i = 0; i < spikeCount; i++) {
      const angle = u.spin + (i / spikeCount) * Math.PI * 2;
      const dist = u.radius * 0.72;
      out.push({
        x: u.x + Math.cos(angle) * dist,
        y: u.y + Math.sin(angle) * dist,
        scaleX: u.radius * 0.52,
        scaleY: u.radius * 0.22,
        rotation: angle,
        shape: 5,
        color: [0.92, 0.16, 0.22, 1],
        accentColor: [1.0, 0.62, 0.62, 0.95],
        param0: 0.5,
        param1: u.bobPhase,
      });
    }

    // Crimson glowing core orb
    out.push({
      x: u.x,
      y: u.y,
      scaleX: u.radius * 0.64,
      scaleY: u.radius * 0.64,
      rotation: 0,
      shape: 0,
      color: [0.84, 0.12, 0.18, 1],
      accentColor: [1.0, 0.45, 0.48, 1],
      param0: 0.65,
      param1: u.bobPhase,
    });

    // Subtle crimson danger ring
    out.push({
      x: u.x,
      y: u.y,
      scaleX: u.radius * 1.32,
      scaleY: u.radius * 1.32,
      rotation: 0,
      shape: 3,
      color: [0.96, 0.24, 0.3, 0.42],
      accentColor: [1.0, 0.5, 0.5, 0.5],
      param0: 0.08,
      param1: u.bobPhase,
    });
  }

  private spawnOceanFish(initialScatter: boolean): OceanFish {
    const pLvl = this.player ? this.player.level : 1;
    const roll = this.rng();
    let lvl: number;
    if (roll < 0.36) {
      lvl = clamp(pLvl, 1, MAX_FISH_LEVEL);
    } else if (roll < 0.64) {
      lvl = clamp(pLvl - (this.rng() < 0.65 ? 1 : 2), 1, MAX_FISH_LEVEL);
    } else if (roll < 0.88) {
      lvl = clamp(pLvl + (this.rng() < 0.65 ? 1 : 2), 2, MAX_FISH_LEVEL);
    } else {
      lvl = clamp(pLvl + 3, 4, MAX_FISH_LEVEL);
    }

    const spec = getSpecies(lvl);
    const px = this.player.x;
    const py = this.player.y;
    const minSafeDist = lvl > pLvl ? 310 : 145;

    let x = WORLD_W * 0.5;
    let y = WORLD_H * 0.5;
    for (let attempt = 0; attempt < 22; attempt++) {
      if (initialScatter) {
        x = this.rand(100, WORLD_W - 100);
        y = this.rand(105, WORLD_H - 145);
      } else {
        const fromLeft = this.rng() < 0.5;
        const halfW = this.viewportW / (2 * Math.max(0.45, this.camZoom)) + 140;
        x = clamp(
          this.camX + (fromLeft ? -halfW : halfW) + this.rand(-160, 160),
          90,
          WORLD_W - 90,
        );
        y = this.rand(105, WORLD_H - 145);
      }
      if (Math.hypot(x - px, y - py) >= minSafeDist) {
        break;
      }
    }

    const dir: 1 | -1 = x < px ? 1 : -1;
    return {
      id: this.nextEntityId++,
      level: lvl,
      spec,
      radius: spec.radius,
      x,
      y,
      vx: dir * spec.speed * this.rand(0.72, 1.1),
      vy: this.rand(-20, 20),
      facing: dir,
      tilt: 0,
      swimPhase: this.rand(0, Math.PI * 2),
      turnTimer: this.rand(1.6, 4.2),
      mouthOpen: 0.1,
    };
  }

  private spawnSeaUrchin(): SeaUrchin {
    const px = this.player.x;
    const py = this.player.y;
    let x = 240;
    let y = 240;
    for (let attempt = 0; attempt < 25; attempt++) {
      x = this.rand(120, WORLD_W - 120);
      y = this.rand(130, WORLD_H - 150);
      if (Math.hypot(x - px, y - py) >= 320) {
        break;
      }
    }
    return {
      id: this.nextEntityId++,
      x,
      y,
      vx: this.rand(-18, 18),
      vy: this.rand(-12, 12),
      radius: 24,
      spin: this.rand(0, Math.PI * 2),
      bobPhase: this.rand(0, Math.PI * 2),
    };
  }

  private computeTargetZoom(radius: number, vw: number, vh: number): number {
    const base = clamp(Math.min(vw, vh) / 680, 0.72, 1.18);
    const zoom = (1.14 / Math.pow(radius / 26, 0.36)) * base;
    return clamp(zoom, 0.46, 1.32);
  }

  private rand(min: number, max: number): number {
    return min + this.rng() * (max - min);
  }
}
