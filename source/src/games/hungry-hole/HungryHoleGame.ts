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
} from '../../contracts';
import {
  ARCADE_DURATION_SEC,
  clamp,
  computeTier,
  computeTierProgress,
  createInitialHazards,
  createInitialProps,
  createInitialRunners,
  createRng,
  lerp,
  MAX_RADIUS,
  MIN_SAFE_RADIUS,
  START_RADIUS,
  START_X,
  START_Y,
  WORLD_H,
  WORLD_W,
  YUM_WORDS,
  type FloatingPopup,
  type HazardMine,
  type RgbaColor,
  type RngFn,
  type RunnerEntity,
  type ShockwaveRing,
  type WorldProp,
} from './entities';

const PULSE_COOLDOWN_SEC = 3.2;
const PULSE_ACTIVE_SEC = 0.75;
const RUNNER_RESPAWN_SEC = 6.5;

const TIER_TOASTS: Record<2 | 3 | 4 | 5, LocalizedText> = {
  2: {
    en: 'Tier 2! Swallow benches, hydrants & bikes!',
    hi: 'स्तर 2! अब बेंच, हाइड्रेंट और साइकिल निगलें!',
  },
  3: {
    en: 'Tier 3! Swallow cars, stalls & trees!',
    hi: 'स्तर 3! अब कारें, स्टॉल और पेड़ निगलें!',
  },
  4: {
    en: 'Tier 4! Swallow buses, trucks & cottages!',
    hi: 'स्तर 4! अब बसें, ट्रक और घर निगल जाओ!',
  },
  5: {
    en: 'Tier 5 Mega Pit! Swallow giant skyscrapers!',
    hi: 'स्तर 5 महा-गड्डा! अब विशाल इमारतें निगल जाओ!',
  },
};

function pickText(text: LocalizedText, locale: Locale): string {
  return locale === 'hi' ? text.hi : text.en;
}

function formatTimerClock(sec: number): string {
  const safe = Math.max(0, Math.ceil(sec));
  const mins = Math.floor(safe / 60);
  const rem = safe % 60;
  return `${String(mins).padStart(2, '0')}:${String(rem).padStart(2, '0')}`;
}

export class HungryHoleGame implements IGameModule {
  public readonly id = 'hungry-hole' as const;
  public readonly worldW = WORLD_W;
  public readonly worldH = WORLD_H;
  public readonly defaultMode = 'zen';

  public readonly modes: GameModeOption[] = [
    {
      id: 'zen',
      label: { en: 'Zen (Unlimited)', hi: 'ज़ेन (असीमित)' },
      description: {
        en: 'Endless wave respawn with zero timer pressure and non-lethal scoring.',
        hi: 'बिना समय सीमा के लगातार नई लहरें और बिना हार वाला मज़ेदार खेल।',
      },
    },
    {
      id: 'arcade',
      label: { en: 'Arcade (90s)', hi: 'आर्केड (90 सेकंड)' },
      description: {
        en: '90-second city frenzy with a signed score summary at 00:00.',
        hi: '90 सेकंड का तेज़ दौर — समय पूरा होने पर पूरा स्कोर सारांश।',
      },
    },
  ];

  public readonly meta: GameMeta = {
    id: 'hungry-hole',
    title: { en: 'Hungry Hole', hi: 'भूखा गड्डा' },
    subtitle: { en: 'Two-Eyed Park & City Vortex', hi: 'दो आँखों वाला पार्क और शहर भँवर' },
    tagline: {
      en: 'Swallow smaller props to grow from snacks to skyscrapers — dodge crimson mines or dip negative!',
      hi: 'छोटी चीज़ें निगलकर विशाल बनें — लाल ख़तरों से बचें वरना स्कोर घटेगा, पर खेल कभी नहीं रुकेगा!',
    },
    badge: { en: 'Park Vortex', hi: 'पार्क भँवर' },
    rules: [
      {
        en: 'Swallow any park or city object smaller than your pit rim to gain +10 to +250 points (up to 3x combo) and grow across Tiers 1–5.',
        hi: 'गड्डे से छोटी चीज़ें निगलकर +10 से +250 अंक (3x कॉम्बो तक) कमाएँ और स्तर 1–5 तक बढ़ें।',
      },
      {
        en: 'Catch scurrying Tom (+120) and Jerry (+180) runners for special bonus points!',
        hi: 'भागते हुए टॉम (+120) और जेरी (+180) को पकड़कर विशेष बोनस अंक जीतें!',
      },
      {
        en: 'Crimson Spiky Mines & Toxic Drums deduct -20 or -30 points (your score can go negative below 0!) and shrink you slightly — you never die.',
        hi: 'लाल काँटेदार माइन और ड्रम -20 या -30 अंक काटते हैं (स्कोर 0 से नीचे भी जा सकता है) — पर आप कभी हारते नहीं।',
      },
      {
        en: 'Press Space or tap Pulse to trigger a short-cooldown magnetic pull around the pit.',
        hi: 'गड्डे के चारों ओर चुंबकीय खिंचाव लाने के लिए Space दबाएँ या पल्स बटन छुएँ।',
      },
    ],
    controlsHint: {
      en: 'WASD / Arrows / Drag • Space = Pulse Pull',
      hi: 'WASD / तीर / ड्रैग • Space = पल्स खिंचाव',
    },
    accentColor: '#f59e0b',
    icon: '🕳️',
    actionButtonLabel: { en: 'Pulse', hi: 'पल्स' },
  };

  private locale: Locale = 'en';
  private mode: 'zen' | 'arcade' = 'zen';
  private rng: RngFn = createRng();

  // Simulation state
  private simTime = 0;
  private timeLeft = ARCADE_DURATION_SEC;
  private roundCompleted = false;
  private score = 0;
  private bestScore = 0;
  private combo = 0;
  private comboTimer = 0;
  private tier: 1 | 2 | 3 | 4 | 5 = 1;
  private maxTierReached: 1 | 2 | 3 | 4 | 5 = 1;
  private eatenCount = 0;
  private caughtRunners = 0;
  private waveCount = 1;
  private runnerRespawnTimer = 0;

  // Player pit
  private holeX = START_X;
  private holeY = START_Y;
  private holeVx = 0;
  private holeVy = 0;
  private holeRadius = START_RADIUS;
  private targetRadius = START_RADIUS;
  private lookX = 0;
  private lookY = 0.2;
  private blinkTimer = 2.0;
  private blinkProgress = 0;
  private chompAnim = 0;
  private shieldTimer = 0;
  private pulseCooldown = 0;
  private pulseActiveTimer = 0;

  // Camera & flashes
  private camX = START_X;
  private camY = START_Y;
  private camZoom = 1.05;
  private viewportW = 800;
  private viewportH = 600;
  private flashPositive = 0;
  private flashNegative = 0;
  private lastReducedMotion = 0;

  // Entities & effects
  private props: WorldProp[] = [];
  private runners: RunnerEntity[] = [];
  private hazards: HazardMine[] = [];
  private rings: ShockwaveRing[] = [];
  private popups: FloatingPopup[] = [];
  private frameBursts: ParticleBurst[] = [];

  // Toast state
  private toastText: LocalizedText | null = null;
  private toastTone: 'positive' | 'negative' | 'info' = 'info';
  private toastTimer = 0;

  public init(locale: Locale): void {
    this.locale = locale;
    this.reset(this.mode);
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
  }

  public reset(mode?: string, seed?: number): void {
    this.mode = mode === 'arcade' ? 'arcade' : 'zen';
    this.rng = createRng(seed);

    this.simTime = 0;
    this.timeLeft = ARCADE_DURATION_SEC;
    this.roundCompleted = false;
    this.score = 0;
    this.combo = 0;
    this.comboTimer = 0;
    this.tier = 1;
    this.maxTierReached = 1;
    this.eatenCount = 0;
    this.caughtRunners = 0;
    this.waveCount = 1;
    this.runnerRespawnTimer = 0;

    this.holeX = START_X;
    this.holeY = START_Y;
    this.holeVx = 0;
    this.holeVy = 0;
    this.holeRadius = START_RADIUS;
    this.targetRadius = START_RADIUS;
    this.lookX = 0;
    this.lookY = 0.2;
    this.blinkTimer = 2.0;
    this.blinkProgress = 0;
    this.chompAnim = 0;
    this.shieldTimer = 0;
    this.pulseCooldown = 0;
    this.pulseActiveTimer = 0;

    this.camX = START_X;
    this.camY = START_Y;
    this.camZoom = 1.05;
    this.flashPositive = 0;
    this.flashNegative = 0;

    this.props = createInitialProps(this.rng);
    this.runners = createInitialRunners(this.rng, START_X, START_Y);
    this.hazards = createInitialHazards(this.rng);
    this.rings = [];
    this.popups = [];
    this.frameBursts = [];

    this.toastText = null;
    this.toastTimer = 0;
  }

  public update(dt: number, input: InputState, reducedMotion: boolean): GameFrameSnapshot {
    const safeDt = clamp(Number.isFinite(dt) ? dt : 0.016, 0.001, 0.05);
    this.lastReducedMotion = reducedMotion ? 1 : 0;
    this.frameBursts = [];

    this.viewportW = Math.max(1, input.viewportW);
    this.viewportH = Math.max(1, input.viewportH);

    // Update camera zoom target smoothly
    const minDim = Math.min(Math.max(240, this.viewportW), Math.max(240, this.viewportH));
    const baseScale = clamp(minDim / 680, 0.72, 1.25);
    const targetZoom = clamp(
      (1.36 / Math.pow(this.holeRadius / START_RADIUS, 0.44)) * baseScale,
      0.46,
      1.55,
    );
    this.camZoom = lerp(this.camZoom, targetZoom, Math.min(1, safeDt * 6));

    // Decay transient visual timers
    this.flashPositive = Math.max(0, this.flashPositive - safeDt * 2.4);
    this.flashNegative = Math.max(0, this.flashNegative - safeDt * 2.2);
    this.chompAnim = Math.max(0, this.chompAnim - safeDt * 4.5);
    if (this.toastTimer > 0) {
      this.toastTimer = Math.max(0, this.toastTimer - safeDt);
      if (this.toastTimer === 0) {
        this.toastText = null;
      }
    }

    if (this.roundCompleted) {
      return this.buildSnapshot(undefined, undefined);
    }

    this.simTime += safeDt;

    if (this.mode === 'arcade') {
      this.timeLeft = Math.max(0, this.timeLeft - safeDt);
      if (this.timeLeft <= 0) {
        this.roundCompleted = true;
        return this.buildSnapshot('tierUp', undefined);
      }
    }

    // Cooldowns & combo decay
    this.shieldTimer = Math.max(0, this.shieldTimer - safeDt);
    this.pulseCooldown = Math.max(0, this.pulseCooldown - safeDt);
    this.pulseActiveTimer = Math.max(0, this.pulseActiveTimer - safeDt);
    if (this.comboTimer > 0) {
      this.comboTimer = Math.max(0, this.comboTimer - safeDt);
      if (this.comboTimer === 0) {
        this.combo = 0;
      }
    }

    let soundCue: GameFrameSnapshot['soundCue'];
    let lastScoreEvent: GameFrameSnapshot['lastScoreEvent'];

    // Pulse action trigger
    if (input.actionJustPressed && this.pulseCooldown <= 0) {
      this.pulseCooldown = PULSE_COOLDOWN_SEC;
      this.pulseActiveTimer = PULSE_ACTIVE_SEC;
      soundCue = 'dash';
      this.rings.push({
        x: this.holeX,
        y: this.holeY,
        radius: this.holeRadius * 0.9,
        maxRadius: this.holeRadius * 4.1 + 85,
        alpha: 0.9,
        color: [0.22, 0.85, 0.96, 1],
        thickness: 0.14,
      });
      this.frameBursts.push({
        x: this.holeX,
        y: this.holeY,
        count: reducedMotion ? 6 : 16,
        color: [0.22, 0.85, 0.96, 1],
        speed: 190,
        radius: 5,
      });
      this.popups.push({
        x: this.holeX,
        y: this.holeY - this.holeRadius - 14,
        vy: -38,
        text: { en: 'Pulse!', hi: 'पल्स!' },
        color: '#67e8f9',
        life: 0.75,
        maxLife: 0.75,
        scale: 1,
      });
    }

    // Steering input (keyboard or unprojected pointer)
    let moveDirX = 0;
    let moveDirY = 0;

    if (Math.abs(input.moveX) > 0.01 || Math.abs(input.moveY) > 0.01) {
      const mag = Math.hypot(input.moveX, input.moveY);
      moveDirX = input.moveX / Math.max(1, mag);
      moveDirY = input.moveY / Math.max(1, mag);
    } else if (input.pointerActive) {
      const screenX = input.pointerNormX * this.viewportW;
      const screenY = input.pointerNormY * this.viewportH;
      const targetWorldX = (screenX - this.viewportW * 0.5) / this.camZoom + this.camX;
      const targetWorldY = (screenY - this.viewportH * 0.5) / this.camZoom + this.camY;
      const dx = targetWorldX - this.holeX;
      const dy = targetWorldY - this.holeY;
      const dist = Math.hypot(dx, dy);
      if (dist > 6) {
        const strength = clamp(dist / 75, 0.35, 1);
        moveDirX = (dx / dist) * strength;
        moveDirY = (dy / dist) * strength;
      }
    }

    const baseSpeed = (305 + Math.min(115, (this.holeRadius - START_RADIUS) * 0.85)) *
      (this.pulseActiveTimer > 0 ? 1.24 : 1);
    const targetVx = moveDirX * baseSpeed;
    const targetVy = moveDirY * baseSpeed;
    const accel = Math.min(1, safeDt * 11);
    this.holeVx = lerp(this.holeVx, targetVx, accel);
    this.holeVy = lerp(this.holeVy, targetVy, accel);

    this.holeX = clamp(this.holeX + this.holeVx * safeDt, this.holeRadius + 16, WORLD_W - this.holeRadius - 16);
    this.holeY = clamp(this.holeY + this.holeVy * safeDt, this.holeRadius + 16, WORLD_H - this.holeRadius - 16);

    // Smooth radius interpolation
    this.holeRadius = lerp(this.holeRadius, this.targetRadius, Math.min(1, safeDt * 7.5));

    // Eye tracking & blinking
    const velMag = Math.hypot(this.holeVx, this.holeVy);
    if (velMag > 15) {
      this.lookX = lerp(this.lookX, this.holeVx / velMag, Math.min(1, safeDt * 8));
      this.lookY = lerp(this.lookY, this.holeVy / velMag, Math.min(1, safeDt * 8));
    }
    this.blinkTimer -= safeDt;
    if (this.blinkTimer <= 0) {
      this.blinkProgress += safeDt * 9;
      if (this.blinkProgress >= 2) {
        this.blinkProgress = 0;
        this.blinkTimer = 2.2 + this.rng() * 2.4;
      }
    }

    // Smooth camera follow clamped nicely near arena bounds
    const halfViewW = (this.viewportW * 0.5) / this.camZoom;
    const halfViewH = (this.viewportH * 0.5) / this.camZoom;
    const targetCamX =
      halfViewW * 2 >= WORLD_W
        ? WORLD_W * 0.5
        : clamp(this.holeX, halfViewW, WORLD_W - halfViewW);
    const targetCamY =
      halfViewH * 2 >= WORLD_H
        ? WORLD_H * 0.5
        : clamp(this.holeY, halfViewH, WORLD_H - halfViewH);
    this.camX = lerp(this.camX, targetCamX, Math.min(1, safeDt * 7));
    this.camY = lerp(this.camY, targetCamY, Math.min(1, safeDt * 7));

    // Update props, magnetic pulse pull, swallowing, and solid bumps
    const pullRange = this.holeRadius * 3.8 + 90;
    let remainingActiveProps = 0;

    for (const prop of this.props) {
      if (prop.eaten) continue;

      if (prop.shake > 0) {
        prop.shake = Math.max(0, prop.shake - safeDt * 2.5);
      }

      if (prop.falling) {
        prop.fallProgress += safeDt * 5.2;
        prop.x = lerp(prop.x, this.holeX, Math.min(1, safeDt * 14));
        prop.y = lerp(prop.y, this.holeY, Math.min(1, safeDt * 14));
        prop.rotation += prop.fallSpin * safeDt * 3;
        prop.scale = Math.max(0.05, 1 - prop.fallProgress * 0.9);
        if (prop.fallProgress >= 1) {
          prop.eaten = true;
        }
        continue;
      }

      remainingActiveProps++;

      const dx = this.holeX - prop.x;
      const dy = this.holeY - prop.y;
      const dist = Math.hypot(dx, dy);
      const isEdible = prop.size < this.holeRadius * 0.94;

      if (isEdible) {
        // Magnetic pulse pull or close rim suction
        if (this.pulseActiveTimer > 0 && dist > 1 && dist < pullRange) {
          const pullStrength = (1 - dist / pullRange) * 320 + 95;
          prop.x += (dx / dist) * pullStrength * safeDt;
          prop.y += (dy / dist) * pullStrength * safeDt;
        } else if (dist > 1 && dist < this.holeRadius * 1.15 + prop.size * 0.2) {
          const rimPull = 140;
          prop.x += (dx / dist) * rimPull * safeDt;
          prop.y += (dy / dist) * rimPull * safeDt;
        }

        const newDist = Math.hypot(this.holeX - prop.x, this.holeY - prop.y);
        const swallowDist =
          this.pulseActiveTimer > 0
            ? this.holeRadius * 1.05
            : Math.max(10, this.holeRadius * 0.94 - prop.size * 0.25);

        if (newDist < swallowDist) {
          prop.falling = true;
          this.eatenCount++;
          this.combo = this.comboTimer > 0 ? Math.min(10, this.combo + 1) : 1;
          this.comboTimer = 2.6;
          const mult = Math.min(3, 1 + Math.floor((this.combo - 1) / 2) * 0.5);
          const gained = Math.round(prop.points * mult);

          this.score += gained;
          this.bestScore = Math.max(this.bestScore, this.score);

          const areaGain = prop.size * prop.size * 0.18;
          this.targetRadius = Math.min(
            MAX_RADIUS,
            Math.sqrt(this.targetRadius * this.targetRadius + areaGain),
          );

          const nextTier = computeTier(this.targetRadius);
          if (nextTier > this.tier) {
            this.tier = nextTier;
            this.maxTierReached = Math.max(this.maxTierReached, nextTier) as 1 | 2 | 3 | 4 | 5;
            soundCue = 'tierUp';
            if (nextTier >= 2) {
              this.setToast(TIER_TOASTS[nextTier as 2 | 3 | 4 | 5], 'positive', 2.8);
            }
            this.rings.push({
              x: this.holeX,
              y: this.holeY,
              radius: this.holeRadius,
              maxRadius: this.holeRadius * 3.2,
              alpha: 0.95,
              color: [0.99, 0.82, 0.22, 1],
              thickness: 0.16,
            });
          } else if (soundCue !== 'tierUp' && soundCue !== 'special') {
            soundCue = 'positive';
          }

          this.flashPositive = Math.min(1, this.flashPositive + 0.55);
          this.chompAnim = 1.0;

          this.rings.push({
            x: prop.x,
            y: prop.y,
            radius: Math.max(8, prop.size * 0.8),
            maxRadius: prop.size * 2.4 + 24,
            alpha: 0.85,
            color: [0.98, 0.8, 0.24, 1],
            thickness: 0.15,
          });

          this.frameBursts.push({
            x: prop.x,
            y: prop.y,
            count: reducedMotion ? 4 : 10,
            color: prop.color,
            speed: 145,
            radius: 4.5,
          });

          const yum = YUM_WORDS[(this.eatenCount - 1) % YUM_WORDS.length];
          const popupText: LocalizedText =
            mult >= 2
              ? { en: `+${gained} ${yum.en}`, hi: `+${gained} ${yum.hi}` }
              : { en: `+${gained}`, hi: `+${gained}` };

          this.popups.push({
            x: prop.x,
            y: prop.y - 12,
            vy: -44,
            text: popupText,
            color: '#fde047',
            life: 0.95,
            maxLife: 0.95,
            scale: mult >= 2 ? 1.15 : 1,
          });

          lastScoreEvent = {
            delta: gained,
            totalScore: this.score,
            worldX: prop.x,
            worldY: prop.y,
          };
        }
      } else {
        // Gentle non-lethal pushback on oversized landmarks/buildings
        const minSeparation = this.holeRadius + prop.size * 0.72;
        if (dist > 0.01 && dist < minSeparation) {
          const overlap = minSeparation - dist;
          this.holeX = clamp(
            this.holeX + (dx / dist) * overlap * 0.65,
            this.holeRadius + 16,
            WORLD_W - this.holeRadius - 16,
          );
          this.holeY = clamp(
            this.holeY + (dy / dist) * overlap * 0.65,
            this.holeRadius + 16,
            WORLD_H - this.holeRadius - 16,
          );
          prop.shake = 0.25;
        }
      }
    }

    // Endless wave respawn when nearly cleared
    if (remainingActiveProps <= 8) {
      this.waveCount++;
      this.props = createInitialProps(
        this.rng,
        { x: this.holeX, y: this.holeY, safeR: this.holeRadius + 24 },
        1,
      );
      this.setToast(
        {
          en: `Wave ${this.waveCount}! Fresh city props spawned!`,
          hi: `लहर ${this.waveCount}! शहर की नई चीज़ें आ गई हैं!`,
        },
        'info',
        2.5,
      );
    }

    // Update Tom & Jerry bonus runners
    let activeRunnerCount = 0;
    for (const r of this.runners) {
      if (r.eaten) continue;

      if (r.falling) {
        r.fallProgress += safeDt * 4.8;
        r.x = lerp(r.x, this.holeX, Math.min(1, safeDt * 15));
        r.y = lerp(r.y, this.holeY, Math.min(1, safeDt * 15));
        r.rotation += r.fallSpin * safeDt * 3;
        r.scale = Math.max(0.05, 1 - r.fallProgress * 0.9);
        if (r.fallProgress >= 1) {
          r.eaten = true;
        }
        continue;
      }

      activeRunnerCount++;
      const dx = r.x - this.holeX;
      const dy = r.y - this.holeY;
      const distToHole = Math.hypot(dx, dy);

      r.panicking = distToHole < this.holeRadius + 165;
      r.wanderTimer -= safeDt;
      if (r.wanderTimer <= 0) {
        r.wanderTimer = 0.55 + this.rng() * 0.9;
        r.wanderAngle += (this.rng() - 0.5) * 1.9;
      }

      let desiredAngle = r.wanderAngle;
      let targetSpeed = r.kind === 'jerry' ? 145 : 132;
      if (r.panicking && distToHole > 1) {
        const fleeAngle = Math.atan2(dy, dx);
        desiredAngle = fleeAngle + Math.sin(this.simTime * 5 + r.dodgePhase) * 0.45;
        targetSpeed = r.kind === 'jerry' ? 210 : 185;
      }

      if (this.pulseActiveTimer > 0 && distToHole < pullRange && distToHole > 1) {
        const pull = 210;
        r.x -= (dx / distToHole) * pull * safeDt;
        r.y -= (dy / distToHole) * pull * safeDt;
      }

      r.vx = lerp(r.vx, Math.cos(desiredAngle) * targetSpeed, Math.min(1, safeDt * 6));
      r.vy = lerp(r.vy, Math.sin(desiredAngle) * targetSpeed, Math.min(1, safeDt * 6));
      r.x += r.vx * safeDt;
      r.y += r.vy * safeDt;

      if (r.x < 80 || r.x > WORLD_W - 80) {
        r.vx *= -1;
        r.wanderAngle = Math.atan2(r.vy, r.vx);
        r.x = clamp(r.x, 80, WORLD_W - 80);
      }
      if (r.y < 80 || r.y > WORLD_H - 80) {
        r.vy *= -1;
        r.wanderAngle = Math.atan2(r.vy, r.vx);
        r.y = clamp(r.y, 80, WORLD_H - 80);
      }

      r.rotation = Math.atan2(r.vy, r.vx);
      r.runCycle += safeDt * 12;

      const catchDist = Math.hypot(r.x - this.holeX, r.y - this.holeY);
      if (r.size < this.holeRadius * 0.94 && catchDist < this.holeRadius * 0.96) {
        r.falling = true;
        this.caughtRunners++;
        this.eatenCount++;
        const bonus = r.points;
        this.score += bonus;
        this.bestScore = Math.max(this.bestScore, this.score);
        this.targetRadius = Math.min(
          MAX_RADIUS,
          Math.sqrt(this.targetRadius * this.targetRadius + r.size * r.size * 0.35),
        );
        const nextTier = computeTier(this.targetRadius);
        if (nextTier > this.tier) {
          this.tier = nextTier;
          this.maxTierReached = Math.max(this.maxTierReached, nextTier) as 1 | 2 | 3 | 4 | 5;
        }

        soundCue = 'special';
        this.flashPositive = Math.min(1, this.flashPositive + 0.85);
        this.chompAnim = 1.0;

        this.rings.push({
          x: r.x,
          y: r.y,
          radius: r.size,
          maxRadius: r.size * 4.5 + 32,
          alpha: 0.95,
          color: [0.99, 0.84, 0.24, 1],
          thickness: 0.16,
        });
        this.frameBursts.push({
          x: r.x,
          y: r.y,
          count: reducedMotion ? 6 : 18,
          color: [0.99, 0.84, 0.24, 1],
          speed: 200,
          radius: 5,
        });

        this.popups.push({
          x: r.x,
          y: r.y - 16,
          vy: -48,
          text: {
            en: `${r.name.en} +${bonus}!`,
            hi: `${r.name.hi} +${bonus}!`,
          },
          color: '#fde047',
          life: 1.25,
          maxLife: 1.25,
          scale: 1.22,
        });

        this.setToast(
          {
            en: `Caught ${r.name.en}! +${bonus} bonus points!`,
            hi: `${r.name.hi} को पकड़ा! +${bonus} बोनस अंक!`,
          },
          'positive',
          2.2,
        );

        lastScoreEvent = {
          delta: bonus,
          totalScore: this.score,
          worldX: r.x,
          worldY: r.y,
          label: pickText(r.name, this.locale),
        };
      }
    }

    if (activeRunnerCount === 0) {
      this.runnerRespawnTimer += safeDt;
      if (this.runnerRespawnTimer >= RUNNER_RESPAWN_SEC) {
        this.runnerRespawnTimer = 0;
        const spawnX = this.holeX > WORLD_W * 0.5 ? 480 : 1520;
        const spawnY = this.holeY > WORLD_H * 0.5 ? 420 : 1080;
        this.runners = createInitialRunners(this.rng, spawnX, spawnY);
      }
    }

    // Update Crimson Spiky Hazard Mines / Toxic Drums (Non-lethal signed -ve scoring)
    for (const h of this.hazards) {
      h.cooldown = Math.max(0, h.cooldown - safeDt);
      h.patrolAngle += h.patrolSpeed * safeDt;
      h.spin += safeDt * (reducedMotion ? 0.6 : 2.3);
      h.pulsePhase += safeDt * 4.0;

      h.x = clamp(h.baseX + Math.cos(h.patrolAngle) * h.patrolRadius, 60, WORLD_W - 60);
      h.y = clamp(h.baseY + Math.sin(h.patrolAngle) * h.patrolRadius, 60, WORLD_H - 60);

      if (this.shieldTimer <= 0 && h.cooldown <= 0) {
        const dx = this.holeX - h.x;
        const dy = this.holeY - h.y;
        const dist = Math.hypot(dx, dy);
        if (dist < this.holeRadius * 0.78 + h.size * 0.78) {
          const penalty = this.tier >= 3 ? -30 : -20;
          this.score += penalty; // Freely goes negative below 0!
          this.combo = 0;
          this.comboTimer = 0;

          this.targetRadius = Math.max(MIN_SAFE_RADIUS, this.targetRadius - 4);
          this.holeRadius = Math.max(MIN_SAFE_RADIUS, this.holeRadius - 2);
          this.tier = computeTier(this.targetRadius);

          const nx = dist > 0.01 ? dx / dist : 0;
          const ny = dist > 0.01 ? dy / dist : -1;
          this.holeVx = nx * 245;
          this.holeVy = ny * 245;

          this.shieldTimer = 1.0;
          h.cooldown = 1.1;
          this.flashNegative = 1.0;
          soundCue = 'negative';

          this.rings.push({
            x: h.x,
            y: h.y,
            radius: h.size,
            maxRadius: h.size * 4.2 + 28,
            alpha: 0.95,
            color: [0.95, 0.16, 0.22, 1],
            thickness: 0.18,
          });
          this.frameBursts.push({
            x: h.x,
            y: h.y,
            count: reducedMotion ? 6 : 18,
            color: [0.95, 0.18, 0.22, 1],
            speed: 195,
            radius: 5,
          });

          this.popups.push({
            x: h.x,
            y: h.y - 16,
            vy: -42,
            text: { en: `${penalty}`, hi: `${penalty}` },
            color: '#fca5a5',
            life: 1.1,
            maxLife: 1.1,
            scale: 1.2,
          });

          this.setToast(
            {
              en: `Hazard mine hit! ${penalty} pts — keep rolling!`,
              hi: `ख़तरनाक माइन से टक्कर! ${penalty} अंक — खेल जारी रखें!`,
            },
            'negative',
            2.2,
          );

          lastScoreEvent = {
            delta: penalty,
            totalScore: this.score,
            worldX: h.x,
            worldY: h.y,
          };
        }
      }
    }

    // Update shockwave rings
    for (let i = this.rings.length - 1; i >= 0; i--) {
      const ring = this.rings[i];
      ring.radius = lerp(ring.radius, ring.maxRadius, Math.min(1, safeDt * 7.5));
      ring.alpha -= safeDt * 1.9;
      if (ring.alpha <= 0.02) {
        this.rings.splice(i, 1);
      }
    }

    // Update floating text popups
    for (let i = this.popups.length - 1; i >= 0; i--) {
      const p = this.popups[i];
      p.life -= safeDt;
      p.y += p.vy * safeDt;
      if (p.life <= 0) {
        this.popups.splice(i, 1);
      }
    }

    return this.buildSnapshot(soundCue, lastScoreEvent);
  }

  public getRenderScene(): RenderScene {
    const instances: RenderInstance[] = [];

    // 1. Shockwave rings
    for (const ring of this.rings) {
      instances.push({
        x: ring.x,
        y: ring.y,
        scaleX: ring.radius,
        scaleY: ring.radius,
        rotation: 0,
        shape: 3,
        color: [ring.color[0], ring.color[1], ring.color[2], ring.alpha],
        accentColor: [1, 1, 1, ring.alpha * 0.5],
        param0: ring.thickness,
        param1: 0,
      });
    }

    // 2. World props
    for (const prop of this.props) {
      if (prop.eaten) continue;
      const edible = prop.size < this.holeRadius * 0.94;
      const shakeOffset = prop.shake > 0 ? Math.sin(this.simTime * 55) * prop.shake * 5 : 0;
      const sx = prop.size * prop.scale;
      const sy = prop.size * prop.aspectY * prop.scale;
      const alpha = edible ? 1.0 : 0.86;

      instances.push({
        x: prop.x + shakeOffset,
        y: prop.y,
        scaleX: sx,
        scaleY: sy,
        rotation: prop.rotation,
        shape: prop.shape,
        color: [prop.color[0], prop.color[1], prop.color[2], alpha],
        accentColor: [prop.accentColor[0], prop.accentColor[1], prop.accentColor[2], alpha],
        param0: prop.param0,
        param1: edible ? 1 : 0,
      });

      // Extra detail cap for landmarks & trees to enrich SDF silhouette
      if (prop.tier >= 4 && !prop.falling) {
        instances.push({
          x: prop.x + shakeOffset,
          y: prop.y,
          scaleX: sx * 0.52,
          scaleY: sy * 0.52,
          rotation: prop.rotation + 0.4,
          shape: prop.kind === 'clocktower' ? 0 : 4,
          color: prop.accentColor,
          accentColor: prop.color,
          param0: 0.35,
          param1: 0,
        });
      }
    }

    // 3. Tom & Jerry runners
    for (const r of this.runners) {
      if (r.eaten) continue;
      const sc = r.size * r.scale;
      const wobble = Math.sin(r.runCycle) * 0.14;
      const fwdX = Math.cos(r.rotation);
      const fwdY = Math.sin(r.rotation);
      const perpX = -fwdY;
      const perpY = fwdX;

      // Body
      instances.push({
        x: r.x,
        y: r.y,
        scaleX: sc * 1.15,
        scaleY: sc * 0.78,
        rotation: r.rotation + wobble,
        shape: 1,
        color: r.color,
        accentColor: r.accentColor,
        param0: 0.1,
        param1: r.runCycle,
      });

      // Ears (round mouse ears for Jerry, cat triangle ears for Tom)
      const earOffsetFwd = sc * 0.45;
      const earOffsetSide = sc * 0.48;
      const earShape = r.kind === 'jerry' ? 0 : 5;
      const earScale = r.kind === 'jerry' ? sc * 0.42 : sc * 0.38;
      for (const side of [-1, 1]) {
        instances.push({
          x: r.x + fwdX * earOffsetFwd + perpX * earOffsetSide * side,
          y: r.y + fwdY * earOffsetFwd + perpY * earOffsetSide * side,
          scaleX: earScale,
          scaleY: earScale,
          rotation: r.rotation + side * 0.4,
          shape: earShape,
          color: r.color,
          accentColor: r.accentColor,
          param0: 0.2,
          param1: 0,
        });
      }
    }

    // 4. Crimson Spiky Hazard Mines & Toxic Drums (distinct crimson [>0.75, <0.3, <0.35, 1] + spikes)
    for (const h of this.hazards) {
      const pulse = 0.85 + 0.18 * Math.sin(h.pulsePhase);

      // Pulsing crimson danger ring
      instances.push({
        x: h.x,
        y: h.y,
        scaleX: h.size * 1.48 * pulse,
        scaleY: h.size * 1.48 * pulse,
        rotation: 0,
        shape: 3,
        color: [0.94, 0.14, 0.2, 0.55],
        accentColor: [1.0, 0.3, 0.28, 0.8],
        param0: 0.14,
        param1: h.pulsePhase,
      });

      // 6 rotating crimson spikes (shape 5)
      const spikeCount = 6;
      for (let i = 0; i < spikeCount; i++) {
        const ang = h.spin + (i / spikeCount) * Math.PI * 2;
        const dist = h.size * 0.92;
        instances.push({
          x: h.x + Math.cos(ang) * dist,
          y: h.y + Math.sin(ang) * dist,
          scaleX: h.size * 0.42,
          scaleY: h.size * 0.42,
          rotation: ang + Math.PI * 0.5,
          shape: 5,
          color: [0.92, 0.12, 0.18, 1],
          accentColor: [0.98, 0.26, 0.24, 1],
          param0: 0.2,
          param1: 0,
        });
      }

      // Crimson core (circle mine or rounded drum)
      instances.push({
        x: h.x,
        y: h.y,
        scaleX: h.size,
        scaleY: h.size,
        rotation: h.spin * 0.5,
        shape: h.kind === 'drum' ? 2 : 0,
        color: [0.86, 0.1, 0.16, 1],
        accentColor: [0.99, 0.25, 0.25, 1],
        param0: 0.35,
        param1: h.pulsePhase,
      });

      // Center warning star/diamond
      instances.push({
        x: h.x,
        y: h.y,
        scaleX: h.size * 0.48,
        scaleY: h.size * 0.48,
        rotation: -h.spin,
        shape: 4,
        color: [0.99, 0.8, 0.18, 1],
        accentColor: [0.95, 0.18, 0.22, 1],
        param0: 0.4,
        param1: 0,
      });
    }

    // 5. Player Hungry Hole (Two-eyed monster pit)
    const hr = this.holeRadius;
    const auraColor: RgbaColor =
      this.shieldTimer > 0
        ? [0.4, 0.9, 1.0, 0.78]
        : this.pulseActiveTimer > 0
          ? [0.22, 0.88, 0.98, 0.85]
          : [0.96, 0.68, 0.2, 0.42];

    // Outer gravity aura ring
    instances.push({
      x: this.holeX,
      y: this.holeY,
      scaleX: hr * (this.pulseActiveTimer > 0 ? 1.48 : 1.24),
      scaleY: hr * (this.pulseActiveTimer > 0 ? 1.48 : 1.24),
      rotation: 0,
      shape: 3,
      color: auraColor,
      accentColor: [1, 1, 1, 0.4],
      param0: 0.12,
      param1: this.simTime,
    });

    // Rim circle
    instances.push({
      x: this.holeX,
      y: this.holeY,
      scaleX: hr,
      scaleY: hr,
      rotation: 0,
      shape: 0,
      color: [0.11, 0.14, 0.24, 1],
      accentColor:
        this.shieldTimer > 0
          ? [0.45, 0.92, 1.0, 1]
          : [0.96, 0.68, 0.22, 1],
      param0: 0.2,
      param1: 0,
    });

    // Deep dark abyss center
    instances.push({
      x: this.holeX,
      y: this.holeY,
      scaleX: hr * 0.84,
      scaleY: hr * 0.84,
      rotation: 0,
      shape: 0,
      color: [0.015, 0.02, 0.05, 1],
      accentColor: [0.05, 0.07, 0.14, 1],
      param0: 0,
      param1: 0,
    });

    // Snapping ivory rim teeth
    const toothCount = 8;
    const toothBite = this.chompAnim * 0.22;
    for (let i = 0; i < toothCount; i++) {
      const ang = (i / toothCount) * Math.PI * 2 + this.simTime * 0.35;
      const toothDist = hr * (0.8 - toothBite);
      instances.push({
        x: this.holeX + Math.cos(ang) * toothDist,
        y: this.holeY + Math.sin(ang) * toothDist,
        scaleX: Math.max(2.6, hr * 0.13),
        scaleY: Math.max(2.6, hr * 0.14),
        rotation: ang - Math.PI * 0.5,
        shape: 5,
        color: [0.98, 0.97, 0.92, 0.95],
        accentColor: [0.85, 0.82, 0.72, 1],
        param0: 0.1,
        param1: 0,
      });
    }

    // Two expressive tracking eyes on the upper pit rim
    const blinkScale = 1 - Math.sin(Math.min(1, this.blinkProgress) * Math.PI) * 0.88;
    const eyeSpreadX = hr * 0.34;
    const eyeOffsetY = -hr * 0.42;
    const eyeR = Math.max(4.5, hr * 0.21);
    const pupilR = Math.max(2.2, eyeR * 0.5);

    for (const side of [-1, 1]) {
      const ex = this.holeX + side * eyeSpreadX;
      const ey = this.holeY + eyeOffsetY;
      // Sclera
      instances.push({
        x: ex,
        y: ey,
        scaleX: eyeR,
        scaleY: Math.max(1.2, eyeR * blinkScale),
        rotation: 0,
        shape: 0,
        color: [0.99, 0.99, 1.0, 1],
        accentColor: [0.15, 0.2, 0.32, 1],
        param0: 0,
        param1: 0,
      });
      // Pupil
      if (blinkScale > 0.35) {
        instances.push({
          x: ex + this.lookX * eyeR * 0.36,
          y: ey + this.lookY * eyeR * 0.36,
          scaleX: pupilR,
          scaleY: Math.max(1, pupilR * blinkScale),
          rotation: 0,
          shape: 0,
          color: [0.06, 0.08, 0.14, 1],
          accentColor: [1, 1, 1, 0.8],
          param0: 0,
          param1: 0,
        });
      }
    }

    const floatingTexts: FloatingText[] = this.popups.map((p) => ({
      x: p.x,
      y: p.y,
      text: pickText(p.text, this.locale),
      color: p.color,
      alpha: clamp(p.life / Math.max(0.01, p.maxLife * 0.45), 0, 1),
      scale: p.scale,
    }));

    return {
      worldW: WORLD_W,
      worldH: WORLD_H,
      camX: this.camX,
      camY: this.camY,
      camZoom: this.camZoom,
      backdrop: {
        theme: 0,
        time: this.simTime,
        camX: this.camX,
        camY: this.camY,
        camZoom: this.camZoom,
        worldW: WORLD_W,
        worldH: WORLD_H,
        viewportW: this.viewportW,
        viewportH: this.viewportH,
        holeX: this.holeX,
        holeY: this.holeY,
        holeRadius: this.holeRadius,
        flashNegative: this.flashNegative,
        flashPositive: this.flashPositive,
        reducedMotion: this.lastReducedMotion,
      },
      instances,
      particleBursts: this.frameBursts,
      floatingTexts,
    };
  }

  public getWorldMetrics(): {
    playerX: number;
    playerY: number;
    nearestPositive?: { x: number; y: number };
    nearestNegative?: { x: number; y: number };
  } {
    let nearestPositive: { x: number; y: number } | undefined;
    let nearestPosDist = Infinity;

    for (const prop of this.props) {
      if (prop.eaten || prop.falling) continue;
      if (prop.size >= this.holeRadius * 0.94) continue;
      const dist = Math.hypot(prop.x - this.holeX, prop.y - this.holeY);
      if (dist < nearestPosDist) {
        nearestPosDist = dist;
        nearestPositive = { x: prop.x, y: prop.y };
      }
    }

    for (const r of this.runners) {
      if (r.eaten || r.falling) continue;
      if (r.size >= this.holeRadius * 0.94) continue;
      const dist = Math.hypot(r.x - this.holeX, r.y - this.holeY);
      if (dist < nearestPosDist) {
        nearestPosDist = dist;
        nearestPositive = { x: r.x, y: r.y };
      }
    }

    let nearestNegative: { x: number; y: number } | undefined;
    let nearestNegDist = Infinity;
    for (const h of this.hazards) {
      const dist = Math.hypot(h.x - this.holeX, h.y - this.holeY);
      if (dist < nearestNegDist) {
        nearestNegDist = dist;
        nearestNegative = { x: h.x, y: h.y };
      }
    }

    return {
      playerX: this.holeX,
      playerY: this.holeY,
      nearestPositive,
      nearestNegative,
    };
  }

  public destroy(): void {
    this.props = [];
    this.runners = [];
    this.hazards = [];
    this.rings = [];
    this.popups = [];
    this.frameBursts = [];
  }

  private setToast(
    text: LocalizedText,
    tone: 'positive' | 'negative' | 'info',
    durationSec: number,
  ): void {
    this.toastText = text;
    this.toastTone = tone;
    this.toastTimer = durationSec;
  }

  private buildSnapshot(
    soundCue: GameFrameSnapshot['soundCue'],
    lastScoreEvent: GameFrameSnapshot['lastScoreEvent'],
  ): GameFrameSnapshot {
    const tierProgress = computeTierProgress(this.holeRadius, this.tier);
    const pulseReady = this.pulseCooldown <= 0;
    const pulseProgress = pulseReady ? 1 : 1 - this.pulseCooldown / PULSE_COOLDOWN_SEC;
    const pulseReadyText: LocalizedText = { en: 'Ready', hi: 'तैयार' };

    const metrics: HudMetric[] = [
      {
        id: 'tier',
        label: { en: 'Tier', hi: 'स्तर' },
        value: `${this.tier}/5`,
        tone: this.tier >= 3 ? 'positive' : 'neutral',
        progress01: tierProgress,
      },
      {
        id: 'time',
        label: { en: 'Time', hi: 'समय' },
        value: this.mode === 'arcade' ? formatTimerClock(this.timeLeft) : '∞',
        tone: this.mode === 'arcade' && this.timeLeft <= 15 ? 'warning' : 'neutral',
      },
      {
        id: 'pulse',
        label: { en: 'Pulse', hi: 'पल्स' },
        value: pulseReady
          ? pickText(pulseReadyText, this.locale)
          : `${this.pulseCooldown.toFixed(1)}s`,
        ...(pulseReady ? { localizedValue: pulseReadyText } : {}),
        tone: pulseReady ? 'positive' : 'neutral',
        progress01: pulseProgress,
      },
    ];

    if (this.combo >= 2) {
      const mult = Math.min(3, 1 + Math.floor((this.combo - 1) / 2) * 0.5);
      metrics.push({
        id: 'combo',
        label: { en: 'Combo', hi: 'कॉम्बो' },
        value: `x${mult.toFixed(1)}`,
        tone: 'positive',
      });
    }

    const snapshot: GameFrameSnapshot = {
      score: Math.trunc(this.score),
      bestScore: Math.trunc(this.bestScore),
      metrics,
    };

    if (this.toastText && this.toastTimer > 0) {
      snapshot.toastMessage = {
        text: pickText(this.toastText, this.locale),
        tone: this.toastTone,
      };
    }

    if (soundCue) {
      snapshot.soundCue = soundCue;
    }

    if (lastScoreEvent) {
      snapshot.lastScoreEvent = lastScoreEvent;
    }

    if (this.roundCompleted) {
      const growthMult = (this.holeRadius / START_RADIUS).toFixed(1);
      snapshot.roundFinished = {
        title: { en: 'Arcade Showcase Complete!', hi: 'आर्केड दौर पूरा हुआ!' },
        subtitle:
          this.score >= 0
            ? {
                en: 'Awesome feast! The two-eyed pit devoured the town without ever stopping.',
                hi: 'शानदार! दो आँखों वाले गड्डे ने बिना रुके पूरा शहर सफ़ाचट कर दिया।',
              }
            : {
                en: 'Time is up! Even with negative mine hits, you kept rolling strong.',
                hi: 'समय समाप्त! लाल माइन की टक्कर के बाद भी आप लगातार खेलते रहे।',
              },
        summaryStats: [
          {
            label: { en: 'Final Score', hi: 'अंतिम स्कोर' },
            value: this.score > 0 ? `+${this.score}` : String(this.score),
          },
          {
            label: { en: 'Objects Swallowed', hi: 'निगली गई चीज़ें' },
            value: String(this.eatenCount),
          },
          {
            label: { en: 'Tom & Jerry Caught', hi: 'टॉम और जेरी पकड़े' },
            value: String(this.caughtRunners),
          },
          {
            label: { en: 'Peak Tier & Size', hi: 'अधिकतम स्तर व आकार' },
            value: `T${this.maxTierReached} (${growthMult}x)`,
          },
        ],
      };
    }

    return snapshot;
  }
}
