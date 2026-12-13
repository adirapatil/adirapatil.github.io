import { describe, expect, it } from 'vitest';
import { formatSignedScore } from '../../src/i18n';

describe('formatSignedScore', () => {
  it.each([
    { score: 0, expected: '0' },
    { score: -0, expected: '0' },
    { score: 25, expected: '+25' },
    { score: 1250, expected: '+1,250' },
    { score: -15, expected: '-15' },
    { score: -120, expected: '-120' },
    { score: -2450, expected: '-2,450' },
    { score: 42.9, expected: '+42' },
    { score: -19.8, expected: '-19' },
    { score: Number.NaN, expected: '0' },
  ])('formats $score cleanly in en and hi locales -> $expected', ({ score, expected }) => {
    expect(formatSignedScore(score, 'en')).toBe(expected);
    expect(formatSignedScore(score, 'hi')).toBe(expected);
  });
});
