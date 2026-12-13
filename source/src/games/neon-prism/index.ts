import type { IGameModule } from '../../contracts';
import { NeonPrismGame } from './NeonPrismGame';

export function createNeonPrismGame(): IGameModule {
  return new NeonPrismGame();
}

export { NeonPrismGame };
