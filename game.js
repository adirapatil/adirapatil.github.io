(() => {
  'use strict';

  // --- DOM References ---
  const canvas = document.getElementById('game-canvas');
  const ctx = canvas.getContext('2d');

  const hudScore = document.getElementById('hud-score');
  const hudProgress = document.getElementById('hud-progress');
  const hudTier = document.getElementById('hud-tier');
  const hudCaught = document.getElementById('hud-caught');
  const hudTime = document.getElementById('hud-time');
  const timerPill = document.getElementById('timer-pill');
  const bannerToast = document.getElementById('banner-toast');
  const controlsHint = document.getElementById('controls-hint');

  const btnSound = document.getElementById('btn-sound');
  const soundIcon = document.getElementById('sound-icon');
  const btnPause = document.getElementById('btn-pause');
  const pauseIcon = document.getElementById('pause-icon');
  const btnRestart = document.getElementById('btn-restart');

  const startDialog = document.getElementById('start-dialog');
  const pauseDialog = document.getElementById('pause-dialog');
  const resultDialog = document.getElementById('result-dialog');
  const startBestEl = document.getElementById('start-best');

  const resultEmojiEl = document.getElementById('result-emoji');
  const resultTitleEl = document.getElementById('result-title');
  const resultMessageEl = document.getElementById('result-message');
  const resScoreEl = document.getElementById('res-score');
  const resEatenEl = document.getElementById('res-eaten');
  const resSizeEl = document.getElementById('res-size');
  const resBestEl = document.getElementById('res-best');

  // --- Fallback for <dialog closedby="any"> (Safari progressive enhancement) ---
  if (!('closedBy' in HTMLDialogElement.prototype)) {
    const isOutside = (e, dialog) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    for (const dialog of document.querySelectorAll('dialog[closedby="any"]')) {
      let pressedOutside = false;
      dialog.addEventListener('pointerdown', (e) => {
        pressedOutside = isOutside(e, dialog);
      });
      dialog.addEventListener('pointerup', (e) => {
        if (pressedOutside && isOutside(e, dialog)) dialog.close();
      });
    }
  }

  // --- Preferences & Constants ---
  const reducedMotionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
  let reducedMotion = reducedMotionQuery.matches;
  reducedMotionQuery.addEventListener('change', (e) => {
    reducedMotion = e.matches;
  });

  const STORAGE_KEY = 'bhookha_gadda_best_v1';
  const WORLD_W = 2000;
  const WORLD_H = 1500;
  const START_RADIUS = 22;
  const ARCADE_SECONDS = 90;
  const GROWTH_FACTOR = 0.23;

  const TIER_MILESTONES = [
    { tier: 1, minR: 0, banner: '' },
    { tier: 2, minR: 30, banner: 'बड़ा हो गया! अब बेंच और साइकिल खाओ! 🚲' },
    { tier: 3, minR: 47, banner: 'कमाल! अब कारें और पेड़ निगल जाओ! 🚗🌳' },
    { tier: 4, minR: 74, banner: 'ज़बरदस्त! अब बस और घर खा जाओ! 🏠🚌' },
    { tier: 5, minR: 108, banner: 'महा-गड्डा! अब बड़ी इमारतें निगल जाओ! 🏙️' }
  ];

  const YUM_WORDS = ['गप्प!', 'यम्मी!', 'बढ़िया!', 'मस्त!', 'स्वादिष्ट!'];

  // --- Procedural Web Audio Synthesizer ---
  class SoundEngine {
    constructor() {
      this.ctx = null;
      this.enabled = true;
      this.lastBumpAt = 0;
    }

    ensureContext() {
      if (!this.enabled) return null;
      if (!this.ctx) {
        const AudioCtx = window.AudioContext || window.webkitAudioContext;
        if (!AudioCtx) return null;
        this.ctx = new AudioCtx();
      }
      if (this.ctx.state === 'suspended') {
        this.ctx.resume().catch(() => {});
      }
      return this.ctx;
    }

    toggle() {
      this.enabled = !this.enabled;
      soundIcon.textContent = this.enabled ? '🔊' : '🔇';
      if (this.enabled) this.playSwallow(1, 1);
    }

    playSwallow(tier, combo) {
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;

      const osc = ac.createOscillator();
      const gain = ac.createGain();

      const baseFreq = Math.max(115, 360 - tier * 42) * (1 + Math.min(combo - 1, 6) * 0.075);
      osc.type = tier >= 4 ? 'triangle' : 'sine';
      osc.frequency.setValueAtTime(baseFreq * 0.72, now);
      osc.frequency.exponentialRampToValueAtTime(baseFreq * 1.65, now + 0.085);
      osc.frequency.exponentialRampToValueAtTime(baseFreq * 0.85, now + 0.18);

      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.16, now + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.2);

      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.21);

      if (tier >= 3) {
        // Deep bass gulp thump for bigger items
        const sub = ac.createOscillator();
        const subGain = ac.createGain();
        sub.type = 'sine';
        sub.frequency.setValueAtTime(140, now);
        sub.frequency.exponentialRampToValueAtTime(48, now + 0.22);
        subGain.gain.setValueAtTime(0.15, now);
        subGain.gain.exponentialRampToValueAtTime(0.001, now + 0.24);
        sub.connect(subGain);
        subGain.connect(ac.destination);
        sub.start(now);
        sub.stop(now + 0.25);
      }
    }

    playBump() {
      const nowMs = performance.now();
      if (nowMs - this.lastBumpAt < 280) return;
      this.lastBumpAt = nowMs;
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(150, now);
      osc.frequency.exponentialRampToValueAtTime(92, now + 0.12);
      gain.gain.setValueAtTime(0.08, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.13);
      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.14);
    }

    playTierUp() {
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;
      const notes = [392, 523.25, 659.25, 783.99];
      notes.forEach((freq, i) => {
        const osc = ac.createOscillator();
        const gain = ac.createGain();
        osc.type = 'triangle';
        const t = now + i * 0.075;
        osc.frequency.setValueAtTime(freq, t);
        gain.gain.setValueAtTime(0.001, t);
        gain.gain.linearRampToValueAtTime(0.14, t + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.26);
        osc.connect(gain);
        gain.connect(ac.destination);
        osc.start(t);
        osc.stop(t + 0.28);
      });
    }

    playWin() {
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;
      const notes = [523.25, 659.25, 783.99, 1046.5];
      notes.forEach((freq, i) => {
        const osc = ac.createOscillator();
        const gain = ac.createGain();
        osc.type = 'sine';
        const t = now + i * 0.1;
        osc.frequency.setValueAtTime(freq, t);
        gain.gain.setValueAtTime(0.001, t);
        gain.gain.linearRampToValueAtTime(0.16, t + 0.03);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.42);
        osc.connect(gain);
        gain.connect(ac.destination);
        osc.start(t);
        osc.stop(t + 0.45);
      });
    }

    playJerrySqueak() {
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(980, now);
      osc.frequency.exponentialRampToValueAtTime(1920, now + 0.08);
      osc.frequency.exponentialRampToValueAtTime(1180, now + 0.19);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.16, now + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.22);
      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.24);
    }

    playTomMeow() {
      const ac = this.ensureContext();
      if (!ac) return;
      const now = ac.currentTime;
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(540, now);
      osc.frequency.exponentialRampToValueAtTime(860, now + 0.09);
      osc.frequency.exponentialRampToValueAtTime(260, now + 0.34);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.18, now + 0.03);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.36);
      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.38);
    }
  }

  const sound = new SoundEngine();

  // --- Utilities ---
  const clamp = (v, min, max) => Math.max(min, Math.min(max, v));
  const lerp = (a, b, t) => a + (b - a) * t;
  const rand = (min, max) => min + Math.random() * (max - min);
  const pick = (arr) => arr[Math.floor(Math.random() * arr.length)];

  function loadBestScore() {
    try {
      return Number(localStorage.getItem(STORAGE_KEY)) || 0;
    } catch {
      return 0;
    }
  }

  function saveBestScore(score) {
    try {
      const prev = loadBestScore();
      if (score > prev) {
        localStorage.setItem(STORAGE_KEY, String(score));
        return score;
      }
      return prev;
    } catch {
      return score;
    }
  }

  // --- World Generation ---
  // Park center: x 660..1340, y 460..1040
  // Inner road loop around park:
  //   Top road: y 320..450, x 480..1520
  //   Bottom road: y 1050..1180, x 480..1520
  //   Left road: x 520..650, y 320..1180
  //   Right road: x 1350..1480, y 320..1180
  //   Avenues out to edges along center lines (x 940..1060, y 690..810 outside park)
  function isOnRoad(x, y, margin = 0) {
    const inHLoop = (x >= 520 - margin && x <= 1480 + margin) &&
      ((y >= 325 - margin && y <= 445 + margin) || (y >= 1055 - margin && y <= 1175 + margin));
    const inVLoop = (y >= 325 - margin && y <= 1175 + margin) &&
      ((x >= 525 - margin && x <= 645 + margin) || (x >= 1355 - margin && x <= 1475 + margin));
    const inNorthSouthAve = (x >= 945 - margin && x <= 1055 + margin) &&
      (y <= 340 + margin || y >= 1160 - margin);
    const inEastWestAve = (y >= 695 - margin && y <= 805 + margin) &&
      (x <= 540 + margin || x >= 1460 - margin);
    return inHLoop || inVLoop || inNorthSouthAve || inEastWestAve;
  }

  function isInPark(x, y, margin = 0) {
    return x >= 665 + margin && x <= 1335 - margin && y >= 465 + margin && y <= 1035 - margin;
  }

  function createWorldObjects() {
    const objects = [];
    let nextId = 1;

    const canPlace = (x, y, r, pad = 10) => {
      if (x < r + 40 || x > WORLD_W - r - 40 || y < r + 40 || y > WORLD_H - r - 40) return false;
      // Keep direct spawn center clear of large obstacles
      const distSpawn = Math.hypot(x - 1000, y - 750);
      if (r > 16 && distSpawn < r + 95) return false;
      if (distSpawn < r + 38) return false;

      for (const o of objects) {
        if (Math.hypot(x - o.x, y - o.y) < r + o.size + pad) return false;
      }
      return true;
    };

    const addObj = (type, tier, size, points, x, y, extra = {}) => {
      objects.push({
        id: nextId++,
        type,
        tier,
        size,
        points,
        x,
        y,
        angle: extra.angle ?? 0,
        color: extra.color ?? '#ef4444',
        accent: extra.accent ?? '#ffffff',
        falling: false,
        eaten: false,
        fallProgress: 0,
        fallSpin: (Math.random() < 0.5 ? -1 : 1) * rand(1.4, 3.2),
        scale: 1,
        leanX: 0,
        leanY: 0,
        shake: 0
      });
    };

    // 1. Place Giant Tier 5 Landmarks on outer corners / blocks
    const t5Specs = [
      { type: 'clocktower', size: 92, pts: 450, x: 250, y: 210, color: '#d97706', accent: '#fef3c7' },
      { type: 'building', size: 96, pts: 500, x: 1745, y: 215, color: '#3b82f6', accent: '#bfdbfe' },
      { type: 'building', size: 100, pts: 520, x: 245, y: 1285, color: '#8b5cf6', accent: '#ddd6fe' },
      { type: 'watertower', size: 84, pts: 420, x: 1755, y: 1285, color: '#0ea5e9', accent: '#e0f2fe' },
      { type: 'building', size: 88, pts: 460, x: 1765, y: 520, color: '#ec4899', accent: '#fbcfe8' },
      { type: 'building', size: 86, pts: 450, x: 235, y: 980, color: '#14b8a6', accent: '#ccfbf1' }
    ];
    for (const s of t5Specs) {
      addObj(s.type, 5, s.size, s.pts, s.x, s.y, { color: s.color, accent: s.accent });
    }

    // 2. Place Tier 4 Houses, Big Trees, Buses, Trucks
    const houseColors = [
      ['#e11d48', '#ffe4e6'],
      ['#ea580c', '#ffedd5'],
      ['#0284c7', '#e0f2fe'],
      ['#7c3aed', '#ede9fe'],
      ['#059669', '#d1fae5'],
      ['#d97706', '#fef3c7']
    ];
    const houseSpots = [
      [250, 510], [390, 210], [740, 175], [1260, 175], [1600, 175],
      [1745, 985], [1260, 1330], [740, 1330]
    ];
    for (const [hx, hy] of houseSpots) {
      const [c, a] = pick(houseColors);
      if (canPlace(hx, hy, 60, 16)) {
        addObj('cottage', 4, rand(56, 65), 220, hx, hy, { color: c, accent: a, angle: pick([0, Math.PI / 2, Math.PI, -Math.PI / 2]) });
      }
    }

    // Buses & Trucks right on the roads
    const roadVehiclesT4 = [
      { type: 'bus', x: 800, y: 385, angle: 0, color: '#f59e0b', accent: '#fef3c7', size: 54 },
      { type: 'bus', x: 1180, y: 1115, angle: Math.PI, color: '#ef4444', accent: '#fee2e2', size: 54 },
      { type: 'truck', x: 585, y: 600, angle: Math.PI / 2, color: '#2563eb', accent: '#f8fafc', size: 50 },
      { type: 'truck', x: 1415, y: 900, angle: -Math.PI / 2, color: '#10b981', accent: '#f8fafc', size: 50 }
    ];
    for (const v of roadVehiclesT4) {
      if (canPlace(v.x, v.y, v.size, 14)) {
        addObj(v.type, 4, v.size, 190, v.x, v.y, { angle: v.angle, color: v.color, accent: v.accent });
      }
    }

    // Big Trees
    let tries = 0;
    let bigTrees = 0;
    while (bigTrees < 5 && tries < 250) {
      tries++;
      const x = rand(120, WORLD_W - 120);
      const y = rand(120, WORLD_H - 120);
      if (isOnRoad(x, y, 56) || isInPark(x, y, -30)) continue;
      if (canPlace(x, y, 54, 14)) {
        addObj('tree_big', 4, rand(51, 58), 180, x, y, { color: pick(['#15803d', '#166534', '#2f855a']) });
        bigTrees++;
      }
    }

    // 3. Place Tier 3 Fountain, Cars, Market Stalls, Scooters, Small Trees
    // Central-ish park fountain (just above spawn)
    if (canPlace(1000, 585, 42, 12)) {
      addObj('fountain', 3, 42, 130, 1000, 585, { color: '#94a3b8', accent: '#38bdf8' });
    }

    // Cars along roads
    const carColors = ['#ef4444', '#3b82f6', '#facc15', '#10b981', '#a855f7', '#fb7185', '#f97316'];
    const carSlots = [
      [1150, 385, 0], [1320, 385, 0], [680, 1115, Math.PI], [900, 1115, Math.PI],
      [585, 920, Math.PI / 2], [1415, 560, -Math.PI / 2],
      [330, 750, 0], [1660, 750, Math.PI], [1000, 160, Math.PI / 2], [1000, 1340, -Math.PI / 2]
    ];
    for (const [cx, cy, ang] of carSlots) {
      if (canPlace(cx, cy, 36, 12)) {
        addObj('car', 3, rand(33, 39), 95, cx, cy, { angle: ang, color: pick(carColors), accent: '#e0f2fe' });
      }
    }

    // Scooters on roads
    const scooterSlots = [[690, 385, 0], [1340, 1115, Math.PI], [585, 470, Math.PI / 2], [1415, 1020, -Math.PI / 2]];
    for (const [sx, sy, ang] of scooterSlots) {
      if (canPlace(sx, sy, 30, 10)) {
        addObj('scooter', 3, 30, 80, sx, sy, { angle: ang, color: pick(['#f43f5e', '#06b6d4', '#eab308', '#8b5cf6']) });
      }
    }

    // Market Stalls around park borders
    const stallSpots = [[740, 520], [1260, 520], [740, 975], [1260, 975]];
    for (const [mx, my] of stallSpots) {
      if (canPlace(mx, my, 38, 12)) {
        addObj('stall', 3, 38, 105, mx, my, { color: pick(['#ef4444', '#2563eb', '#f59e0b', '#10b981']), accent: '#ffffff' });
      }
    }

    // Small Trees around park and yards
    tries = 0;
    let smallTrees = 0;
    while (smallTrees < 11 && tries < 350) {
      tries++;
      const x = rand(100, WORLD_W - 100);
      const y = rand(100, WORLD_H - 100);
      if (isOnRoad(x, y, 42)) continue;
      if (canPlace(x, y, 36, 12)) {
        addObj('tree_small', 3, rand(32, 39), 85, x, y, { color: pick(['#22c55e', '#16a34a', '#4ade80']) });
        smallTrees++;
      }
    }

    // 4. Place Tier 2 Benches, Bushes, Hydrants, Trash Cans, Bicycles, Streetlamps
    const parkBenches = [
      [840, 700, 0], [1160, 700, 0], [840, 820, 0], [1160, 820, 0],
      [930, 910, 0], [1070, 910, 0]
    ];
    for (const [bx, by, ang] of parkBenches) {
      if (canPlace(bx, by, 24, 10)) {
        addObj('bench', 2, 24, 45, bx, by, { angle: ang, color: '#b45309', accent: '#78350f' });
      }
    }

    const t2Types = [
      { type: 'hydrant', size: 19, pts: 35, color: '#dc2626', accent: '#fca5a5' },
      { type: 'trashcan', size: 21, pts: 40, color: '#0284c7', accent: '#bae6fd' },
      { type: 'bush', size: 23, pts: 40, color: '#15803d', accent: '#fb7185' },
      { type: 'bike', size: 25, pts: 50, color: '#f97316', accent: '#1e293b' },
      { type: 'lamp', size: 20, pts: 38, color: '#475569', accent: '#fef08a' }
    ];

    tries = 0;
    let t2Count = 0;
    while (t2Count < 30 && tries < 600) {
      tries++;
      // Bias half near park so progression is immediately right nearby
      const nearPark = t2Count < 16;
      const x = nearPark ? rand(460, 1540) : rand(90, WORLD_W - 90);
      const y = nearPark ? rand(280, 1220) : rand(90, WORLD_H - 90);
      if (isOnRoad(x, y, 22)) continue;
      const spec = t2Types[t2Count % t2Types.length];
      if (canPlace(x, y, spec.size, 10)) {
        addObj(spec.type, 2, spec.size + rand(-1.5, 2), spec.pts, x, y, {
          color: spec.color,
          accent: spec.accent,
          angle: rand(0, Math.PI * 2)
        });
        t2Count++;
      }
    }

    // 5. Place Tier 1 Tasty Snacks & Tiny Props — ring right around spawn first!
    const t1Specs = [
      { type: 'apple', size: 10, pts: 10, color: '#ef4444', accent: '#22c55e' },
      { type: 'laddoo', size: 10.5, pts: 12, color: '#f59e0b', accent: '#fef08a' },
      { type: 'flower', size: 11, pts: 10, color: '#ec4899', accent: '#fde047' },
      { type: 'cone', size: 13, pts: 15, color: '#f97316', accent: '#ffffff' },
      { type: 'cup', size: 11.5, pts: 12, color: '#92400e', accent: '#fef3c7' },
      { type: 'duck', size: 12, pts: 15, color: '#facc15', accent: '#f97316' },
      { type: 'mushroom', size: 11.5, pts: 12, color: '#dc2626', accent: '#ffffff' }
    ];

    // Guaranteed appetizing starter ring right around spawn (1000, 750)
    for (let i = 0; i < 14; i++) {
      const a = (i / 14) * Math.PI * 2 + rand(-0.1, 0.1);
      const dist = rand(65, 160);
      const x = 1000 + Math.cos(a) * dist;
      const y = 750 + Math.sin(a) * dist;
      const spec = t1Specs[i % t1Specs.length];
      if (canPlace(x, y, spec.size, 6)) {
        addObj(spec.type, 1, spec.size, spec.pts, x, y, { color: spec.color, accent: spec.accent });
      }
    }

    // Rest of Tier 1 sprinkled generously across park and sidewalks
    tries = 0;
    let t1Extra = 0;
    while (t1Extra < 38 && tries < 800) {
      tries++;
      const inCentral = t1Extra < 24;
      const x = inCentral ? rand(650, 1350) : rand(120, WORLD_W - 120);
      const y = inCentral ? rand(450, 1050) : rand(120, WORLD_H - 120);
      const spec = t1Specs[t1Extra % t1Specs.length];
      if (spec.type !== 'cone' && isOnRoad(x, y, 8)) continue;
      if (canPlace(x, y, spec.size, 8)) {
        addObj(spec.type, 1, spec.size + rand(-0.8, 1.4), spec.pts, x, y, {
          color: spec.color,
          accent: spec.accent
        });
        t1Extra++;
      }
    }

    return objects;
  }

  // --- Running Tom & Jerry Characters ---
  function createTomAndJerry(holeX = 1000, holeY = 750) {
    // Spawn both right inside view so the chase begins immediately!
    const jx = clamp(holeX + 145, 160, WORLD_W - 160);
    const jy = clamp(holeY - 65, 160, WORLD_H - 160);
    const tx = clamp(holeX - 140, 160, WORLD_W - 160);
    const ty = clamp(holeY - 85, 160, WORLD_H - 160);

    return [
      {
        id: 'jerry',
        kind: 'jerry',
        name: 'जेरी',
        emoji: '🐭',
        size: 14,
        points: 250,
        tier: 1,
        color: '#c57b37',
        x: jx,
        y: jy,
        vx: 110,
        vy: 35,
        angle: 0.3,
        runCycle: 0,
        dodgePhase: rand(0, Math.PI * 2),
        wanderTimer: 0.7,
        wanderAng: 0.4,
        panicking: false,
        dustTimer: 0,
        falling: false,
        eaten: false,
        fallProgress: 0,
        fallSpin: 4.5,
        scale: 1,
        shake: 0
      },
      {
        id: 'tom',
        kind: 'tom',
        name: 'टॉम',
        emoji: '🐱',
        size: 20,
        points: 500,
        tier: 2,
        color: '#647aa3',
        x: tx,
        y: ty,
        vx: 115,
        vy: 12,
        angle: 0.1,
        runCycle: 1.5,
        dodgePhase: rand(0, Math.PI * 2),
        wanderTimer: 0.9,
        wanderAng: 0.1,
        panicking: false,
        dustTimer: 0,
        falling: false,
        eaten: false,
        fallProgress: 0,
        fallSpin: -3.8,
        scale: 1,
        shake: 0
      }
    ];
  }

  // --- Game State ---
  let viewW = 800;
  let viewH = 600;
  let dpr = Math.min(window.devicePixelRatio || 1, 2);

  const state = {
    mode: 'zen', // 'zen' (unlimited) | 'arcade'
    running: false,
    paused: false,
    ended: false,
    score: 0,
    bestScore: loadBestScore(),
    timeLeft: ARCADE_SECONDS,
    combo: 0,
    comboTimer: 0,
    tier: 1,
    totalObjects: 0,
    eatenObjects: 0,
    caughtRunners: 0,
    runnerRespawnTimer: 0,
    objects: [],
    runners: [],
    particles: [],
    popups: [],
    rings: [],
    hole: {
      x: 1000,
      y: 750,
      vx: 0,
      vy: 0,
      r: START_RADIUS,
      targetR: START_RADIUS,
      jelly: 0,
      jellyVel: 0,
      vortexPhase: 0,
      // Two Eyes & Chomping Teeth state
      lookX: 0,
      lookY: 0,
      blinkTimer: 2.4,
      blinkProgress: 0, // 0 open -> 1 closed
      mood: 'normal', // 'normal' | 'hungry' | 'chomp' | 'bump' | 'celebrate'
      moodTimer: 0,
      chompAnim: 0 // 1 -> 0 snapping teeth bite animation
    },
    camera: {
      x: 1000,
      y: 750,
      zoom: 1.3,
      shake: 0
    },
    pointer: {
      active: false,
      down: false,
      screenX: 0,
      screenY: 0,
      isTouch: false
    },
    keys: {
      up: false,
      down: false,
      left: false,
      right: false
    },
    movedOnce: false,
    bannerTimeout: null
  };

  // --- Resize Handling ---
  function resize() {
    const rect = canvas.parentElement.getBoundingClientRect();
    viewW = Math.max(240, rect.width);
    viewH = Math.max(240, rect.height);
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.round(viewW * dpr);
    canvas.height = Math.round(viewH * dpr);
  }
  window.addEventListener('resize', resize);
  resize();

  // --- Banner Helper ---
  function showBanner(text, duration = 2600) {
    if (!text) return;
    bannerToast.textContent = text;
    bannerToast.hidden = false;
    clearTimeout(state.bannerTimeout);
    state.bannerTimeout = setTimeout(() => {
      bannerToast.hidden = true;
    }, duration);
  }

  // --- Reset / Start Game ---
  function resetGame(mode = state.mode) {
    state.mode = mode;
    state.running = true;
    state.paused = false;
    state.ended = false;
    state.score = 0;
    state.timeLeft = ARCADE_SECONDS;
    state.combo = 0;
    state.comboTimer = 0;
    state.tier = 1;
    state.objects = createWorldObjects();
    state.totalObjects = state.objects.length;
    state.eatenObjects = 0;
    state.caughtRunners = 0;
    state.runnerRespawnTimer = 0;
    state.runners = createTomAndJerry(1000, 750);
    state.particles = [];
    state.popups = [];
    state.rings = [];
    state.movedOnce = false;

    state.hole = {
      x: 1000,
      y: 750,
      vx: 0,
      vy: 0,
      r: START_RADIUS,
      targetR: START_RADIUS,
      jelly: 0,
      jellyVel: 0,
      vortexPhase: 0,
      lookX: 0,
      lookY: 0.2,
      blinkTimer: 2.1,
      blinkProgress: 0,
      mood: 'normal',
      moodTimer: 0,
      chompAnim: 0
    };

    state.camera.x = 1000;
    state.camera.y = 750;
    state.camera.zoom = computeTargetZoom(START_RADIUS);
    state.camera.shake = 0;
    state.pointer.down = false;

    timerPill.hidden = false;
    timerPill.classList.remove('urgent');
    pauseIcon.textContent = '⏸️';
    controlsHint.classList.remove('faded');
    bannerToast.hidden = true;
    updateHud();
    canvas.focus({ preventScroll: true });
  }

  function computeTargetZoom(holeR) {
    const baseScale = Math.min(viewW, viewH) / 680;
    const clampedBase = clamp(baseScale, 0.72, 1.25);
    const zoom = (1.36 / Math.pow(holeR / START_RADIUS, 0.44)) * clampedBase;
    return clamp(zoom, 0.44, 1.55);
  }

  function formatTime(sec) {
    const s = Math.max(0, Math.ceil(sec));
    const mins = Math.floor(s / 60);
    const rem = s % 60;
    return `${String(mins).padStart(2, '0')}:${String(rem).padStart(2, '0')}`;
  }

  function updateHud() {
    hudScore.textContent = state.score.toLocaleString('en-IN');
    const pct = state.totalObjects > 0
      ? Math.round((state.eatenObjects / state.totalObjects) * 100)
      : 0;
    hudProgress.textContent = `${pct}%`;
    hudTier.textContent = `${state.tier}/5`;
    if (hudCaught) hudCaught.textContent = String(state.caughtRunners);
    if (state.mode === 'arcade') {
      hudTime.textContent = formatTime(state.timeLeft);
      timerPill.classList.toggle('urgent', state.timeLeft <= 15 && state.running && !state.ended);
    } else {
      hudTime.textContent = '∞';
      timerPill.classList.remove('urgent');
    }
  }

  function finishGame(wonAll) {
    if (state.ended) return;
    state.ended = true;
    state.running = false;
    state.bestScore = saveBestScore(state.score);

    const pct = Math.round((state.eatenObjects / Math.max(1, state.totalObjects)) * 100);
    const growthMult = (state.hole.targetR / START_RADIUS).toFixed(1);

    if (wonAll) {
      sound.playWin();
      resultEmojiEl.textContent = '🏆👀';
      resultTitleEl.textContent = 'पूरा शहर सफाचट!';
      resultMessageEl.textContent = 'वाह! दो आँखों वाले गड्डे ने 100% सारी चीज़ें निगल लीं!';
    } else {
      sound.playTierUp();
      resultEmojiEl.textContent = pct >= 70 ? '🎉👀' : '😋👀';
      resultTitleEl.textContent = 'समय समाप्त!';
      resultMessageEl.textContent =
        pct >= 75
          ? 'गज़ब! तुमने लगभग पूरा शहर चट कर दिया!'
          : 'बढ़िया कोशिश! फिर से खेलो और और ज़्यादा चीज़ें खाओ!';
    }

    resScoreEl.textContent = state.score.toLocaleString('en-IN');
    resEatenEl.textContent = `${pct}%`;
    resSizeEl.textContent = `${growthMult}x`;
    resBestEl.textContent = state.bestScore.toLocaleString('en-IN');
    startBestEl.textContent = state.bestScore.toLocaleString('en-IN');

    if (!resultDialog.open) resultDialog.showModal();
  }

  // --- Effects Spawners ---
  function spawnSwallowParticles(x, y, color, count) {
    const n = reducedMotion ? Math.min(4, count) : count;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const spd = rand(45, 160);
      state.particles.push({
        x,
        y,
        vx: Math.cos(a) * spd,
        vy: Math.sin(a) * spd - 20,
        r: rand(2.5, 5.5),
        color,
        life: 0,
        maxLife: rand(0.32, 0.58)
      });
    }
  }

  function spawnPopup(x, y, text, color = '#fffbeb', big = false) {
    state.popups.push({
      x,
      y,
      text,
      color,
      big,
      life: 0,
      maxLife: big ? 0.95 : 0.7
    });
  }

  function spawnRing(x, y, startR, endR, color) {
    state.rings.push({
      x,
      y,
      startR,
      endR,
      color,
      life: 0,
      maxLife: 0.55
    });
  }

  // --- Update Loop ---
  function update(dt) {
    if (!state.running || state.paused || state.ended) return;

    const h = state.hole;

    // Timer starts once player makes first move
    if (state.mode === 'arcade' && state.movedOnce) {
      state.timeLeft -= dt;
      if (state.timeLeft <= 0) {
        state.timeLeft = 0;
        updateHud();
        finishGame(false);
        return;
      }
    }

    // Combo decay
    if (state.comboTimer > 0) {
      state.comboTimer -= dt;
      if (state.comboTimer <= 0) state.combo = 0;
    }

    // --- Movement Input (Keyboard + Mouse/Touch) ---
    let dirX = 0;
    let dirY = 0;
    if (state.keys.left) dirX -= 1;
    if (state.keys.right) dirX += 1;
    if (state.keys.up) dirY -= 1;
    if (state.keys.down) dirY += 1;

    const maxSpeed = 240 + (h.r - START_RADIUS) * 1.45;

    if (dirX !== 0 || dirY !== 0) {
      const len = Math.hypot(dirX, dirY);
      const targetVx = (dirX / len) * maxSpeed;
      const targetVy = (dirY / len) * maxSpeed;
      h.vx = lerp(h.vx, targetVx, 1 - Math.exp(-12 * dt));
      h.vy = lerp(h.vy, targetVy, 1 - Math.exp(-12 * dt));
      markMoved();
    } else if (state.pointer.active && (state.pointer.down || !state.pointer.isTouch)) {
      // Convert pointer screen coords to world coords
      const worldPx = (state.pointer.screenX - viewW / 2) / state.camera.zoom + state.camera.x;
      // On touch, offset target slightly above finger so finger doesn't hide the cute eyes
      const touchLift = state.pointer.isTouch ? 42 / state.camera.zoom : 0;
      const worldPy = (state.pointer.screenY - viewH / 2) / state.camera.zoom + state.camera.y - touchLift;

      const dx = worldPx - h.x;
      const dy = worldPy - h.y;
      const dist = Math.hypot(dx, dy);

      if (dist > 6) {
        const speedFactor = clamp(dist / 70, 0.12, 1);
        const targetVx = (dx / dist) * maxSpeed * speedFactor;
        const targetVy = (dy / dist) * maxSpeed * speedFactor;
        h.vx = lerp(h.vx, targetVx, 1 - Math.exp(-13 * dt));
        h.vy = lerp(h.vy, targetVy, 1 - Math.exp(-13 * dt));
        if (dist > 14) markMoved();
      } else {
        h.vx *= Math.exp(-14 * dt);
        h.vy *= Math.exp(-14 * dt);
      }
    } else {
      h.vx *= Math.exp(-10 * dt);
      h.vy *= Math.exp(-10 * dt);
    }

    h.x = clamp(h.x + h.vx * dt, h.r + 12, WORLD_W - h.r - 12);
    h.y = clamp(h.y + h.vy * dt, h.r + 12, WORLD_H - h.r - 12);

    // Smooth hole growth & jelly spring
    h.r = lerp(h.r, h.targetR, 1 - Math.exp(-7 * dt));
    const springForce = -110 * h.jelly - 11 * h.jellyVel;
    h.jellyVel += springForce * dt;
    h.jelly += h.jellyVel * dt;
    h.vortexPhase += dt * (reducedMotion ? 0 : 1.7 + Math.hypot(h.vx, h.vy) * 0.004);
    if (h.chompAnim > 0) {
      h.chompAnim = Math.max(0, h.chompAnim - dt * 4.4);
    }

    // --- Objects Interaction & Swallowing ---
    let nearestEdible = null;
    let nearestEdibleDist = Infinity;
    let activelyFallingCount = 0;

    for (const obj of state.objects) {
      if (obj.eaten) continue;

      if (obj.shake > 0) {
        obj.shake = Math.max(0, obj.shake - dt * 4.5);
      }

      if (obj.falling) {
        activelyFallingCount++;
        obj.fallProgress += dt * 2.9;
        const pull = 1 - Math.exp(-14 * dt);
        obj.x = lerp(obj.x, h.x, pull);
        obj.y = lerp(obj.y, h.y + h.r * 0.1, pull);
        obj.scale = clamp(1 - obj.fallProgress * 0.82, 0.14, 1);
        obj.angle += obj.fallSpin * dt;

        if (obj.fallProgress >= 1) {
          obj.eaten = true;
          onObjectSwallowed(obj);
        }
        continue;
      }

      const dx = obj.x - h.x;
      const dy = obj.y - h.y;
      const dist = Math.hypot(dx, dy);
      const isEdible = h.r >= obj.size * 1.06;

      if (isEdible) {
        if (dist < nearestEdibleDist && dist < h.r * 5.2 + 90) {
          nearestEdibleDist = dist;
          nearestEdible = obj;
        }

        // Rim suction & tipping before full fall
        const pullRadius = h.r * 1.24 + obj.size * 0.25;
        if (dist < pullRadius) {
          const proximity = 1 - dist / pullRadius;
          const pullStrength = (95 + h.r * 1.3) * proximity;
          if (dist > 1) {
            obj.x -= (dx / dist) * pullStrength * dt;
            obj.y -= (dy / dist) * pullStrength * dt;
            obj.leanX = lerp(obj.leanX, -(dx / dist) * proximity * 0.45, 1 - Math.exp(-15 * dt));
            obj.leanY = lerp(obj.leanY, -(dy / dist) * proximity * 0.45, 1 - Math.exp(-15 * dt));
          }

          // Drop into the pit!
          if (dist < h.r * 0.92) {
            obj.falling = true;
            obj.fallProgress = 0.05;
            if (h.mood !== 'celebrate' && h.mood !== 'chomp') {
              h.mood = 'hungry';
              h.moodTimer = 0.25;
            }
          }
        } else {
          obj.leanX *= Math.exp(-10 * dt);
          obj.leanY *= Math.exp(-10 * dt);
        }
      } else {
        obj.leanX *= Math.exp(-10 * dt);
        obj.leanY *= Math.exp(-10 * dt);

        // Soft solid bump on items still too big to swallow
        const minSep = h.r * 0.42 + obj.size * 0.62;
        if (dist < minSep && dist > 0.01) {
          const push = (minSep - dist) * 0.85;
          h.x = clamp(h.x - (dx / dist) * push, h.r + 12, WORLD_W - h.r - 12);
          h.y = clamp(h.y - (dy / dist) * push, h.r + 12, WORLD_H - h.r - 12);
          obj.shake = 1;
          if (h.mood !== 'celebrate') {
            h.mood = 'bump';
            h.moodTimer = 0.34;
          }
          sound.playBump();
        }
      }
    }

    // --- Running Tom & Jerry Chase AI ---
    const jerry = state.runners.find((r) => r.kind === 'jerry' && !r.eaten && !r.falling);
    let activeRunners = 0;

    for (const runner of state.runners) {
      if (runner.eaten) continue;
      activeRunners++;

      if (runner.shake > 0) runner.shake = Math.max(0, runner.shake - dt * 4.5);

      if (runner.falling) {
        activelyFallingCount++;
        runner.fallProgress += dt * 2.7;
        const pull = 1 - Math.exp(-14 * dt);
        runner.x = lerp(runner.x, h.x, pull);
        runner.y = lerp(runner.y, h.y + h.r * 0.1, pull);
        runner.scale = clamp(1 - runner.fallProgress * 0.82, 0.15, 1);
        runner.angle += runner.fallSpin * dt;

        if (runner.fallProgress >= 1) {
          runner.eaten = true;
          onRunnerCaught(runner);
        }
        continue;
      }

      const dx = runner.x - h.x;
      const dy = runner.y - h.y;
      const dist = Math.hypot(dx, dy);
      const isEdible = h.r >= runner.size * 1.04;
      const panicDist = h.r * 3.8 + (runner.kind === 'jerry' ? 195 : 225);

      if (isEdible && dist < nearestEdibleDist && dist < h.r * 6 + 140) {
        nearestEdibleDist = dist;
        nearestEdible = runner;
      }

      let desiredX = 0;
      let desiredY = 0;
      const playerMaxSpd = 240 + (h.r - START_RADIUS) * 1.45;
      const sprintSpd = Math.min(playerMaxSpd * (runner.kind === 'jerry' ? 0.78 : 0.74), runner.kind === 'jerry' ? 235 : 215);
      const cruiseSpd = runner.kind === 'jerry' ? 145 : 135;
      let targetSpd = cruiseSpd;

      runner.dodgePhase += dt * (runner.kind === 'jerry' ? 4.4 : 3.2);

      if (isEdible && dist < panicDist) {
        // PANIC! Sprint away from our hungry hole with cartoon zigzag!
        runner.panicking = true;
        targetSpd = sprintSpd;
        const awayAng = Math.atan2(dy, dx);
        const zig = Math.sin(runner.dodgePhase) * (runner.kind === 'jerry' ? 0.55 : 0.36);
        desiredX = Math.cos(awayAng + zig);
        desiredY = Math.sin(awayAng + zig);
      } else {
        runner.panicking = false;
        if (runner.kind === 'tom' && jerry) {
          // Classic Tom chases Jerry until our hole gets big enough to chase Tom!
          const tx = jerry.x - runner.x;
          const ty = jerry.y - runner.y;
          const td = Math.hypot(tx, ty) || 1;
          desiredX = tx / td;
          desiredY = ty / td;
          targetSpd = 148;
        } else {
          runner.wanderTimer -= dt;
          if (runner.wanderTimer <= 0) {
            runner.wanderTimer = rand(0.9, 1.9);
            runner.wanderAng += rand(-1.3, 1.3);
          }
          desiredX = Math.cos(runner.wanderAng);
          desiredY = Math.sin(runner.wanderAng);
          const tom = state.runners.find((r) => r.kind === 'tom' && !r.eaten && !r.falling);
          if (runner.kind === 'jerry' && tom) {
            const tx = runner.x - tom.x;
            const ty = runner.y - tom.y;
            const td = Math.hypot(tx, ty);
            if (td > 1 && td < 190) {
              desiredX += (tx / td) * 1.4;
              desiredY += (ty / td) * 1.4;
              targetSpd = 165;
            }
          }
        }
      }

      // Smooth boundary steering so they curve around edges cleanly
      const padEdge = 145;
      if (runner.x < padEdge) desiredX += (padEdge - runner.x) / 55;
      if (runner.x > WORLD_W - padEdge) desiredX -= (runner.x - (WORLD_W - padEdge)) / 55;
      if (runner.y < padEdge) desiredY += (padEdge - runner.y) / 55;
      if (runner.y > WORLD_H - padEdge) desiredY -= (runner.y - (WORLD_H - padEdge)) / 55;

      const dLen = Math.hypot(desiredX, desiredY) || 1;
      runner.vx = lerp(runner.vx, (desiredX / dLen) * targetSpd, 1 - Math.exp(-8 * dt));
      runner.vy = lerp(runner.vy, (desiredY / dLen) * targetSpd, 1 - Math.exp(-8 * dt));

      runner.x = clamp(runner.x + runner.vx * dt, 55, WORLD_W - 55);
      runner.y = clamp(runner.y + runner.vy * dt, 55, WORLD_H - 55);

      const spd = Math.hypot(runner.vx, runner.vy);
      if (spd > 10) {
        runner.angle = Math.atan2(runner.vy, runner.vx);
      }
      runner.runCycle += dt * (4 + spd * 0.09);

      // Cartoon dust puffs behind scurrying paws
      runner.dustTimer -= dt;
      if (runner.dustTimer <= 0 && !reducedMotion && (runner.panicking || spd > 135)) {
        runner.dustTimer = runner.panicking ? 0.08 : 0.16;
        state.particles.push({
          x: runner.x - Math.cos(runner.angle) * runner.size * 0.8 + rand(-4, 4),
          y: runner.y - Math.sin(runner.angle) * runner.size * 0.8 + rand(-4, 4),
          vx: -runner.vx * 0.15 + rand(-18, 18),
          vy: -runner.vy * 0.15 + rand(-18, 18),
          r: rand(3, 6.2),
          color: 'rgba(255, 255, 255, 0.78)',
          life: 0,
          maxLife: rand(0.22, 0.38)
        });
      }

      if (isEdible) {
        const pullRadius = h.r * 1.2 + runner.size * 0.35;
        if (dist < pullRadius) {
          const proximity = 1 - dist / pullRadius;
          const pullStr = (150 + h.r * 1.6) * proximity;
          if (dist > 1) {
            runner.x -= (dx / dist) * pullStr * dt;
            runner.y -= (dy / dist) * pullStr * dt;
          }
          if (dist < h.r * 0.96) {
            runner.falling = true;
            runner.fallProgress = 0.06;
            if (h.mood !== 'celebrate' && h.mood !== 'chomp') {
              h.mood = 'hungry';
              h.moodTimer = 0.28;
            }
          }
        }
      } else {
        const minSep = h.r * 0.45 + runner.size * 0.65;
        if (dist < minSep && dist > 0.01) {
          runner.shake = 1;
          runner.x = clamp(runner.x + (dx / dist) * 14, 55, WORLD_W - 55);
          runner.y = clamp(runner.y + (dy / dist) * 14, 55, WORLD_H - 55);
          if (h.mood !== 'celebrate') {
            h.mood = 'bump';
            h.moodTimer = 0.32;
          }
          sound.playBump();
        }
      }
    }

    // After catching both Tom & Jerry, respawn a fresh chase 5 seconds later!
    if (activeRunners === 0 && state.eatenObjects < state.totalObjects) {
      state.runnerRespawnTimer += dt;
      if (state.runnerRespawnTimer >= 5.0) {
        state.runnerRespawnTimer = 0;
        const spawnX = clamp(h.x + (h.x < WORLD_W / 2 ? 260 : -260), 220, WORLD_W - 220);
        const spawnY = clamp(h.y + (h.y < WORLD_H / 2 ? 200 : -200), 220, WORLD_H - 220);
        state.runners = createTomAndJerry(spawnX, spawnY);
        showBanner('टॉम और जेरी फिर से भाग रहे हैं — पीछा करो! 🐱🐭', 2600);
      }
    }

    // --- Two Eyes Expression & Tracking ---
    if (h.moodTimer > 0) {
      h.moodTimer -= dt;
      if (h.moodTimer <= 0) h.mood = 'normal';
    } else if (activelyFallingCount > 0) {
      h.mood = 'hungry';
    }

    // Blinking
    h.blinkTimer -= dt;
    if (h.blinkTimer <= 0) {
      h.blinkProgress += dt * 11;
      if (h.blinkProgress >= 2) {
        h.blinkProgress = 0;
        h.blinkTimer = rand(2.3, 5.2);
      }
    }

    // Eye gaze target: look down into pit if actively swallowing, else nearest edible, else movement direction
    let targetLookX = 0;
    let targetLookY = 0.15;
    if (activelyFallingCount > 0) {
      targetLookX = 0;
      targetLookY = 0.85; // Watching the snack fall inside!
    } else if (nearestEdible) {
      const ex = nearestEdible.x - h.x;
      const ey = nearestEdible.y - (h.y - h.r * 0.55);
      const ed = Math.hypot(ex, ey) || 1;
      targetLookX = clamp(ex / ed, -1, 1);
      targetLookY = clamp(ey / ed, -1, 1);
    } else if (Math.hypot(h.vx, h.vy) > 20) {
      const sp = Math.hypot(h.vx, h.vy);
      targetLookX = h.vx / sp;
      targetLookY = h.vy / sp;
    }
    h.lookX = lerp(h.lookX, targetLookX, 1 - Math.exp(-12 * dt));
    h.lookY = lerp(h.lookY, targetLookY, 1 - Math.exp(-12 * dt));

    // --- Particles, Popups & Rings ---
    for (let i = state.particles.length - 1; i >= 0; i--) {
      const p = state.particles[i];
      p.life += dt;
      if (p.life >= p.maxLife) {
        state.particles.splice(i, 1);
      } else {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.vx *= Math.exp(-4 * dt);
        p.vy *= Math.exp(-4 * dt);
      }
    }

    for (let i = state.popups.length - 1; i >= 0; i--) {
      const pop = state.popups[i];
      pop.life += dt;
      pop.y -= 36 * dt;
      if (pop.life >= pop.maxLife) state.popups.splice(i, 1);
    }

    for (let i = state.rings.length - 1; i >= 0; i--) {
      const ring = state.rings[i];
      ring.life += dt;
      if (ring.life >= ring.maxLife) state.rings.splice(i, 1);
    }

    // --- Smooth Camera Follow & Zoom ---
    const targetZoom = computeTargetZoom(h.r);
    state.camera.zoom = lerp(state.camera.zoom, targetZoom, 1 - Math.exp(-3.5 * dt));

    // Clamp camera softly so map edges don't show giant void
    const halfViewW = viewW / (2 * state.camera.zoom);
    const halfViewH = viewH / (2 * state.camera.zoom);
    const camTargetX = halfViewW * 2 >= WORLD_W
      ? WORLD_W / 2
      : clamp(h.x, halfViewW - 40, WORLD_W - halfViewW + 40);
    const camTargetY = halfViewH * 2 >= WORLD_H
      ? WORLD_H / 2
      : clamp(h.y, halfViewH - 40, WORLD_H - halfViewH + 40);

    state.camera.x = lerp(state.camera.x, camTargetX, 1 - Math.exp(-8 * dt));
    state.camera.y = lerp(state.camera.y, camTargetY, 1 - Math.exp(-8 * dt));
    if (state.camera.shake > 0) {
      state.camera.shake = Math.max(0, state.camera.shake - dt * 28);
    }

    updateHud();
  }

  function markMoved() {
    if (!state.movedOnce) {
      state.movedOnce = true;
      controlsHint.classList.add('faded');
    }
  }

  function onObjectSwallowed(obj) {
    const h = state.hole;
    state.eatenObjects++;

    // Combo multiplier
    state.combo = state.comboTimer > 0 ? Math.min(state.combo + 1, 8) : 1;
    state.comboTimer = 1.35;
    const mult = 1 + Math.floor((state.combo - 1) / 2) * 0.5;
    const gained = Math.round(obj.points * mult);
    state.score += gained;

    // Area-based growth
    const newArea = h.targetR * h.targetR + GROWTH_FACTOR * obj.size * obj.size;
    h.targetR = Math.min(200, Math.sqrt(newArea));

    // Tactile jelly gulp, teeth chomp & happy squint
    h.jellyVel += Math.min(6.5, 2.5 + obj.tier * 0.8);
    h.chompAnim = 1;
    if (h.mood !== 'celebrate') {
      h.mood = 'chomp';
      h.moodTimer = 0.24;
    }

    if (!reducedMotion && obj.tier >= 3) {
      state.camera.shake = Math.min(8, 2 + obj.tier * 1.3);
    }

    sound.playSwallow(obj.tier, state.combo);
    spawnSwallowParticles(h.x, h.y, obj.color, 5 + obj.tier * 2);

    const label = state.combo >= 4 && state.combo % 2 === 0
      ? `${pick(YUM_WORDS)} +${gained}`
      : `+${gained}`;
    spawnPopup(h.x + rand(-18, 18), h.y - h.r * 0.9, label, obj.tier >= 4 ? '#fde047' : '#ffffff', obj.tier >= 4);

    // Check tier progression
    let newTier = state.tier;
    for (const m of TIER_MILESTONES) {
      if (h.targetR >= m.minR) newTier = m.tier;
    }
    if (newTier > state.tier) {
      state.tier = newTier;
      h.mood = 'celebrate';
      h.moodTimer = 1.15;
      sound.playTierUp();
      spawnRing(h.x, h.y, h.r * 0.8, h.r * 2.4, '#fbbf24');
      spawnSwallowParticles(h.x, h.y, '#fbbf24', 18);
      const info = TIER_MILESTONES.find((m) => m.tier === newTier);
      if (info && info.banner) showBanner(info.banner);
    }

    // Check 100% map clear
    if (state.eatenObjects >= state.totalObjects) {
      updateHud();
      setTimeout(() => finishGame(true), 420);
    }
  }

  function onRunnerCaught(runner) {
    const h = state.hole;
    state.caughtRunners++;
    state.score += runner.points;

    const bonusSize = runner.size * 1.45;
    h.targetR = Math.min(200, Math.sqrt(h.targetR * h.targetR + GROWTH_FACTOR * bonusSize * bonusSize));
    h.jellyVel += 6.2;
    h.chompAnim = 1;
    h.mood = 'celebrate';
    h.moodTimer = 0.9;

    if (!reducedMotion) state.camera.shake = 6;
    if (runner.kind === 'jerry') sound.playJerrySqueak();
    else sound.playTomMeow();

    spawnSwallowParticles(h.x, h.y, runner.color, 14);
    spawnSwallowParticles(h.x, h.y, '#fde047', 10);
    spawnRing(h.x, h.y, h.r * 0.75, h.r * 2.1, runner.kind === 'jerry' ? '#f59e0b' : '#60a5fa');
    spawnPopup(h.x, h.y - h.r * 1.05, `${runner.emoji} ${runner.name} +${runner.points}!`, '#fde047', true);
    showBanner(`${runner.emoji} ${runner.name} पकड़ा गया! +${runner.points}`, 2300);

    let newTier = state.tier;
    for (const m of TIER_MILESTONES) {
      if (h.targetR >= m.minR) newTier = m.tier;
    }
    if (newTier > state.tier) {
      state.tier = newTier;
      sound.playTierUp();
    }
  }

  // --- Drawing Functions ---
  function drawGround() {
    // Base lush park & neighborhood grass
    ctx.fillStyle = '#73c66a';
    ctx.fillRect(0, 0, WORLD_W, WORLD_H);

    // Subtle alternating lawn stripes
    ctx.fillStyle = 'rgba(255, 255, 255, 0.045)';
    for (let x = 0; x < WORLD_W; x += 90) {
      ctx.fillRect(x, 0, 45, WORLD_H);
    }

    // Neighborhood corner concrete yards
    ctx.fillStyle = '#8ad17e';
    ctx.fillRect(60, 60, 420, 240);
    ctx.fillRect(1520, 60, 420, 240);
    ctx.fillRect(60, 1200, 420, 240);
    ctx.fillRect(1520, 1200, 420, 240);

    // Sidewalks around roads
    ctx.fillStyle = '#d9dfe6';
    // Ring sidewalk
    ctx.fillRect(508, 308, 984, 884);
    // Cut park interior back to bright grass
    ctx.fillStyle = '#7ed173';
    ctx.fillRect(662, 462, 676, 576);

    // Connecting avenue sidewalks
    ctx.fillStyle = '#d9dfe6';
    ctx.fillRect(928, 0, 144, 320);
    ctx.fillRect(928, 1180, 144, 320);
    ctx.fillRect(0, 678, 520, 144);
    ctx.fillRect(1480, 678, 520, 144);

    // Asphalt Roads
    ctx.fillStyle = '#424c5c';
    // Horizontal ring segments
    ctx.fillRect(525, 325, 950, 120);
    ctx.fillRect(525, 1055, 950, 120);
    // Vertical ring segments
    ctx.fillRect(525, 325, 120, 850);
    ctx.fillRect(1355, 325, 120, 850);
    // 4 Avenues to map edges
    ctx.fillRect(945, 0, 110, 330);
    ctx.fillRect(945, 1170, 110, 330);
    ctx.fillRect(0, 695, 530, 110);
    ctx.fillRect(1470, 695, 530, 110);

    // Road lane dashes
    ctx.save();
    ctx.strokeStyle = 'rgba(254, 240, 138, 0.78)';
    ctx.lineWidth = 4;
    ctx.setLineDash([24, 20]);
    ctx.beginPath();
    ctx.moveTo(645, 385); ctx.lineTo(1355, 385);
    ctx.moveTo(645, 1115); ctx.lineTo(1355, 1115);
    ctx.moveTo(585, 445); ctx.lineTo(585, 1055);
    ctx.moveTo(1415, 445); ctx.lineTo(1415, 1055);
    ctx.moveTo(1000, 10); ctx.lineTo(1000, 320);
    ctx.moveTo(1000, 1180); ctx.lineTo(1000, 1490);
    ctx.moveTo(10, 750); ctx.lineTo(520, 750);
    ctx.moveTo(1480, 750); ctx.lineTo(1990, 750);
    ctx.stroke();
    ctx.restore();

    // Zebra Crosswalks
    ctx.fillStyle = 'rgba(255, 255, 255, 0.72)';
    for (let i = 0; i < 5; i++) {
      // North & South crosswalks
      ctx.fillRect(956 + i * 20, 332, 10, 34);
      ctx.fillRect(956 + i * 20, 1132, 10, 34);
      // West & East crosswalks
      ctx.fillRect(534, 706 + i * 20, 34, 10);
      ctx.fillRect(1432, 706 + i * 20, 34, 10);
    }

    // Central Park Paths & Sunlit Plaza
    ctx.fillStyle = '#e7dbb9';
    ctx.fillRect(962, 462, 76, 576);
    ctx.fillRect(662, 712, 676, 76);

    ctx.beginPath();
    ctx.arc(1000, 750, 118, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#d4c39a';
    ctx.lineWidth = 6;
    ctx.stroke();

    // Decorative inner circle in plaza
    ctx.beginPath();
    ctx.arc(1000, 750, 72, 0, Math.PI * 2);
    ctx.strokeStyle = 'rgba(180, 155, 110, 0.45)';
    ctx.lineWidth = 3;
    ctx.stroke();

    // Map border fence line
    ctx.strokeStyle = 'rgba(22, 60, 34, 0.55)';
    ctx.lineWidth = 14;
    ctx.strokeRect(7, 7, WORLD_W - 14, WORLD_H - 14);
  }

  function drawHolePit(h) {
    const rx = h.r * (1 + h.jelly * 0.16);
    const ry = h.r * 0.88 * (1 - h.jelly * 0.14);

    ctx.save();
    ctx.translate(h.x, h.y);

    // Subtle ground lip / rim bevel
    ctx.beginPath();
    ctx.ellipse(0, 2, rx * 1.07, ry * 1.07, 0, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(18, 28, 20, 0.28)';
    ctx.fill();

    // Inner earth rim wall along top curve
    ctx.beginPath();
    ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
    const pitGrad = ctx.createRadialGradient(0, ry * 0.18, rx * 0.1, 0, 0, rx * 1.05);
    pitGrad.addColorStop(0, '#040409');
    pitGrad.addColorStop(0.68, '#0c0a18');
    pitGrad.addColorStop(0.9, '#1f1936');
    pitGrad.addColorStop(1, '#31294f');
    ctx.fillStyle = pitGrad;
    ctx.fill();

    // Subtle swirling vortex depth arcs inside pit
    ctx.save();
    ctx.beginPath();
    ctx.ellipse(0, 0, rx * 0.94, ry * 0.94, 0, 0, Math.PI * 2);
    ctx.clip();

    ctx.strokeStyle = 'rgba(148, 128, 224, 0.14)';
    ctx.lineWidth = Math.max(1.5, h.r * 0.045);
    for (let i = 0; i < 3; i++) {
      const a0 = h.vortexPhase + i * ((Math.PI * 2) / 3);
      ctx.beginPath();
      ctx.ellipse(0, ry * 0.06, rx * (0.42 + i * 0.16), ry * (0.42 + i * 0.16), 0, a0, a0 + 1.25);
      ctx.stroke();
    }
    ctx.restore();

    ctx.restore();
  }

  function drawHoleTeeth(h, rx, ry) {
    // Bold, unmistakable cartoon teeth curving along the upper & lower mouth rim
    const biteAmount = h.chompAnim > 0 && !reducedMotion
      ? Math.sin(h.chompAnim * Math.PI)
      : 0;
    const hungryOpen = h.mood === 'hungry' ? -0.05 : 0;
    const clench = h.mood === 'bump' ? 0.16 : 0;
    const lunge = biteAmount * 0.34 + clench + hungryOpen;

    ctx.save();
    // Clip neatly inside the pit ellipse so teeth emerge directly from the dark rim
    ctx.beginPath();
    ctx.ellipse(0, 0, rx * 1.01, ry * 1.01, 0, 0, Math.PI * 2);
    ctx.clip();

    const strokeW = Math.max(1.2, Math.min(h.r * 0.036, 3.2));

    const drawTeethRow = (isTop) => {
      // 5 bold teeth on top (2 big fangs + 3 middle), 4 bold teeth on bottom
      const toothCount = isTop ? 5 : 4;
      const startAng = isTop ? -Math.PI * 0.84 : Math.PI * 0.2;
      const endAng = isTop ? -Math.PI * 0.16 : Math.PI * 0.8;
      const step = (endAng - startAng) / toothCount;
      const dirY = isTop ? 1 : -1;

      for (let i = 0; i < toothCount; i++) {
        const a1 = startAng + i * step + step * 0.04;
        const a2 = startAng + (i + 1) * step - step * 0.04;
        const mid = (a1 + a2) * 0.5;
        const isFang = isTop && (i === 0 || i === toothCount - 1);
        const baseDepth = isFang ? 0.56 : (isTop ? 0.42 : 0.36);
        const depth = clamp(baseDepth + lunge, 0.24, 0.78);

        const x1 = Math.cos(a1) * rx * 1.06;
        const y1 = Math.sin(a1) * ry * 1.06;
        const x2 = Math.cos(a2) * rx * 1.06;
        const y2 = Math.sin(a2) * ry * 1.06;

        // Tip extends boldly inward into the dark pit
        const tipX = Math.cos(mid) * rx * (1 - depth * 0.52);
        const tipY = Math.sin(mid) * ry * (1 - depth) + dirY * ry * lunge * 0.28;

        ctx.beginPath();
        ctx.moveTo(x1, y1);
        if (isFang) {
          ctx.lineTo(tipX, tipY);
          ctx.lineTo(x2, y2);
        } else {
          // Chunky rounded cartoon tooth
          const shoulder1X = lerp(x1, tipX, 0.72);
          const shoulder1Y = lerp(y1, tipY, 0.72);
          const shoulder2X = lerp(x2, tipX, 0.72);
          const shoulder2Y = lerp(y2, tipY, 0.72);
          ctx.lineTo(shoulder1X, shoulder1Y);
          ctx.quadraticCurveTo(tipX, tipY + dirY * ry * 0.06, shoulder2X, shoulder2Y);
          ctx.lineTo(x2, y2);
        }
        ctx.closePath();

        ctx.fillStyle = '#ffffff';
        ctx.fill();

        ctx.strokeStyle = '#141225';
        ctx.lineWidth = strokeW;
        ctx.lineJoin = 'round';
        ctx.stroke();
      }
    };

    drawTeethRow(true);
    drawTeethRow(false);

    ctx.restore();
  }

  function drawHoleRimAndEyes(h) {
    const rx = h.r * (1 + h.jelly * 0.16);
    const ry = h.r * 0.88 * (1 - h.jelly * 0.14);

    ctx.save();
    ctx.translate(h.x, h.y);

    // Bold chomping teeth lining the upper & lower mouth rim
    drawHoleTeeth(h, rx, ry);

    // Crisp rim outline around opening
    ctx.beginPath();
    ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
    ctx.strokeStyle = '#141225';
    ctx.lineWidth = Math.max(2.2, Math.min(h.r * 0.055, 5));
    ctx.stroke();

    // --- THE TWO EXPRESSIVE EYES (दो आईज) ---
    // Perched proudly right atop the upper rim so ALL upper teeth & fangs remain clearly visible!
    const eyeScale = h.mood === 'hungry' ? 1.12 : h.mood === 'celebrate' ? 1.08 : 1;
    const eyeR = clamp(h.r * 0.25, 8.2, 42) * eyeScale;
    const eyeOffsetX = Math.max(eyeR * 1.12, rx * 0.34);
    const eyeCenterY = -ry * 1.06 - eyeR * 0.12;

    // Blink height factor (1 open -> 0.08 closed)
    let openAmt = 1;
    if (h.blinkProgress > 0) {
      const t = h.blinkProgress <= 1 ? h.blinkProgress : 2 - h.blinkProgress;
      openAmt = clamp(1 - t * 0.94, 0.06, 1);
    }

    const eyePositions = [-eyeOffsetX, eyeOffsetX];

    // Cute rosy cheeks when happily chomping or celebrating
    if (h.mood === 'chomp' || h.mood === 'celebrate') {
      ctx.fillStyle = 'rgba(255, 122, 162, 0.55)';
      ctx.beginPath();
      ctx.ellipse(-eyeOffsetX - eyeR * 0.72, eyeCenterY + eyeR * 0.68, eyeR * 0.42, eyeR * 0.24, 0, 0, Math.PI * 2);
      ctx.ellipse(eyeOffsetX + eyeR * 0.72, eyeCenterY + eyeR * 0.68, eyeR * 0.42, eyeR * 0.24, 0, 0, Math.PI * 2);
      ctx.fill();
    }

    for (let idx = 0; idx < 2; idx++) {
      const ex = eyePositions[idx];
      const ey = eyeCenterY;

      ctx.save();
      ctx.translate(ex, ey);

      // Soft shadow under each eye so it pops cleanly above the hole rim
      ctx.beginPath();
      ctx.ellipse(0, eyeR * 0.18, eyeR * 1.06, eyeR * 0.95, 0, 0, Math.PI * 2);
      ctx.fillStyle = 'rgba(0, 0, 0, 0.34)';
      ctx.fill();

      if (h.mood === 'chomp') {
        // Joyful happy squint (^ ^) eyes on swallow!
        ctx.beginPath();
        ctx.arc(0, 0, eyeR, 0, Math.PI * 2);
        ctx.fillStyle = '#ffffff';
        ctx.fill();
        ctx.lineWidth = Math.max(2, eyeR * 0.16);
        ctx.strokeStyle = '#141225';
        ctx.stroke();

        ctx.beginPath();
        ctx.arc(0, eyeR * 0.22, eyeR * 0.48, Math.PI * 1.15, Math.PI * 1.85);
        ctx.lineCap = 'round';
        ctx.lineWidth = Math.max(2.4, eyeR * 0.22);
        ctx.strokeStyle = '#141225';
        ctx.stroke();
      } else {
        // White glossy sclera (squashed vertically during blink)
        ctx.save();
        ctx.scale(1, openAmt);

        ctx.beginPath();
        ctx.arc(0, 0, eyeR, 0, Math.PI * 2);
        const scleraGrad = ctx.createRadialGradient(-eyeR * 0.25, -eyeR * 0.25, eyeR * 0.15, 0, 0, eyeR);
        scleraGrad.addColorStop(0, '#ffffff');
        scleraGrad.addColorStop(0.82, '#f8fafc');
        scleraGrad.addColorStop(1, '#dbe4f0');
        ctx.fillStyle = scleraGrad;
        ctx.fill();

        ctx.lineWidth = Math.max(2, eyeR * 0.16);
        ctx.strokeStyle = '#141225';
        ctx.stroke();

        // Pupil tracking
        const pupilMaxOffset = eyeR * 0.34;
        const px = h.lookX * pupilMaxOffset;
        const py = h.lookY * pupilMaxOffset;
        const pupilR = eyeR * (h.mood === 'hungry' ? 0.52 : 0.46);

        ctx.beginPath();
        ctx.arc(px, py, pupilR, 0, Math.PI * 2);
        ctx.fillStyle = '#101224';
        ctx.fill();

        // Specular catchlights (sparkle star on celebrate!)
        if (h.mood === 'celebrate') {
          drawStarSparkle(ctx, px - pupilR * 0.12, py - pupilR * 0.12, pupilR * 0.65, '#fde047');
        } else {
          ctx.beginPath();
          ctx.arc(px - pupilR * 0.28, py - pupilR * 0.28, pupilR * 0.34, 0, Math.PI * 2);
          ctx.fillStyle = '#ffffff';
          ctx.fill();

          ctx.beginPath();
          ctx.arc(px + pupilR * 0.28, py + pupilR * 0.24, pupilR * 0.15, 0, Math.PI * 2);
          ctx.fillStyle = 'rgba(255, 255, 255, 0.85)';
          ctx.fill();
        }
        ctx.restore();

        // Expressive eyebrows for 'bump' or 'hungry'
        if (h.mood === 'bump') {
          const slope = idx === 0 ? 1 : -1;
          ctx.beginPath();
          ctx.moveTo(-eyeR * 0.72, -eyeR * 0.92 - slope * eyeR * 0.22);
          ctx.lineTo(eyeR * 0.72, -eyeR * 0.92 + slope * eyeR * 0.28);
          ctx.lineCap = 'round';
          ctx.lineWidth = Math.max(2.4, eyeR * 0.22);
          ctx.strokeStyle = '#141225';
          ctx.stroke();
        } else if (h.mood === 'hungry') {
          ctx.beginPath();
          ctx.arc(0, -eyeR * 0.75, eyeR * 0.62, Math.PI * 1.2, Math.PI * 1.8);
          ctx.lineCap = 'round';
          ctx.lineWidth = Math.max(1.8, eyeR * 0.15);
          ctx.strokeStyle = '#141225';
          ctx.stroke();
        }
      }

      ctx.restore();
    }

    ctx.restore();
  }

  function drawStarSparkle(context, x, y, r, color) {
    context.save();
    context.translate(x, y);
    context.fillStyle = color;
    context.beginPath();
    for (let i = 0; i < 8; i++) {
      const rad = i % 2 === 0 ? r : r * 0.35;
      const a = (i * Math.PI) / 4;
      const sx = Math.cos(a) * rad;
      const sy = Math.sin(a) * rad;
      if (i === 0) context.moveTo(sx, sy);
      else context.lineTo(sx, sy);
    }
    context.closePath();
    context.fill();
    context.restore();
  }

  // --- Handcrafted Vector Object Renderer ---
  function drawObject(obj, isFallingInPit) {
    const r = obj.size;
    const shakeX = obj.shake > 0 && !reducedMotion ? Math.sin(obj.shake * 36) * 3.5 * obj.shake : 0;

    ctx.save();
    ctx.translate(obj.x + shakeX + obj.leanX * r * 0.35, obj.y + obj.leanY * r * 0.35);
    ctx.scale(obj.scale, obj.scale);
    ctx.rotate(obj.angle);

    // Drop shadow when standing on ground
    if (!isFallingInPit) {
      ctx.fillStyle = 'rgba(15, 23, 42, 0.22)';
      ctx.beginPath();
      ctx.ellipse(r * 0.14, r * 0.22, r * 0.96, r * 0.78, 0, 0, Math.PI * 2);
      ctx.fill();
    }

    switch (obj.type) {
      case 'apple': {
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.88, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = 'rgba(255,255,255,0.35)';
        ctx.beginPath();
        ctx.arc(-r * 0.28, -r * 0.25, r * 0.24, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.ellipse(r * 0.25, -r * 0.75, r * 0.38, r * 0.18, -0.5, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'laddoo': {
        ctx.fillStyle = '#f59e0b';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.9, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#fde047';
        for (let i = 0; i < 5; i++) {
          const a = i * 1.25;
          ctx.beginPath();
          ctx.arc(Math.cos(a) * r * 0.38, Math.sin(a) * r * 0.38, r * 0.14, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.fillStyle = '#15803d';
        ctx.beginPath();
        ctx.arc(0, -r * 0.1, r * 0.13, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'flower': {
        ctx.fillStyle = obj.color;
        for (let i = 0; i < 5; i++) {
          const a = (i * Math.PI * 2) / 5;
          ctx.beginPath();
          ctx.arc(Math.cos(a) * r * 0.48, Math.sin(a) * r * 0.48, r * 0.42, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.36, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'cone': {
        ctx.fillStyle = '#ea580c';
        ctx.fillRect(-r * 0.75, -r * 0.75, r * 1.5, r * 1.5);
        ctx.fillStyle = '#f97316';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.65, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = r * 0.24;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.35, 0, Math.PI * 2);
        ctx.stroke();
        break;
      }
      case 'cup': {
        ctx.fillStyle = '#92400e';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.85, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#fef3c7';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.68, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#451a03';
        ctx.beginPath();
        ctx.arc(r * 0.22, 0, r * 0.14, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'duck': {
        ctx.fillStyle = '#facc15';
        ctx.beginPath();
        ctx.ellipse(-r * 0.08, 0, r * 0.86, r * 0.66, 0, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#f97316';
        ctx.beginPath();
        ctx.ellipse(r * 0.78, 0, r * 0.28, r * 0.2, 0, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#111827';
        ctx.beginPath();
        ctx.arc(r * 0.35, -r * 0.2, r * 0.12, 0, Math.PI * 2);
        ctx.arc(r * 0.35, r * 0.2, r * 0.12, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'mushroom': {
        ctx.fillStyle = '#dc2626';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.88, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#ffffff';
        ctx.beginPath();
        ctx.arc(-r * 0.3, -r * 0.2, r * 0.2, 0, Math.PI * 2);
        ctx.arc(r * 0.32, r * 0.15, r * 0.18, 0, Math.PI * 2);
        ctx.arc(0, r * 0.38, r * 0.14, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'hydrant': {
        ctx.fillStyle = '#b91c1c';
        ctx.fillRect(-r * 0.9, -r * 0.26, r * 1.8, r * 0.52);
        ctx.fillStyle = '#ef4444';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.72, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#fecaca';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.32, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'trashcan': {
        ctx.fillStyle = '#0369a1';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.88, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#38bdf8';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.68, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#0c4a6e';
        ctx.fillRect(-r * 0.36, -r * 0.14, r * 0.72, r * 0.28);
        break;
      }
      case 'bush': {
        ctx.fillStyle = '#15803d';
        const puffs = [[-0.36, -0.18, 0.56], [0.36, -0.14, 0.54], [0, 0.28, 0.58], [0, -0.3, 0.5]];
        for (const [px, py, pr] of puffs) {
          ctx.beginPath();
          ctx.arc(px * r, py * r, pr * r, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.fillStyle = '#22c55e';
        ctx.beginPath();
        ctx.arc(-r * 0.12, -r * 0.12, r * 0.45, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.arc(r * 0.22, -r * 0.18, r * 0.13, 0, Math.PI * 2);
        ctx.arc(-r * 0.28, r * 0.16, r * 0.13, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'bench': {
        ctx.fillStyle = '#334155';
        ctx.fillRect(-r * 1.12, -r * 0.52, r * 0.22, r * 1.04);
        ctx.fillRect(r * 0.9, -r * 0.52, r * 0.22, r * 1.04);
        ctx.fillStyle = '#b45309';
        ctx.fillRect(-r * 0.96, -r * 0.46, r * 1.92, r * 0.38);
        ctx.fillStyle = '#d97706';
        ctx.fillRect(-r * 0.96, r * 0.04, r * 1.92, r * 0.42);
        break;
      }
      case 'bike': {
        ctx.strokeStyle = '#1e293b';
        ctx.lineWidth = r * 0.22;
        ctx.beginPath();
        ctx.moveTo(-r * 0.85, 0);
        ctx.lineTo(r * 0.85, 0);
        ctx.stroke();
        ctx.strokeStyle = obj.color;
        ctx.lineWidth = r * 0.18;
        ctx.beginPath();
        ctx.moveTo(-r * 0.5, 0);
        ctx.lineTo(r * 0.45, 0);
        ctx.moveTo(r * 0.4, -r * 0.52);
        ctx.lineTo(r * 0.4, r * 0.52);
        ctx.stroke();
        ctx.fillStyle = '#0f172a';
        ctx.beginPath();
        ctx.ellipse(-r * 0.2, 0, r * 0.22, r * 0.14, 0, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'lamp': {
        ctx.fillStyle = '#475569';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.48, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#fef08a';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.72, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = '#334155';
        ctx.lineWidth = r * 0.16;
        ctx.stroke();
        break;
      }
      case 'scooter': {
        ctx.fillStyle = '#1e293b';
        ctx.fillRect(-r * 0.9, -r * 0.16, r * 1.8, r * 0.32);
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 0.72, -r * 0.36, r * 1.35, r * 0.72, r * 0.3);
        ctx.fill();
        ctx.fillStyle = '#e2e8f0';
        ctx.fillRect(r * 0.45, -r * 0.48, r * 0.16, r * 0.96);
        break;
      }
      case 'car': {
        // Wheels
        ctx.fillStyle = '#0f172a';
        ctx.fillRect(-r * 0.82, -r * 0.76, r * 0.44, r * 1.52);
        ctx.fillRect(r * 0.38, -r * 0.76, r * 0.44, r * 1.52);
        // Body
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 1.15, -r * 0.66, r * 2.3, r * 1.32, r * 0.34);
        ctx.fill();
        // Windshield & Rear glass
        ctx.fillStyle = '#bae6fd';
        ctx.beginPath();
        ctx.roundRect(-r * 0.56, -r * 0.5, r * 1.24, r * 1.0, r * 0.2);
        ctx.fill();
        // Roof
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 0.35, -r * 0.44, r * 0.72, r * 0.88, r * 0.16);
        ctx.fill();
        // Headlights
        ctx.fillStyle = '#fef08a';
        ctx.fillRect(r * 0.98, -r * 0.48, r * 0.16, r * 0.24);
        ctx.fillRect(r * 0.98, r * 0.24, r * 0.16, r * 0.24);
        break;
      }
      case 'stall': {
        // Striped market awning
        const stripes = 5;
        const w = (r * 1.8) / stripes;
        for (let i = 0; i < stripes; i++) {
          ctx.fillStyle = i % 2 === 0 ? obj.color : obj.accent;
          ctx.fillRect(-r * 0.9 + i * w, -r * 0.72, w + 0.5, r * 1.44);
        }
        ctx.strokeStyle = 'rgba(15, 23, 42, 0.28)';
        ctx.lineWidth = 2.5;
        ctx.strokeRect(-r * 0.9, -r * 0.72, r * 1.8, r * 1.44);
        break;
      }
      case 'fountain': {
        ctx.fillStyle = '#cbd5e1';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.98, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#38bdf8';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.78, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = 'rgba(255,255,255,0.65)';
        ctx.lineWidth = 2.5;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.46, 0, Math.PI * 2);
        ctx.stroke();
        ctx.fillStyle = '#e0f2fe';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.22, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'tree_small':
      case 'tree_big': {
        const isBig = obj.type === 'tree_big';
        ctx.fillStyle = '#14532d';
        ctx.beginPath();
        ctx.arc(r * 0.06, r * 0.06, r * 0.92, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = obj.color;
        const lobes = isBig ? 7 : 5;
        for (let i = 0; i < lobes; i++) {
          const a = (i * Math.PI * 2) / lobes;
          ctx.beginPath();
          ctx.arc(Math.cos(a) * r * 0.36, Math.sin(a) * r * 0.36, r * 0.56, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.fillStyle = isBig ? '#22c55e' : '#86efac';
        ctx.beginPath();
        ctx.arc(-r * 0.16, -r * 0.16, r * 0.46, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
      case 'bus': {
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 1.45, -r * 0.62, r * 2.9, r * 1.24, r * 0.24);
        ctx.fill();
        ctx.fillStyle = '#bae6fd';
        ctx.fillRect(r * 0.95, -r * 0.5, r * 0.36, r * 1.0);
        ctx.fillStyle = obj.accent;
        ctx.fillRect(-r * 0.95, -r * 0.38, r * 0.62, r * 0.76);
        ctx.fillRect(-r * 0.05, -r * 0.38, r * 0.62, r * 0.76);
        break;
      }
      case 'truck': {
        // Cargo box
        ctx.fillStyle = '#f8fafc';
        ctx.beginPath();
        ctx.roundRect(-r * 1.25, -r * 0.64, r * 1.65, r * 1.28, r * 0.14);
        ctx.fill();
        ctx.strokeStyle = '#cbd5e1';
        ctx.lineWidth = 2.5;
        ctx.stroke();
        // Cab
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(r * 0.45, -r * 0.56, r * 0.8, r * 1.12, r * 0.2);
        ctx.fill();
        ctx.fillStyle = '#bae6fd';
        ctx.fillRect(r * 0.9, -r * 0.44, r * 0.26, r * 0.88);
        break;
      }
      case 'cottage': {
        // Pitched roof house
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.roundRect(-r * 0.95, -r * 0.82, r * 1.9, r * 1.64, r * 0.12);
        ctx.fill();
        // Left & right roof halves
        ctx.fillStyle = obj.color;
        ctx.fillRect(-r * 0.95, -r * 0.82, r * 1.9, r * 0.82);
        ctx.fillStyle = 'rgba(0, 0, 0, 0.15)';
        ctx.fillRect(-r * 0.95, 0, r * 1.9, r * 0.82);
        // Roof ridge line
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 3.5;
        ctx.beginPath();
        ctx.moveTo(-r * 0.95, 0);
        ctx.lineTo(r * 0.95, 0);
        ctx.stroke();
        // Chimney
        ctx.fillStyle = '#475569';
        ctx.fillRect(r * 0.35, -r * 0.58, r * 0.32, r * 0.32);
        break;
      }
      case 'building': {
        // Multi-story skyscraper rooftop view
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 0.96, -r * 0.96, r * 1.92, r * 1.92, r * 0.16);
        ctx.fill();
        // Inner roof deck
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.roundRect(-r * 0.78, -r * 0.78, r * 1.56, r * 1.56, r * 0.1);
        ctx.fill();
        // Helipad / roof detail
        ctx.strokeStyle = obj.color;
        ctx.lineWidth = 4;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.42, 0, Math.PI * 2);
        ctx.stroke();
        ctx.fillStyle = obj.color;
        ctx.fillRect(-r * 0.18, -r * 0.22, r * 0.08, r * 0.44);
        ctx.fillRect(r * 0.1, -r * 0.22, r * 0.08, r * 0.44);
        ctx.fillRect(-r * 0.18, -r * 0.04, r * 0.36, r * 0.08);
        break;
      }
      case 'clocktower': {
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.roundRect(-r * 0.9, -r * 0.9, r * 1.8, r * 1.8, r * 0.18);
        ctx.fill();
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.62, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = '#78350f';
        ctx.lineWidth = 4;
        ctx.stroke();
        // Clock hands
        ctx.beginPath();
        ctx.moveTo(0, 0); ctx.lineTo(0, -r * 0.42);
        ctx.moveTo(0, 0); ctx.lineTo(r * 0.32, r * 0.1);
        ctx.stroke();
        break;
      }
      case 'watertower': {
        ctx.fillStyle = '#475569';
        ctx.strokeStyle = '#475569';
        ctx.lineWidth = 6;
        ctx.beginPath();
        ctx.moveTo(-r * 0.8, -r * 0.8); ctx.lineTo(r * 0.8, r * 0.8);
        ctx.moveTo(r * 0.8, -r * 0.8); ctx.lineTo(-r * 0.8, r * 0.8);
        ctx.stroke();
        ctx.fillStyle = obj.color;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.78, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = obj.accent;
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.48, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = '#0284c7';
        ctx.beginPath();
        ctx.arc(0, 0, r * 0.18, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
    }

    // Darken slightly as it drops deep into the dark pit
    if (isFallingInPit && obj.fallProgress > 0.25) {
      ctx.fillStyle = `rgba(4, 4, 12, ${clamp((obj.fallProgress - 0.25) * 0.9, 0, 0.72)})`;
      ctx.beginPath();
      ctx.arc(0, 0, r * 1.4, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  // --- Cartoon Tom & Jerry Renderer ---
  function drawRunner(runner, isFallingInPit) {
    const r = runner.size;
    const stride = Math.sin(runner.runCycle);
    const bob = Math.abs(Math.cos(runner.runCycle)) * 2.2;
    const shakeX = runner.shake > 0 && !reducedMotion ? Math.sin(runner.shake * 36) * 3.5 * runner.shake : 0;

    ctx.save();
    ctx.translate(runner.x + shakeX, runner.y - (isFallingInPit ? 0 : bob));
    ctx.scale(runner.scale, runner.scale);

    if (!isFallingInPit) {
      ctx.fillStyle = 'rgba(15, 23, 42, 0.24)';
      ctx.beginPath();
      ctx.ellipse(2, r * 0.45 + bob, r * 1.05, r * 0.65, 0, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.save();
    ctx.rotate(runner.angle);

    if (runner.kind === 'jerry') {
      // --- JERRY (Nimble brown cartoon mouse) ---
      const tailWag = Math.sin(runner.runCycle * 1.4) * r * 0.45;
      ctx.strokeStyle = '#d98a5f';
      ctx.lineWidth = Math.max(2.2, r * 0.16);
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-r * 0.85, 0);
      ctx.quadraticCurveTo(-r * 1.45, tailWag, -r * 1.95, -tailWag * 0.65);
      ctx.stroke();

      // Scurrying little pink feet
      ctx.fillStyle = '#f5a998';
      ctx.beginPath();
      ctx.ellipse(-r * 0.35 + stride * r * 0.32, -r * 0.58, r * 0.28, r * 0.16, 0.3, 0, Math.PI * 2);
      ctx.ellipse(-r * 0.35 - stride * r * 0.32, r * 0.58, r * 0.28, r * 0.16, -0.3, 0, Math.PI * 2);
      ctx.ellipse(r * 0.32 - stride * r * 0.26, -r * 0.52, r * 0.24, r * 0.14, -0.2, 0, Math.PI * 2);
      ctx.ellipse(r * 0.32 + stride * r * 0.26, r * 0.52, r * 0.24, r * 0.14, 0.2, 0, Math.PI * 2);
      ctx.fill();

      // Warm brown body
      ctx.fillStyle = '#b96f2d';
      ctx.strokeStyle = '#3b1f09';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.ellipse(-r * 0.1, 0, r * 0.92, r * 0.66, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Tan snout highlight
      ctx.fillStyle = '#f0c58d';
      ctx.beginPath();
      ctx.ellipse(r * 0.52, 0, r * 0.52, r * 0.44, 0, 0, Math.PI * 2);
      ctx.fill();

      // Big round mouse ears with pink centers
      [-1, 1].forEach((side) => {
        ctx.fillStyle = '#b96f2d';
        ctx.strokeStyle = '#3b1f09';
        ctx.lineWidth = 1.8;
        ctx.beginPath();
        ctx.arc(r * 0.06, side * r * 0.68, r * 0.46, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = '#f9a8d4';
        ctx.beginPath();
        ctx.arc(r * 0.1, side * r * 0.68, r * 0.29, 0, Math.PI * 2);
        ctx.fill();
      });

      // Cartoon eyes (widen in panic!)
      const eyeSize = runner.panicking ? r * 0.25 : r * 0.2;
      [-1, 1].forEach((side) => {
        ctx.fillStyle = '#ffffff';
        ctx.strokeStyle = '#1e1b18';
        ctx.lineWidth = 1.3;
        ctx.beginPath();
        ctx.arc(r * 0.52, side * r * 0.24, eyeSize, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = '#111827';
        ctx.beginPath();
        ctx.arc(r * 0.56 + (runner.panicking ? -r * 0.06 : r * 0.04), side * r * 0.24, eyeSize * 0.48, 0, Math.PI * 2);
        ctx.fill();
      });

      // Shiny nose & whiskers
      ctx.fillStyle = '#1f1410';
      ctx.beginPath();
      ctx.arc(r * 1.02, 0, r * 0.17, 0, Math.PI * 2);
      ctx.fill();

      ctx.strokeStyle = '#3b1f09';
      ctx.lineWidth = 1.1;
      [-1, 1].forEach((side) => {
        ctx.beginPath();
        ctx.moveTo(r * 0.85, side * r * 0.16);
        ctx.lineTo(r * 1.12, side * r * 0.54);
        ctx.moveTo(r * 0.78, side * r * 0.22);
        ctx.lineTo(r * 0.92, side * r * 0.64);
        ctx.stroke();
      });
    } else {
      // --- TOM (Classic blue-grey tomcat with white paws, muzzle & tail tip) ---
      const tailWag = Math.sin(runner.runCycle * 1.15) * r * 0.52;
      ctx.strokeStyle = '#5c7399';
      ctx.lineWidth = Math.max(4, r * 0.22);
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(-r * 0.95, 0);
      ctx.quadraticCurveTo(-r * 1.55, tailWag, -r * 2.05, -tailWag * 0.55);
      ctx.stroke();

      ctx.fillStyle = '#f8fafc';
      ctx.beginPath();
      ctx.arc(-r * 2.05, -tailWag * 0.55, r * 0.17, 0, Math.PI * 2);
      ctx.fill();

      // Galloping white-tipped cartoon paws
      ctx.fillStyle = '#ffffff';
      ctx.strokeStyle = '#1e293b';
      ctx.lineWidth = 1.6;
      [
        [-r * 0.55 + stride * r * 0.42, -r * 0.62],
        [-r * 0.55 - stride * r * 0.42, r * 0.62],
        [r * 0.42 - stride * r * 0.42, -r * 0.58],
        [r * 0.42 + stride * r * 0.42, r * 0.58]
      ].forEach(([px, py]) => {
        ctx.beginPath();
        ctx.ellipse(px, py, r * 0.28, r * 0.17, 0, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      });

      // Sleek blue-grey cat torso
      ctx.fillStyle = '#60789e';
      ctx.strokeStyle = '#1e293b';
      ctx.lineWidth = 2.2;
      ctx.beginPath();
      ctx.ellipse(-r * 0.12, 0, r * 1.02, r * 0.68, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Light grey fur stripe
      ctx.fillStyle = '#cbd5e1';
      ctx.beginPath();
      ctx.ellipse(-r * 0.18, 0, r * 0.58, r * 0.34, 0, 0, Math.PI * 2);
      ctx.fill();

      // Cat head
      ctx.fillStyle = '#60789e';
      ctx.beginPath();
      ctx.arc(r * 0.56, 0, r * 0.58, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Pointed triangular cat ears
      const earBack = runner.panicking ? -r * 0.18 : 0;
      [-1, 1].forEach((side) => {
        ctx.fillStyle = '#60789e';
        ctx.beginPath();
        ctx.moveTo(r * 0.25, side * r * 0.38);
        ctx.lineTo(r * 0.16 + earBack, side * r * 0.98);
        ctx.lineTo(r * 0.68, side * r * 0.48);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = '#f9a8d4';
        ctx.beginPath();
        ctx.moveTo(r * 0.32, side * r * 0.45);
        ctx.lineTo(r * 0.24 + earBack, side * r * 0.84);
        ctx.lineTo(r * 0.58, side * r * 0.5);
        ctx.closePath();
        ctx.fill();
      });

      // White cartoon muzzle pads
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.ellipse(r * 0.88, -r * 0.18, r * 0.24, r * 0.22, 0, 0, Math.PI * 2);
      ctx.ellipse(r * 0.88, r * 0.18, r * 0.24, r * 0.22, 0, 0, Math.PI * 2);
      ctx.fill();

      // Bright yellow-green cartoon cat eyes
      const eyeR = runner.panicking ? r * 0.22 : r * 0.17;
      [-1, 1].forEach((side) => {
        ctx.fillStyle = '#fde047';
        ctx.strokeStyle = '#1e293b';
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(r * 0.66, side * r * 0.22, eyeR, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = '#0f172a';
        ctx.beginPath();
        ctx.ellipse(r * 0.68 + (runner.panicking ? -r * 0.05 : r * 0.04), side * r * 0.22, eyeR * 0.38, eyeR * 0.58, 0, 0, Math.PI * 2);
        ctx.fill();
      });

      // Nose & whiskers
      ctx.fillStyle = '#1e293b';
      ctx.beginPath();
      ctx.arc(r * 1.06, 0, r * 0.13, 0, Math.PI * 2);
      ctx.fill();

      ctx.strokeStyle = '#1e293b';
      ctx.lineWidth = 1.3;
      [-1, 1].forEach((side) => {
        ctx.beginPath();
        ctx.moveTo(r * 0.9, side * r * 0.18);
        ctx.lineTo(r * 1.18, side * r * 0.62);
        ctx.moveTo(r * 0.84, side * r * 0.26);
        ctx.lineTo(r * 0.96, side * r * 0.72);
        ctx.stroke();
      });
    }

    ctx.restore();

    // Unrotated name / panic badge right above Tom & Jerry
    if (!isFallingInPit) {
      const badgeY = -r * 1.32;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      const label = runner.panicking ? `${runner.name} !` : runner.name;
      ctx.font = '800 12px system-ui, "Noto Sans Devanagari", sans-serif';
      const w = ctx.measureText(label).width + 12;
      ctx.fillStyle = runner.panicking ? 'rgba(239, 68, 68, 0.94)' : 'rgba(15, 23, 42, 0.82)';
      ctx.beginPath();
      ctx.roundRect(-w / 2, badgeY - 9, w, 18, 9);
      ctx.fill();
      ctx.fillStyle = '#ffffff';
      ctx.fillText(label, 0, badgeY + 0.5);
    } else if (runner.fallProgress > 0.25) {
      ctx.fillStyle = `rgba(4, 4, 12, ${clamp((runner.fallProgress - 0.25) * 0.9, 0, 0.72)})`;
      ctx.beginPath();
      ctx.arc(0, 0, r * 1.5, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  function drawRunnerPointers() {
    for (const runner of state.runners) {
      if (runner.eaten || runner.falling) continue;
      const sx = (runner.x - state.camera.x) * state.camera.zoom + viewW / 2;
      const sy = (runner.y - state.camera.y) * state.camera.zoom + viewH / 2;
      if (sx > 30 && sx < viewW - 30 && sy > 30 && sy < viewH - 30) continue;

      const ang = Math.atan2(sy - viewH / 2, sx - viewW / 2);
      const pad = 34;
      const ix = clamp(sx, pad, viewW - pad);
      const iy = clamp(sy, pad, viewH - pad);

      ctx.save();
      ctx.translate(ix, iy);
      ctx.save();
      ctx.rotate(ang);
      ctx.fillStyle = runner.kind === 'jerry' ? '#f59e0b' : '#60a5fa';
      ctx.strokeStyle = '#111827';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(22, 0);
      ctx.lineTo(11, -7);
      ctx.lineTo(13, 0);
      ctx.lineTo(11, 7);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
      ctx.restore();

      ctx.fillStyle = 'rgba(15, 23, 42, 0.88)';
      ctx.strokeStyle = runner.kind === 'jerry' ? '#f59e0b' : '#60a5fa';
      ctx.lineWidth = 2.2;
      ctx.beginPath();
      ctx.arc(0, 0, 14, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
      ctx.font = '14px system-ui, sans-serif';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(runner.emoji, 0, 1);
      ctx.restore();
    }
  }

  function drawOffscreenFinder() {
    const pct = state.totalObjects > 0 ? state.eatenObjects / state.totalObjects : 0;
    if (pct < 0.85 || state.eatenObjects >= state.totalObjects) return;

    // Find closest remaining item
    let closest = null;
    let minDist = Infinity;
    for (const o of state.objects) {
      if (o.eaten || o.falling) continue;
      const d = Math.hypot(o.x - state.hole.x, o.y - state.hole.y);
      if (d < minDist) {
        minDist = d;
        closest = o;
      }
    }
    if (!closest) return;

    const sx = (closest.x - state.camera.x) * state.camera.zoom + viewW / 2;
    const sy = (closest.y - state.camera.y) * state.camera.zoom + viewH / 2;
    if (sx > 28 && sx < viewW - 28 && sy > 28 && sy < viewH - 28) return;

    const ang = Math.atan2(sy - viewH / 2, sx - viewW / 2);
    const pad = 28;
    const ix = clamp(sx, pad, viewW - pad);
    const iy = clamp(sy, pad, viewH - pad);

    ctx.save();
    ctx.translate(ix, iy);
    ctx.rotate(ang);
    ctx.fillStyle = '#fbbf24';
    ctx.strokeStyle = '#111827';
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(12, 0);
    ctx.lineTo(-9, -8);
    ctx.lineTo(-5, 0);
    ctx.lineTo(-9, 8);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.restore();
  }

  function render() {
    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Clear outer backdrop
    ctx.fillStyle = '#529b4d';
    ctx.fillRect(0, 0, viewW, viewH);

    // Camera transform
    const shakeX = state.camera.shake > 0 ? rand(-state.camera.shake, state.camera.shake) : 0;
    const shakeY = state.camera.shake > 0 ? rand(-state.camera.shake, state.camera.shake) : 0;

    ctx.save();
    ctx.translate(viewW / 2 + shakeX, viewH / 2 + shakeY);
    ctx.scale(state.camera.zoom, state.camera.zoom);
    ctx.translate(-state.camera.x, -state.camera.y);

    // 1. World ground
    drawGround();

    // 2. Shockwave rings on ground
    for (const ring of state.rings) {
      const t = ring.life / ring.maxLife;
      const rad = lerp(ring.startR, ring.endR, 1 - Math.pow(1 - t, 3));
      ctx.save();
      ctx.strokeStyle = ring.color;
      ctx.globalAlpha = 1 - t;
      ctx.lineWidth = 6 * (1 - t) + 1.5;
      ctx.beginPath();
      ctx.ellipse(ring.x, ring.y, rad, rad * 0.88, 0, 0, Math.PI * 2);
      ctx.stroke();
      ctx.restore();
    }

    // 3. Hole Dark Pit Interior
    const h = state.hole;
    drawHolePit(h);

    // 4. Falling objects CLIPPED inside the hole opening (authentic dropping-in illusion!)
    const rx = h.r * (1 + h.jelly * 0.16);
    const ry = h.r * 0.88 * (1 - h.jelly * 0.14);
    const fallingInside = [];
    const standing = [];
    for (const obj of state.objects) {
      if (obj.eaten) continue;
      if (obj.falling && obj.fallProgress >= 0.14) {
        fallingInside.push({ item: obj, isRunner: false });
      } else {
        standing.push({ item: obj, isRunner: false });
      }
    }
    for (const runner of state.runners) {
      if (runner.eaten) continue;
      if (runner.falling && runner.fallProgress >= 0.14) {
        fallingInside.push({ item: runner, isRunner: true });
      } else {
        standing.push({ item: runner, isRunner: true });
      }
    }

    if (fallingInside.length > 0) {
      ctx.save();
      ctx.beginPath();
      ctx.ellipse(h.x, h.y, rx * 1.01, ry * 1.01, 0, 0, Math.PI * 2);
      ctx.clip();
      for (const entry of fallingInside) {
        if (entry.isRunner) drawRunner(entry.item, true);
        else drawObject(entry.item, true);
      }
      ctx.restore();
    }

    // 5. Standing world objects + running Tom & Jerry sorted by Y for crisp 2.5D layering
    standing.sort((a, b) => a.item.y - b.item.y);
    for (const entry of standing) {
      if (entry.isRunner) drawRunner(entry.item, false);
      else drawObject(entry.item, false);
    }

    // 6. Hole Rim Highlight + THE TWO EXPRESSIVE EYES on top!
    drawHoleRimAndEyes(h);

    // 7. Particles
    for (const p of state.particles) {
      const alpha = 1 - p.life / p.maxLife;
      ctx.globalAlpha = alpha;
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;

    // 8. Floating Score / Hindi Yum Popups
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    for (const pop of state.popups) {
      const t = pop.life / pop.maxLife;
      ctx.globalAlpha = 1 - Math.pow(t, 2);
      const fontSize = Math.round((pop.big ? 24 : 17) / Math.max(0.65, state.camera.zoom));
      ctx.font = `800 ${fontSize}px system-ui, "Noto Sans Devanagari", sans-serif`;
      ctx.lineWidth = 4;
      ctx.strokeStyle = 'rgba(15, 23, 42, 0.85)';
      ctx.strokeText(pop.text, pop.x, pop.y);
      ctx.fillStyle = pop.color;
      ctx.fillText(pop.text, pop.x, pop.y);
    }
    ctx.globalAlpha = 1;

    ctx.restore();

    // 9. Offscreen finder arrows for Tom & Jerry and last remaining items
    drawRunnerPointers();
    drawOffscreenFinder();

    ctx.restore();
  }

  // --- Main RAF Loop ---
  let lastTime = performance.now();
  function frame(now) {
    const dt = Math.min(0.05, (now - lastTime) / 1000);
    lastTime = now;
    update(dt);
    render();
    requestAnimationFrame(frame);
  }

  // --- Input Listeners ---
  function updatePointerPos(e) {
    const rect = canvas.getBoundingClientRect();
    state.pointer.screenX = e.clientX - rect.left;
    state.pointer.screenY = e.clientY - rect.top;
    state.pointer.active = true;
    state.pointer.isTouch = e.pointerType === 'touch';
  }

  canvas.addEventListener('pointerdown', (e) => {
    sound.ensureContext();
    canvas.setPointerCapture(e.pointerId);
    state.pointer.down = true;
    updatePointerPos(e);
  });

  canvas.addEventListener('pointermove', (e) => {
    updatePointerPos(e);
  });

  canvas.addEventListener('pointerup', () => {
    state.pointer.down = false;
  });

  canvas.addEventListener('pointercancel', () => {
    state.pointer.down = false;
    state.pointer.active = false;
  });

  canvas.addEventListener('pointerleave', (e) => {
    if (!state.pointer.down && e.pointerType !== 'touch') {
      state.pointer.active = false;
    }
  });

  const KEY_MAP = {
    ArrowUp: 'up',
    KeyW: 'up',
    ArrowDown: 'down',
    KeyS: 'down',
    ArrowLeft: 'left',
    KeyA: 'left',
    ArrowRight: 'right',
    KeyD: 'right'
  };

  window.addEventListener('keydown', (e) => {
    if (e.code === 'KeyP' && state.running && !state.ended) {
      e.preventDefault();
      togglePause();
      return;
    }
    const dir = KEY_MAP[e.code];
    if (dir && state.running && !state.paused) {
      e.preventDefault();
      state.keys[dir] = true;
      sound.ensureContext();
    }
  });

  window.addEventListener('keyup', (e) => {
    const dir = KEY_MAP[e.code];
    if (dir) state.keys[dir] = false;
  });

  // --- Pause & UI Controls ---
  function togglePause() {
    if (!state.running || state.ended) return;
    if (state.paused) {
      state.paused = false;
      pauseIcon.textContent = '⏸️';
      if (pauseDialog.open) pauseDialog.close('resume');
      canvas.focus({ preventScroll: true });
    } else {
      state.paused = true;
      pauseIcon.textContent = '▶️';
      if (!pauseDialog.open) pauseDialog.showModal();
    }
  }

  btnSound.addEventListener('click', () => sound.toggle());
  btnPause.addEventListener('click', () => togglePause());
  btnRestart.addEventListener('click', () => {
    sound.ensureContext();
    resetGame(state.mode);
  });

  // --- Native Dialog Close Handlers (reset returnValue per Modern Web Guidance) ---
  startDialog.addEventListener('close', () => {
    const choice = startDialog.returnValue;
    startDialog.returnValue = '';
    const selected = startDialog.querySelector('input[name="game-mode"]:checked');
    const mode = selected ? selected.value : 'zen';
    if (choice === 'play' || !state.running) {
      sound.ensureContext();
      resetGame(mode);
    }
  });

  pauseDialog.addEventListener('close', () => {
    const choice = pauseDialog.returnValue;
    pauseDialog.returnValue = '';
    state.paused = false;
    pauseIcon.textContent = '⏸️';
    if (choice === 'restart') {
      resetGame(state.mode);
    } else if (choice === 'menu') {
      state.running = false;
      startBestEl.textContent = state.bestScore.toLocaleString('en-IN');
      startDialog.showModal();
    } else {
      canvas.focus({ preventScroll: true });
    }
  });

  resultDialog.addEventListener('close', () => {
    const choice = resultDialog.returnValue;
    resultDialog.returnValue = '';
    if (choice === 'menu') {
      startBestEl.textContent = state.bestScore.toLocaleString('en-IN');
      startDialog.showModal();
    } else {
      resetGame(state.mode);
    }
  });

  // --- Init ---
  startBestEl.textContent = state.bestScore.toLocaleString('en-IN');
  // Pre-populate a live preview world behind the start modal
  state.objects = createWorldObjects();
  state.totalObjects = state.objects.length;
  state.runners = createTomAndJerry(1000, 750);
  startDialog.showModal();
  requestAnimationFrame(frame);
})();
