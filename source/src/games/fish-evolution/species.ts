import type { GameOptionChoice, LocalizedText } from '../../contracts';

export type RgbaColor = [number, number, number, number];

export type FishStyle =
  | 'minnow'
  | 'tang'
  | 'puffer'
  | 'snapper'
  | 'sword'
  | 'barracuda'
  | 'shark'
  | 'orca'
  | 'dragon'
  | 'whale';

export interface FishSpeciesDef {
  readonly level: number;
  readonly name: LocalizedText;
  readonly radius: number;
  readonly bodyColor: RgbaColor;
  readonly finColor: RgbaColor;
  readonly accentColor: RgbaColor;
  readonly style: FishStyle;
  readonly speed: number;
  readonly points: number;
}

export interface FishSpeedPreset {
  readonly value: 'slow' | 'medium' | 'fast';
  readonly label: LocalizedText;
  readonly playerBase: number;
  readonly fishMult: number;
  readonly boostMult: number;
}

export const FISH_SPEED_PRESETS: readonly FishSpeedPreset[] = [
  {
    value: 'slow',
    label: { en: '🐢 Slow', hi: '🐢 धीमी' },
    playerBase: 130,
    fishMult: 0.72,
    boostMult: 1.45,
  },
  {
    value: 'medium',
    label: { en: '🐠 Medium', hi: '🐠 मध्यम' },
    playerBase: 175,
    fishMult: 0.92,
    boostMult: 1.5,
  },
  {
    value: 'fast',
    label: { en: '🚀 Fast', hi: '🚀 तेज़' },
    playerBase: 230,
    fishMult: 1.18,
    boostMult: 1.55,
  },
] as const;

export const SPEED_OPTION_CHOICES: GameOptionChoice[] = FISH_SPEED_PRESETS.map((preset) => ({
  value: preset.value,
  label: preset.label,
}));

export function getSpeedPreset(value: string): FishSpeedPreset {
  return (
    FISH_SPEED_PRESETS.find((preset) => preset.value === value) ?? FISH_SPEED_PRESETS[1]
  );
}

export const FISH_SPECIES: readonly FishSpeciesDef[] = [
  {
    level: 1,
    name: { en: 'Golden Minnow', hi: 'सुनहरी मीनो' },
    radius: 15,
    bodyColor: [0.99, 0.88, 0.28, 1.0],
    finColor: [0.96, 0.62, 0.04, 1.0],
    accentColor: [1.0, 0.98, 0.92, 1.0],
    style: 'minnow',
    speed: 68,
    points: 25,
  },
  {
    level: 2,
    name: { en: 'Blue Tang', hi: 'नीली तितली मछली' },
    radius: 21,
    bodyColor: [0.22, 0.74, 0.97, 1.0],
    finColor: [0.01, 0.52, 0.78, 1.0],
    accentColor: [0.08, 0.15, 0.3, 1.0],
    style: 'tang',
    speed: 76,
    points: 50,
  },
  {
    level: 3,
    name: { en: 'Pufferfish', hi: 'पफ़र मछली' },
    radius: 27,
    bodyColor: [0.98, 0.57, 0.24, 1.0],
    finColor: [0.92, 0.35, 0.05, 1.0],
    accentColor: [1.0, 0.95, 0.78, 1.0],
    style: 'puffer',
    speed: 70,
    points: 85,
  },
  {
    level: 4,
    name: { en: 'Coral Snapper', hi: 'मूंगा स्नैपर' },
    radius: 34,
    bodyColor: [0.85, 0.27, 0.94, 1.0],
    finColor: [0.64, 0.11, 0.69, 1.0],
    accentColor: [0.98, 0.81, 0.91, 1.0],
    style: 'snapper',
    speed: 84,
    points: 130,
  },
  {
    level: 5,
    name: { en: 'Swordfish', hi: 'तलवार मछली' },
    radius: 42,
    bodyColor: [0.05, 0.65, 0.91, 1.0],
    finColor: [0.01, 0.41, 0.63, 1.0],
    accentColor: [0.88, 0.95, 1.0, 1.0],
    style: 'sword',
    speed: 96,
    points: 190,
  },
  {
    level: 6,
    name: { en: 'Crimson Barracuda', hi: 'लाल बैराकुडा' },
    radius: 51,
    bodyColor: [0.94, 0.27, 0.27, 1.0],
    finColor: [0.6, 0.11, 0.11, 1.0],
    accentColor: [0.99, 0.79, 0.79, 1.0],
    style: 'barracuda',
    speed: 94,
    points: 260,
  },
  {
    level: 7,
    name: { en: 'Great Shark', hi: 'ग्रेट शार्क' },
    radius: 62,
    bodyColor: [0.39, 0.45, 0.55, 1.0],
    finColor: [0.2, 0.25, 0.33, 1.0],
    accentColor: [0.89, 0.91, 0.94, 1.0],
    style: 'shark',
    speed: 98,
    points: 360,
  },
  {
    level: 8,
    name: { en: 'Orca Whale', hi: 'ओर्का व्हेल' },
    radius: 74,
    bodyColor: [0.1, 0.14, 0.23, 1.0],
    finColor: [0.18, 0.24, 0.36, 1.0],
    accentColor: [0.97, 0.98, 1.0, 1.0],
    style: 'orca',
    speed: 94,
    points: 500,
  },
  {
    level: 9,
    name: { en: 'Sea Dragon', hi: 'सी ड्रैगन' },
    radius: 87,
    bodyColor: [0.06, 0.73, 0.51, 1.0],
    finColor: [0.02, 0.47, 0.34, 1.0],
    accentColor: [0.99, 0.88, 0.28, 1.0],
    style: 'dragon',
    speed: 98,
    points: 680,
  },
  {
    level: 10,
    name: { en: 'Leviathan Boss', hi: 'महा-व्हेल बॉस' },
    radius: 102,
    bodyColor: [0.31, 0.27, 0.9, 1.0],
    finColor: [0.19, 0.18, 0.51, 1.0],
    accentColor: [0.98, 0.75, 0.14, 1.0],
    style: 'whale',
    speed: 90,
    points: 1000,
  },
] as const;

export const MAX_FISH_LEVEL = 10;

export function getSpecies(level: number): FishSpeciesDef {
  const idx = Math.max(0, Math.min(FISH_SPECIES.length - 1, Math.trunc(level) - 1));
  return FISH_SPECIES[idx];
}

export function xpRequiredForLevel(level: number): number {
  return Math.round(5 + (Math.max(1, level) - 1) * 3.5);
}

const PLAYER_RADII = [26, 32, 39, 47, 56, 66, 77, 89, 102, 116] as const;

export function playerRadiusForLevel(level: number): number {
  const clamped = Math.max(1, Math.trunc(level));
  if (clamped <= PLAYER_RADII.length) {
    return PLAYER_RADII[clamped - 1];
  }
  return 116 + (clamped - PLAYER_RADII.length) * 10;
}

export function createMulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
