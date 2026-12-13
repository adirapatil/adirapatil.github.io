import { describe, expect, it } from 'vitest';
import { parseRoute } from '../../src/router';

describe('hash router', () => {
  it('parses dashboard hashes without redirect', () => {
    expect(parseRoute('')).toEqual({ route: { view: 'dashboard' }, needsRedirect: false });
    expect(parseRoute('#')).toEqual({ route: { view: 'dashboard' }, needsRedirect: false });
    expect(parseRoute('#/')).toEqual({ route: { view: 'dashboard' }, needsRedirect: false });
  });

  it.each([
    { hash: '#/game/hungry-hole', search: '', gameId: 'hungry-hole', seed: undefined },
    { hash: '#/game/fish-evolution', search: '', gameId: 'fish-evolution', seed: undefined },
    { hash: '#/game/neon-prism', search: '', gameId: 'neon-prism', seed: undefined },
    { hash: '#/game/hungry-hole?seed=42', search: '', gameId: 'hungry-hole', seed: 42 },
    { hash: '#/game/fish-evolution/', search: '?seed=1337', gameId: 'fish-evolution', seed: 1337 },
    { hash: '#/game/neon-prism?seed=-7', search: '', gameId: 'neon-prism', seed: -7 },
  ])('parses valid game route $hash', ({ hash, search, gameId, seed }) => {
    const parsed = parseRoute(hash, search);
    expect(parsed.needsRedirect).toBe(false);
    expect(parsed.route).toEqual({ view: 'game', gameId, seed });
  });

  it('ignores non-numeric seed query parameters safely', () => {
    const parsed = parseRoute('#/game/hungry-hole?seed=abc', '');
    expect(parsed.needsRedirect).toBe(false);
    expect(parsed.route).toEqual({ view: 'game', gameId: 'hungry-hole', seed: undefined });
  });

  it('falls back to dashboard with redirect flag on unknown routes', () => {
    expect(parseRoute('#/unknown')).toEqual({
      route: { view: 'dashboard' },
      needsRedirect: true,
    });
    expect(parseRoute('#/game/not-a-game')).toEqual({
      route: { view: 'dashboard' },
      needsRedirect: true,
    });
    expect(parseRoute('#/game/hungry-hole/extra')).toEqual({
      route: { view: 'dashboard' },
      needsRedirect: true,
    });
  });
});
