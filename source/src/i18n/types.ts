import type { GameMeta, Locale } from '../contracts';

export interface TranslationDictionary {
  brandName: string;
  skipToContent: string;
  navAriaLabel: string;
  dashboardPageTitle: string;
  gamePageTitleSuffix: string;
  langToggleLabel: string;
  langToggleAriaLabel: string;
  langSwitchedAnnouncement: string;
  rendererWebgpu: string;
  rendererCanvas2d: string;
  rendererStatusAriaLabel: string;
  heroEyebrow: string;
  heroTitle: string;
  heroSubtitle: string;
  pillZeroServer: string;
  pillNoLogin: string;
  pillNeverDie: string;
  pillSignedScore: string;
  gamesSectionTitle: string;
  playNow: string;
  bestScoreLabel: string;
  modesAvailableLabel: string;
  nonLethalBadge: string;
  footerNote: string;
  backToDashboard: string;
  backButtonAriaLabel: string;
  pauseMenuButton: string;
  pauseMenuAriaLabel: string;
  resumeGame: string;
  restartRound: string;
  soundOn: string;
  soundOff: string;
  soundToggleAriaLabel: string;
  helpRules: string;
  helpButtonAriaLabel: string;
  gameOptionsTitle: string;
  selectModeTitle: string;
  startGame: string;
  closeDialog: string;
  closeDialogAriaLabel: string;
  scoreLabel: string;
  bestLabel: string;
  controlsHintTitle: string;
  desktopControlsHint: string;
  pausedDialogTitle: string;
  pausedDialogSubtitle: string;
  rulesDialogTitle: string;
  roundSummaryTitle: string;
  playAgain: string;
  gameStartedAnnouncement: string;
  gamePausedAnnouncement: string;
  gameResumedAnnouncement: string;
  gameRestartedAnnouncement: string;
  soundMutedAnnouncement: string;
  soundUnmutedAnnouncement: string;
  positiveMilestoneAnnouncement: string;
  negativeScoreAnnouncement: string;
  canvasAriaLabelTemplate: string;
  hudLandmarkAriaLabel: string;
  hudMetricsRegionLabel: string;
  gameStageAriaLabel: string;
}

export type TranslationKey = keyof TranslationDictionary;

export type RouteTitleContext =
  | { view: 'dashboard' }
  | { view: 'game'; gameMeta: GameMeta };

export type LocaleChangeListener = (locale: Locale) => void;
