import type { LocalizedText, SdfShapeKind } from '../../contracts';

export const WORLD_W = 2000;
export const WORLD_H = 1500;
export const START_X = 1000;
export const START_Y = 750;
export const START_RADIUS = 26;
export const MIN_SAFE_RADIUS = 22;
export const MAX_RADIUS = 138;
export const ARCADE_DURATION_SEC = 90;

export const TIER_THRESHOLDS: readonly number[] = [0, 34, 52, 78, 110];

export const YUM_WORDS: readonly LocalizedText[] = [
  { en: 'Gulp!', hi: 'गप्प!' },
  { en: 'Yum!', hi: 'यम्मी!' },
  { en: 'Tasty!', hi: 'स्वादिष्ट!' },
  { en: 'Nice!', hi: 'बढ़िया!' },
  { en: 'Mega!', hi: 'ज़बरदस्त!' },
];

export type RgbaColor = [number, number, number, number];
export type RngFn = () => number;

export interface WorldProp {
  id: number;
  kind: string;
  tier: 1 | 2 | 3 | 4 | 5;
  size: number;
  points: number;
  x: number;
  y: number;
  rotation: number;
  shape: SdfShapeKind;
  aspectY: number;
  param0: number;
  color: RgbaColor;
  accentColor: RgbaColor;
  falling: boolean;
  eaten: boolean;
  fallProgress: number;
  fallSpin: number;
  scale: number;
  shake: number;
}

export interface RunnerEntity {
  id: string;
  kind: 'jerry' | 'tom';
  name: LocalizedText;
  size: number;
  points: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  rotation: number;
  runCycle: number;
  dodgePhase: number;
  wanderTimer: number;
  wanderAngle: number;
  panicking: boolean;
  falling: boolean;
  eaten: boolean;
  fallProgress: number;
  fallSpin: number;
  scale: number;
  color: RgbaColor;
  accentColor: RgbaColor;
}

export interface HazardMine {
  id: number;
  kind: 'mine' | 'drum';
  size: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  baseX: number;
  baseY: number;
  patrolRadius: number;
  patrolAngle: number;
  patrolSpeed: number;
  spin: number;
  pulsePhase: number;
  cooldown: number;
}

export interface ShockwaveRing {
  x: number;
  y: number;
  radius: number;
  maxRadius: number;
  alpha: number;
  color: RgbaColor;
  thickness: number;
}

export interface FloatingPopup {
  x: number;
  y: number;
  vy: number;
  text: LocalizedText;
  color: string;
  life: number;
  maxLife: number;
  scale: number;
}

export function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

export function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

export function createRng(seed?: number): RngFn {
  if (seed === undefined || !Number.isFinite(seed)) {
    return () => Math.random();
  }
  let state = (Math.trunc(seed) >>> 0) || 0x9e3779b9;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function randRange(rng: RngFn, min: number, max: number): number {
  return min + rng() * (max - min);
}

function pick<T>(rng: RngFn, list: readonly T[]): T {
  return list[Math.floor(rng() * list.length) % list.length];
}

export function computeTier(radius: number): 1 | 2 | 3 | 4 | 5 {
  for (let i = TIER_THRESHOLDS.length - 1; i >= 0; i--) {
    if (radius >= TIER_THRESHOLDS[i]) {
      return (i + 1) as 1 | 2 | 3 | 4 | 5;
    }
  }
  return 1;
}

export function computeTierProgress(radius: number, tier: 1 | 2 | 3 | 4 | 5): number {
  if (tier >= 5) {
    return clamp((radius - TIER_THRESHOLDS[4]) / (MAX_RADIUS - TIER_THRESHOLDS[4]), 0, 1);
  }
  const curMin = TIER_THRESHOLDS[tier - 1];
  const nextMin = TIER_THRESHOLDS[tier];
  return clamp((radius - curMin) / Math.max(1, nextMin - curMin), 0, 1);
}

export function isOnRoad(x: number, y: number, margin = 0): boolean {
  const inHLoop =
    x >= 520 - margin &&
    x <= 1480 + margin &&
    ((y >= 325 - margin && y <= 445 + margin) || (y >= 1055 - margin && y <= 1175 + margin));
  const inVLoop =
    y >= 325 - margin &&
    y <= 1175 + margin &&
    ((x >= 525 - margin && x <= 645 + margin) || (x >= 1355 - margin && x <= 1475 + margin));
  const inNorthSouthAve =
    x >= 945 - margin && x <= 1055 + margin && (y <= 340 + margin || y >= 1160 - margin);
  const inEastWestAve =
    y >= 695 - margin && y <= 805 + margin && (x <= 540 + margin || x >= 1460 - margin);
  return inHLoop || inVLoop || inNorthSouthAve || inEastWestAve;
}

export function isInPark(x: number, y: number, margin = 0): boolean {
  return (
    x >= 665 + margin &&
    x <= 1335 - margin &&
    y >= 465 + margin &&
    y <= 1035 - margin
  );
}

interface PropTemplate {
  kind: string;
  size: number;
  points: number;
  shape: SdfShapeKind;
  aspectY: number;
  param0: number;
  color: RgbaColor;
  accentColor: RgbaColor;
}

// Note: All positive props avoid crimson RGB ranges so hazards remain unmistakably crimson.
const TIER_1_TEMPLATES: readonly PropTemplate[] = [
  {
    kind: 'laddoo',
    size: 11,
    points: 12,
    shape: 0,
    aspectY: 1,
    param0: 0.25,
    color: [0.96, 0.62, 0.08, 1],
    accentColor: [1.0, 0.94, 0.54, 1],
  },
  {
    kind: 'apple',
    size: 10.5,
    points: 10,
    shape: 0,
    aspectY: 0.95,
    param0: 0.2,
    color: [0.95, 0.44, 0.16, 1],
    accentColor: [0.22, 0.8, 0.35, 1],
  },
  {
    kind: 'flower',
    size: 11.5,
    points: 14,
    shape: 4,
    aspectY: 1,
    param0: 0.45,
    color: [0.94, 0.42, 0.72, 1],
    accentColor: [0.99, 0.88, 0.28, 1],
  },
  {
    kind: 'cone',
    size: 13,
    points: 16,
    shape: 5,
    aspectY: 1.15,
    param0: 0.2,
    color: [0.98, 0.48, 0.1, 1],
    accentColor: [0.98, 0.98, 0.98, 1],
  },
  {
    kind: 'duck',
    size: 12,
    points: 15,
    shape: 1,
    aspectY: 0.82,
    param0: 0,
    color: [0.98, 0.82, 0.14, 1],
    accentColor: [0.98, 0.48, 0.1, 1],
  },
  {
    kind: 'gem_cup',
    size: 11.5,
    points: 14,
    shape: 2,
    aspectY: 1.1,
    param0: 0.35,
    color: [0.16, 0.78, 0.86, 1],
    accentColor: [0.88, 0.98, 1.0, 1],
  },
];

const TIER_2_TEMPLATES: readonly PropTemplate[] = [
  {
    kind: 'hydrant',
    size: 20,
    points: 35,
    shape: 0,
    aspectY: 1.08,
    param0: 0.25,
    color: [0.96, 0.46, 0.14, 1],
    accentColor: [1.0, 0.88, 0.6, 1],
  },
  {
    kind: 'trashcan',
    size: 21,
    points: 40,
    shape: 2,
    aspectY: 1,
    param0: 0.3,
    color: [0.06, 0.56, 0.88, 1],
    accentColor: [0.76, 0.92, 0.99, 1],
  },
  {
    kind: 'bush',
    size: 23,
    points: 42,
    shape: 0,
    aspectY: 0.95,
    param0: 0.2,
    color: [0.14, 0.58, 0.28, 1],
    accentColor: [0.96, 0.54, 0.74, 1],
  },
  {
    kind: 'bike',
    size: 24,
    points: 50,
    shape: 1,
    aspectY: 0.68,
    param0: 0,
    color: [0.96, 0.52, 0.12, 1],
    accentColor: [0.22, 0.3, 0.42, 1],
  },
  {
    kind: 'lamp',
    size: 20,
    points: 38,
    shape: 4,
    aspectY: 1,
    param0: 0.4,
    color: [0.35, 0.45, 0.56, 1],
    accentColor: [0.99, 0.94, 0.54, 1],
  },
];

export function createInitialProps(
  rng: RngFn,
  excludeCenter?: { x: number; y: number; safeR: number },
  waveMultiplier = 1,
): WorldProp[] {
  const objects: WorldProp[] = [];
  let nextId = 1;

  const spawnOriginX = excludeCenter?.x ?? START_X;
  const spawnOriginY = excludeCenter?.y ?? START_Y;
  const spawnSafeR = excludeCenter?.safeR ?? 38;

  const canPlace = (x: number, y: number, r: number, pad = 10): boolean => {
    if (x < r + 40 || x > WORLD_W - r - 40 || y < r + 40 || y > WORLD_H - r - 40) {
      return false;
    }
    const distSpawn = Math.hypot(x - spawnOriginX, y - spawnOriginY);
    if (r > 18 && distSpawn < r + spawnSafeR + 55) return false;
    if (distSpawn < r + spawnSafeR) return false;

    // Keep the guaranteed hazard spawn zone clear of big props
    const distHazardZone = Math.hypot(x - START_X, y - (START_Y + 130));
    if (distHazardZone < r + 44) return false;

    for (const o of objects) {
      if (Math.hypot(x - o.x, y - o.y) < r + o.size + pad) return false;
    }
    return true;
  };

  const addObj = (
    kind: string,
    tier: 1 | 2 | 3 | 4 | 5,
    size: number,
    points: number,
    x: number,
    y: number,
    shape: SdfShapeKind,
    color: RgbaColor,
    accentColor: RgbaColor,
    opts?: { rotation?: number; aspectY?: number; param0?: number },
  ) => {
    objects.push({
      id: nextId++,
      kind,
      tier,
      size,
      points: Math.round(points * waveMultiplier),
      x,
      y,
      rotation: opts?.rotation ?? 0,
      shape,
      aspectY: opts?.aspectY ?? 1,
      param0: opts?.param0 ?? (shape === 1 ? 0 : 0.25),
      color,
      accentColor,
      falling: false,
      eaten: false,
      fallProgress: 0,
      fallSpin: (rng() < 0.5 ? -1 : 1) * randRange(rng, 1.5, 3.2),
      scale: 1,
      shake: 0,
    });
  };

  // Guaranteed close edible starter prop directly to the right of spawn for deterministic steering
  const firstSpec = TIER_1_TEMPLATES[0];
  addObj(
    firstSpec.kind,
    1,
    firstSpec.size,
    firstSpec.points,
    START_X + 78,
    START_Y,
    firstSpec.shape,
    firstSpec.color,
    firstSpec.accentColor,
    { aspectY: firstSpec.aspectY, param0: firstSpec.param0 },
  );

  // 1. Tier 5 Giant Landmarks (points <= 250 per spec)
  const t5Specs: Array<{
    kind: string;
    size: number;
    pts: number;
    x: number;
    y: number;
    shape: SdfShapeKind;
    param0?: number;
    color: RgbaColor;
    accent: RgbaColor;
  }> = [
    {
      kind: 'clocktower',
      size: 90,
      pts: 240,
      x: 250,
      y: 210,
      shape: 2,
      color: [0.85, 0.47, 0.04, 1],
      accent: [0.99, 0.95, 0.78, 1],
    },
    {
      kind: 'skyscraper',
      size: 94,
      pts: 250,
      x: 1745,
      y: 215,
      shape: 2,
      color: [0.23, 0.51, 0.96, 1],
      accent: [0.75, 0.86, 0.99, 1],
    },
    {
      kind: 'plaza_tower',
      size: 96,
      pts: 250,
      x: 245,
      y: 1285,
      shape: 2,
      color: [0.55, 0.36, 0.96, 1],
      accent: [0.87, 0.84, 0.99, 1],
    },
    {
      kind: 'watertower',
      size: 84,
      pts: 230,
      x: 1755,
      y: 1285,
      shape: 0,
      color: [0.05, 0.65, 0.91, 1],
      accent: [0.88, 0.95, 0.99, 1],
    },
    {
      kind: 'mall',
      size: 88,
      pts: 240,
      x: 1765,
      y: 520,
      shape: 2,
      color: [0.92, 0.32, 0.62, 1],
      accent: [0.98, 0.81, 0.91, 1],
    },
    {
      kind: 'stadium',
      size: 86,
      pts: 235,
      x: 235,
      y: 980,
      shape: 1,
      param0: 0,
      color: [0.08, 0.72, 0.65, 1],
      accent: [0.8, 0.98, 0.95, 1],
    },
  ];
  for (const s of t5Specs) {
    if (canPlace(s.x, s.y, s.size, 12)) {
      addObj(s.kind, 5, s.size, s.pts, s.x, s.y, s.shape, s.color, s.accent, {
        param0: s.param0 ?? 0.22,
      });
    }
  }

  // 2. Tier 4 Houses, Buses, Trucks, Big Trees
  const housePalettes: Array<[RgbaColor, RgbaColor]> = [
    [[0.92, 0.38, 0.14, 1], [1.0, 0.93, 0.84, 1]],
    [[0.02, 0.52, 0.78, 1], [0.88, 0.95, 0.99, 1]],
    [[0.49, 0.23, 0.93, 1], [0.93, 0.91, 0.99, 1]],
    [[0.04, 0.59, 0.41, 1], [0.82, 0.98, 0.9, 1]],
    [[0.85, 0.47, 0.04, 1], [0.99, 0.95, 0.78, 1]],
  ];
  const houseSpots: Array<[number, number]> = [
    [250, 510],
    [390, 210],
    [740, 175],
    [1260, 175],
    [1600, 175],
    [1745, 985],
    [1260, 1330],
    [740, 1330],
  ];
  for (const [hx, hy] of houseSpots) {
    const [col, acc] = pick(rng, housePalettes);
    const sz = randRange(rng, 55, 64);
    if (canPlace(hx, hy, sz, 14)) {
      addObj('cottage', 4, sz, 195, hx, hy, 2, col, acc, {
        rotation: pick(rng, [0, Math.PI / 2, Math.PI, -Math.PI / 2]),
        aspectY: 0.85,
        param0: 0.2,
      });
    }
  }

  const roadVehiclesT4: Array<{
    kind: string;
    x: number;
    y: number;
    rot: number;
    col: RgbaColor;
    acc: RgbaColor;
    size: number;
  }> = [
    {
      kind: 'bus',
      x: 800,
      y: 385,
      rot: 0,
      col: [0.96, 0.62, 0.04, 1],
      acc: [0.99, 0.95, 0.78, 1],
      size: 54,
    },
    {
      kind: 'bus',
      x: 1180,
      y: 1115,
      rot: Math.PI,
      col: [0.95, 0.42, 0.14, 1],
      acc: [0.99, 0.92, 0.82, 1],
      size: 54,
    },
    {
      kind: 'truck',
      x: 585,
      y: 600,
      rot: Math.PI / 2,
      col: [0.15, 0.39, 0.92, 1],
      acc: [0.97, 0.98, 0.99, 1],
      size: 50,
    },
    {
      kind: 'truck',
      x: 1415,
      y: 900,
      rot: -Math.PI / 2,
      col: [0.06, 0.72, 0.5, 1],
      acc: [0.97, 0.98, 0.99, 1],
      size: 50,
    },
  ];
  for (const v of roadVehiclesT4) {
    if (canPlace(v.x, v.y, v.size, 12)) {
      addObj(v.kind, 4, v.size, 185, v.x, v.y, 2, v.col, v.acc, {
        rotation: v.rot,
        aspectY: 0.56,
        param0: 0.25,
      });
    }
  }

  let tries = 0;
  let bigTrees = 0;
  while (bigTrees < 5 && tries < 220) {
    tries++;
    const x = randRange(rng, 120, WORLD_W - 120);
    const y = randRange(rng, 120, WORLD_H - 120);
    if (isOnRoad(x, y, 56) || isInPark(x, y, -30)) continue;
    const sz = randRange(rng, 51, 58);
    if (canPlace(x, y, sz, 12)) {
      addObj(
        'tree_big',
        4,
        sz,
        175,
        x,
        y,
        0,
        pick(rng, [
          [0.08, 0.5, 0.24, 1],
          [0.09, 0.4, 0.2, 1],
          [0.18, 0.52, 0.35, 1],
        ]),
        [0.52, 0.88, 0.56, 1],
      );
      bigTrees++;
    }
  }

  // 3. Tier 3 Fountain, Cars, Scooters, Market Stalls, Small Trees
  if (canPlace(1000, 585, 42, 12)) {
    addObj('fountain', 3, 42, 130, 1000, 585, 0, [0.58, 0.64, 0.72, 1], [0.22, 0.74, 0.97, 1]);
  }

  const carColors: RgbaColor[] = [
    [0.95, 0.42, 0.16, 1],
    [0.23, 0.51, 0.96, 1],
    [0.98, 0.8, 0.08, 1],
    [0.06, 0.72, 0.5, 1],
    [0.66, 0.33, 0.97, 1],
    [0.96, 0.44, 0.65, 1],
  ];
  const carSlots: Array<[number, number, number]> = [
    [1150, 385, 0],
    [1320, 385, 0],
    [680, 1115, Math.PI],
    [900, 1115, Math.PI],
    [585, 920, Math.PI / 2],
    [1415, 560, -Math.PI / 2],
    [330, 750, 0],
    [1660, 750, Math.PI],
    [1000, 160, Math.PI / 2],
    [1000, 1340, -Math.PI / 2],
  ];
  for (const [cx, cy, ang] of carSlots) {
    const sz = randRange(rng, 33, 39);
    if (canPlace(cx, cy, sz, 10)) {
      addObj('car', 3, sz, 95, cx, cy, 2, pick(rng, carColors), [0.88, 0.95, 0.99, 1], {
        rotation: ang,
        aspectY: 0.62,
        param0: 0.35,
      });
    }
  }

  const scooterSlots: Array<[number, number, number]> = [
    [690, 385, 0],
    [1340, 1115, Math.PI],
    [585, 470, Math.PI / 2],
    [1415, 1020, -Math.PI / 2],
  ];
  for (const [sx, sy, ang] of scooterSlots) {
    if (canPlace(sx, sy, 30, 10)) {
      addObj(
        'scooter',
        3,
        30,
        80,
        sx,
        sy,
        1,
        pick(rng, [
          [0.02, 0.71, 0.83, 1],
          [0.92, 0.7, 0.03, 1],
          [0.55, 0.36, 0.96, 1],
        ]),
        [0.95, 0.98, 1.0, 1],
        { rotation: ang, aspectY: 0.6, param0: 0 },
      );
    }
  }

  const stallSpots: Array<[number, number]> = [
    [740, 520],
    [1260, 520],
    [740, 975],
    [1260, 975],
  ];
  for (const [mx, my] of stallSpots) {
    if (canPlace(mx, my, 38, 10)) {
      addObj(
        'stall',
        3,
        38,
        105,
        mx,
        my,
        2,
        pick(rng, [
          [0.15, 0.39, 0.92, 1],
          [0.96, 0.62, 0.04, 1],
          [0.06, 0.72, 0.5, 1],
        ]),
        [1, 1, 1, 1],
        { aspectY: 0.78, param0: 0.2 },
      );
    }
  }

  tries = 0;
  let smallTrees = 0;
  while (smallTrees < 11 && tries < 320) {
    tries++;
    const x = randRange(rng, 100, WORLD_W - 100);
    const y = randRange(rng, 100, WORLD_H - 100);
    if (isOnRoad(x, y, 42)) continue;
    const sz = randRange(rng, 32, 39);
    if (canPlace(x, y, sz, 10)) {
      addObj(
        'tree_small',
        3,
        sz,
        85,
        x,
        y,
        0,
        pick(rng, [
          [0.13, 0.77, 0.37, 1],
          [0.09, 0.64, 0.29, 1],
          [0.29, 0.87, 0.5, 1],
        ]),
        [0.82, 0.98, 0.86, 1],
      );
      smallTrees++;
    }
  }

  // 4. Tier 2 Park Benches & Urban Props
  const parkBenches: Array<[number, number, number]> = [
    [840, 700, 0],
    [1160, 700, 0],
    [840, 820, 0],
    [1160, 820, 0],
    [930, 910, 0],
    [1070, 910, 0],
  ];
  for (const [bx, by, ang] of parkBenches) {
    if (canPlace(bx, by, 24, 10)) {
      addObj('bench', 2, 24, 45, bx, by, 2, [0.71, 0.33, 0.04, 1], [0.47, 0.21, 0.06, 1], {
        rotation: ang,
        aspectY: 0.52,
        param0: 0.25,
      });
    }
  }

  tries = 0;
  let t2Count = 0;
  while (t2Count < 30 && tries < 600) {
    tries++;
    const nearPark = t2Count < 16;
    const x = nearPark ? randRange(rng, 460, 1540) : randRange(rng, 90, WORLD_W - 90);
    const y = nearPark ? randRange(rng, 280, 1220) : randRange(rng, 90, WORLD_H - 90);
    if (isOnRoad(x, y, 22)) continue;
    const spec = TIER_2_TEMPLATES[t2Count % TIER_2_TEMPLATES.length];
    const sz = spec.size + randRange(rng, -1.2, 1.8);
    if (canPlace(x, y, sz, 10)) {
      addObj(spec.kind, 2, sz, spec.points, x, y, spec.shape, spec.color, spec.accentColor, {
        rotation: randRange(rng, 0, Math.PI * 2),
        aspectY: spec.aspectY,
        param0: spec.param0,
      });
      t2Count++;
    }
  }

  // 5. Tier 1 Starter Ring around Spawn + Park & Sidewalk Snacks
  for (let i = 0; i < 14; i++) {
    const angle = (i / 14) * Math.PI * 2 + randRange(rng, -0.08, 0.08);
    const dist = randRange(rng, 72, 155);
    const x = START_X + Math.cos(angle) * dist;
    const y = START_Y + Math.sin(angle) * dist;
    const spec = TIER_1_TEMPLATES[i % TIER_1_TEMPLATES.length];
    if (canPlace(x, y, spec.size, 6)) {
      addObj(spec.kind, 1, spec.size, spec.points, x, y, spec.shape, spec.color, spec.accentColor, {
        rotation: randRange(rng, 0, Math.PI * 2),
        aspectY: spec.aspectY,
        param0: spec.param0,
      });
    }
  }

  tries = 0;
  let t1Extra = 0;
  while (t1Extra < 40 && tries < 800) {
    tries++;
    const inCentral = t1Extra < 26;
    const x = inCentral ? randRange(rng, 650, 1350) : randRange(rng, 120, WORLD_W - 120);
    const y = inCentral ? randRange(rng, 450, 1050) : randRange(rng, 120, WORLD_H - 120);
    const spec = TIER_1_TEMPLATES[t1Extra % TIER_1_TEMPLATES.length];
    if (spec.kind !== 'cone' && isOnRoad(x, y, 8)) continue;
    const sz = spec.size + randRange(rng, -0.7, 1.3);
    if (canPlace(x, y, sz, 8)) {
      addObj(spec.kind, 1, sz, spec.points, x, y, spec.shape, spec.color, spec.accentColor, {
        rotation: randRange(rng, 0, Math.PI * 2),
        aspectY: spec.aspectY,
        param0: spec.param0,
      });
      t1Extra++;
    }
  }

  return objects;
}

export function createInitialRunners(
  rng: RngFn,
  holeX = START_X,
  holeY = START_Y,
): RunnerEntity[] {
  const jx = clamp(holeX + 150, 160, WORLD_W - 160);
  const jy = clamp(holeY - 70, 160, WORLD_H - 160);
  const tx = clamp(holeX - 145, 160, WORLD_W - 160);
  const ty = clamp(holeY - 90, 160, WORLD_H - 160);

  return [
    {
      id: 'jerry',
      kind: 'jerry',
      name: { en: 'Jerry', hi: 'जेरी' },
      size: 14,
      points: 180,
      x: jx,
      y: jy,
      vx: 112,
      vy: 36,
      rotation: 0.3,
      runCycle: 0,
      dodgePhase: randRange(rng, 0, Math.PI * 2),
      wanderTimer: 0.7,
      wanderAngle: 0.4,
      panicking: false,
      falling: false,
      eaten: false,
      fallProgress: 0,
      fallSpin: 4.5,
      scale: 1,
      color: [0.84, 0.54, 0.24, 1],
      accentColor: [0.99, 0.87, 0.65, 1],
    },
    {
      id: 'tom',
      kind: 'tom',
      name: { en: 'Tom', hi: 'टॉम' },
      size: 19,
      points: 120,
      x: tx,
      y: ty,
      vx: 118,
      vy: 14,
      rotation: 0.1,
      runCycle: 1.5,
      dodgePhase: randRange(rng, 0, Math.PI * 2),
      wanderTimer: 0.9,
      wanderAngle: 0.1,
      panicking: false,
      falling: false,
      eaten: false,
      fallProgress: 0,
      fallSpin: -3.8,
      scale: 1,
      color: [0.42, 0.54, 0.76, 1],
      accentColor: [0.88, 0.94, 1.0, 1],
    },
  ];
}

export function createInitialHazards(rng: RngFn): HazardMine[] {
  // Guaranteed accessible hazard near start (south of start, well within initial viewport,
  // clear of the positive prop to the east of start) so steering south always encounters it reliably.
  const specs: Array<{
    kind: 'mine' | 'drum';
    x: number;
    y: number;
    patrolR: number;
    speed: number;
    size: number;
  }> = [
    { kind: 'mine', x: START_X, y: START_Y + 130, patrolR: 18, speed: 0.9, size: 18 },
    { kind: 'drum', x: 760, y: 385, patrolR: 65, speed: 1.15, size: 20 },
    { kind: 'mine', x: 1240, y: 385, patrolR: 70, speed: -1.1, size: 19 },
    { kind: 'drum', x: 585, y: 740, patrolR: 75, speed: 1.05, size: 20 },
    { kind: 'mine', x: 1415, y: 740, patrolR: 75, speed: -1.2, size: 19 },
    { kind: 'drum', x: 840, y: 1115, patrolR: 70, speed: 1.1, size: 20 },
    { kind: 'mine', x: 1160, y: 1115, patrolR: 70, speed: -1.15, size: 19 },
    { kind: 'mine', x: 780, y: 610, patrolR: 45, speed: 1.25, size: 18 },
    { kind: 'mine', x: 1220, y: 880, patrolR: 45, speed: -1.25, size: 18 },
    { kind: 'drum', x: 430, y: 390, patrolR: 55, speed: 0.95, size: 20 },
    { kind: 'mine', x: 1570, y: 1100, patrolR: 55, speed: -0.95, size: 19 },
    { kind: 'drum', x: 1000, y: 260, patrolR: 50, speed: 1.0, size: 20 },
  ];

  return specs.map((s, idx) => ({
    id: idx + 1,
    kind: s.kind,
    size: s.size,
    x: s.x,
    y: s.y,
    vx: 0,
    vy: 0,
    baseX: s.x,
    baseY: s.y,
    patrolRadius: s.patrolR,
    patrolAngle: idx === 0 ? 0 : randRange(rng, 0, Math.PI * 2),
    patrolSpeed: s.speed,
    spin: randRange(rng, 0, Math.PI * 2),
    pulsePhase: randRange(rng, 0, Math.PI * 2),
    cooldown: 0,
  }));
}
