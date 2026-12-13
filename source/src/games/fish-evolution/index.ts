import type { IGameModule } from '../../contracts';
import { FishEvolutionGame } from './FishEvolutionGame';

export function createFishEvolutionGame(): IGameModule {
  return new FishEvolutionGame();
}

export { FishEvolutionGame };
