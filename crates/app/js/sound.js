// The soundtrack: an original old-school hip-hop groove, played live with WebAudio.
// Drums, upright bass, piano and vinyl are short public-domain recordings (public/sound/LICENSE.txt),
// fetched only once the player turns the sound on. Every voice also has a synthesised version, used
// until its recording is ready or when it can't be loaded. The game never needs sound.
//
// Scenes: 'table' (the strategy map), 'street' (inside a city), 'world' (the atlas).
// Places add a quiet ambience under the music: street, store, precinct, laundromat.
// Eras change the palette: early electro, then harder boom-bap, then darker and slower.

const BPM = { table: 88, street: 92, world: 80 };
const SWING = 0.12;
const LOOK = 0.12; // seconds scheduled ahead

// One bar of sixteenths per voice. k kick, s snare (g a ghost note), h hat (o open), bass note
// offsets, motif.
const PATTERNS = {
  table: {
    k: 'x.....x...x.....',
    s: '....x..g.g..x...',
    h: 'x.x.x.x.x.x.x.xo',
    bass: [0, null, null, null, null, null, -2, null, 0, null, null, 3, null, null, -2, null],
    motif: [[0, 7], [4, null], [8, 10], [12, null]],
    chords: [[0, 3, 7, 10], [-2, 2, 5, 9]],
    root: 41, // F2
  },
  street: {
    k: 'x..x..x...x..x..',
    s: '....x..g.g..x..g',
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

// The palette of each era: tempo shift, swing, busier hats, claps, scratches, darker chords, how
// strong the ghost notes are, and which drums: 'electro' (an 808 and a sharp snare) or 'dusty'.
const ERAS = {
  Vacuum: { bpm: 6, swing: 0.04, hats: false, clap: true, scratch: 0, dark: 0, ghost: 0.0, kit: 'electro' },
  WhiteWave: { bpm: 8, swing: 0.06, hats: true, clap: true, scratch: 0.05, dark: 0, ghost: 0.12, kit: 'electro' },
  Crackdown: { bpm: 0, swing: 0.12, hats: false, clap: false, scratch: 0.1, dark: 0, ghost: 0.22, kit: 'dusty' },
  Wars: { bpm: -2, swing: 0.16, hats: false, clap: false, scratch: 0.18, dark: -1, ghost: 0.3, kit: 'dusty' },
  Reckoning: { bpm: -6, swing: 0.14, hats: false, clap: false, scratch: 0.08, dark: -1, ghost: 0.26, kit: 'dusty' },
  Millennium: { bpm: -2, swing: 0.1, hats: true, clap: false, scratch: 0.04, dark: 0, ghost: 0.18, kit: 'electro' },
};

// Recordings, and the note each pitched one was played at.
const KITS = {
  electro: { kick: 'kick-808', snare: 'snare-crack' },
  dusty: { kick: 'kick-dusty', snare: 'snare-fat' },
};
const BASS = 36;
const PIANO = [['piano-f4', 65], ['piano-cs5', 73], ['piano-a5', 81]];
const FILES = ['kick-808', 'kick-dusty', 'snare-crack', 'snare-fat', 'hat', 'hat-open', 'bass-c2',
  'piano-f4', 'piano-cs5', 'piano-a5', 'hiss', 'scratch', 'backspin'];

const samples = {};
let loading = false;
let ctx = null;
let master = null;
let bus = null;
let musicGain = null;
let ambGain = null;
let ambBus = null;
let amb = null;
let era = ERAS.Vacuum;
let place = '';
let crackle = null;
let noise = null;
let state = { on: false, music: 0.5, ambience: 0.5, scene: 'table' };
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
  musicGain = ctx.createGain();
  ambGain = ctx.createGain();
  ambBus = ctx.createGain();
  master.connect(ctx.destination);
  bus.connect(warm).connect(comp).connect(musicGain).connect(master);
  ambBus.connect(ambGain).connect(master);
  const len = ctx.sampleRate;
  noise = ctx.createBuffer(1, len, ctx.sampleRate);
  const d = noise.getChannelData(0);
  for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
  crackle = makeCrackle();
  // A hidden tab stays silent and does no work.
  document.addEventListener('visibilitychange', () => {
    if (!state.on) return;
    if (document.hidden) {
      clearInterval(timer);
      timer = null;
      ctx.suspend();
    } else {
      ctx.resume();
      run();
    }
  });
}

// Fetches the recordings one after another, drums first. A failure leaves the synthesised voice in
// place and is tried again the next time the sound is turned on.
async function loadKit() {
  if (loading || navigator.connection?.saveData) return;
  loading = true;
  for (const name of FILES) {
    if (samples[name]) continue;
    try {
      const res = await fetch(`/sound/${name}.wav`);
      if (!res.ok) continue;
      const raw = await res.arrayBuffer();
      samples[name] = await new Promise((ok, no) => { ctx.decodeAudioData(raw, ok, no); });
      if (name === 'hiss') swapCrackle();
    } catch { /* the synthesised voice stays */ }
  }
  loading = false;
}

// Plays a recording if it is there; says whether it was.
function play(name, t, { gain, rate = 1, dur, freq, attack = 0 }) {
  const buf = samples[name];
  if (!buf) return false;
  const src = ctx.createBufferSource();
  src.buffer = buf;
  src.playbackRate.value = rate;
  const g = ctx.createGain();
  if (attack) {
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(gain, t + attack);
  } else g.gain.setValueAtTime(gain, t);
  if (dur) g.gain.setTargetAtTime(0.0001, t + dur * 0.7, dur * 0.12);
  let out = src;
  if (freq) {
    const f = ctx.createBiquadFilter();
    f.type = 'lowpass';
    f.frequency.value = freq;
    out = src.connect(f);
  }
  out.connect(g).connect(bus);
  src.start(t);
  if (dur) src.stop(t + dur * 1.5);
  return true;
}

// The real record noise takes over from the made-up one.
function swapCrackle() {
  const src = ctx.createBufferSource();
  src.buffer = samples.hiss;
  src.loop = true;
  const g = ctx.createGain();
  g.gain.value = 0.05;
  src.connect(g).connect(bus);
  src.start();
  crackle.stop();
  crackle = src;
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

function noiseHit(t, { freq, type, q = 1, dur, gain, out = bus }) {
  const src = ctx.createBufferSource();
  src.buffer = noise;
  const f = ctx.createBiquadFilter();
  f.type = type;
  f.frequency.value = freq;
  f.Q.value = q;
  const g = ctx.createGain();
  g.gain.setValueAtTime(gain, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  src.connect(f).connect(g).connect(out);
  src.start(t, Math.random() * 0.5, dur + 0.05);
}

// A turntable scratch: a noise burst whose pitch is dragged back and forth.
function scratch(t, len) {
  if (play('scratch', t, { gain: 0.3, rate: 0.95 + Math.random() * 0.15 })) return;
  const src = ctx.createBufferSource();
  src.buffer = noise;
  const f = ctx.createBiquadFilter();
  f.type = 'bandpass';
  f.Q.value = 6;
  f.frequency.setValueAtTime(500, t);
  f.frequency.exponentialRampToValueAtTime(2400, t + len * 0.45);
  f.frequency.exponentialRampToValueAtTime(400, t + len);
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(0.32, t + 0.02);
  g.gain.setValueAtTime(0.32, t + len * 0.5);
  g.gain.exponentialRampToValueAtTime(0.0001, t + len);
  src.connect(f).connect(g).connect(bus);
  src.start(t, Math.random() * 0.5, len + 0.05);
}

function kick(t, vel = 1) {
  if (play(KITS[era.kit].kick, t, { gain: 0.6 * vel })) return;
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.frequency.setValueAtTime(130, t);
  o.frequency.exponentialRampToValueAtTime(42, t + 0.18);
  g.gain.setValueAtTime(0.95 * vel, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + 0.42);
  o.connect(g).connect(bus);
  o.start(t);
  o.stop(t + 0.45);
}

function snare(t, vel = 1) {
  // A ghost note is the same drum, barely touched: quieter and duller.
  if (play(KITS[era.kit].snare, t, { gain: 0.4 * vel, freq: vel < 0.6 ? 2600 : 0 })) return;
  noiseHit(t, { freq: 1800, type: 'bandpass', q: 0.8, dur: 0.2, gain: 0.5 * vel });
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.type = 'triangle';
  o.frequency.setValueAtTime(220, t);
  o.frequency.exponentialRampToValueAtTime(160, t + 0.08);
  g.gain.setValueAtTime(0.25 * vel, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + 0.12);
  o.connect(g).connect(bus);
  o.start(t);
  o.stop(t + 0.15);
}

function hat(t, open, vel = 1) {
  if (play(open ? 'hat-open' : 'hat', t, { gain: (open ? 0.12 : 0.2) * vel })) return;
  noiseHit(t, { freq: 8000, type: 'highpass', dur: open ? 0.22 : 0.045, gain: (open ? 0.13 : 0.1) * vel });
}

function bass(t, midi, dur) {
  if (play('bass-c2', t, { gain: 0.26, rate: hz(midi) / hz(BASS), dur, freq: 900, attack: 0.004 })) return;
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

// An old upright piano. Without it, a soft electric-piano tone: two detuned sines and a quick
// bell partial.
function keys(t, midi, dur, gain = 0.07) {
  const [name, at] = PIANO.reduce((a, b) => (Math.abs(b[1] - midi) < Math.abs(a[1] - midi) ? b : a));
  if (play(name, t, { gain: gain * 2.2, rate: hz(midi) / hz(at), dur, freq: 2400 })) return;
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

function run() {
  if (timer) return;
  next = Math.max(next, ctx.currentTime + 0.1);
  timer = setInterval(schedule, 25);
}

function schedule() {
  // After a stall, pick the beat up again instead of playing everything that was missed at once.
  if (next < ctx.currentTime - 0.2) next = ctx.currentTime + 0.05;
  const p = PATTERNS[state.scene] ?? PATTERNS.table;
  const sixteenth = 60 / ((BPM[state.scene] ?? 88) + era.bpm) / 4;
  while (next < ctx.currentTime + LOOK) {
    const t = next + (step % 2 ? sixteenth * (era.swing ?? SWING) : 0);
    // Hands, not a machine: hits land a few milliseconds late, never early, and vary in weight.
    const loose = () => t + Math.random() * 0.006;
    const weight = 0.92 + Math.random() * 0.08;
    // The last bar of four turns the beat around with a pick-up kick.
    const turn = bar % 4 === 3;
    if (p.k[step] === 'x') kick(t, step === 0 ? 1 : 0.9 * weight);
    else if (turn && step === 13 && era.ghost) kick(t, 0.55);
    if (p.s[step] === 'x') {
      snare(loose(), weight);
      if (era.clap) noiseHit(t + 0.012, { freq: 1200, type: 'bandpass', q: 1.4, dur: 0.12, gain: 0.2 });
    } else if (p.s[step] === 'g' && era.ghost) snare(loose(), era.ghost * (0.8 + Math.random() * 0.4));
    const h = p.h[step];
    if (h === 'x' || h === 'o') hat(loose(), h === 'o', (step % 4 === 0 ? 1 : 0.7) * weight);
    else if (era.hats && step % 2 === 1) hat(loose(), false, 0.45);
    if (step === 14 && turn && Math.random() < era.scratch * 4) scratch(t, sixteenth * 2);
    // Once in a long while, the record is spun back before the loop starts over.
    if (step === 12 && bar % 16 === 15 && Math.random() < era.scratch * 3) {
      play('backspin', t, { gain: 0.16 });
    }
    const chord = p.chords[bar % p.chords.length].map((n) => n + era.dark);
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

/** Sound on or off, music and ambience levels (0..1). Must first be called from a tap. */
export function setSound(on, music, ambience) {
  state.on = !!on;
  state.music = Math.min(Math.max(music, 0), 1);
  state.ambience = Math.min(Math.max(ambience ?? music, 0), 1);
  if (!state.on && !ctx) return;
  setup();
  const now = ctx.currentTime;
  musicGain.gain.setTargetAtTime(state.music * state.music * 0.6, now, 0.2);
  ambGain.gain.setTargetAtTime(state.ambience * state.ambience * 0.9, now, 0.2);
  if (state.on) {
    ctx.resume();
    loadKit();
    if (!timer) {
      step = 0;
      run();
    }
    fade(1);
    startAmbience();
  } else {
    fade(0, 0.5);
    setTimeout(() => {
      if (state.on) return;
      clearInterval(timer);
      timer = null;
      stopAmbience();
      ctx.suspend();
    }, 600);
  }
}

/** The era of the campaign: the palette shifts at the next bar. */
export function setEra(name) {
  era = ERAS[name] ?? ERAS.Vacuum;
}

/** Where the player stands: '' (the map), street, store, precinct or suds. */
export function setPlace(name) {
  if (name === place) return;
  place = name;
  if (state.on && ctx) startAmbience();
}

// A continuous bed for the place, plus a few sounds now and then. Quiet by design.
function startAmbience() {
  stopAmbience();
  if (!place) return;
  const nodes = [];
  const loop = (gain, freq, type = 'lowpass') => {
    const src = ctx.createBufferSource();
    src.buffer = noise;
    src.loop = true;
    const f = ctx.createBiquadFilter();
    f.type = type;
    f.frequency.value = freq;
    const g = ctx.createGain();
    g.gain.value = gain;
    src.connect(f).connect(g).connect(ambBus);
    src.start();
    nodes.push(src);
    return g;
  };
  const hum = (hzv, gain, type = 'sine') => {
    const o = ctx.createOscillator();
    o.type = type;
    o.frequency.value = hzv;
    const g = ctx.createGain();
    g.gain.value = gain;
    o.connect(g).connect(ambBus);
    o.start();
    nodes.push(o);
  };
  const tone = (t, f, dur, gain, type = 'sine') => {
    const o = ctx.createOscillator();
    o.type = type;
    o.frequency.value = f;
    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(gain, t + 0.01);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(g).connect(ambBus);
    o.start(t);
    o.stop(t + dur + 0.05);
  };
  let events = () => {};
  if (place === 'street') {
    loop(0.35, 320);
    events = (t) => {
      if (Math.random() < 0.5) {
        tone(t, 392, 0.28, 0.05, 'square');
        tone(t, 494, 0.28, 0.04, 'square');
      } else {
        const o = ctx.createOscillator();
        const g = ctx.createGain();
        o.frequency.setValueAtTime(700, t);
        o.frequency.linearRampToValueAtTime(1000, t + 1.2);
        o.frequency.linearRampToValueAtTime(700, t + 2.4);
        g.gain.setValueAtTime(0.0001, t);
        g.gain.exponentialRampToValueAtTime(0.025, t + 0.6);
        g.gain.exponentialRampToValueAtTime(0.0001, t + 2.6);
        o.connect(g).connect(ambBus);
        o.start(t);
        o.stop(t + 2.7);
      }
    };
  } else if (place === 'store') {
    hum(60, 0.03);
    hum(120, 0.015);
    loop(0.05, 900);
    events = (t) => { tone(t, 1318, 0.9, 0.05); tone(t + 0.22, 1046, 1.2, 0.05); };
  } else if (place === 'precinct') {
    hum(120, 0.012, 'sawtooth');
    loop(0.04, 700);
    events = (t) => {
      if (Math.random() < 0.7) noiseHit(t, { freq: 1600, type: 'bandpass', q: 3, dur: 0.5, gain: 0.08, out: ambBus });
      else for (let i = 0; i < 4; i++) { tone(t + i * 0.05, i % 2 ? 480 : 440, 0.05, 0.03); }
    };
  } else if (place === 'suds') {
    const g = loop(0.12, 260);
    const lfo = ctx.createOscillator();
    const depth = ctx.createGain();
    lfo.frequency.value = 0.5;
    depth.gain.value = 0.08;
    lfo.connect(depth).connect(g.gain);
    lfo.start();
    nodes.push(lfo);
    events = (t) => tone(t, 880, 0.15, 0.02, 'triangle');
  }
  let alive = true;
  const tickle = () => {
    if (!alive) return;
    events(ctx.currentTime + 0.05);
    amb.timer = setTimeout(tickle, 5000 + Math.random() * 7000);
  };
  amb = { nodes, stop: () => { alive = false; } };
  amb.timer = setTimeout(tickle, 2500 + Math.random() * 3000);
}

function stopAmbience() {
  if (!amb) return;
  amb.stop();
  clearTimeout(amb.timer);
  for (const n of amb.nodes) { try { n.stop(); } catch { /* already stopped */ } }
  amb = null;
}

/** Where the player is: the groove changes at the next bar. */
export function setScene(scene) {
  if (!PATTERNS[scene] || scene === state.scene) return;
  state.scene = scene;
}

const GAME_CUES = {
  tap: (t) => hat(t, false, 0.6),
  page: (t) => noiseHit(t, { freq: 2600, type: 'bandpass', q: 0.7, dur: 0.16, gain: 0.07 }),
  stamp: (t) => { kick(t, 0.5); snare(t + 0.01, 0.4); },
  // Two dice on brick: a handful of uneven clicks that settle.
  dice: (t) => [0, 0.05, 0.12, 0.21, 0.33].forEach((d, i) => noiseHit(t + d,
    { freq: 2100 + 500 * (i % 2), type: 'bandpass', q: 5, dur: 0.045, gain: 0.3 - i * 0.045 })),
  cash: (t) => [0, 0.06, 0.12].forEach((d) => noiseHit(t + d,
    { freq: 3400, type: 'bandpass', q: 1.2, dur: 0.06, gain: 0.09 })),
  pick: (t) => { noiseHit(t, { freq: 3000, type: 'bandpass', q: 1, dur: 0.07, gain: 0.09 }); keys(t, 81, 0.25, 0.035); },
  good: (t) => { keys(t, 69, 0.6, 0.06); keys(t + 0.12, 74, 0.9, 0.06); },
  bad: (t) => { kick(t, 0.6); keys(t + 0.03, 57, 0.9, 0.06); keys(t + 0.03, 58, 0.9, 0.04); },
  threat: (t) => { bass(t, 33, 0.9); bass(t + 0.45, 34, 0.9); },
  lamp: (t) => noiseHit(t, { freq: 5200, type: 'bandpass', q: 3, dur: 0.12, gain: 0.06 }),
  hit: (t) => snare(t, 0.7),
  miss: (t) => kick(t, 0.45),
  crew: (t) => { kick(t, 0.5); kick(t + 0.14, 0.5); },
};
Object.assign(GAME_CUES, { won: GAME_CUES.good, lost: GAME_CUES.bad, backed: GAME_CUES.page });

/** A subtle cue for a real story moment or a move in a street game. Never the only way something is shown. */
export function cue(kind) {
  if (!state.on || !ctx) return;
  const t = ctx.currentTime + 0.02;
  if (kind === 'story') {
    noiseHit(t, { freq: 900, type: 'bandpass', q: 2, dur: 0.5, gain: 0.08 });
    keys(t + 0.05, 74, 0.9, 0.05);
    keys(t + 0.2, 69, 1.1, 0.04);
  } else if (Object.hasOwn(GAME_CUES, kind)) GAME_CUES[kind](t);
}
