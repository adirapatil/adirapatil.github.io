import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import fs from 'node:fs/promises';
import path from 'node:path';

type GameId = 'hungry-hole' | 'fish-evolution' | 'neon-prism';

interface ViewportSpec {
  name: 'mobile' | 'ipad' | 'desktop';
  width: number;
  height: number;
}

const VIEWPORTS: readonly ViewportSpec[] = [
  { name: 'mobile', width: 390, height: 844 },
  { name: 'ipad', width: 820, height: 1180 },
  { name: 'desktop', width: 1440, height: 900 },
] as const;

const GAME_IDS: readonly GameId[] = [
  'hungry-hole',
  'fish-evolution',
  'neon-prism',
] as const;

const SCREENSHOT_DIR = path.resolve(process.cwd(), 'test-results/screenshots');

interface DebugWorldMetrics {
  playerX: number;
  playerY: number;
  nearestPositive?: { x: number; y: number };
  nearestNegative?: { x: number; y: number };
}

interface DebugTelemetry {
  rendererMode: 'webgpu' | 'canvas2d';
  activeGameId: GameId | null;
  getSnapshot: () => { score: number; bestScore: number } | null;
  getWorldMetrics: () => DebugWorldMetrics | null;
}

interface GuardState {
  consoleErrors: string[];
  pageErrors: string[];
  externalRequests: string[];
}

function attachRuntimeGuards(page: Page): GuardState {
  const state: GuardState = {
    consoleErrors: [],
    pageErrors: [],
    externalRequests: [],
  };

  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      state.consoleErrors.push(msg.text());
    }
  });

  page.on('pageerror', (err) => {
    state.pageErrors.push(err.message);
  });

  page.on('request', (req) => {
    const url = req.url();
    const isAllowed =
      url.startsWith('http://127.0.0.1:4173') ||
      url.startsWith('data:') ||
      url.startsWith('blob:');
    if (!isAllowed) {
      state.externalRequests.push(url);
    }
  });

  return state;
}

function assertNoRuntimeViolations(state: GuardState): void {
  expect(state.consoleErrors, `Console errors: ${state.consoleErrors.join('; ')}`).toEqual([]);
  expect(state.pageErrors, `Page errors: ${state.pageErrors.join('; ')}`).toEqual([]);
  expect(
    state.externalRequests,
    `External network requests: ${state.externalRequests.join('; ')}`,
  ).toEqual([]);
}

async function assertNoHorizontalOverflow(page: Page, contextLabel: string): Promise<void> {
  const { scrollWidth, innerWidth } = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth,
    innerWidth: window.innerWidth,
  }));
  expect(
    scrollWidth,
    `${contextLabel}: scrollWidth (${scrollWidth}) exceeded innerWidth (${innerWidth})`,
  ).toBeLessThanOrEqual(innerWidth);
}

async function assertNoLoginOrNameInputs(page: Page): Promise<void> {
  const forbiddenInputs = await page.evaluate(() => {
    return Array.from(document.querySelectorAll('input')).filter((el) => {
      const type = (el.getAttribute('type') ?? 'text').toLowerCase();
      return type !== 'radio' && type !== 'checkbox';
    }).length;
  });
  expect(forbiddenInputs).toBe(0);
}

async function runA11ySnippetsAudit(page: Page, contextLabel: string): Promise<void> {
  // 1. Axe WCAG 2.1 AA scan
  const axeResults = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
    .analyze();
  expect(
    axeResults.violations,
    `${contextLabel} axe violations: ${JSON.stringify(axeResults.violations, null, 2)}`,
  ).toEqual([]);

  // 2. Orphaned form inputs (from a11y-snippets.md)
  const orphanedInputs = await page.evaluate(() =>
    Array.from(document.querySelectorAll('input, select, textarea'))
      .filter((i) => {
        const hasId = i.id && document.querySelector(`label[for="${i.id}"]`);
        const hasAria =
          i.getAttribute('aria-label') || i.getAttribute('aria-labelledby');
        return !hasId && !hasAria && !i.closest('label');
      })
      .map((i) => ({
        tag: i.tagName,
        id: i.id,
        name: (i as HTMLInputElement).name,
        placeholder: (i as HTMLInputElement).placeholder,
      })),
  );
  expect(orphanedInputs, `${contextLabel} orphaned inputs`).toEqual([]);

  // 3. Global page checks (from a11y-snippets.md)
  const pageChecks = await page.evaluate(() => ({
    lang: document.documentElement.lang || '',
    title: document.title || '',
    viewport:
      document.querySelector('meta[name="viewport"]')?.getAttribute('content') || '',
  }));
  expect(['en', 'hi']).toContain(pageChecks.lang);
  expect(pageChecks.title.trim().length).toBeGreaterThan(0);
  expect(pageChecks.viewport).toContain('width=device-width');
  expect(pageChecks.viewport.toLowerCase()).not.toContain('user-scalable=no');

  // 4. Tap target size >= 48x48px for all visible interactive controls
  const smallTargets = await page.evaluate(() => {
    const dialogOpen = document.querySelector('dialog[open]');
    const scopeRoot: Document | Element = dialogOpen ?? document;
    const candidates = Array.from(
      scopeRoot.querySelectorAll<HTMLElement>(
        'button, a[href], input:not(.visually-hidden), select, textarea, label.mode-radio-card',
      ),
    );

    const violations: Array<{ tag: string; text: string; width: number; height: number }> = [];
    for (const el of candidates) {
      if (el.hidden) continue;
      if (el.classList.contains('skip-link') && document.activeElement !== el) continue;
      const style = window.getComputedStyle(el);
      if (style.display === 'none' || style.visibility === 'hidden') continue;
      const rect = el.getBoundingClientRect();
      if (rect.width === 0 && rect.height === 0) continue;
      if (rect.width < 48 || rect.height < 48) {
        violations.push({
          tag: el.tagName,
          text: (el.getAttribute('aria-label') || el.textContent || '').trim(),
          width: Math.round(rect.width * 10) / 10,
          height: Math.round(rect.height * 10) / 10,
        });
      }
    }
    return violations;
  });
  expect(
    smallTargets,
    `${contextLabel} tap targets < 48x48px: ${JSON.stringify(smallTargets)}`,
  ).toEqual([]);
}

async function releaseDirectionalKeys(page: Page): Promise<void> {
  await Promise.all([
    page.keyboard.up('ArrowLeft').catch(() => {}),
    page.keyboard.up('ArrowRight').catch(() => {}),
    page.keyboard.up('ArrowUp').catch(() => {}),
    page.keyboard.up('ArrowDown').catch(() => {}),
  ]);
}

async function steerWithKeyboardUntil(
  page: Page,
  targetKind: 'positive' | 'negative',
  predicate: (score: number) => boolean,
  maxSteps = 160,
): Promise<number> {
  const held = new Set<string>();
  const setKey = async (key: string, down: boolean) => {
    if (down && !held.has(key)) {
      held.add(key);
      await page.keyboard.down(key);
    } else if (!down && held.has(key)) {
      held.delete(key);
      await page.keyboard.up(key);
    }
  };

  let latestScore = 0;
  try {
    for (let i = 0; i < maxSteps; i++) {
      const state = await page.evaluate((kind) => {
        const dbg = (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry })
          .__ARCADE_DEBUG__;
        const snap = dbg?.getSnapshot();
        const metrics = dbg?.getWorldMetrics();
        const target =
          kind === 'positive' ? metrics?.nearestPositive : metrics?.nearestNegative;
        return {
          score: snap?.score ?? 0,
          playerX: metrics?.playerX ?? 0,
          playerY: metrics?.playerY ?? 0,
          target,
        };
      }, targetKind);

      latestScore = state.score;
      if (predicate(latestScore)) {
        return latestScore;
      }

      if (state.target) {
        const dx = state.target.x - state.playerX;
        const dy = state.target.y - state.playerY;
        await setKey('ArrowRight', dx > 10);
        await setKey('ArrowLeft', dx < -10);
        await setKey('ArrowDown', dy > 10);
        await setKey('ArrowUp', dy < -10);
      }

      await page.waitForTimeout(60);
    }
  } finally {
    await releaseDirectionalKeys(page);
  }

  return latestScore;
}

test.beforeAll(async () => {
  await fs.mkdir(SCREENSHOT_DIR, { recursive: true });
});

test.describe('WebGPU Arcade — Full E2E, Multi-Viewport & A11y Suite', () => {
  for (const vp of VIEWPORTS) {
    test(`Dashboard layout, i18n, keyboard nav & a11y on ${vp.name} (${vp.width}x${vp.height})`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: vp.width, height: vp.height });
      const guards = attachRuntimeGuards(page);

      await page.goto('/#/');
      await expect(page.locator('h1.hero-title')).toBeVisible();
      await expect(page.locator('article.game-card')).toHaveCount(3);

      // Zero server / auth / name inputs & zero horizontal overflow
      await assertNoLoginOrNameInputs(page);
      await assertNoHorizontalOverflow(page, `dashboard-${vp.name}-en`);

      // Verify WebGPU probed active (wait for async requestAdapter() probe to settle)
      await expect(page.locator('.renderer-chip')).toHaveAttribute('data-mode', 'webgpu');
      const rendererMode = await page.evaluate(
        () =>
          (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
            ?.rendererMode,
      );
      expect(rendererMode).toBe('webgpu');

      // Semantic landmarks & heading order
      await expect(page.locator('header')).toHaveCount(1);
      await expect(page.locator('nav')).toHaveCount(1);
      await expect(page.locator('main#main-content')).toHaveCount(1);
      await expect(page.locator('footer')).toHaveCount(1);
      await expect(page.locator('h1')).toHaveCount(1);
      await expect(page.locator('h2.game-card-title')).toHaveCount(3);

      // Keyboard Tab & Shift+Tab focus movement
      await page.keyboard.press('Tab');
      const firstFocused = await page.evaluate(() => document.activeElement?.tagName);
      expect(firstFocused).toBe('A'); // Skip link
      await page.keyboard.press('Tab');
      const secondFocused = await page.evaluate(() =>
        document.activeElement?.getAttribute('data-testid'),
      );
      expect(secondFocused).toBe('dashboard-lang-toggle');
      await page.keyboard.press('Shift+Tab');
      const backToSkip = await page.evaluate(() =>
        document.activeElement?.classList.contains('skip-link'),
      );
      expect(backToSkip).toBe(true);

      // Run full /a11y-debugging checks in EN
      await runA11ySnippetsAudit(page, `dashboard-${vp.name}-en`);
      await page.screenshot({
        path: path.join(SCREENSHOT_DIR, `dashboard-${vp.name}-en.png`),
        fullPage: true,
      });

      // Switch to Hindi and re-verify
      await page.getByTestId('dashboard-lang-toggle').click();
      await expect(page.locator('html')).toHaveAttribute('lang', 'hi');
      await expect(page).toHaveTitle('वेबजीपीयू आर्केड — बिना रुके खेलें');
      await expect(page.locator('h2.game-card-title').first()).toContainText('भूखा गड्डा');
      await assertNoHorizontalOverflow(page, `dashboard-${vp.name}-hi`);
      await runA11ySnippetsAudit(page, `dashboard-${vp.name}-hi`);

      if (vp.name === 'mobile') {
        await page.screenshot({
          path: path.join(SCREENSHOT_DIR, 'dashboard-mobile-hi.png'),
          fullPage: true,
        });
      }

      assertNoRuntimeViolations(guards);
    });
  }

  test('Playable WebGPU games: +ve/-ve non-lethal scoring, paused i18n & dialog a11y across viewports', async ({
    page,
  }) => {
    const viewportMap: Record<GameId, ViewportSpec> = {
      'hungry-hole': VIEWPORTS[0], // mobile 390x844
      'fish-evolution': VIEWPORTS[1], // ipad 820x1180
      'neon-prism': VIEWPORTS[2], // desktop 1440x900
    };

    const guards = attachRuntimeGuards(page);

    for (const gameId of GAME_IDS) {
      const vp = viewportMap[gameId];
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto(`/#/game/${gameId}?seed=42`);

      const canvas = page.locator('canvas.game-canvas');
      await expect(canvas).toBeVisible();
      await assertNoHorizontalOverflow(page, `game-${gameId}-${vp.name}`);
      await assertNoLoginOrNameInputs(page);

      // Verify real WebGPU active during gameplay
      const debugState = await page.evaluate(() => {
        const dbg = (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry })
          .__ARCADE_DEBUG__;
        return {
          rendererMode: dbg?.rendererMode,
          activeGameId: dbg?.activeGameId,
        };
      });
      expect(debugState.rendererMode).toBe('webgpu');
      expect(debugState.activeGameId).toBe(gameId);

      // Mobile HUD <= 112px leaving generous canvas height
      if (vp.name === 'mobile') {
        const hudBox = await page.locator('header.game-hud-header').boundingBox();
        const canvasBox = await canvas.boundingBox();
        expect(hudBox).not.toBeNull();
        expect(canvasBox).not.toBeNull();
        expect(hudBox!.height).toBeLessThanOrEqual(112);
        expect(canvasBox!.height).toBeGreaterThanOrEqual(vp.height - 115);
      }

      // Focus canvas and verify real pointer drag input moves the player smoothly
      const box = await canvas.boundingBox();
      expect(box).not.toBeNull();
      const beforeDrag = await page.evaluate(
        () =>
          (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
            ?.getWorldMetrics() ?? null,
      );
      expect(beforeDrag).not.toBeNull();
      await page.mouse.move(box!.x + box!.width * 0.5, box!.y + box!.height * 0.5);
      await page.mouse.down();
      await page.mouse.move(box!.x + box!.width * 0.78, box!.y + box!.height * 0.4, {
        steps: 10,
      });
      await page.waitForTimeout(160);
      await page.mouse.up();
      const afterDrag = await page.evaluate(
        () =>
          (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
            ?.getWorldMetrics() ?? null,
      );
      expect(afterDrag).not.toBeNull();
      const dragDistance = Math.hypot(
        afterDrag!.playerX - beforeDrag!.playerX,
        afterDrag!.playerY - beforeDrag!.playerY,
      );
      expect(
        dragDistance,
        `${gameId}: pointer drag did not move player (${dragDistance})`,
      ).toBeGreaterThan(1);
      await canvas.focus();

      // Steer toward hazard first so score drops < 0, proving non-lethal negative scoring
      const negScore = await steerWithKeyboardUntil(
        page,
        'negative',
        (score) => score < 0,
        180,
      );
      expect(negScore, `${gameId} should reach negative score`).toBeLessThan(0);
      await expect(page.getByTestId('hud-score')).toHaveAttribute('data-tone', 'negative');
      await expect(page.getByTestId('hud-score')).toContainText('-');
      await expect(page.locator('dialog[open]')).toHaveCount(0); // Never died / no game-over

      // Continue playing from negative score toward positive targets until score > 0
      const posScore = await steerWithKeyboardUntil(
        page,
        'positive',
        (score) => score > 0,
        220,
      );
      expect(posScore, `${gameId} should recover to positive score`).toBeGreaterThan(0);
      await expect(page.getByTestId('hud-score')).toHaveAttribute('data-tone', 'positive');
      await expect(page.getByTestId('hud-score')).toContainText('+');

      await page.screenshot({
        path: path.join(SCREENSHOT_DIR, `game-${gameId}-${vp.name}.png`),
      });

      // Active game a11y audit
      await runA11ySnippetsAudit(page, `game-${gameId}-${vp.name}-en`);

      // Open native <dialog> pause menu via Esc and verify focus + paused i18n switching
      const pauseBtn = page.getByTestId('hud-pause-btn');
      await pauseBtn.focus();
      await page.keyboard.press('Enter');
      const dialog = page.locator('dialog.arcade-dialog[open]');
      await expect(dialog).toBeVisible();

      const focusInsideDialog = await page.evaluate(() =>
        document.querySelector('dialog[open]')?.contains(document.activeElement),
      );
      expect(focusInsideDialog).toBe(true);

      // Snapshot score before switching locale while paused
      const scoreBeforeLang = await page.evaluate(
        () =>
          (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
            ?.getSnapshot()?.score ?? null,
      );

      await page.getByTestId('dialog-lang-toggle').click();
      await expect(page.locator('html')).toHaveAttribute('lang', 'hi');
      await expect(dialog.locator('h1.dialog-title')).toContainText('खेल रुका हुआ है');

      // Score must remain frozen while paused during language switch
      const scoreAfterLang = await page.evaluate(
        () =>
          (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
            ?.getSnapshot()?.score ?? null,
      );
      expect(scoreAfterLang).toBe(scoreBeforeLang);

      await runA11ySnippetsAudit(page, `dialog-${gameId}-${vp.name}-hi`);
      if (gameId === 'hungry-hole') {
        await page.screenshot({
          path: path.join(SCREENSHOT_DIR, 'dialog-pause-mobile-hi.png'),
        });
      }

      // Switch back to EN inside dialog, then press Escape to resume and verify focus returns
      await page.getByTestId('dialog-lang-toggle').click();
      await expect(page.locator('html')).toHaveAttribute('lang', 'en');
      await page.keyboard.press('Escape');
      await expect(page.locator('dialog[open]')).toHaveCount(0);

      const returnedFocusToPause = await page.evaluate(
        () => document.activeElement?.getAttribute('data-testid') === 'hud-pause-btn',
      );
      expect(returnedFocusToPause).toBe(true);

      // Return to Dashboard via Back button
      await page.getByTestId('hud-back-btn').click();
      await expect(page.locator('h1.hero-title')).toBeVisible();
    }

    assertNoRuntimeViolations(guards);
  });

  test('Unknown hash falls back cleanly to Dashboard & Canvas2D fallback works when navigator.gpu is absent', async ({
    page,
  }) => {
    const guards = attachRuntimeGuards(page);

    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'gpu', {
        value: undefined,
        configurable: true,
      });
    });

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/#/does-not-exist');

    await expect(page.locator('h1.hero-title')).toBeVisible();
    await expect(page.locator('.renderer-chip')).toHaveAttribute('data-mode', 'canvas2d');
    await expect(page.locator('.renderer-chip')).toContainText('2D Fallback');

    // Launch a game under Canvas2D fallback and verify gameplay runs with zero errors
    await page.locator('button[data-game-id="neon-prism"]').click();
    await expect(page.locator('canvas.game-canvas')).toBeVisible();

    const mode = await page.evaluate(
      () =>
        (window as unknown as { __ARCADE_DEBUG__?: DebugTelemetry }).__ARCADE_DEBUG__
          ?.rendererMode,
    );
    expect(mode).toBe('canvas2d');

    const score = await steerWithKeyboardUntil(
      page,
      'positive',
      (s) => s > 0,
      140,
    );
    expect(score).toBeGreaterThan(0);

    assertNoRuntimeViolations(guards);
  });
});
