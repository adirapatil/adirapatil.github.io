use mini_games_core::SoundCue;

pub const fn cue_name(cue: SoundCue) -> &'static str {
    match cue {
        SoundCue::Positive => "positive",
        SoundCue::Negative => "negative",
        SoundCue::TierUp => "tierUp",
        SoundCue::Dash => "dash",
        SoundCue::Special => "special",
    }
}

pub const AUDIO_BOOTSTRAP_JS: &str = r#"
(() => {
  if (window.__ARCADE_AUDIO__) {
    return;
  }
  let ctx = null;
  let muted = false;

  function ensureContext() {
    if (ctx) return ctx;
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return null;
    try {
      ctx = new AudioCtx();
      return ctx;
    } catch {
      return null;
    }
  }

  function playTone(c, startTime, startFreq, endFreq, duration, type, peakGain) {
    const osc = c.createOscillator();
    const gain = c.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(startFreq, startTime);
    osc.frequency.exponentialRampToValueAtTime(Math.max(40, endFreq), startTime + duration);

    gain.gain.setValueAtTime(0.0001, startTime);
    gain.gain.linearRampToValueAtTime(peakGain, startTime + Math.min(0.015, duration * 0.2));
    gain.gain.exponentialRampToValueAtTime(0.0001, startTime + duration);

    osc.connect(gain);
    gain.connect(c.destination);
    osc.start(startTime);
    osc.stop(startTime + duration + 0.01);
  }

  function unlock() {
    const c = ensureContext();
    if (c && c.state === 'suspended') {
      void c.resume().catch(() => {});
    }
  }

  function setMuted(nextMuted) {
    muted = Boolean(nextMuted);
  }

  function play(cue) {
    if (muted) return;
    const c = ensureContext();
    if (!c) return;
    if (c.state === 'suspended') {
      void c.resume().catch(() => {});
    }
    const now = c.currentTime;
    switch (cue) {
      case 'positive':
        playTone(c, now, 520, 780, 0.09, 'sine', 0.12);
        break;
      case 'negative':
        playTone(c, now, 220, 110, 0.18, 'sawtooth', 0.11);
        break;
      case 'tierUp':
        playTone(c, now, 440, 554, 0.1, 'triangle', 0.13);
        playTone(c, now + 0.08, 554, 659, 0.1, 'triangle', 0.13);
        playTone(c, now + 0.16, 659, 880, 0.16, 'triangle', 0.14);
        break;
      case 'dash':
        playTone(c, now, 320, 640, 0.12, 'sine', 0.1);
        break;
      case 'special':
        playTone(c, now, 587, 880, 0.11, 'triangle', 0.12);
        playTone(c, now + 0.09, 880, 1174, 0.15, 'sine', 0.12);
        break;
    }
  }

  window.__ARCADE_AUDIO__ = { unlock, setMuted, play };

  const gestureUnlock = () => unlock();
  window.addEventListener('pointerdown', gestureUnlock, { passive: true });
  window.addEventListener('keydown', gestureUnlock, { passive: true });
})();
"#;

pub fn init_audio_bridge(muted: bool) {
    let script = format!(
        "{AUDIO_BOOTSTRAP_JS}\nif (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.setMuted({});",
        if muted { "true" } else { "false" }
    );
    let _ = dioxus::document::eval(&script);
}

pub fn sync_audio_muted(muted: bool) {
    let script = format!(
        "if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.setMuted({});",
        if muted { "true" } else { "false" }
    );
    let _ = dioxus::document::eval(&script);
}

pub fn unlock_audio() {
    let _ = dioxus::document::eval(
        "if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.unlock();",
    );
}

pub fn play_sound_cue(cue: SoundCue) {
    let name = cue_name(cue);
    let script = format!("if (window.__ARCADE_AUDIO__) window.__ARCADE_AUDIO__.play('{name}');");
    let _ = dioxus::document::eval(&script);
}
