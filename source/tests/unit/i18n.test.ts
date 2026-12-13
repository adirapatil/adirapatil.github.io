import { beforeEach, describe, expect, it } from 'vitest';
import type { LocalizedText } from '../../src/contracts';
import { createAllCatalogGames } from '../../src/games/registry';
import {
  getDictionaries,
  getLocale,
  LOCALE_STORAGE_KEY,
  pickLocalized,
  setLocale,
  syncDocumentLocale,
  toggleLocale,
} from '../../src/i18n';

function assertLocalizedText(text: LocalizedText | undefined, label: string): void {
  expect(text, `${label} should be defined`).toBeDefined();
  expect(typeof text?.en, `${label}.en should be string`).toBe('string');
  expect(typeof text?.hi, `${label}.hi should be string`).toBe('string');
  expect(text!.en.trim().length, `${label}.en should be non-empty`).toBeGreaterThan(0);
  expect(text!.hi.trim().length, `${label}.hi should be non-empty`).toBeGreaterThan(0);
}

describe('i18n dictionaries & game localization parity', () => {
  beforeEach(() => {
    window.localStorage.clear();
    setLocale('en');
  });

  it('has 100% key parity and non-empty strings between en and hi dictionaries', () => {
    const { en, hi } = getDictionaries();
    const enKeys = Object.keys(en).sort();
    const hiKeys = Object.keys(hi).sort();

    expect(enKeys).toEqual(hiKeys);
    expect(enKeys.length).toBeGreaterThan(0);

    for (const key of enKeys) {
      const enVal = en[key as keyof typeof en];
      const hiVal = hi[key as keyof typeof hi];
      expect(typeof enVal).toBe('string');
      expect(typeof hiVal).toBe('string');
      expect(enVal.trim().length, `en.${key} must be non-empty`).toBeGreaterThan(0);
      expect(hiVal.trim().length, `hi.${key} must be non-empty`).toBeGreaterThan(0);

      const enPlaceholders = (enVal.match(/\{[a-zA-Z0-9_]+\}/g) ?? []).sort();
      const hiPlaceholders = (hiVal.match(/\{[a-zA-Z0-9_]+\}/g) ?? []).sort();
      expect(hiPlaceholders, `placeholders mismatch for key ${key}`).toEqual(enPlaceholders);
    }
  });

  it('syncs document lang, title, and localStorage on locale switch', () => {
    syncDocumentLocale({ view: 'dashboard' }, 'en');
    expect(document.documentElement.lang).toBe('en');
    expect(document.title).toBe('WebGPU Arcade — Play Without Limits');

    const next = toggleLocale();
    expect(next).toBe('hi');
    expect(getLocale()).toBe('hi');
    expect(window.localStorage.getItem(LOCALE_STORAGE_KEY)).toBe('hi');
    expect(document.documentElement.lang).toBe('hi');
    expect(document.title).toBe('वेबजीपीयू आर्केड — बिना रुके खेलें');

    const [firstGame] = createAllCatalogGames();
    syncDocumentLocale({ view: 'game', gameMeta: firstGame.meta }, 'en');
    expect(document.documentElement.lang).toBe('en');
    expect(document.title).toBe(`${firstGame.meta.title.en} | WebGPU Arcade`);

    syncDocumentLocale({ view: 'game', gameMeta: firstGame.meta }, 'hi');
    expect(document.documentElement.lang).toBe('hi');
    expect(document.title).toBe(`${firstGame.meta.title.hi} | वेबजीपीयू आर्केड`);
  });

  it('provides complete en/hi localization for all 3 games (meta, modes, options)', () => {
    const games = createAllCatalogGames();
    expect(games.map((g) => g.id)).toEqual([
      'hungry-hole',
      'fish-evolution',
      'neon-prism',
    ]);

    for (const game of games) {
      game.init('en');
      const { meta } = game;
      assertLocalizedText(meta.title, `${game.id}.meta.title`);
      assertLocalizedText(meta.subtitle, `${game.id}.meta.subtitle`);
      assertLocalizedText(meta.tagline, `${game.id}.meta.tagline`);
      assertLocalizedText(meta.badge, `${game.id}.meta.badge`);
      assertLocalizedText(meta.controlsHint, `${game.id}.meta.controlsHint`);
      expect(meta.rules.length, `${game.id}.meta.rules`).toBeGreaterThan(0);
      meta.rules.forEach((rule, idx) => {
        assertLocalizedText(rule, `${game.id}.meta.rules[${idx}]`);
      });
      if (meta.actionButtonLabel) {
        assertLocalizedText(meta.actionButtonLabel, `${game.id}.meta.actionButtonLabel`);
      }

      expect(game.modes.length, `${game.id}.modes`).toBeGreaterThan(0);
      for (const mode of game.modes) {
        expect(mode.id.trim().length).toBeGreaterThan(0);
        assertLocalizedText(mode.label, `${game.id}.modes[${mode.id}].label`);
        assertLocalizedText(mode.description, `${game.id}.modes[${mode.id}].description`);
      }

      for (const opt of game.options ?? []) {
        assertLocalizedText(opt.label, `${game.id}.options[${opt.id}].label`);
        expect(opt.choices.length).toBeGreaterThan(0);
        for (const choice of opt.choices) {
          assertLocalizedText(choice.label, `${game.id}.options[${opt.id}].choices[${choice.value}]`);
        }
      }

      expect(pickLocalized(meta.title, 'en')).toBe(meta.title.en);
      expect(pickLocalized(meta.title, 'hi')).toBe(meta.title.hi);
      game.destroy();
    }
  });
});
