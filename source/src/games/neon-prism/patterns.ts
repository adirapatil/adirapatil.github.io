import type { RenderInstance } from '../../contracts';

export type CollectibleKind = 'orb' | 'pulse' | 'star';
export type HazardKind = 'barrier' | 'mine';

export interface CollectibleEntity {
  id: number;
  kind: CollectibleKind;
  x: number;
  y: number;
  baseX: number;
  baseY: number;
  vx: number;
  vy: number;
  radius: number;
  points: number;
  orbitRadius: number;
  orbitSpeed: number;
  phase: number;
  pulled: boolean;
}

export interface HazardEntity {
  id: number;
  kind: HazardKind;
  x: number;
  y: number;
  baseX: number;
  baseY: number;
  vx: number;
  vy: number;
  halfW: number;
  halfH: number;
  radius: number;
  penalty: number;
  rotation: number;
  rotSpeed: number;
  patrolAmpX: number;
  patrolAmpY: number;
  patrolFreq: number;
  phase: number;
}

export interface ShockwaveRing {
  x: number;
  y: number;
  radius: number;
  maxRadius: number;
  alpha: number;
  color: [number, number, number, number];
  thickness: number;
}

export type SeededRng = () => number;

export function createSeededRng(seed: number): SeededRng {
  let state = (seed >>> 0) || 0x9e3779b9;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function randRange(rng: SeededRng, min: number, max: number): number {
  return min + (max - min) * rng();
}

export function clamp(val: number, min: number, max: number): number {
  if (val < min) return min;
  if (val > max) return max;
  return val;
}

export function makeCollectible(
  id: number,
  kind: CollectibleKind,
  x: number,
  y: number,
  rng: SeededRng,
): CollectibleEntity {
  const isStar = kind === 'star';
  const isPulse = kind === 'pulse';
  const radius = isStar ? 21 : isPulse ? 17 : 13;
  const points = isStar ? 75 : isPulse ? 35 : 15;
  const orbitRadius = isStar ? randRange(rng, 10, 22) : randRange(rng, 4, 16);
  const orbitSpeed = randRange(rng, 0.8, 1.9) * (rng() < 0.5 ? 1 : -1);

  return {
    id,
    kind,
    x,
    y,
    baseX: x,
    baseY: y,
    vx: 0,
    vy: 0,
    radius,
    points,
    orbitRadius,
    orbitSpeed,
    phase: randRange(rng, 0, Math.PI * 2),
    pulled: false,
  };
}

export function makeHazard(
  id: number,
  kind: HazardKind,
  x: number,
  y: number,
  rng: SeededRng,
  heavy = false,
): HazardEntity {
  if (kind === 'barrier') {
    const halfW = randRange(rng, 42, 62);
    const halfH = randRange(rng, 14, 18);
    return {
      id,
      kind,
      x,
      y,
      baseX: x,
      baseY: y,
      vx: 0,
      vy: 0,
      halfW,
      halfH,
      radius: Math.max(halfW, halfH),
      penalty: 25,
      rotation: randRange(rng, 0, Math.PI * 2),
      rotSpeed: randRange(rng, 0.35, 0.75) * (rng() < 0.5 ? 1 : -1),
      patrolAmpX: randRange(rng, 14, 34),
      patrolAmpY: randRange(rng, 10, 28),
      patrolFreq: randRange(rng, 0.5, 0.95),
      phase: randRange(rng, 0, Math.PI * 2),
    };
  }

  const radius = heavy ? 28 : 22;
  const penalty = heavy ? 35 : 20;
  return {
    id,
    kind: 'mine',
    x,
    y,
    baseX: x,
    baseY: y,
    vx: 0,
    vy: 0,
    halfW: radius,
    halfH: radius,
    radius,
    penalty,
    rotation: randRange(rng, 0, Math.PI * 2),
    rotSpeed: randRange(rng, 0.8, 1.5) * (rng() < 0.5 ? 1 : -1),
    patrolAmpX: randRange(rng, 12, 32),
    patrolAmpY: randRange(rng, 12, 32),
    patrolFreq: randRange(rng, 0.65, 1.25),
    phase: randRange(rng, 0, Math.PI * 2),
  };
}

export interface InitialArenaSpawn {
  collectibles: CollectibleEntity[];
  hazards: HazardEntity[];
  nextId: number;
}

export function spawnInitialArena(
  rng: SeededRng,
  worldW: number,
  worldH: number,
  spawnX: number,
  spawnY: number,
): InitialArenaSpawn {
  const collectibles: CollectibleEntity[] = [];
  const hazards: HazardEntity[] = [];
  let nextId = 1;

  const margin = 90;

  // Guaranteed nearby positive arc so player has immediate rewarding targets
  const nearPositiveOffsets: Array<{ dx: number; dy: number; kind: CollectibleKind }> = [
    { dx: 130, dy: -35, kind: 'orb' },
    { dx: 175, dy: 20, kind: 'pulse' },
    { dx: 120, dy: 95, kind: 'orb' },
    { dx: -145, dy: -75, kind: 'orb' },
    { dx: 0, dy: -165, kind: 'star' },
  ];
  for (const item of nearPositiveOffsets) {
    collectibles.push(
      makeCollectible(
        nextId++,
        item.kind,
        clamp(spawnX + item.dx, margin, worldW - margin),
        clamp(spawnY + item.dy, margin, worldH - margin),
        rng,
      ),
    );
  }

  // Guaranteed nearby negative hazards within easy reach (never overlapping spawn)
  const nearHazards: Array<{ dx: number; dy: number; kind: HazardKind; heavy: boolean }> = [
    { dx: -195, dy: 85, kind: 'mine', heavy: false },
    { dx: 245, dy: -135, kind: 'barrier', heavy: false },
    { dx: -115, dy: 215, kind: 'mine', heavy: true },
  ];
  for (const h of nearHazards) {
    hazards.push(
      makeHazard(
        nextId++,
        h.kind,
        clamp(spawnX + h.dx, margin + 40, worldW - margin - 40),
        clamp(spawnY + h.dy, margin + 40, worldH - margin - 40),
        rng,
        h.heavy,
      ),
    );
  }

  // Geometric constellation clusters across the arena
  const clusterCount = 7;
  for (let c = 0; c < clusterCount; c++) {
    const cx = randRange(rng, 180, worldW - 180);
    const cy = randRange(rng, 160, worldH - 160);
    if (Math.hypot(cx - spawnX, cy - spawnY) < 220) {
      continue;
    }

    const ringCount = 5;
    const ringRadius = randRange(rng, 68, 105);
    const baseAngle = randRange(rng, 0, Math.PI * 2);

    // Center star or pulse gem
    collectibles.push(
      makeCollectible(nextId++, c % 2 === 0 ? 'star' : 'pulse', cx, cy, rng),
    );

    for (let i = 0; i < ringCount; i++) {
      const angle = baseAngle + (i / ringCount) * Math.PI * 2;
      const px = clamp(cx + Math.cos(angle) * ringRadius, margin, worldW - margin);
      const py = clamp(cy + Math.sin(angle) * ringRadius, margin, worldH - margin);
      const kind: CollectibleKind = i % 3 === 0 ? 'pulse' : 'orb';
      collectibles.push(makeCollectible(nextId++, kind, px, py, rng));
    }
  }

  // Additional scattered orbs/gems/stars up to target density
  while (collectibles.length < 48) {
    const x = randRange(rng, margin, worldW - margin);
    const y = randRange(rng, margin, worldH - margin);
    if (Math.hypot(x - spawnX, y - spawnY) < 110) continue;
    const roll = rng();
    const kind: CollectibleKind = roll > 0.86 ? 'star' : roll > 0.56 ? 'pulse' : 'orb';
    collectibles.push(makeCollectible(nextId++, kind, x, y, rng));
  }

  // Additional crimson glitch barriers & void mines across the arena
  while (hazards.length < 16) {
    const x = randRange(rng, margin + 40, worldW - margin - 40);
    const y = randRange(rng, margin + 40, worldH - margin - 40);
    if (Math.hypot(x - spawnX, y - spawnY) < 220) continue;

    let tooClose = false;
    for (const existing of hazards) {
      if (Math.hypot(x - existing.baseX, y - existing.baseY) < 150) {
        tooClose = true;
        break;
      }
    }
    if (tooClose) continue;

    const kind: HazardKind = hazards.length % 2 === 0 ? 'barrier' : 'mine';
    const heavy = kind === 'mine' && rng() > 0.65;
    hazards.push(makeHazard(nextId++, kind, x, y, rng, heavy));
  }

  return { collectibles, hazards, nextId };
}

export function findSafeRespawnPosition(
  rng: SeededRng,
  worldW: number,
  worldH: number,
  playerX: number,
  playerY: number,
  minPlayerDist: number,
  margin = 100,
): { x: number; y: number } {
  for (let attempt = 0; attempt < 24; attempt++) {
    const x = randRange(rng, margin, worldW - margin);
    const y = randRange(rng, margin, worldH - margin);
    if (Math.hypot(x - playerX, y - playerY) >= minPlayerDist) {
      return { x, y };
    }
  }
  return {
    x: clamp(playerX + (playerX < worldW * 0.5 ? 320 : -320), margin, worldW - margin),
    y: clamp(playerY + (playerY < worldH * 0.5 ? 240 : -240), margin, worldH - margin),
  };
}

export function collectibleColor(kind: CollectibleKind): [number, number, number, number] {
  switch (kind) {
    case 'orb':
      return [0.06, 0.88, 0.98, 1];
    case 'pulse':
      return [0.96, 0.24, 0.84, 1];
    case 'star':
      return [1.0, 0.82, 0.16, 1];
  }
}

export function pushCollectibleInstances(
  out: RenderInstance[],
  item: CollectibleEntity,
  time: number,
  reducedMotion: boolean,
): void {
  const pulse = reducedMotion ? 1 : 1 + 0.09 * Math.sin(time * 4.2 + item.phase);

  if (item.kind === 'orb') {
    out.push({
      x: item.x,
      y: item.y,
      scaleX: item.radius * pulse,
      scaleY: item.radius * pulse,
      rotation: time * 0.8 + item.phase,
      shape: 0,
      color: [0.06, 0.90, 0.98, 1],
      accentColor: [0.80, 0.99, 1.0, 1],
      param0: 0.72,
      param1: item.phase,
    });
    return;
  }

  if (item.kind === 'pulse') {
    out.push({
      x: item.x,
      y: item.y,
      scaleX: item.radius * 1.15 * pulse,
      scaleY: item.radius * 1.15 * pulse,
      rotation: time * 1.4 + item.phase,
      shape: 4,
      color: [0.96, 0.24, 0.84, 1],
      accentColor: [1.0, 0.82, 0.98, 1],
      param0: 0.85,
      param1: item.phase,
    });
    return;
  }

  // Golden Star Prism
  out.push({
    x: item.x,
    y: item.y,
    scaleX: item.radius * 1.3 * pulse,
    scaleY: item.radius * 1.3 * pulse,
    rotation: time * 1.8 + item.phase,
    shape: 4,
    color: [1.0, 0.82, 0.16, 1],
    accentColor: [1.0, 0.98, 0.78, 1],
    param0: 0.95,
    param1: item.phase,
  });
}

export function pushHazardInstances(
  out: RenderInstance[],
  hazard: HazardEntity,
  time: number,
  reducedMotion: boolean,
): void {
  const pulse = reducedMotion ? 1 : 1 + 0.08 * Math.sin(time * 5.2 + hazard.phase);

  if (hazard.kind === 'barrier') {
    // Crimson Glitch Barrier (rounded rect, crimson [>0.75, <0.3, <0.35, 1])
    out.push({
      x: hazard.x,
      y: hazard.y,
      scaleX: hazard.halfW,
      scaleY: hazard.halfH,
      rotation: hazard.rotation,
      shape: 2,
      color: [0.92, 0.12, 0.22, 1],
      accentColor: [1.0, 0.28, 0.34, 1],
      param0: 0.35,
      param1: hazard.phase,
    });
    // Inner glitch warning bar
    out.push({
      x: hazard.x,
      y: hazard.y,
      scaleX: hazard.halfW * 0.62 * pulse,
      scaleY: hazard.halfH * 0.34,
      rotation: hazard.rotation,
      shape: 2,
      color: [0.98, 0.22, 0.28, 1],
      accentColor: [1.0, 0.72, 0.72, 1],
      param0: 0.4,
      param1: hazard.phase,
    });
    return;
  }

  // Crimson Void Mine (star + spike in crimson [>0.75, <0.3, <0.35, 1])
  out.push({
    x: hazard.x,
    y: hazard.y,
    scaleX: hazard.radius * 1.18 * pulse,
    scaleY: hazard.radius * 1.18 * pulse,
    rotation: hazard.rotation,
    shape: 4,
    color: [0.90, 0.11, 0.21, 1],
    accentColor: [1.0, 0.26, 0.32, 1],
    param0: 0.88,
    param1: hazard.phase,
  });
  out.push({
    x: hazard.x,
    y: hazard.y,
    scaleX: hazard.radius * 0.76 * pulse,
    scaleY: hazard.radius * 0.76 * pulse,
    rotation: -hazard.rotation * 1.3,
    shape: 5,
    color: [0.96, 0.18, 0.26, 1],
    accentColor: [1.0, 0.65, 0.65, 1],
    param0: 0.7,
    param1: hazard.phase,
  });
}
