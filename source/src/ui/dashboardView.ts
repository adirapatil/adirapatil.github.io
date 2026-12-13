import type { GameId, IGameModule, Locale, RendererMode } from '../contracts';
import { formatSignedScore, pickLocalized, t } from '../i18n';

export interface DashboardViewCallbacks {
  onSelectGame: (gameId: GameId) => void;
  onToggleLocale: () => void;
  getBestScore: (gameId: GameId) => number;
}

interface GameCardRefs {
  game: IGameModule;
  titleEl: HTMLHeadingElement;
  subtitleEl: HTMLParagraphElement;
  badgeEl: HTMLSpanElement;
  taglineEl: HTMLParagraphElement;
  bestLabelEl: HTMLSpanElement;
  bestValueEl: HTMLElement;
  modesLabelEl: HTMLSpanElement;
  modesValueEl: HTMLElement;
  playBtn: HTMLButtonElement;
}

export class DashboardView {
  public readonly root: HTMLDivElement;

  private readonly games: IGameModule[];
  private readonly callbacks: DashboardViewCallbacks;

  private skipLink!: HTMLAnchorElement;
  private brandNameEl!: HTMLSpanElement;
  private navEl!: HTMLElement;
  private rendererChipEl!: HTMLSpanElement;
  private rendererLabelEl!: HTMLSpanElement;
  private langBtn!: HTMLButtonElement;
  private heroEyebrowEl!: HTMLParagraphElement;
  private heroTitleEl!: HTMLHeadingElement;
  private heroSubtitleEl!: HTMLParagraphElement;
  private pillEls: HTMLSpanElement[] = [];
  private gamesSectionEl!: HTMLElement;
  private footerNoteEl!: HTMLParagraphElement;
  private cardRefs: GameCardRefs[] = [];

  private locale: Locale;
  private rendererMode: RendererMode;

  constructor(
    games: IGameModule[],
    locale: Locale,
    rendererMode: RendererMode,
    callbacks: DashboardViewCallbacks,
  ) {
    this.games = games;
    this.locale = locale;
    this.rendererMode = rendererMode;
    this.callbacks = callbacks;

    this.root = document.createElement('div');
    this.root.className = 'dashboard-shell';

    this.buildDom();
    this.renderTexts();
  }

  public setLocale(locale: Locale): void {
    this.locale = locale;
    this.renderTexts();
  }

  public setRendererMode(mode: RendererMode): void {
    this.rendererMode = mode;
    this.renderRendererChip();
  }

  public refreshBestScores(): void {
    for (const card of this.cardRefs) {
      const best = this.callbacks.getBestScore(card.game.id);
      card.bestValueEl.textContent = formatSignedScore(best, this.locale);
    }
  }

  public destroy(): void {
    this.root.remove();
  }

  private buildDom(): void {
    // Header landmark
    const header = document.createElement('header');
    header.className = 'site-header';

    this.skipLink = document.createElement('a');
    this.skipLink.href = '#main-content';
    this.skipLink.className = 'skip-link visually-hidden';
    header.appendChild(this.skipLink);

    const headerInner = document.createElement('div');
    headerInner.className = 'site-header-inner';

    const brandLockup = document.createElement('div');
    brandLockup.className = 'brand-lockup';

    const brandMark = document.createElement('span');
    brandMark.className = 'brand-mark';
    brandMark.setAttribute('aria-hidden', 'true');
    brandMark.textContent = 'WG';

    this.brandNameEl = document.createElement('span');
    this.brandNameEl.className = 'brand-name';

    brandLockup.append(brandMark, this.brandNameEl);

    this.navEl = document.createElement('nav');
    this.navEl.className = 'header-nav';

    this.rendererChipEl = document.createElement('span');
    this.rendererChipEl.className = 'renderer-chip';
    this.rendererChipEl.setAttribute('role', 'status');
    const dot = document.createElement('span');
    dot.className = 'renderer-chip-dot';
    dot.setAttribute('aria-hidden', 'true');
    this.rendererLabelEl = document.createElement('span');
    this.rendererChipEl.append(dot, this.rendererLabelEl);

    this.langBtn = document.createElement('button');
    this.langBtn.type = 'button';
    this.langBtn.className = 'btn btn-ghost';
    this.langBtn.dataset.testid = 'dashboard-lang-toggle';
    this.langBtn.addEventListener('click', () => {
      this.callbacks.onToggleLocale();
    });

    this.navEl.append(this.rendererChipEl, this.langBtn);
    headerInner.append(brandLockup, this.navEl);
    header.appendChild(headerInner);

    // Main landmark
    const main = document.createElement('main');
    main.id = 'main-content';
    main.className = 'dashboard-main';
    main.tabIndex = -1;

    // Hero banner
    const hero = document.createElement('section');
    hero.className = 'hero-banner';
    hero.setAttribute('aria-labelledby', 'hero-heading');

    this.heroEyebrowEl = document.createElement('p');
    this.heroEyebrowEl.className = 'hero-eyebrow';

    this.heroTitleEl = document.createElement('h1');
    this.heroTitleEl.id = 'hero-heading';
    this.heroTitleEl.className = 'hero-title';

    this.heroSubtitleEl = document.createElement('p');
    this.heroSubtitleEl.className = 'hero-subtitle';

    const pillsList = document.createElement('ul');
    pillsList.className = 'hero-pills';
    for (let i = 0; i < 4; i++) {
      const li = document.createElement('li');
      const pill = document.createElement('span');
      pill.className = 'hero-pill';
      li.appendChild(pill);
      pillsList.appendChild(li);
      this.pillEls.push(pill);
    }

    hero.append(this.heroEyebrowEl, this.heroTitleEl, this.heroSubtitleEl, pillsList);

    // Games grid section
    this.gamesSectionEl = document.createElement('section');
    this.gamesSectionEl.className = 'games-section';

    const grid = document.createElement('div');
    grid.className = 'games-grid';

    for (const game of this.games) {
      const card = document.createElement('article');
      card.className = 'game-card';
      card.style.setProperty('--card-accent', game.meta.accentColor);
      card.dataset.gameCard = game.id;

      const cardTop = document.createElement('div');
      cardTop.className = 'game-card-top';

      const identity = document.createElement('div');
      identity.className = 'game-card-identity';

      const iconEl = document.createElement('span');
      iconEl.className = 'game-icon';
      iconEl.setAttribute('aria-hidden', 'true');
      iconEl.textContent = game.meta.icon;

      const titles = document.createElement('div');
      titles.className = 'game-card-titles';

      const titleEl = document.createElement('h2');
      titleEl.className = 'game-card-title';

      const subtitleEl = document.createElement('p');
      subtitleEl.className = 'game-card-subtitle';

      titles.append(titleEl, subtitleEl);
      identity.append(iconEl, titles);

      const badgeEl = document.createElement('span');
      badgeEl.className = 'game-badge';

      cardTop.append(identity, badgeEl);

      const taglineEl = document.createElement('p');
      taglineEl.className = 'game-tagline';

      const statsRow = document.createElement('div');
      statsRow.className = 'game-stats-row';

      const bestPill = document.createElement('span');
      bestPill.className = 'meta-pill';
      const bestLabelEl = document.createElement('span');
      const bestValueEl = document.createElement('strong');
      bestPill.append(bestLabelEl, bestValueEl);

      const modesPill = document.createElement('span');
      modesPill.className = 'meta-pill';
      const modesLabelEl = document.createElement('span');
      const modesValueEl = document.createElement('strong');
      modesPill.append(modesLabelEl, modesValueEl);

      statsRow.append(bestPill, modesPill);

      const playBtn = document.createElement('button');
      playBtn.type = 'button';
      playBtn.className = 'btn btn-primary btn-full';
      playBtn.dataset.gameId = game.id;
      playBtn.addEventListener('click', () => {
        this.callbacks.onSelectGame(game.id);
      });

      card.append(cardTop, taglineEl, statsRow, playBtn);
      grid.appendChild(card);

      this.cardRefs.push({
        game,
        titleEl,
        subtitleEl,
        badgeEl,
        taglineEl,
        bestLabelEl,
        bestValueEl,
        modesLabelEl,
        modesValueEl,
        playBtn,
      });
    }

    this.gamesSectionEl.appendChild(grid);
    main.append(hero, this.gamesSectionEl);

    // Footer landmark
    const footer = document.createElement('footer');
    footer.className = 'site-footer';
    this.footerNoteEl = document.createElement('p');
    footer.appendChild(this.footerNoteEl);

    this.root.append(header, main, footer);
  }

  private renderRendererChip(): void {
    const loc = this.locale;
    this.rendererChipEl.dataset.mode = this.rendererMode;
    this.rendererChipEl.setAttribute('aria-label', t('rendererStatusAriaLabel', loc));
    this.rendererLabelEl.textContent =
      this.rendererMode === 'webgpu' ? t('rendererWebgpu', loc) : t('rendererCanvas2d', loc);
  }

  private renderTexts(): void {
    const loc = this.locale;

    this.skipLink.textContent = t('skipToContent', loc);
    this.brandNameEl.textContent = t('brandName', loc);
    this.navEl.setAttribute('aria-label', t('navAriaLabel', loc));
    this.gamesSectionEl.setAttribute('aria-label', t('gamesSectionTitle', loc));

    this.langBtn.textContent = t('langToggleLabel', loc);
    this.langBtn.setAttribute('aria-label', t('langToggleAriaLabel', loc));
    this.langBtn.setAttribute('aria-pressed', loc === 'hi' ? 'true' : 'false');

    this.renderRendererChip();

    this.heroEyebrowEl.textContent = t('heroEyebrow', loc);
    this.heroTitleEl.textContent = t('heroTitle', loc);
    this.heroSubtitleEl.textContent = t('heroSubtitle', loc);

    const pillKeys = [
      'pillZeroServer',
      'pillNoLogin',
      'pillNeverDie',
      'pillSignedScore',
    ] as const;
    pillKeys.forEach((key, idx) => {
      if (this.pillEls[idx]) {
        this.pillEls[idx].textContent = t(key, loc);
      }
    });

    for (const card of this.cardRefs) {
      const meta = card.game.meta;
      const title = pickLocalized(meta.title, loc);
      card.titleEl.textContent = title;
      card.subtitleEl.textContent = pickLocalized(meta.subtitle, loc);
      card.badgeEl.textContent = pickLocalized(meta.badge, loc);
      card.taglineEl.textContent = pickLocalized(meta.tagline, loc);

      card.bestLabelEl.textContent = `${t('bestScoreLabel', loc)}:`;
      card.bestValueEl.textContent = formatSignedScore(
        this.callbacks.getBestScore(card.game.id),
        loc,
      );

      card.modesLabelEl.textContent = `${t('modesAvailableLabel', loc)}:`;
      card.modesValueEl.textContent = card.game.modes
        .map((m) => pickLocalized(m.label, loc))
        .join(' • ');

      card.playBtn.textContent = t('playNow', loc);
      card.playBtn.setAttribute('aria-label', `${t('playNow', loc)} — ${title}`);
    }

    this.footerNoteEl.textContent = t('footerNote', loc);
  }
}
