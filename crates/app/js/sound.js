// The soundtrack: an original old-school hip-hop groove, synthesised live with WebAudio.
// No samples and no recordings, so nothing to license. Drum machine, warm bass, a sparse
// keys motif and vinyl crackle. Silent until the player turns it on; the game never needs it.
//
// Scenes: 'table' (the strategy map), 'street' (inside a city), 'world' (the atlas).

const BPM = { table: 88, street: 92, world: 80 };
const SWING = 0.12;
const LOOK = 0.12; // seconds scheduled ahead

// One bar of sixteenths per voice. k kick, s snare, h hat (o open), b bass note offsets, m motif.
const PATTERNS = {
  table: {
    k: 'x.....x...x.....',
    s: '....x.......x...',
    h: 'x.x.x.x.x.x.x.xo',
    bass: [0, null, null, null, null, null, -2, null, 0, null, null, 3, null, null, -2, null],
    motif: [[0, 7], [4, null], [8, 10], [12, null]],
    chords: [[0, 3, 7, 10], [-2, 2, 5, 9]],
    root: 41, // F2
  },
  street: {
    k: 'x..x..x...x..x..',
    s: '....x.......x..x',
    h: 'xxx.xxx.xxx.xxx.',
    bass: [0, null, 0, null, null, null, 3, null, 5, null, null, 3, null, 0, null, null],
    motif: [[2, 12], [6, 10], [10, 7], [14, null]],
    chords: [[0, 3, 7, 10], [5, 8, 12, 15]],
    root: 38, // D2
  },
  world: {
    k: 'x.......x.......',
    s: '....x.......x...',
    h: '..x...x...x...x.',
    bass: [0, null, null, null, null, null, null, null, -5, null, null, null, null, null, null, null],
    motif: [[0, 7], [8, 5]],
    chords: [[0, 4, 7, 11], [-3, 0, 4, 7]],
    root: 43, // G2
  },
};

let ctx = null;
let master = null;
let bus = null;
let crackle = null;
let noise = null;
let state = { on: false, volume: 0.5, scene: 'table' };
let step = 0;
let bar = 0;
let next = 0;
let timer = null;

const hz = (midi) => 440 * Math.pow(2, (midi - 69) / 12);

function setup() {
  if (ctx) return;
  ctx = new (window.AudioContext || window.webkitAudioContext)();
  master = ctx.createGain();
  master.gain.value = 0;
  const comp = ctx.createDynamicsCompressor();
  comp.threshold.value = -18;
  comp.ratio.value = 3;
  // A gentle low-pass keeps the whole mix warm, like an old tape.
  const warm = ctx.createBiquadFilter();
  warm.type = 'lowpass';
  warm.frequency.value = 7000;
  bus = ctx.createGain();
  bus.connect(warm).connect(comp).connect(master).connect(ctx.destination);
  const len = ctx.sampleRate;
  noise = ctx.createBuffer(1, len, ctx.sampleRate);
  const d = noise.getChannelData(0);
  for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
  crackle = makeCrackle();
}

function makeCrackle() {
  const len = ctx.sampleRate * 2;
  const buf = ctx.createBuffer(1, len, ctx.sampleRate);
  const d = buf.getChannelData(0);
  for (let i = 0; i < len; i++) {
    d[i] = (Math.random() < 0.0009 ? (Math.random() * 2 - 1) * 0.8 : 0) + (Math.random() * 2 - 1) * 0.012;
  }
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.loop = true;
  const hp = ctx.createBiquadFilter();
  hp.type = 'highpass';
  hp.frequency.value = 1200;
  const g = ctx.createGain();
  g.gain.value = 0.18;
  src.connect(hp).connect(g).connect(bus);
  src.start();
  return src;
}

function noiseHit(t, { freq, type, q = 1, dur, gain }) {
  const src = ctx.createBufferSource();
  src.buffer = noise;
  const f = ctx.createBiquadFilter();
  f.type = type;
  f.frequency.value = freq;
  f.Q.value = q;
  const g = ctx.createGain();
  g.gain.setValueAtTime(gain, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  src.connect(f).connect(g).connect(bus);
  src.start(t, Math.random() * 0.5, dur + 0.05);
}

function kick(t) {
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.frequency.setValueAtTime(130, t);
  o.frequency.exponentialRampToValueAtTime(42, t + 0.18);
  g.gain.setValueAtTime(0.95, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + 0.42);
  o.connect(g).connect(bus);
  o.start(t);
  o.stop(t + 0.45);
}

function snare(t) {
  noiseHit(t, { freq: 1800, type: 'bandpass', q: 0.8, dur: 0.2, gain: 0.5 });
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.type = 'triangle';
  o.frequency.setValueAtTime(220, t);
  o.frequency.exponentialRampToValueAtTime(160, t + 0.08);
  g.gain.setValueAtTime(0.25, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + 0.12);
  o.connect(g).connect(bus);
  o.start(t);
  o.stop(t + 0.15);
}

function hat(t, open) {
  noiseHit(t, { freq: 8000, type: 'highpass', dur: open ? 0.22 : 0.045, gain: open ? 0.13 : 0.1 });
}

function bass(t, midi, dur) {
  const o = ctx.createOscillator();
  const f = ctx.createBiquadFilter();
  const g = ctx.createGain();
  o.type = 'sawtooth';
  o.frequency.value = hz(midi);
  f.type = 'lowpass';
  f.frequency.setValueAtTime(520, t);
  f.frequency.exponentialRampToValueAtTime(180, t + dur);
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(0.42, t + 0.015);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(f).connect(g).connect(bus);
  o.start(t);
  o.stop(t + dur + 0.05);
}

// A soft electric-piano tone: two detuned sines and a quick bell partial.
function keys(t, midi, dur, gain = 0.07) {
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(gain, t + 0.01);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  g.connect(bus);
  for (const [mul, det, level] of [[1, -4, 1], [1, 4, 1], [3.01, 0, 0.18]]) {
    const o = ctx.createOscillator();
    const lg = ctx.createGain();
    o.frequency.value = hz(midi) * mul;
    o.detune.value = det;
    lg.gain.value = level;
    o.connect(lg).connect(g);
    o.start(t);
    o.stop(t + dur + 0.05);
  }
}

function schedule() {
  const p = PATTERNS[state.scene] ?? PATTERNS.table;
  const sixteenth = 60 / (BPM[state.scene] ?? 88) / 4;
  while (next < ctx.currentTime + LOOK) {
    const t = next + (step % 2 ? sixteenth * SWING : 0);
    if (p.k[step] === 'x') kick(t);
    if (p.s[step] === 'x') snare(t);
    if (p.h[step] === 'x' || p.h[step] === 'o') hat(t, p.h[step] === 'o');
    const chord = p.chords[bar % p.chords.length];
    const b = p.bass[step];
    if (b !== null && b !== undefined) bass(t, p.root + b + chord[0], sixteenth * 2.6);
    if (step === 0) for (const n of chord) keys(t, p.root + 24 + n, sixteenth * 14, 0.035);
    // The motif plays every other bar: room to breathe while the player reads.
    if (bar % 2 === 1) {
      for (const [at, n] of p.motif) if (at === step && n !== null) keys(t, p.root + 36 + n, sixteenth * 3);
    }
    next += sixteenth;
    step = (step + 1) % 16;
    if (step === 0) bar++;
  }
}

function fade(to, secs = 1.2) {
  const now = ctx.currentTime;
  master.gain.cancelScheduledValues(now);
  master.gain.setValueAtTime(master.gain.value, now);
  master.gain.linearRampToValueAtTime(to, now + secs);
}

/** Turn the music on or off and set its volume (0..1). Must first be called from a tap. */
export function setSound(on, volume) {
  state.on = !!on;
  state.volume = Math.min(Math.max(volume, 0), 1);
  if (!state.on && !ctx) return;
  setup();
  if (state.on) {
    ctx.resume();
    if (!timer) {
      next = ctx.currentTime + 0.1;
      step = 0;
      timer = setInterval(schedule, 25);
    }
    fade(state.volume * state.volume * 0.6);
  } else {
    fade(0, 0.5);
    setTimeout(() => {
      if (state.on) return;
      clearInterval(timer);
      timer = null;
      ctx.suspend();
    }, 600);
  }
}

/** Where the player is: the groove changes at the next bar. */
export function setScene(scene) {
  if (!PATTERNS[scene] || scene === state.scene) return;
  state.scene = scene;
}

/** A subtle cue for a real story moment. Never the only way something is shown. */
export function cue(kind) {
  if (!state.on || !ctx) return;
  const t = ctx.currentTime + 0.02;
  if (kind === 'story') {
    noiseHit(t, { freq: 900, type: 'bandpass', q: 2, dur: 0.5, gain: 0.08 });
    keys(t + 0.05, 74, 0.9, 0.05);
    keys(t + 0.2, 69, 1.1, 0.04);
  }
}
