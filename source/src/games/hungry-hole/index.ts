import type { IGameModule } from '../../contracts';
import { HungryHoleGame } from './HungryHoleGame';

export function createHungryHoleGame(): IGameModule {
  return new HungryHoleGame();
}

export { HungryHoleGame };
