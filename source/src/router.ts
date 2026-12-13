import type { GameId } from './contracts';

export const VALID_GAME_IDS: readonly GameId[] = [
  'hungry-hole',
  'fish-evolution',
  'neon-prism',
] as const;

export type AppRoute =
  | { view: 'dashboard' }
  | { view: 'game'; gameId: GameId; seed?: number };

function isGameId(value: string): value is GameId {
  return (VALID_GAME_IDS as readonly string[]).includes(value);
}

function parseOptionalSeed(queryString: string): number | undefined {
  if (!queryString) {
    return undefined;
  }
  const params = new URLSearchParams(queryString);
  const raw = params.get('seed');
  if (raw === null || raw.trim() === '') {
    return undefined;
  }
  const parsed = Number(raw);
  return Number.isFinite(parsed) ? Math.trunc(parsed) : undefined;
}

export function parseRoute(
  hash: string = typeof window !== 'undefined' ? window.location.hash : '#/',
  search: string = typeof window !== 'undefined' ? window.location.search : '',
): { route: AppRoute; needsRedirect: boolean } {
  const trimmed = hash.trim();
  if (trimmed === '' || trimmed === '#' || trimmed === '#/') {
    return { route: { view: 'dashboard' }, needsRedirect: false };
  }

  const withoutHash = trimmed.startsWith('#') ? trimmed.slice(1) : trimmed;
  const [pathPart, hashQuery = ''] = withoutHash.split('?');
  const normalizedPath = pathPart.replace(/\/+$/, '') || '/';

  if (normalizedPath === '/') {
    return { route: { view: 'dashboard' }, needsRedirect: false };
  }

  const match = /^\/game\/([a-z0-9-]+)$/i.exec(normalizedPath);
  if (match && isGameId(match[1])) {
    const seed = parseOptionalSeed(hashQuery) ?? parseOptionalSeed(search);
    return {
      route: { view: 'game', gameId: match[1], seed },
      needsRedirect: false,
    };
  }

  return { route: { view: 'dashboard' }, needsRedirect: true };
}

export function redirectToDashboard(): void {
  if (typeof window === 'undefined') {
    return;
  }
  const targetUrl = `${window.location.pathname}${window.location.search}#/`;
  try {
    window.history.replaceState(null, '', targetUrl);
  } catch {
    window.location.hash = '#/';
  }
}

export function navigateToDashboard(): void {
  if (typeof window === 'undefined') {
    return;
  }
  if (window.location.hash !== '#/') {
    window.location.hash = '#/';
  }
}

export function navigateToGame(gameId: GameId): void {
  if (typeof window === 'undefined') {
    return;
  }
  const target = `#/game/${gameId}`;
  if (window.location.hash !== target) {
    window.location.hash = target;
  }
}

export function resolveCurrentRoute(): AppRoute {
  const { route, needsRedirect } = parseRoute();
  if (needsRedirect) {
    redirectToDashboard();
  }
  return route;
}

export function onRouteChange(listener: (route: AppRoute) => void): () => void {
  const handler = () => {
    listener(resolveCurrentRoute());
  };
  window.addEventListener('hashchange', handler);
  return () => {
    window.removeEventListener('hashchange', handler);
  };
}
