import type { GameId, IGameModule } from '../contracts';
import { createFishEvolutionGame } from './fish-evolution';
import { createHungryHoleGame } from './hungry-hole';
import { createNeonPrismGame } from './neon-prism';

export type GameFactory = () => IGameModule;

const GAME_FACTORIES: Record<GameId, GameFactory> = {
  'hungry-hole': createHungryHoleGame,
  'fish-evolution': createFishEvolutionGame,
  'neon-prism': createNeonPrismGame,
};

export const GAME_IDS: readonly GameId[] = [
  'hungry-hole',
  'fish-evolution',
  'neon-prism',
] as const;

export function createGameById(id: GameId): IGameModule {
  return GAME_FACTORIES[id]();
}

export function createAllCatalogGames(): IGameModule[] {
  return GAME_IDS.map((id) => GAME_FACTORIES[id]());
}
