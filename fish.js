(() => {
  'use strict';

  // --- DOM References ---
  const canvas = document.getElementById('fish-canvas');
  const ctx = canvas.getContext('2d');

  const hudLevel = document.getElementById('hud-level');
  const hudXpText = document.getElementById('hud-xp-text');
  const hudXpFill = document.getElementById('hud-xp-fill');
  const hudPowerBox = document.querySelector('.power-box');
  const hudPowerText = document.getElementById('hud-power-text');
  const hudPowerFill = document.getElementById('hud-power-fill');
  const hudScore = document.getElementById('hud-score');
  const hudEaten = document.getElementById('hud-eaten');
  const levelToast = document.getElementById('level-toast');
  const controlsHint = document.getElementById('controls-hint');

  const btnSpeed = document.getElementById('btn-speed');
  const btnSound = document.getElementById('btn-sound');
  const soundIcon = document.getElementById('sound-icon');
  const btnPause = document.getElementById('btn-pause');
  const pauseIcon = document.getElementById('pause-icon');
  const btnRestart = document.getElementById('btn-restart');

  const startDialog = document.getElementById('start-dialog');
  const pauseDialog = document.getElementById('pause-dialog');
  const gameoverDialog = document.getElementById('gameover-dialog');

  const startBestLevelEl = document.getElementById('start-best-level');
  const startBestScoreEl = document.getElementById('start-best-score');
  const resLevelEl = document.getElementById('res-level');
  const resScoreEl = document.getElementById('res-score');
  const resEatenEl = document.getElementById('res-eaten');
  const resBestLevelEl = document.getElementById('res-best-level');

  // --- Fallback for <dialog closedby="any"> (Safari progressive enhancement) ---
  if (!('closedBy' in HTMLDialogElement.prototype)) {
    const isOutside = (e, dialog) => {
      const r = dialog.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    };
    for (const dialog of document.querySelectorAll('dialog[closedby="any"]')) {
      let pressedOutside = false;
      dialog.addEventListener('pointerdown', (e) => { pressedOutside = isOutside(e, dialog); });
      dialog.addEventListener('pointerup', (e) => { if (pressedOutside && isOutside(e, dialog)) dialog.close(); });
    }
  }

  // --- Reduced Motion Preference ---
  const reducedMotionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
  let reducedMotion = reducedMotionQuery.matches;
  reducedMotionQuery.addEventListener('change', (e) => { reducedMotion = e.matches; });

  // --- Constants & Species Roster (Levels 1..10) ---
  const WORLD_W = 2400;
  const WORLD_H = 1560;
  const TARGET_FISH_COUNT = 34;
  const STORAGE_KEY_LVL = 'fish_evo_best_level_v1';
  const STORAGE_KEY_SCORE = 'fish_evo_best_score_v1';

  const SPECIES = [
    { level: 1, name: 'सुनहरी मीनो', radius: 14, body: '#fde047', fin: '#f59e0b', stripe: '#fffbeb', style: 'minnow', speed: 66, points: 25 },
    { level: 2, name: 'नीली तितली मछली', radius: 20, body: '#38bdf8', fin: '#0284c7', stripe: '#0f172a', style: 'tang', speed: 74, points: 50 },
    { level: 3, name: 'पफ़र मछली', radius: 26, body: '#fb923c', fin: '#ea580c', stripe: '#fef3c7', style: 'puffer', speed: 68, points: 85 },
    { level: 4, name: 'मूंगा स्नैपर', radius: 33, body: '#d946ef', fin: '#a21caf', stripe: '#fbcfe8', style: 'snapper', speed: 82, points: 130 },
    { level: 5, name: 'तलवार मछली', radius: 41, body: '#0ea5e9', fin: '#0369a1', stripe: '#e0f2fe', style: 'sword', speed: 94, points: 190 },
    { level: 6, name: 'लाल बैराकुडा', radius: 50, body: '#ef4444', fin: '#991b1b', stripe: '#fecaca', style: 'barracuda', speed: 92, points: 260 },
    { level: 7, name: 'ग्रेट शार्क', radius: 61, body: '#64748b', fin: '#334155', stripe: '#e2e8f0', style: 'shark', speed: 96, points: 360 },
    { level: 8, name: 'ओर्का व्हेल', radius: 74, body: '#0f172a', fin: '#1e293b', stripe: '#ffffff', style: 'orca', speed: 92, points: 500 },
    { level: 9, name: 'सी ड्रैगन', radius: 87, body: '#10b981', fin: '#047857', stripe: '#fde047', style: 'dragon', speed: 96, points: 680 },
    { level: 10, name: 'महा-व्हेल बॉस', radius: 102, body: '#4f46e5', fin: '#312e81', stripe: '#fbbf24', style: 'whale', speed: 88, points: 1000 }
  ];

  const getSpecies = (lvl) => SPECIES[clamp(lvl - 1, 0, SPECIES.length - 1)];
  const xpRequiredForLevel = (lvl) => Math.round(5 + (lvl - 1) * 3.5);
  const playerRadiusForLevel = (lvl) => {
    // Medium starting size (26) scaling smoothly upward
    const base = [26, 32, 39, 47, 56, 66, 77, 89, 102, 116];
    if (lvl <= base.length) return base[lvl - 1];
    return 116 + (lvl - 10) * 10;
  };

  // --- Utilities ---
  const clamp = (v, min, max) => Math.max(min, Math.min(max, v));
  const lerp = (a, b, t) => a + (b - a) * t;
  const rand = (min, max) => min + Math.random() * (max - min);

  function loadBest(key, fallback) {
    try { return Number(localStorage.getItem(key)) || fallback; } catch { return fallback; }
  }
  function saveBest(key, val) {
    try {
      const prev = loadBest(key, 0);
      if (val > prev) { localStorage.setItem(key, String(val)); return val; }
      return prev;
    } catch { return val; }
  }

  // --- Underwater Procedural Audio ---
  class OceanAudio {
    constructor() {
      this.ctx = null;
      this.enabled = true;
    }

    ensure() {
      if (!this.enabled) return null;
      if (!this.ctx) {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (!AC) return null;
        this.ctx = new AC();
      }
      if (this.ctx.state === 'suspended') this.ctx.resume().catch(() => {});
      return this.ctx;
    }

    toggle() {
      this.enabled = !this.enabled;
      soundIcon.textContent = this.enabled ? '🔊' : '🔇';
      if (this.enabled) this.playChomp(1);
    }

    playChomp(level) {
      const ac = this.ensure();
      if (!ac) return;
      const now = ac.currentTime;
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      const base = Math.max(130, 390 - level * 26);
      osc.type = 'sine';
      osc.frequency.setValueAtTime(base * 0.7, now);
      osc.frequency.exponentialRampToValueAtTime(base * 1.75, now + 0.065);
      osc.frequency.exponentialRampToValueAtTime(base * 0.6, now + 0.16);
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.16, now + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.19);
    }

    playLevelUp() {
      const ac = this.ensure();
      if (!ac) return;
      const now = ac.currentTime;
      const notes = [440, 554.37, 659.25, 880];
      notes.forEach((f, i) => {
        const osc = ac.createOscillator();
        const gain = ac.createGain();
        osc.type = 'triangle';
        const t = now + i * 0.075;
        osc.frequency.setValueAtTime(f, t);
        gain.gain.setValueAtTime(0.001, t);
        gain.gain.linearRampToValueAtTime(0.15, t + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.001, t + 0.3);
        osc.connect(gain);
        gain.connect(ac.destination);
        osc.start(t);
        osc.stop(t + 0.32);
      });
    }

    playHurt() {
      const ac = this.ensure();
      if (!ac) return;
      const now = ac.currentTime;
      const osc = ac.createOscillator();
      const gain = ac.createGain();
      osc.type = 'sawtooth';
      osc.frequency.setValueAtTime(210, now);
      osc.frequency.exponentialRampToValueAtTime(75, now + 0.24);
      gain.gain.setValueAtTime(0.12, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.26);
      osc.connect(gain);
      gain.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 0.27);
    }
  }

  const audio = new OceanAudio();

  // --- Decorative Seabed Props ---
  const seaweeds = Array.from({ length: 34 }, (_, i) => ({
    x: 60 + (i / 34) * (WORLD_W - 120) + rand(-25, 25),
    h: rand(85, 195),
    w: rand(12, 22),
    hue: rand(130, 172),
    phase: rand(0, Math.PI * 2)
  }));

  const corals = Array.from({ length: 18 }, (_, i) => ({
    x: 90 + (i / 18) * (WORLD_W - 180) + rand(-40, 40),
    r: rand(26, 56),
    color: ['#fb7185', '#f472b6', '#fb923c', '#c084fc', '#facc15'][i % 5]
  }));

  const ambientBubbles = Array.from({ length: 48 }, () => ({
    x: rand(0, WORLD_W),
    y: rand(0, WORLD_H),
    r: rand(2.5, 8.5),
    vy: rand(22, 58),
    wobble: rand(0, Math.PI * 2)
  }));

  // --- State ---
  let viewW = 900;
  let viewH = 600;
  let dpr = Math.min(window.devicePixelRatio || 1, 2);

  const SPEED_PRESETS = [
    { key: 'slow', label: '🐢 स्लो', playerBase: 105, fishMult: 0.72, boostMult: 1.38 },
    { key: 'medium', label: '🐠 मीडियम', playerBase: 145, fishMult: 0.92, boostMult: 1.42 },
    { key: 'fast', label: '🚀 तेज़', playerBase: 205, fishMult: 1.22, boostMult: 1.48 }
  ];

  const state = {
    speedIndex: 1, // Default: 🐠 मीडियम
    running: false,
    paused: false,
    ended: false,
    score: 0,
    eaten: 0,
    bestLevel: loadBest(STORAGE_KEY_LVL, 1),
    bestScore: loadBest(STORAGE_KEY_SCORE, 0),
    time: 0,
    movedOnce: false,
    toastTimer: null,
    player: null,
    fishes: [],
    particles: [],
    popups: [],
    rings: [],
    cam: { x: WORLD_W / 2, y: WORLD_H / 2, zoom: 1, shake: 0 },
    ptr: { active: false, down: false, sx: 0, sy: 0, touch: false },
    keys: { up: false, down: false, left: false, right: false, boost: false }
  };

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

  function targetZoomForRadius(r) {
    const base = clamp(Math.min(viewW, viewH) / 680, 0.72, 1.18);
    const z = (1.14 / Math.pow(r / 26, 0.36)) * base;
    return clamp(z, 0.46, 1.32);
  }

  function showToast(text, duration = 2700) {
    levelToast.textContent = text;
    levelToast.hidden = false;
    clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => { levelToast.hidden = true; }, duration);
  }

  function spawnOceanFish(initialScatter = false) {
    const pLvl = state.player ? state.player.level : 1;
    const roll = Math.random();
    let lvl;
    if (roll < 0.34) {
      // Same level — big rewarding prey!
      lvl = clamp(pLvl, 1, 10);
    } else if (roll < 0.62) {
      // Slightly smaller easy snacks
      lvl = clamp(pLvl - (Math.random() < 0.65 ? 1 : 2), 1, 10);
    } else if (roll < 0.88) {
      // Bigger predator (+1 or +2)
      lvl = clamp(pLvl + (Math.random() < 0.65 ? 1 : 2), 2, 10);
    } else {
      // Rare ocean giant (+3 or Boss)
      lvl = clamp(pLvl + 3, 4, 10);
    }

    const spec = getSpecies(lvl);
    const px = state.player ? state.player.x : WORLD_W / 2;
    const py = state.player ? state.player.y : WORLD_H / 2;

    let x, y;
    const minSafeDist = lvl > pLvl ? 310 : 150;
    for (let attempt = 0; attempt < 20; attempt++) {
      if (initialScatter) {
        x = rand(100, WORLD_W - 100);
        y = rand(110, WORLD_H - 160);
      } else {
        // Spawn comfortably around viewport edges
        const fromLeft = Math.random() < 0.5;
        const halfW = viewW / (2 * state.cam.zoom) + 140;
        x = clamp(state.cam.x + (fromLeft ? -halfW : halfW) + rand(-180, 180), 90, WORLD_W - 90);
        y = rand(110, WORLD_H - 160);
      }
      if (Math.hypot(x - px, y - py) >= minSafeDist) break;
    }

    const dir = x < px ? 1 : -1;
    return {
      level: lvl,
      spec,
      radius: spec.radius,
      x,
      y,
      vx: dir * spec.speed * rand(0.75, 1.15),
      vy: rand(-22, 22),
      facing: dir,
      tilt: 0,
      swimPhase: rand(0, Math.PI * 2),
      turnTimer: rand(1.6, 4.2),
      mouthOpen: 0,
      panicking: false,
      chasing: false
    };
  }

  function resetGame() {
    state.running = true;
    state.paused = false;
    state.ended = false;
    state.score = 0;
    state.eaten = 0;
    state.movedOnce = false;
    state.particles = [];
    state.popups = [];
    state.rings = [];

    state.player = {
      x: WORLD_W / 2,
      y: WORLD_H * 0.48,
      vx: 0,
      vy: 0,
      facing: 1,
      tilt: 0,
      level: 1,
      xp: 0,
      xpNext: xpRequiredForLevel(1),
      radius: playerRadiusForLevel(1),
      targetRadius: playerRadiusForLevel(1),
      power: 75, // Dynamic Power (0..100): rises when eating/leveling, falls when boosting/swimming/bumping — fish NEVER dies!
      invuln: 1.2,
      swimPhase: 0,
      mouthOpen: 0,
      chompAnim: 0
    };

    state.cam.x = state.player.x;
    state.cam.y = state.player.y;
    state.cam.zoom = targetZoomForRadius(state.player.radius);
    state.cam.shake = 0;

    state.fishes = [];
    // Place 5 inviting Lv. 1 fish right near spawn so player levels up quickly!
    const spec1 = getSpecies(1);
    for (let i = 0; i < 5; i++) {
      const a = (i / 5) * Math.PI * 2 + 0.3;
      const d = rand(115, 205);
      const dir = Math.cos(a) >= 0 ? 1 : -1;
      state.fishes.push({
        level: 1,
        spec: spec1,
        radius: spec1.radius,
        x: state.player.x + Math.cos(a) * d,
        y: state.player.y + Math.sin(a) * d,
        vx: dir * spec1.speed * 0.8,
        vy: rand(-18, 18),
        facing: dir,
        tilt: 0,
        swimPhase: rand(0, Math.PI * 2),
        turnTimer: rand(1.6, 3.6),
        mouthOpen: 0,
        panicking: false,
        chasing: false
      });
    }
    for (let i = 5; i < TARGET_FISH_COUNT; i++) {
      state.fishes.push(spawnOceanFish(true));
    }

    pauseIcon.textContent = '⏸️';
    controlsHint.classList.remove('faded');
    levelToast.hidden = true;
    updateHud();
    canvas.focus({ preventScroll: true });
  }

  function updateHud() {
    const p = state.player;
    if (!p) return;
    hudLevel.textContent = `लेवल ${p.level}`;
    hudXpText.textContent = `${Math.floor(p.xp)} / ${p.xpNext}`;
    hudXpFill.style.inlineSize = `${clamp((p.xp / p.xpNext) * 100, 0, 100)}%`;

    const pctPower = Math.round(clamp(p.power, 0, 100));
    hudPowerText.textContent = `${pctPower}%`;
    hudPowerFill.style.inlineSize = `${pctPower}%`;
    if (hudPowerBox) hudPowerBox.classList.toggle('low', pctPower <= 25);

    hudScore.textContent = state.score.toLocaleString('en-IN');
    hudEaten.textContent = String(state.eaten);
  }

  function spawnBubbles(x, y, count, color = 'rgba(224, 242, 254, 0.85)') {
    const n = reducedMotion ? Math.min(3, count) : count;
    for (let i = 0; i < n; i++) {
      const a = Math.random() * Math.PI * 2;
      const spd = rand(35, 130);
      state.particles.push({
        x, y,
        vx: Math.cos(a) * spd,
        vy: Math.sin(a) * spd - 35,
        r: rand(2.5, 6.2),
        color,
        life: 0,
        maxLife: rand(0.35, 0.65)
      });
    }
  }

  function spawnPopup(x, y, text, color = '#fde047', big = false) {
    state.popups.push({ x, y, text, color, big, life: 0, maxLife: big ? 1.05 : 0.72 });
  }

  function triggerLevelUp() {
    const p = state.player;
    p.level++;
    p.xp -= p.xpNext;
    p.xpNext = xpRequiredForLevel(p.level);
    p.targetRadius = playerRadiusForLevel(p.level);
    p.invuln = Math.max(p.invuln, 1.4);
    p.power = 100; // Full Power boost on every Level Up!

    state.bestLevel = saveBest(STORAGE_KEY_LVL, p.level);
    audio.playLevelUp();

    state.rings.push({
      x: p.x, y: p.y,
      sr: p.radius * 0.8,
      er: p.radius * 2.8,
      color: '#fde047',
      life: 0,
      maxLife: 0.62
    });
    spawnBubbles(p.x, p.y, 18, '#fde047');

    const unlocked = getSpecies(p.level);
    const msg = p.level <= 10
      ? `🎉 लेवल ${p.level}! अब ${unlocked.name} (Lv.${p.level}) को भी खाओ!`
      : `👑 महा-लेवल ${p.level}! तुम समुद्र के बादशाह हो!`;
    showToast(msg, 3000);
    spawnPopup(p.x, p.y - p.radius * 1.35, `LEVEL UP! Lv.${p.level}`, '#fde047', true);
  }

  function endGame() {
    if (state.ended) return;
    state.ended = true;
    state.running = false;
    state.bestLevel = saveBest(STORAGE_KEY_LVL, state.player.level);
    state.bestScore = saveBest(STORAGE_KEY_SCORE, state.score);

    resLevelEl.textContent = `लेवल ${state.player.level}`;
    resScoreEl.textContent = state.score.toLocaleString('en-IN');
    resEatenEl.textContent = String(state.eaten);
    resBestLevelEl.textContent = `लेवल ${state.bestLevel}`;
    startBestLevelEl.textContent = `लेवल ${state.bestLevel}`;
    startBestScoreEl.textContent = state.bestScore.toLocaleString('en-IN');

    if (!gameoverDialog.open) gameoverDialog.showModal();
  }

  // --- Update Loop ---
  function update(dt) {
    state.time += dt;

    // Ambient bubbles always float gently
    for (const b of ambientBubbles) {
      b.y -= b.vy * dt * (reducedMotion ? 0.25 : 1);
      b.x += Math.sin(state.time * 1.8 + b.wobble) * 10 * dt;
      if (b.y < -20) {
        b.y = WORLD_H + 15;
        b.x = rand(0, WORLD_W);
      }
    }

    if (!state.running || state.paused || state.ended) return;

    const p = state.player;
    if (p.invuln > 0) p.invuln = Math.max(0, p.invuln - dt);
    if (p.chompAnim > 0) p.chompAnim = Math.max(0, p.chompAnim - dt * 5.2);

    // Smooth size growth
    p.radius = lerp(p.radius, p.targetRadius, 1 - Math.exp(-6.5 * dt));

    // Dynamic Power: goes DOWN while boosting or swimming slowly hungry, goes UP when eating & leveling!
    const wantsBoost = state.keys.boost || (state.ptr.down && !state.ptr.touch);
    const boosting = wantsBoost && p.power > 5;
    if (boosting) {
      p.power = Math.max(0, p.power - dt * 22);
    } else if (state.movedOnce) {
      // Gentle energy dip while swimming actively (floor at 12% so player feels power fluctuating without dying)
      if (p.power > 12) {
        p.power = Math.max(12, p.power - dt * 2.4);
      }
    }

    // Balanced speed preset (default: Medium) with smooth power scaling
    const preset = SPEED_PRESETS[state.speedIndex];
    const powerSpeedFactor = 0.86 + (p.power / 100) * 0.24; // 0.86x low power -> 1.10x full power
    const baseSpeed = (preset.playerBase + p.level * 5) * powerSpeedFactor * (boosting ? preset.boostMult : 1);
    let dx = (state.keys.right ? 1 : 0) - (state.keys.left ? 1 : 0);
    let dy = (state.keys.down ? 1 : 0) - (state.keys.up ? 1 : 0);

    if (dx || dy) {
      const l = Math.hypot(dx, dy);
      p.vx = lerp(p.vx, (dx / l) * baseSpeed, 1 - Math.exp(-9.5 * dt));
      p.vy = lerp(p.vy, (dy / l) * baseSpeed, 1 - Math.exp(-9.5 * dt));
      markMoved();
    } else if (state.ptr.active && (state.ptr.down || !state.ptr.touch)) {
      const wx = (state.ptr.sx - viewW / 2) / state.cam.zoom + state.cam.x;
      const wy = (state.ptr.sy - viewH / 2) / state.cam.zoom + state.cam.y;
      const rx = wx - p.x;
      const ry = wy - p.y;
      const dist = Math.hypot(rx, ry);
      if (dist > 10) {
        const f = clamp(dist / 84, 0.16, 1);
        p.vx = lerp(p.vx, (rx / dist) * baseSpeed * f, 1 - Math.exp(-9.5 * dt));
        p.vy = lerp(p.vy, (ry / dist) * baseSpeed * f, 1 - Math.exp(-9.5 * dt));
        if (dist > 16) markMoved();
      } else {
        p.vx *= Math.exp(-11 * dt);
        p.vy *= Math.exp(-11 * dt);
      }
    } else {
      p.vx *= Math.exp(-6.5 * dt);
      p.vy *= Math.exp(-6.5 * dt);
    }

    p.x = clamp(p.x + p.vx * dt, p.radius + 16, WORLD_W - p.radius - 16);
    p.y = clamp(p.y + p.vy * dt, p.radius + 24, WORLD_H - p.radius - 85);

    const pSpd = Math.hypot(p.vx, p.vy);
    if (Math.abs(p.vx) > 8) p.facing = p.vx >= 0 ? 1 : -1;
    const targetTilt = pSpd > 15 ? clamp((p.vy / (pSpd || 1)) * 0.42, -0.45, 0.45) : 0;
    p.tilt = lerp(p.tilt, targetTilt, 1 - Math.exp(-10 * dt));
    p.swimPhase += dt * (4.5 + pSpd * 0.045);

    if (boosting && !reducedMotion && Math.random() < 0.45) {
      state.particles.push({
        x: p.x - p.facing * p.radius * 1.15,
        y: p.y + rand(-p.radius * 0.3, p.radius * 0.3),
        vx: -p.vx * 0.25 + rand(-20, 20),
        vy: -30 + rand(-15, 15),
        r: rand(2.5, 5.5),
        color: 'rgba(186, 230, 253, 0.85)',
        life: 0,
        maxLife: 0.38
      });
    }

    // --- Fish AI, Eating & Collisions ---
    let nearEdibleAhead = false;

    for (let i = state.fishes.length - 1; i >= 0; i--) {
      const f = state.fishes[i];
      const fx = f.x - p.x;
      const fy = f.y - p.y;
      const dist = Math.hypot(fx, fy);
      const canEat = f.level <= p.level;
      const danger = f.level > p.level;

      if (canEat && dist < p.radius * 2.5 + f.radius) {
        nearEdibleAhead = true;
      }

      // Swim AI
      f.turnTimer -= dt;
      f.panicking = false;
      f.chasing = false;

      const fishBaseSpd = f.spec.speed * preset.fishMult;
      if (canEat && dist < p.radius * 3.4 + 100) {
        // Edible fish swims gently away
        f.panicking = true;
        const awayX = fx / (dist || 1);
        const awayY = fy / (dist || 1);
        const fleeSpd = fishBaseSpd * 1.12;
        f.vx = lerp(f.vx, awayX * fleeSpd, 1 - Math.exp(-4.5 * dt));
        f.vy = lerp(f.vy, awayY * fleeSpd, 1 - Math.exp(-4.5 * dt));
      } else if (danger && dist < f.radius * 2.8 + 150 && p.invuln <= 0) {
        // Bigger fish nudges slowly toward player (never lethal!)
        f.chasing = true;
        const toX = -fx / (dist || 1);
        const toY = -fy / (dist || 1);
        const huntSpd = Math.min(fishBaseSpd * 1.08, baseSpeed * 0.78);
        f.vx = lerp(f.vx, toX * huntSpd, 1 - Math.exp(-3.5 * dt));
        f.vy = lerp(f.vy, toY * huntSpd, 1 - Math.exp(-3.5 * dt));
      } else {
        if (f.turnTimer <= 0) {
          f.turnTimer = rand(2.2, 5.2);
          const dir = Math.random() < 0.25 ? -f.facing : f.facing;
          f.vx = dir * fishBaseSpd * rand(0.7, 1.05);
          f.vy = rand(-18, 18);
        }
      }

      // Soft world boundary turnaround
      if (f.x < 90) f.vx = Math.abs(f.vx) + 45;
      if (f.x > WORLD_W - 90) f.vx = -Math.abs(f.vx) - 45;
      if (f.y < 95) f.vy = Math.abs(f.vy) + 35;
      if (f.y > WORLD_H - 135) f.vy = -Math.abs(f.vy) - 35;

      f.x += f.vx * dt;
      f.y += f.vy * dt;

      if (Math.abs(f.vx) > 5) f.facing = f.vx >= 0 ? 1 : -1;
      const fSpd = Math.hypot(f.vx, f.vy);
      f.tilt = lerp(f.tilt, clamp((f.vy / (fSpd || 1)) * 0.35, -0.35, 0.35), 1 - Math.exp(-8 * dt));
      f.swimPhase += dt * (4 + fSpd * 0.04);
      f.mouthOpen = lerp(f.mouthOpen, f.chasing ? 0.9 : 0.1, 1 - Math.exp(-10 * dt));

      // Collision Check!
      const hitDist = p.radius * 0.82 + f.radius * 0.72;
      if (dist < hitDist) {
        if (canEat) {
          // CHOMP!! Eat the fish -> XP + Score + Power UP!
          state.fishes.splice(i, 1);
          state.eaten++;
          const xpGain = Math.max(1, Math.round(f.level * 1.35));
          const powerGain = Math.min(30, 12 + f.level * 3);
          state.score += f.spec.points;
          state.bestScore = saveBest(STORAGE_KEY_SCORE, state.score);
          p.xp += xpGain;
          p.power = Math.min(100, p.power + powerGain);
          p.chompAnim = 1;

          audio.playChomp(f.level);
          spawnBubbles(f.x, f.y, 7 + f.level, f.spec.body);
          spawnPopup(
            f.x,
            f.y - f.radius,
            `+${f.spec.points} • ⚡+${powerGain}`,
            f.level === p.level ? '#fde047' : '#86efac',
            f.level >= p.level
          );

          if (!reducedMotion && f.level >= p.level) {
            state.cam.shake = Math.min(6, 2 + f.level * 0.45);
          }

          while (p.xp >= p.xpNext) {
            triggerLevelUp();
          }
          continue;
        } else if (p.invuln <= 0) {
          // Bumped a bigger fish -> Power drops, gentle bounce, fish NEVER dies!
          const powerLoss = 22;
          p.power = Math.max(0, p.power - powerLoss);
          p.invuln = 1.6;
          audio.playHurt();
          spawnBubbles(p.x, p.y, 12, '#fca5a5');
          spawnPopup(p.x, p.y - p.radius, `⚡ पावर -${powerLoss}`, '#fca5a5', true);
          if (!reducedMotion) state.cam.shake = 5;

          const pushX = -fx / (dist || 1);
          const pushY = -fy / (dist || 1);
          p.vx = pushX * 195;
          p.vy = pushY * 195;
        }
      }
    }

    // Keep the ocean bustling with balanced fish
    while (state.fishes.length < TARGET_FISH_COUNT) {
      state.fishes.push(spawnOceanFish(false));
    }

    // Animate player mouth opening toward nearby food
    const targetMouth = p.chompAnim > 0.35 ? 0 : nearEdibleAhead ? 0.95 : 0.12;
    p.mouthOpen = lerp(p.mouthOpen, targetMouth, 1 - Math.exp(-16 * dt));

    // Particles, Popups & Rings
    for (let i = state.particles.length - 1; i >= 0; i--) {
      const pt = state.particles[i];
      pt.life += dt;
      if (pt.life >= pt.maxLife) state.particles.splice(i, 1);
      else {
        pt.x += pt.vx * dt;
        pt.y += pt.vy * dt;
        pt.vx *= Math.exp(-3.5 * dt);
        pt.vy *= Math.exp(-3.5 * dt);
      }
    }
    for (let i = state.popups.length - 1; i >= 0; i--) {
      const pop = state.popups[i];
      pop.life += dt;
      pop.y -= 34 * dt;
      if (pop.life >= pop.maxLife) state.popups.splice(i, 1);
    }
    for (let i = state.rings.length - 1; i >= 0; i--) {
      state.rings[i].life += dt;
      if (state.rings[i].life >= state.rings[i].maxLife) state.rings.splice(i, 1);
    }

    // Smooth camera follow & zoom out as fish grows
    state.cam.zoom = lerp(state.cam.zoom, targetZoomForRadius(p.radius), 1 - Math.exp(-3.2 * dt));
    const hw = viewW / (2 * state.cam.zoom);
    const hh = viewH / (2 * state.cam.zoom);
    const tx = hw * 2 >= WORLD_W ? WORLD_W / 2 : clamp(p.x, hw - 20, WORLD_W - hw + 20);
    const ty = hh * 2 >= WORLD_H ? WORLD_H / 2 : clamp(p.y, hh - 20, WORLD_H - hh + 20);
    state.cam.x = lerp(state.cam.x, tx, 1 - Math.exp(-8 * dt));
    state.cam.y = lerp(state.cam.y, ty, 1 - Math.exp(-8 * dt));
    if (state.cam.shake > 0) state.cam.shake = Math.max(0, state.cam.shake - dt * 28);

    updateHud();
  }

  function markMoved() {
    if (!state.movedOnce) {
      state.movedOnce = true;
      controlsHint.classList.add('faded');
    }
  }

  // --- Ocean & Fish Drawing ---
  function drawOceanBackground() {
    const grad = ctx.createLinearGradient(0, 0, 0, WORLD_H);
    grad.addColorStop(0, '#0ea5e9');
    grad.addColorStop(0.35, '#0369a1');
    grad.addColorStop(0.78, '#0c365c');
    grad.addColorStop(1, '#08203a');
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, WORLD_W, WORLD_H);

    // Sunbeams (god rays) streaming from surface
    ctx.save();
    for (let i = 0; i < 9; i++) {
      const sway = reducedMotion ? 0 : Math.sin(state.time * 0.45 + i * 1.1) * 35;
      const rx = 180 + i * 260 + sway;
      const rg = ctx.createLinearGradient(rx, 0, rx + 90, WORLD_H * 0.65);
      rg.addColorStop(0, 'rgba(224, 242, 254, 0.14)');
      rg.addColorStop(1, 'rgba(224, 242, 254, 0)');
      ctx.fillStyle = rg;
      ctx.beginPath();
      ctx.moveTo(rx - 45, 0);
      ctx.lineTo(rx + 45, 0);
      ctx.lineTo(rx + 185, WORLD_H * 0.68);
      ctx.lineTo(rx + 20, WORLD_H * 0.68);
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();

    // Gently swaying coral reefs along seabed
    for (const c of corals) {
      ctx.fillStyle = c.color;
      ctx.globalAlpha = 0.65;
      ctx.beginPath();
      ctx.arc(c.x, WORLD_H - 64, c.r, Math.PI, 0);
      ctx.arc(c.x - c.r * 0.65, WORLD_H - 58, c.r * 0.68, Math.PI, 0);
      ctx.arc(c.x + c.r * 0.65, WORLD_H - 58, c.r * 0.68, Math.PI, 0);
      ctx.fill();
    }
    ctx.globalAlpha = 1;

    // Swaying seaweeds
    for (const sw of seaweeds) {
      const sway = reducedMotion ? 0 : Math.sin(state.time * 1.6 + sw.phase) * 16;
      ctx.strokeStyle = `hsla(${sw.hue}, 62%, 38%, 0.72)`;
      ctx.lineWidth = sw.w;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(sw.x, WORLD_H - 50);
      ctx.quadraticCurveTo(sw.x + sway, WORLD_H - 50 - sw.h * 0.5, sw.x - sway * 0.6, WORLD_H - 50 - sw.h);
      ctx.stroke();
    }

    // Sandy Ocean Floor
    ctx.fillStyle = '#c8a97e';
    ctx.beginPath();
    ctx.moveTo(0, WORLD_H - 58);
    for (let x = 0; x <= WORLD_W; x += 120) {
      ctx.lineTo(x, WORLD_H - 58 + Math.sin(x * 0.01) * 14);
    }
    ctx.lineTo(WORLD_W, WORLD_H);
    ctx.lineTo(0, WORLD_H);
    ctx.closePath();
    ctx.fill();

    // Ambient air bubbles
    ctx.strokeStyle = 'rgba(224, 242, 254, 0.35)';
    ctx.fillStyle = 'rgba(224, 242, 254, 0.14)';
    ctx.lineWidth = 1.5;
    for (const b of ambientBubbles) {
      ctx.beginPath();
      ctx.arc(b.x, b.y, b.r, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    }
  }

  function drawFishEntity(entity, isPlayer) {
    const r = entity.radius;
    const wag = Math.sin(entity.swimPhase) * r * 0.28;
    const style = isPlayer ? 'player' : entity.spec.style;
    const bodyCol = isPlayer ? '#ff7a2f' : entity.spec.body;
    const finCol = isPlayer ? '#fbbf24' : entity.spec.fin;
    const stripeCol = isPlayer ? '#fff7ed' : entity.spec.stripe;

    ctx.save();
    ctx.translate(entity.x, entity.y);

    // Invulnerability blink shimmer for player
    if (isPlayer && entity.invuln > 0 && Math.floor(state.time * 14) % 2 === 0) {
      ctx.globalAlpha = 0.62;
    }

    ctx.save();
    ctx.scale(entity.facing, 1);
    ctx.rotate(entity.tilt * entity.facing);

    // Tail fin (animated sway!)
    ctx.fillStyle = finCol;
    ctx.strokeStyle = '#08203a';
    ctx.lineWidth = Math.max(1.8, r * 0.075);
    ctx.lineJoin = 'round';
    ctx.beginPath();
    ctx.moveTo(-r * 0.92, 0);
    ctx.lineTo(-r * 1.62, -r * 0.65 + wag);
    ctx.quadraticCurveTo(-r * 1.32, wag * 0.5, -r * 1.62, r * 0.65 + wag);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    // Top dorsal fin (extra dramatic on sharks, orcas & high-level player!)
    ctx.fillStyle = finCol;
    ctx.beginPath();
    if (style === 'shark' || style === 'orca' || style === 'barracuda') {
      ctx.moveTo(-r * 0.25, -r * 0.64);
      ctx.lineTo(-r * 0.12, -r * 1.34);
      ctx.quadraticCurveTo(r * 0.22, -r * 0.9, r * 0.35, -r * 0.6);
    } else {
      ctx.moveTo(-r * 0.45, -r * 0.56);
      ctx.quadraticCurveTo(0, -r * 1.12, r * 0.42, -r * 0.55);
    }
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    // Bottom pelvic fin
    ctx.beginPath();
    ctx.moveTo(-r * 0.25, r * 0.55);
    ctx.quadraticCurveTo(-r * 0.08, r * 0.96, r * 0.22, r * 0.56);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    // Swordfish spear bill!
    if (style === 'sword') {
      ctx.fillStyle = '#bae6fd';
      ctx.beginPath();
      ctx.moveTo(r * 0.95, -r * 0.12);
      ctx.lineTo(r * 1.85, 0);
      ctx.lineTo(r * 0.95, r * 0.12);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
    }

    // Main fish body (with animated chomp mouth wedge!)
    const mouthGap = clamp(entity.mouthOpen * 0.44, 0, 0.5);
    const bodyRx = style === 'puffer' ? r * 1.02 : style === 'whale' || style === 'shark' ? r * 1.34 : r * 1.18;
    const bodyRy = style === 'puffer' ? r * 0.95 : r * 0.74;

    ctx.fillStyle = bodyCol;
    ctx.beginPath();
    ctx.ellipse(0, 0, bodyRx, bodyRy, 0, mouthGap, Math.PI * 2 - mouthGap);
    ctx.lineTo(bodyRx * 0.34, 0);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();

    // Species stripes / belly highlight clipped to body
    ctx.save();
    ctx.beginPath();
    ctx.ellipse(0, 0, bodyRx * 0.96, bodyRy * 0.94, 0, mouthGap, Math.PI * 2 - mouthGap);
    ctx.lineTo(bodyRx * 0.34, 0);
    ctx.closePath();
    ctx.clip();

    if (style === 'orca' || style === 'shark' || style === 'whale') {
      ctx.fillStyle = stripeCol;
      ctx.beginPath();
      ctx.ellipse(r * 0.1, bodyRy * 0.62, bodyRx * 0.92, bodyRy * 0.48, 0, 0, Math.PI * 2);
      ctx.fill();
    } else if (isPlayer || style === 'tang' || style === 'barracuda') {
      ctx.fillStyle = stripeCol;
      ctx.globalAlpha = isPlayer ? 0.92 : 0.72;
      ctx.fillRect(-r * 0.36, -bodyRy, r * 0.24, bodyRy * 2);
      ctx.fillRect(r * 0.08, -bodyRy, r * 0.2, bodyRy * 2);
      ctx.globalAlpha = 1;
    } else {
      // Soft glossy dorsal sheen
      ctx.fillStyle = 'rgba(255, 255, 255, 0.22)';
      ctx.beginPath();
      ctx.ellipse(0, -bodyRy * 0.45, bodyRx * 0.78, bodyRy * 0.28, 0, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();

    // Pufferfish cute spikes
    if (style === 'puffer') {
      ctx.strokeStyle = '#9a3412';
      ctx.lineWidth = 2;
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * Math.PI * 2;
        ctx.beginPath();
        ctx.moveTo(Math.cos(a) * r * 0.95, Math.sin(a) * r * 0.9);
        ctx.lineTo(Math.cos(a) * r * 1.18, Math.sin(a) * r * 1.12);
        ctx.stroke();
      }
    }

    // Teeth inside open mouth for big predators & evolved Lv. 3+ player!
    if (mouthGap > 0.14 && (style === 'shark' || style === 'barracuda' || style === 'orca' || (isPlayer && entity.level >= 3))) {
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.moveTo(bodyRx * 0.78, -bodyRy * mouthGap * 0.72);
      ctx.lineTo(bodyRx * 0.68, -bodyRy * mouthGap * 0.2);
      ctx.lineTo(bodyRx * 0.58, -bodyRy * mouthGap * 0.56);
      ctx.closePath();
      ctx.fill();

      ctx.beginPath();
      ctx.moveTo(bodyRx * 0.78, bodyRy * mouthGap * 0.72);
      ctx.lineTo(bodyRx * 0.68, bodyRy * mouthGap * 0.2);
      ctx.lineTo(bodyRx * 0.58, bodyRy * mouthGap * 0.56);
      ctx.closePath();
      ctx.fill();
    }

    // Fluttering pectoral side fin
    const finFlap = Math.sin(entity.swimPhase * 1.2) * 0.25;
    ctx.save();
    ctx.translate(r * 0.05, r * 0.18);
    ctx.rotate(finFlap);
    ctx.fillStyle = finCol;
    ctx.beginPath();
    ctx.ellipse(-r * 0.14, r * 0.14, r * 0.34, r * 0.18, -0.45, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();
    ctx.restore();

    // Glossy cartoon eye!
    const eyeR = clamp(r * 0.22, 4.2, 16);
    const eyeX = bodyRx * 0.52;
    const eyeY = -bodyRy * 0.26;
    ctx.fillStyle = '#ffffff';
    ctx.strokeStyle = '#08203a';
    ctx.lineWidth = Math.max(1.4, eyeR * 0.18);
    ctx.beginPath();
    ctx.arc(eyeX, eyeY, eyeR, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();

    ctx.fillStyle = '#0f172a';
    ctx.beginPath();
    ctx.arc(eyeX + eyeR * 0.22, eyeY, eyeR * 0.5, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(eyeX + eyeR * 0.08, eyeY - eyeR * 0.22, eyeR * 0.22, 0, Math.PI * 2);
    ctx.fill();

    // Royal Ocean Crown for Lv. 5+ player!
    if (isPlayer && entity.level >= 5) {
      const cw = r * 0.42;
      const ch = r * 0.34;
      ctx.fillStyle = '#fde047';
      ctx.strokeStyle = '#854d0e';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(eyeX - cw * 0.6, -bodyRy * 0.92);
      ctx.lineTo(eyeX - cw * 0.45, -bodyRy * 0.92 - ch);
      ctx.lineTo(eyeX - cw * 0.1, -bodyRy * 0.92 - ch * 0.45);
      ctx.lineTo(eyeX + cw * 0.1, -bodyRy * 0.92 - ch * 1.1);
      ctx.lineTo(eyeX + cw * 0.35, -bodyRy * 0.92 - ch * 0.45);
      ctx.lineTo(eyeX + cw * 0.55, -bodyRy * 0.92 - ch * 0.9);
      ctx.lineTo(eyeX + cw * 0.6, -bodyRy * 0.92);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
    }

    ctx.restore();

    // --- Crisp Floating Level Badge (always unflipped & readable!) ---
    const pLvl = state.player ? state.player.level : 1;
    const badgeY = -r * 1.15 - 12;
    let label, bg, fg;

    if (isPlayer) {
      label = `आप • Lv.${entity.level} • ⚡${Math.round(entity.power ?? 75)}%`;
      bg = (entity.power ?? 75) <= 25 ? 'rgba(248, 113, 113, 0.95)' : 'rgba(250, 204, 21, 0.95)';
      fg = '#082f49';
    } else if (entity.level <= pLvl) {
      label = entity.level === pLvl ? `★ Lv.${entity.level}` : `Lv.${entity.level}`;
      bg = entity.level === pLvl ? 'rgba(34, 197, 94, 0.94)' : 'rgba(22, 163, 74, 0.85)';
      fg = '#ffffff';
    } else {
      label = `⚠️ Lv.${entity.level}`;
      bg = 'rgba(220, 38, 38, 0.92)';
      fg = '#ffffff';
    }

    const fontPx = Math.round(clamp(12 / Math.max(0.65, state.cam.zoom), 11, 20));
    ctx.font = `800 ${fontPx}px system-ui, "Noto Sans Devanagari", sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    const padX = fontPx * 0.55;
    const bw = ctx.measureText(label).width + padX * 2;
    const bh = fontPx * 1.55;

    ctx.fillStyle = bg;
    ctx.beginPath();
    ctx.roundRect(-bw / 2, badgeY - bh / 2, bw, bh, bh / 2);
    ctx.fill();

    ctx.fillStyle = fg;
    ctx.fillText(label, 0, badgeY + 0.5);

    ctx.restore();
  }

  function render() {
    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const sx = state.cam.shake > 0 ? rand(-state.cam.shake, state.cam.shake) : 0;
    const sy = state.cam.shake > 0 ? rand(-state.cam.shake, state.cam.shake) : 0;

    ctx.save();
    ctx.translate(viewW / 2 + sx, viewH / 2 + sy);
    ctx.scale(state.cam.zoom, state.cam.zoom);
    ctx.translate(-state.cam.x, -state.cam.y);

    drawOceanBackground();

    // Shockwave rings
    for (const ring of state.rings) {
      const t = ring.life / ring.maxLife;
      const rad = lerp(ring.sr, ring.er, 1 - Math.pow(1 - t, 3));
      ctx.save();
      ctx.strokeStyle = ring.color;
      ctx.globalAlpha = 1 - t;
      ctx.lineWidth = 6 * (1 - t) + 1.5;
      ctx.beginPath();
      ctx.arc(ring.x, ring.y, rad, 0, Math.PI * 2);
      ctx.stroke();
      ctx.restore();
    }

    // Draw ocean fish (smaller first, bigger predators on top)
    const sorted = state.fishes.slice().sort((a, b) => a.radius - b.radius);
    for (const f of sorted) {
      drawFishEntity(f, false);
    }

    // Draw Player Fish
    if (state.player) {
      drawFishEntity(state.player, true);
    }

    // Particles
    for (const pt of state.particles) {
      ctx.globalAlpha = 1 - pt.life / pt.maxLife;
      ctx.fillStyle = pt.color;
      ctx.beginPath();
      ctx.arc(pt.x, pt.y, pt.r, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;

    // Popups
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    for (const pop of state.popups) {
      const t = pop.life / pop.maxLife;
      ctx.globalAlpha = 1 - t * t;
      const fs = Math.round((pop.big ? 22 : 16) / Math.max(0.65, state.cam.zoom));
      ctx.font = `800 ${fs}px system-ui, "Noto Sans Devanagari", sans-serif`;
      ctx.lineWidth = 4;
      ctx.strokeStyle = 'rgba(7, 24, 48, 0.85)';
      ctx.strokeText(pop.text, pop.x, pop.y);
      ctx.fillStyle = pop.color;
      ctx.fillText(pop.text, pop.x, pop.y);
    }
    ctx.globalAlpha = 1;

    ctx.restore();
    ctx.restore();
  }

  // --- Loop ---
  let lastNow = performance.now();
  function frame(now) {
    const dt = Math.min(0.05, (now - lastNow) / 1000);
    lastNow = now;
    update(dt);
    render();
    requestAnimationFrame(frame);
  }

  // --- Input Listeners ---
  function updatePtr(e) {
    const rect = canvas.getBoundingClientRect();
    state.ptr.sx = e.clientX - rect.left;
    state.ptr.sy = e.clientY - rect.top;
    state.ptr.active = true;
    state.ptr.touch = e.pointerType === 'touch';
  }

  canvas.addEventListener('pointerdown', (e) => {
    audio.ensure();
    canvas.setPointerCapture(e.pointerId);
    state.ptr.down = true;
    updatePtr(e);
  });
  canvas.addEventListener('pointermove', (e) => updatePtr(e));
  canvas.addEventListener('pointerup', () => { state.ptr.down = false; });
  canvas.addEventListener('pointercancel', () => { state.ptr.down = false; state.ptr.active = false; });
  canvas.addEventListener('pointerleave', (e) => { if (!state.ptr.down && e.pointerType !== 'touch') state.ptr.active = false; });

  const KEY_MAP = {
    ArrowUp: 'up', KeyW: 'up',
    ArrowDown: 'down', KeyS: 'down',
    ArrowLeft: 'left', KeyA: 'left',
    ArrowRight: 'right', KeyD: 'right',
    Space: 'boost', ShiftLeft: 'boost', ShiftRight: 'boost'
  };

  window.addEventListener('keydown', (e) => {
    if (e.code === 'KeyP' && state.running && !state.ended) {
      e.preventDefault();
      togglePause();
      return;
    }
    const k = KEY_MAP[e.code];
    if (k && state.running && !state.paused) {
      e.preventDefault();
      state.keys[k] = true;
      audio.ensure();
    }
  });
  window.addEventListener('keyup', (e) => {
    const k = KEY_MAP[e.code];
    if (k) state.keys[k] = false;
  });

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

  btnSpeed.addEventListener('click', () => {
    state.speedIndex = (state.speedIndex + 1) % SPEED_PRESETS.length;
    const preset = SPEED_PRESETS[state.speedIndex];
    btnSpeed.textContent = preset.label;
    showToast(`स्पीड: ${preset.label}`, 1400);
    canvas.focus({ preventScroll: true });
  });
  btnSound.addEventListener('click', () => audio.toggle());
  btnPause.addEventListener('click', () => togglePause());
  btnRestart.addEventListener('click', () => { audio.ensure(); resetGame(); });

  startDialog.addEventListener('close', () => {
    startDialog.returnValue = '';
    audio.ensure();
    resetGame();
  });

  pauseDialog.addEventListener('close', () => {
    const choice = pauseDialog.returnValue;
    pauseDialog.returnValue = '';
    state.paused = false;
    pauseIcon.textContent = '⏸️';
    if (choice === 'restart') resetGame();
    else canvas.focus({ preventScroll: true });
  });

  gameoverDialog.addEventListener('close', () => {
    gameoverDialog.returnValue = '';
    resetGame();
  });

  // --- Init ---
  startBestLevelEl.textContent = `लेवल ${state.bestLevel}`;
  startBestScoreEl.textContent = state.bestScore.toLocaleString('en-IN');

  // Pre-populate live ocean backdrop behind start modal
  state.player = {
    x: WORLD_W / 2, y: WORLD_H * 0.48, vx: 0, vy: 0, facing: 1, tilt: 0,
    level: 1, xp: 0, xpNext: xpRequiredForLevel(1), radius: 26, targetRadius: 26,
    power: 75, invuln: 0, swimPhase: 0, mouthOpen: 0.2, chompAnim: 0
  };
  for (let i = 0; i < TARGET_FISH_COUNT; i++) {
    state.fishes.push(spawnOceanFish(true));
  }
  startDialog.showModal();
  requestAnimationFrame(frame);
})();
