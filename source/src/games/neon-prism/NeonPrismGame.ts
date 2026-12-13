import type {
  FloatingText,
  GameFrameSnapshot,
  GameMeta,
  GameModeOption,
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
import { formatSignedScore } from '../../i18n';
import {
  clamp,
  collectibleColor,
  createSeededRng,
  findSafeRespawnPosition,
  makeCollectible,
  makeHazard,
  pushCollectibleInstances,
  pushHazardInstances,
  spawnInitialArena,
  type CollectibleEntity,
  type HazardEntity,
  type SeededRng,
  type ShockwaveRing,
} from './patterns';

const WORLD_W = 2000;
const WORLD_H = 1400;
const SURGE_DURATION_SEC = 90;
const PLAYER_RADIUS = 20;
const PLAYER_MAX_SPEED = 410;
const PLAYER_ACCEL = 2200;
const PLAYER_DRAG = 6.2;
const DASH_COOLDOWN_SEC = 1.6;
const DASH_ACTIVE_SEC = 0.55;
const DASH_IMPULSE = 640;
const MAGNET_RADIUS = 320;
const MAGNET_PULL_SPEED = 620;
const SHIELD_DURATION_SEC = 1.0;
const STREAK_DECAY_SEC = 4.2;

export interface WorldMetrics {
  playerX: number;
  playerY: number;
  nearestPositive?: { x: number; y: number };
  nearestNegative?: { x: number; y: number };
}

function streakMultiplierForCount(streakCount: number): number {
  if (streakCount >= 10) return 4;
  if (streakCount >= 6) return 3;
  if (streakCount >= 3) return 2;
  return 1;
}

function pickText(text: LocalizedText, locale: Locale): string {
  return locale === 'hi' ? text.hi : text.en;
}

export class NeonPrismGame implements IGameModule {
  public readonly id = 'neon-prism' as const;
  public readonly worldW = WORLD_W;
  public readonly worldH = WORLD_H;
  public readonly defaultMode = 'endless';

  public readonly modes: GameModeOption[] = [
    {
      id: 'endless',
      label: { en: 'Endless Synth', hi: 'अनंत सिंथ' },
      description: {
        en: 'Unlimited non-lethal neon arena with respawning prism waves.',
        hi: 'अनंत नियोन एरीना — बिना रुके खेलें, लगातार नए प्रिज्म तरंगें।',
      },
    },
    {
      id: 'surge',
      label: { en: 'Surge (90s)', hi: 'सर्ज (90 सेकंड)' },
      description: {
        en: '90-second high-energy showcase to maximize your +/- prism score.',
        hi: '90 सेकंड की तेज़ चुनौती — अपना उच्चतम +/- स्कोर बनाएं।',
      },
    },
  ];

  public readonly meta: GameMeta = {
    id: 'neon-prism',
    title: { en: 'Neon Prism', hi: 'नियोन प्रिज्म' },
    subtitle: {
      en: 'WebGPU compute particle trails & cyber prism arena',
      hi: 'वेबजीपीयू कण प्रवाह और चमकता प्रिज्म एरीना',
    },
    tagline: {
      en: 'Ride synth-grid trails, chain x4 prism streaks, and phase-dash past crimson glitch hazards.',
      hi: 'नियोन ग्रिड पर उड़ें, x4 प्रिज्म स्ट्रीक बनाएं, और लाल ग्लिच बाधाओं से बचें।',
    },
    badge: { en: 'GPU Particles', hi: 'जीपीयू कण' },
    rules: [
      {
        en: 'Collect Cyan Orbs (+15), Magenta Pulse Gems (+35), and Golden Star Prisms (+75) to build up to a x4 streak.',
        hi: 'नीले ऑर्ब (+15), मैजेंटा जेम (+35) और सुनहरे स्टार प्रिज्म (+75) बटोरकर x4 स्ट्रीक गुणक बनाएं।',
      },
      {
        en: 'Crimson Glitch Barriers & Void Mines subtract -20 to -35 points (score can drop below 0), reset your streak, and grant a 1.0s phase shield.',
        hi: 'लाल ग्लिच बैरियर और वॉइड माइन से टकराने पर -20 से -35 अंक घटते हैं (स्कोर शून्य से नीचे भी जा सकता है) और 1.0 सेकंड शील्ड मिलती है।',
      },
      {
        en: 'You never die! Press Space or Phase Dash to burst forward and magnet-pull nearby prisms.',
        hi: 'आप कभी नहीं हारते! Space या फेज़ डैश दबाकर तेज़ छलांग लगाएं और पास के प्रिज्म खींचें।',
      },
    ],
    controlsHint: {
      en: 'WASD / Arrows / Drag • Space = Phase Dash',
      hi: 'WASD / तीर / ड्रैग • Space = फेज़ डैश',
    },
    accentColor: '#22d3ee',
    icon: '💎',
    actionButtonLabel: { en: 'Phase Dash', hi: 'फेज़ डैश' },
  };

  private locale: Locale = 'en';
  private mode: string = this.defaultMode;
  private rng: SeededRng = createSeededRng(0x4e454f4e);
  private nextEntityId = 1;

  // Player state
  private playerX = WORLD_W * 0.5;
  private playerY = WORLD_H * 0.5;
  private playerVx = 0;
  private playerVy = 0;
  private playerAngle = -Math.PI * 0.5;

  // Camera & viewport
  private camX = WORLD_W * 0.5;
  private camY = WORLD_H * 0.5;
  private camZoom = 1;
  private viewportW = 1280;
  private viewportH = 720;

  // Gameplay & scoring state
  private time = 0;
  private timeRemaining = SURGE_DURATION_SEC;
  private score = 0;
  private bestScore = 0;
  private streakCount = 0;
  private multiplier = 1;
  private peakMultiplier = 1;
  private streakTimer = 0;
  private collectedCount = 0;
  private hazardHits = 0;

  // Abilities & feedback timers
  private dashCooldown = 0;
  private dashTimer = 0;
  private shieldTimer = 0;
  private trailTimer = 0;
  private flashPositive = 0;
  private flashNegative = 0;
  private lastReducedMotion = false;
  private roundComplete = false;

  // Toast
  private toastText: LocalizedText | null = null;
  private toastTone: 'positive' | 'negative' | 'info' = 'info';
  private toastTimer = 0;

  // Arena entities
  private collectibles: CollectibleEntity[] = [];
  private hazards: HazardEntity[] = [];
  private shockwaves: ShockwaveRing[] = [];
  private floatingTexts: FloatingText[] = [];
  private particleBursts: ParticleBurst[] = [];

  public init(locale: Locale): void {
    this.locale = locale;
    this.reset(this.defaultMode);
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
  }

  public reset(mode?: string, seed?: number): void {
    if (mode && this.modes.some((m) => m.id === mode)) {
      this.mode = mode;
    }

    const effectiveSeed =
      typeof seed === 'number' && Number.isFinite(seed) ? seed >>> 0 : 0x50524953;
    this.rng = createSeededRng(effectiveSeed);

    this.playerX = WORLD_W * 0.5;
    this.playerY = WORLD_H * 0.5;
    this.playerVx = 0;
    this.playerVy = 0;
    this.playerAngle = -Math.PI * 0.5;

    this.camX = this.playerX;
    this.camY = this.playerY;

    this.time = 0;
    this.timeRemaining = SURGE_DURATION_SEC;
    this.score = 0;
    this.streakCount = 0;
    this.multiplier = 1;
    this.peakMultiplier = 1;
    this.streakTimer = 0;
    this.collectedCount = 0;
    this.hazardHits = 0;

    this.dashCooldown = 0;
    this.dashTimer = 0;
    this.shieldTimer = 0;
    this.trailTimer = 0;
    this.flashPositive = 0;
    this.flashNegative = 0;
    this.roundComplete = false;

    this.toastText = null;
    this.toastTimer = 0;

    const spawned = spawnInitialArena(
      this.rng,
      WORLD_W,
      WORLD_H,
      this.playerX,
      this.playerY,
    );
    this.collectibles = spawned.collectibles;
    this.hazards = spawned.hazards;
    this.nextEntityId = spawned.nextId;

    this.shockwaves = [];
    this.floatingTexts = [];
    this.particleBursts = [];
  }

  public update(dt: number, input: InputState, reducedMotion: boolean): GameFrameSnapshot {
    const safeDt = Math.min(0.05, Math.max(0.001, Number.isFinite(dt) ? dt : 0.016));
    this.lastReducedMotion = reducedMotion;
    this.particleBursts = [];

    if (input.viewportW > 0 && input.viewportH > 0) {
      this.viewportW = input.viewportW;
      this.viewportH = input.viewportH;
    }
    this.camZoom = clamp(
      Math.min(this.viewportW / 900, this.viewportH / 660),
      0.72,
      1.2,
    );

    if (this.roundComplete) {
      return this.buildSnapshot(undefined, undefined);
    }

    this.time += safeDt;
    if (this.mode === 'surge') {
      this.timeRemaining = Math.max(0, this.timeRemaining - safeDt);
    }

    // Decay feedback timers
    this.dashCooldown = Math.max(0, this.dashCooldown - safeDt);
    this.dashTimer = Math.max(0, this.dashTimer - safeDt);
    this.shieldTimer = Math.max(0, this.shieldTimer - safeDt);
    this.flashPositive = Math.max(0, this.flashPositive - safeDt * 2.2);
    this.flashNegative = Math.max(0, this.flashNegative - safeDt * 2.0);
    if (this.toastTimer > 0) {
      this.toastTimer = Math.max(0, this.toastTimer - safeDt);
      if (this.toastTimer === 0) {
        this.toastText = null;
      }
    }

    if (this.streakTimer > 0) {
      this.streakTimer = Math.max(0, this.streakTimer - safeDt);
      if (this.streakTimer === 0 && this.streakCount > 0) {
        this.streakCount = 0;
        this.multiplier = 1;
      }
    }

    // Determine steering vector from keyboard or pointer unprojection
    let steerX = input.moveX;
    let steerY = input.moveY;
    const keyMag = Math.hypot(steerX, steerY);
    if (keyMag > 1) {
      steerX /= keyMag;
      steerY /= keyMag;
    }

    if (keyMag < 0.05 && input.pointerActive) {
      const screenX = input.pointerNormX * this.viewportW;
      const screenY = input.pointerNormY * this.viewportH;
      const targetWorldX = (screenX - this.viewportW * 0.5) / this.camZoom + this.camX;
      const targetWorldY = (screenY - this.viewportH * 0.5) / this.camZoom + this.camY;
      const dx = targetWorldX - this.playerX;
      const dy = targetWorldY - this.playerY;
      const dist = Math.hypot(dx, dy);
      if (dist > 6) {
        const gain = clamp(dist / 70, 0.25, 1);
        steerX = (dx / dist) * gain;
        steerY = (dy / dist) * gain;
      }
    }

    let soundCue: GameFrameSnapshot['soundCue'];
    let lastScoreEvent: ScoreEvent | undefined;

    // Action: Magnet / Phase Dash
    if ((input.actionJustPressed || input.actionPressed) && this.dashCooldown <= 0) {
      this.triggerPhaseDash(steerX, steerY, reducedMotion);
      soundCue = 'dash';
    }

    // Integrate player craft physics
    const speedFactor = this.dashTimer > 0 ? 1.45 : 1.0;
    this.playerVx += steerX * PLAYER_ACCEL * speedFactor * safeDt;
    this.playerVy += steerY * PLAYER_ACCEL * speedFactor * safeDt;

    const damping = Math.exp(-PLAYER_DRAG * safeDt);
    this.playerVx *= damping;
    this.playerVy *= damping;

    const maxSpeed = PLAYER_MAX_SPEED * (this.dashTimer > 0 ? 1.55 : 1.0);
    const speed = Math.hypot(this.playerVx, this.playerVy);
    if (speed > maxSpeed) {
      this.playerVx = (this.playerVx / speed) * maxSpeed;
      this.playerVy = (this.playerVy / speed) * maxSpeed;
    }

    this.playerX += this.playerVx * safeDt;
    this.playerY += this.playerVy * safeDt;

    // Soft arena boundary bounce
    const pad = PLAYER_RADIUS + 26;
    if (this.playerX < pad) {
      this.playerX = pad;
      this.playerVx = Math.abs(this.playerVx) * 0.4;
    } else if (this.playerX > WORLD_W - pad) {
      this.playerX = WORLD_W - pad;
      this.playerVx = -Math.abs(this.playerVx) * 0.4;
    }
    if (this.playerY < pad) {
      this.playerY = pad;
      this.playerVy = Math.abs(this.playerVy) * 0.4;
    } else if (this.playerY > WORLD_H - pad) {
      this.playerY = WORLD_H - pad;
      this.playerVy = -Math.abs(this.playerVy) * 0.4;
    }

    if (speed > 24) {
      this.playerAngle = Math.atan2(this.playerVy, this.playerVx);
    } else if (Math.hypot(steerX, steerY) > 0.1) {
      this.playerAngle = Math.atan2(steerY, steerX);
    }

    // Emit GPU compute particle wake when moving or dashing
    this.trailTimer -= safeDt;
    if ((speed > 75 || this.dashTimer > 0) && this.trailTimer <= 0) {
      this.trailTimer = this.dashTimer > 0 ? 0.035 : 0.075;
      const backX = this.playerX - Math.cos(this.playerAngle) * 18;
      const backY = this.playerY - Math.sin(this.playerAngle) * 18;
      this.emitBurst(
        backX,
        backY,
        this.dashTimer > 0 ? (reducedMotion ? 4 : 12) : reducedMotion ? 2 : 5,
        this.dashTimer > 0 ? [0.65, 0.45, 1.0, 1] : [0.10, 0.90, 1.0, 1],
        this.dashTimer > 0 ? 150 : 75,
        this.dashTimer > 0 ? 5.5 : 4.0,
      );
    }

    // Update collectibles & magnet attraction + pickups
    const motionScale = reducedMotion ? 0.25 : 1.0;
    const magnetActive = this.dashTimer > 0;
    for (let i = 0; i < this.collectibles.length; i++) {
      const c = this.collectibles[i];
      const dx = this.playerX - c.x;
      const dy = this.playerY - c.y;
      const dist = Math.hypot(dx, dy);

      if (magnetActive && dist < MAGNET_RADIUS && dist > 1) {
        c.pulled = true;
        const pull = MAGNET_PULL_SPEED * (1.25 - clamp(dist / MAGNET_RADIUS, 0, 0.8));
        c.vx = (dx / dist) * pull;
        c.vy = (dy / dist) * pull;
        c.x += c.vx * safeDt;
        c.y += c.vy * safeDt;
      } else if (c.pulled) {
        c.vx *= Math.exp(-5 * safeDt);
        c.vy *= Math.exp(-5 * safeDt);
        c.x = clamp(c.x + c.vx * safeDt, 70, WORLD_W - 70);
        c.y = clamp(c.y + c.vy * safeDt, 70, WORLD_H - 70);
        if (Math.hypot(c.vx, c.vy) < 20) {
          c.pulled = false;
          c.baseX = c.x;
          c.baseY = c.y;
        }
      } else {
        const orbitAngle = this.time * c.orbitSpeed * motionScale + c.phase;
        c.x = c.baseX + Math.cos(orbitAngle) * c.orbitRadius * motionScale;
        c.y = c.baseY + Math.sin(orbitAngle) * c.orbitRadius * motionScale;
      }

      // Check pickup collision
      const pickupRange = PLAYER_RADIUS + c.radius + 4;
      if (Math.hypot(this.playerX - c.x, this.playerY - c.y) <= pickupRange) {
        const prevMultiplier = this.multiplier;
        this.streakCount += 1;
        this.streakTimer = STREAK_DECAY_SEC;
        this.multiplier = streakMultiplierForCount(this.streakCount);
        this.peakMultiplier = Math.max(this.peakMultiplier, this.multiplier);
        this.collectedCount += 1;

        const gained = c.points * this.multiplier;
        this.score += gained;
        if (this.score > this.bestScore) {
          this.bestScore = this.score;
        }
        this.flashPositive = Math.min(1, this.flashPositive + 0.65);

        const burstColor = collectibleColor(c.kind);
        this.emitBurst(
          c.x,
          c.y,
          c.kind === 'star' ? 28 : c.kind === 'pulse' ? 20 : 14,
          burstColor,
          c.kind === 'star' ? 240 : 180,
          c.kind === 'star' ? 6.5 : 5,
        );

        this.shockwaves.push({
          x: c.x,
          y: c.y,
          radius: c.radius * 0.8,
          maxRadius: c.kind === 'star' ? 92 : 64,
          alpha: 0.9,
          color: burstColor,
          thickness: 0.16,
        });

        this.spawnFloatingText(
          c.x,
          c.y - 12,
          `+${gained}`,
          c.kind === 'star' ? '#fde047' : c.kind === 'pulse' ? '#f472b6' : '#67e8f9',
          c.kind === 'star' ? 1.25 : 1.05,
        );

        lastScoreEvent = {
          delta: gained,
          totalScore: this.score,
          worldX: c.x,
          worldY: c.y,
        };

        if (c.kind === 'star') {
          soundCue = 'special';
          this.setToast(
            {
              en: `Star Prism! +${gained} (x${this.multiplier})`,
              hi: `सुनहरा स्टार प्रिज्म! +${gained} (x${this.multiplier})`,
            },
            'positive',
          );
        } else if (this.multiplier > prevMultiplier) {
          soundCue = 'tierUp';
          this.setToast(
            {
              en: `Streak x${this.multiplier}!`,
              hi: `स्ट्रीक x${this.multiplier}!`,
            },
            'positive',
          );
        } else if (!soundCue) {
          soundCue = 'positive';
        }

        // Respawn collectible safely away from player
        const pos = findSafeRespawnPosition(
          this.rng,
          WORLD_W,
          WORLD_H,
          this.playerX,
          this.playerY,
          260,
        );
        const roll = this.rng();
        const nextKind = roll > 0.84 ? 'star' : roll > 0.54 ? 'pulse' : 'orb';
        this.collectibles[i] = makeCollectible(
          this.nextEntityId++,
          nextKind,
          pos.x,
          pos.y,
          this.rng,
        );
      }
    }

    // Update hazards & non-lethal crimson collisions
    for (let i = 0; i < this.hazards.length; i++) {
      const h = this.hazards[i];
      const patPhase = this.time * h.patrolFreq * motionScale + h.phase;
      h.x = clamp(
        h.baseX + Math.sin(patPhase) * h.patrolAmpX * motionScale,
        100,
        WORLD_W - 100,
      );
      h.y = clamp(
        h.baseY + Math.cos(patPhase * 0.85) * h.patrolAmpY * motionScale,
        100,
        WORLD_H - 100,
      );
      h.rotation += h.rotSpeed * motionScale * safeDt;

      if (this.shieldTimer <= 0 && this.checkHazardHit(h)) {
        const penalty = h.penalty;
        // Signed score freely drops below zero — never clamped, player never dies
        this.score -= penalty;
        this.hazardHits += 1;
        this.streakCount = 0;
        this.multiplier = 1;
        this.streakTimer = 0;
        this.shieldTimer = SHIELD_DURATION_SEC;
        this.flashNegative = 1.0;

        // Knockback away from hazard
        let kx = this.playerX - h.x;
        let ky = this.playerY - h.y;
        const kDist = Math.hypot(kx, ky);
        if (kDist < 0.001) {
          kx = 1;
          ky = 0;
        } else {
          kx /= kDist;
          ky /= kDist;
        }
        this.playerVx = kx * 420;
        this.playerVy = ky * 420;

        this.emitBurst(h.x, h.y, 26, [0.98, 0.16, 0.24, 1], 240, 6);
        this.shockwaves.push({
          x: this.playerX,
          y: this.playerY,
          radius: 18,
          maxRadius: 118,
          alpha: 1,
          color: [0.98, 0.18, 0.28, 1],
          thickness: 0.22,
        });

        this.spawnFloatingText(
          this.playerX,
          this.playerY - 18,
          `-${penalty}`,
          '#fca5a5',
          1.25,
        );

        this.setToast(
          {
            en: `Glitch hit! -${penalty} pts`,
            hi: `ग्लिच टक्कर! -${penalty} अंक`,
          },
          'negative',
        );

        soundCue = 'negative';
        lastScoreEvent = {
          delta: -penalty,
          totalScore: this.score,
          worldX: this.playerX,
          worldY: this.playerY,
        };

        // Gently relocate hazard if it was a mine so it doesn't camp the spawn/shield recovery
        if (h.kind === 'mine') {
          const pos = findSafeRespawnPosition(
            this.rng,
            WORLD_W,
            WORLD_H,
            this.playerX,
            this.playerY,
            300,
            130,
          );
          this.hazards[i] = makeHazard(
            this.nextEntityId++,
            'mine',
            pos.x,
            pos.y,
            this.rng,
            h.penalty >= 35,
          );
        }
      }
    }

    // Update shockwave rings
    for (let i = this.shockwaves.length - 1; i >= 0; i--) {
      const ring = this.shockwaves[i];
      ring.radius += (ring.maxRadius - ring.radius) * Math.min(1, safeDt * 7.5) + 45 * safeDt;
      ring.alpha -= safeDt * 1.9;
      if (ring.alpha <= 0.02 || ring.radius >= ring.maxRadius) {
        this.shockwaves.splice(i, 1);
      }
    }

    // Update floating texts
    for (let i = this.floatingTexts.length - 1; i >= 0; i--) {
      const ft = this.floatingTexts[i];
      ft.y -= 42 * safeDt;
      ft.alpha -= safeDt * 1.05;
      if (ft.alpha <= 0.02) {
        this.floatingTexts.splice(i, 1);
      }
    }

    // Smooth camera follow clamped safely inside world bounds
    const halfViewW = (this.viewportW * 0.5) / this.camZoom;
    const halfViewH = (this.viewportH * 0.5) / this.camZoom;
    const targetCamX =
      halfViewW * 2 >= WORLD_W
        ? WORLD_W * 0.5
        : clamp(this.playerX, halfViewW, WORLD_W - halfViewW);
    const targetCamY =
      halfViewH * 2 >= WORLD_H
        ? WORLD_H * 0.5
        : clamp(this.playerY, halfViewH, WORLD_H - halfViewH);
    const camLerp = 1 - Math.exp(-8.5 * safeDt);
    this.camX += (targetCamX - this.camX) * camLerp;
    this.camY += (targetCamY - this.camY) * camLerp;

    if (this.mode === 'surge' && this.timeRemaining <= 0) {
      this.roundComplete = true;
    }

    return this.buildSnapshot(soundCue, lastScoreEvent);
  }

  public getRenderScene(): RenderScene {
    const instances: RenderInstance[] = [];
    const reduced = this.lastReducedMotion;

    // Arena edge rails (subtle cyber border)
    const railColor: [number, number, number, number] = [0.14, 0.45, 0.72, 0.55];
    const railAccent: [number, number, number, number] = [0.22, 0.85, 0.98, 0.75];
    const railThick = 8;
    instances.push(
      {
        x: WORLD_W * 0.5,
        y: 16,
        scaleX: WORLD_W * 0.5 - 24,
        scaleY: railThick,
        rotation: 0,
        shape: 2,
        color: railColor,
        accentColor: railAccent,
        param0: 0.4,
        param1: 0,
      },
      {
        x: WORLD_W * 0.5,
        y: WORLD_H - 16,
        scaleX: WORLD_W * 0.5 - 24,
        scaleY: railThick,
        rotation: 0,
        shape: 2,
        color: railColor,
        accentColor: railAccent,
        param0: 0.4,
        param1: 0,
      },
      {
        x: 16,
        y: WORLD_H * 0.5,
        scaleX: railThick,
        scaleY: WORLD_H * 0.5 - 24,
        rotation: 0,
        shape: 2,
        color: railColor,
        accentColor: railAccent,
        param0: 0.4,
        param1: 0,
      },
      {
        x: WORLD_W - 16,
        y: WORLD_H * 0.5,
        scaleX: railThick,
        scaleY: WORLD_H * 0.5 - 24,
        rotation: 0,
        shape: 2,
        color: railColor,
        accentColor: railAccent,
        param0: 0.4,
        param1: 0,
      },
    );

    // Shockwave rings
    for (const ring of this.shockwaves) {
      instances.push({
        x: ring.x,
        y: ring.y,
        scaleX: ring.radius,
        scaleY: ring.radius,
        rotation: 0,
        shape: 3,
        color: [ring.color[0], ring.color[1], ring.color[2], ring.alpha],
        accentColor: [1, 1, 1, ring.alpha],
        param0: ring.thickness,
        param1: 0,
      });
    }

    // Collectibles (+ve)
    for (const item of this.collectibles) {
      pushCollectibleInstances(instances, item, this.time, reduced);
    }

    // Hazards (-ve)
    for (const hazard of this.hazards) {
      pushHazardInstances(instances, hazard, this.time, reduced);
    }

    // Magnet / Shield rings around player
    if (this.dashTimer > 0) {
      instances.push({
        x: this.playerX,
        y: this.playerY,
        scaleX: 46 + (reduced ? 0 : Math.sin(this.time * 16) * 4),
        scaleY: 46 + (reduced ? 0 : Math.sin(this.time * 16) * 4),
        rotation: this.time * 2,
        shape: 3,
        color: [0.35, 0.85, 1.0, 0.72],
        accentColor: [0.85, 0.55, 1.0, 0.9],
        param0: 0.14,
        param1: this.time,
      });
    }

    if (this.shieldTimer > 0) {
      const shimmerAlpha = 0.45 + 0.35 * Math.sin(this.time * 22);
      instances.push({
        x: this.playerX,
        y: this.playerY,
        scaleX: 34,
        scaleY: 34,
        rotation: 0,
        shape: 3,
        color: [0.98, 0.45, 0.55, shimmerAlpha],
        accentColor: [1.0, 0.88, 0.88, shimmerAlpha],
        param0: 0.18,
        param1: this.time,
      });
    }

    // Player Prism Craft (diamond/star prism + directional nose)
    const craftScale = this.dashTimer > 0 ? 1.18 : 1.0;
    const shieldTint = this.shieldTimer > 0 && Math.sin(this.time * 28) > 0;
    instances.push({
      x: this.playerX,
      y: this.playerY,
      scaleX: (PLAYER_RADIUS + 6) * craftScale,
      scaleY: (PLAYER_RADIUS + 6) * craftScale,
      rotation: this.playerAngle + Math.PI * 0.25,
      shape: 4,
      color: shieldTint ? [0.95, 0.72, 0.98, 1] : [0.14, 0.92, 0.98, 1],
      accentColor: [0.92, 0.98, 1.0, 1],
      param0: 0.95,
      param1: this.time,
    });
    instances.push({
      x: this.playerX + Math.cos(this.playerAngle) * 10,
      y: this.playerY + Math.sin(this.playerAngle) * 10,
      scaleX: 11 * craftScale,
      scaleY: 8 * craftScale,
      rotation: this.playerAngle,
      shape: 5,
      color: [0.92, 0.98, 1.0, 1],
      accentColor: [0.35, 0.90, 1.0, 1],
      param0: 0.8,
      param1: 0,
    });

    return {
      worldW: WORLD_W,
      worldH: WORLD_H,
      camX: this.camX,
      camY: this.camY,
      camZoom: this.camZoom,
      backdrop: {
        theme: 2,
        time: this.time,
        camX: this.camX,
        camY: this.camY,
        camZoom: this.camZoom,
        worldW: WORLD_W,
        worldH: WORLD_H,
        viewportW: this.viewportW,
        viewportH: this.viewportH,
        holeX: this.playerX,
        holeY: this.playerY,
        holeRadius: PLAYER_RADIUS,
        flashNegative: this.flashNegative,
        flashPositive: this.flashPositive,
        reducedMotion: reduced ? 1 : 0,
      },
      instances,
      particleBursts: this.particleBursts,
      floatingTexts: this.floatingTexts,
    };
  }

  public getWorldMetrics(): WorldMetrics {
    let nearestPositive: { x: number; y: number } | undefined;
    let bestPosDist = Infinity;
    for (const c of this.collectibles) {
      const d = Math.hypot(c.x - this.playerX, c.y - this.playerY);
      if (d < bestPosDist) {
        bestPosDist = d;
        nearestPositive = { x: c.x, y: c.y };
      }
    }

    let nearestNegative: { x: number; y: number } | undefined;
    let bestNegDist = Infinity;
    for (const h of this.hazards) {
      const d = Math.hypot(h.x - this.playerX, h.y - this.playerY);
      if (d < bestNegDist) {
        bestNegDist = d;
        nearestNegative = { x: h.x, y: h.y };
      }
    }

    return {
      playerX: this.playerX,
      playerY: this.playerY,
      nearestPositive,
      nearestNegative,
    };
  }

  public destroy(): void {
    this.collectibles = [];
    this.hazards = [];
    this.shockwaves = [];
    this.floatingTexts = [];
    this.particleBursts = [];
  }

  private triggerPhaseDash(steerX: number, steerY: number, reducedMotion: boolean): void {
    this.dashCooldown = DASH_COOLDOWN_SEC;
    this.dashTimer = DASH_ACTIVE_SEC;

    let dirX = steerX;
    let dirY = steerY;
    const steerMag = Math.hypot(dirX, dirY);
    if (steerMag > 0.05) {
      dirX /= steerMag;
      dirY /= steerMag;
    } else {
      dirX = Math.cos(this.playerAngle);
      dirY = Math.sin(this.playerAngle);
    }

    this.playerVx += dirX * DASH_IMPULSE;
    this.playerVy += dirY * DASH_IMPULSE;
    this.playerAngle = Math.atan2(dirY, dirX);

    this.emitBurst(
      this.playerX,
      this.playerY,
      reducedMotion ? 8 : 22,
      [0.45, 0.85, 1.0, 1],
      220,
      6,
    );
    this.shockwaves.push({
      x: this.playerX,
      y: this.playerY,
      radius: 16,
      maxRadius: 120,
      alpha: 0.95,
      color: [0.35, 0.92, 1.0, 1],
      thickness: 0.18,
    });
  }

  private checkHazardHit(h: HazardEntity): boolean {
    if (h.kind === 'mine') {
      const dist = Math.hypot(this.playerX - h.x, this.playerY - h.y);
      return dist <= PLAYER_RADIUS + h.radius - 3;
    }

    // OBB vs Circle check for rotating Crimson Glitch Barriers
    const dx = this.playerX - h.x;
    const dy = this.playerY - h.y;
    const cos = Math.cos(-h.rotation);
    const sin = Math.sin(-h.rotation);
    const localX = dx * cos - dy * sin;
    const localY = dx * sin + dy * cos;

    const closestX = clamp(localX, -h.halfW, h.halfW);
    const closestY = clamp(localY, -h.halfH, h.halfH);
    const distX = localX - closestX;
    const distY = localY - closestY;
    return distX * distX + distY * distY <= (PLAYER_RADIUS - 2) * (PLAYER_RADIUS - 2);
  }

  private emitBurst(
    x: number,
    y: number,
    count: number,
    color: [number, number, number, number],
    speed: number,
    radius: number,
  ): void {
    const scale = this.lastReducedMotion ? 0.35 : 1;
    this.particleBursts.push({
      x,
      y,
      count: Math.max(1, Math.round(count * scale)),
      color,
      speed: speed * (this.lastReducedMotion ? 0.45 : 1),
      radius,
    });
  }

  private spawnFloatingText(
    x: number,
    y: number,
    text: string,
    color: string,
    scale: number,
  ): void {
    this.floatingTexts.push({
      x,
      y,
      text,
      color,
      alpha: 1,
      scale,
    });
    if (this.floatingTexts.length > 24) {
      this.floatingTexts.shift();
    }
  }

  private setToast(text: LocalizedText, tone: 'positive' | 'negative' | 'info'): void {
    this.toastText = text;
    this.toastTone = tone;
    this.toastTimer = 1.6;
  }

  private buildSnapshot(
    soundCue: GameFrameSnapshot['soundCue'],
    lastScoreEvent: ScoreEvent | undefined,
  ): GameFrameSnapshot {
    const dashReady = this.dashCooldown <= 0;
    const dashReady01 = dashReady ? 1 : clamp(1 - this.dashCooldown / DASH_COOLDOWN_SEC, 0, 1);
    const readyLabel: LocalizedText = { en: 'Ready', hi: 'तैयार' };
    const dashMetric: HudMetric & { localizedValue?: LocalizedText } = {
      id: 'dash',
      label: { en: 'Dash', hi: 'डैश' },
      value: dashReady ? pickText(readyLabel, this.locale) : `${this.dashCooldown.toFixed(1)}s`,
      ...(dashReady ? { localizedValue: readyLabel } : {}),
      tone: dashReady ? 'positive' : 'warning',
      progress01: dashReady01,
    };

    const metrics: HudMetric[] = [
      {
        id: 'streak',
        label: { en: 'Streak', hi: 'स्ट्रीक' },
        value: `x${this.multiplier}`,
        tone: this.multiplier > 1 ? 'positive' : 'neutral',
        progress01:
          this.streakTimer > 0 ? clamp(this.streakTimer / STREAK_DECAY_SEC, 0, 1) : 0,
      },
      dashMetric,
    ];

    if (this.mode === 'surge') {
      const secs = Math.ceil(this.timeRemaining);
      metrics.push({
        id: 'time',
        label: { en: 'Time', hi: 'समय' },
        value: `${secs}s`,
        tone: secs <= 10 ? 'warning' : 'neutral',
        progress01: clamp(this.timeRemaining / SURGE_DURATION_SEC, 0, 1),
      });
    }

    const snapshot: GameFrameSnapshot = {
      score: Math.trunc(this.score),
      bestScore: Math.trunc(this.bestScore),
      metrics,
      soundCue,
      lastScoreEvent,
    };

    if (this.toastText && this.toastTimer > 0) {
      snapshot.toastMessage = {
        text: pickText(this.toastText, this.locale),
        tone: this.toastTone,
      };
    }

    if (this.roundComplete) {
      snapshot.roundFinished = {
        title: { en: 'Surge Complete!', hi: 'सर्ज पूरा हुआ!' },
        subtitle: {
          en: 'Non-lethal 90-second Neon Prism showcase finished.',
          hi: '90 सेकंड का नियोन प्रिज्म राउंड सफलतापूर्वक पूरा हुआ।',
        },
        summaryStats: [
          {
            label: { en: 'Final Score', hi: 'अंतिम स्कोर' },
            value: formatSignedScore(this.score, this.locale),
          },
          {
            label: { en: 'Prisms Collected', hi: 'बटोरे गए प्रिज्म' },
            value: String(this.collectedCount),
          },
          {
            label: { en: 'Peak Streak', hi: 'सर्वोच्च स्ट्रीक' },
            value: `x${this.peakMultiplier}`,
          },
          {
            label: { en: 'Glitch Hits', hi: 'ग्लिच टक्करें' },
            value: String(this.hazardHits),
          },
        ],
      };
    }

    return snapshot;
  }
}
