// Music and sound effects. Silent, and nothing downloaded, until the player turns the sound on.
//
// Music: whole recorded instrumentals (public/sound/LICENSE.txt), streamed one at a time and shuffled.
// The map plays the calm ones, a city the ones with more drive, trouble the dark ones. A track that
// will not load means silence, never a loop.
//
// Effects: dice, chips and cards are recordings; everything with a pitch is made here, always in G
// major pentatonic. The tracks sit in G, D, C or their relative minors, so a win never clashes with
// the music, and two effects at once make a chord. Each way of winning climbs the same ladder.
//
// Effects and music have their own volumes. The game never needs sound.

// ── State ──

const DIR = '/sound/';
const SHOTS = ['chip-1', 'chip-2', 'chip-3', 'chip-4', 'pour', 'shake', 'throw-1', 'throw-2', 'die-1', 'die-2',
  'card', 'bill', 'coins', 'kick-dusty', 'snare-fat'];
const state = { on: false, music: 0.5, effects: 0.7, scene: 'table', dark: false, game: false };
const samples = {};
let ctx = null, master = null, duckGain = null, musicGain = null, fxGain = null, fxBus = null, ambBus = null, noise = null;
let loading = false, place = '', amb = null;

const store = (go) => { try { return go(localStorage); } catch { return null; } };
const clamp = (x) => Math.min(Math.max(Number(x) || 0, 0), 1);
const loud = (x) => x ** 1.5; // a slider that feels even
const hz = (midi) => 440 * 2 ** ((midi - 69) / 12);
const any = (list) => list[Math.floor(Math.random() * list.length)];
/** The ladder every win climbs: G A B D E, and again an octave up. */
const rung = (i) => 67 + [0, 2, 4, 7, 9][((i % 5) + 5) % 5] + 12 * Math.floor(i / 5);

function setup() {
  const Ctx = window.AudioContext || window.webkitAudioContext;
  if (ctx || !Ctx) return;
  ctx = new Ctx();
  const gain = (v, to) => { const g = ctx.createGain(); g.gain.value = v; g.connect(to); return g; };
  // The last stage: untouched up to three quarters, then it bends and never reaches the edge.
  const soft = ctx.createWaveShaper(), curve = new Float32Array(4097);
  for (let i = 0; i < curve.length; i++) {
    const x = (i / 2048 - 1) * 4, a = Math.abs(x);
    curve[i] = Math.sign(x) * (a < 0.75 ? a : 0.75 + 0.2 * Math.tanh((a - 0.75) / 0.2));
  }
  soft.curve = curve;
  soft.connect(ctx.destination);
  master = gain(0, gain(0.25, soft));
  musicGain = gain(0, master);
  duckGain = gain(1, musicGain);
  fxGain = gain(0, master);
  // Warm rather than shrill: the top of the chips and bells is rounded off.
  const warm = ctx.createBiquadFilter();
  warm.type = 'lowpass';
  warm.frequency.value = 8500;
  warm.Q.value = 0.5;
  warm.connect(fxGain);
  fxBus = gain(1.7, warm);
  ambBus = gain(0.45, fxGain);
  noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
  const d = noise.getChannelData(0);
  for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  // A hidden tab stays silent and does no work.
  document.addEventListener('visibilitychange', () => { if (state.on) document.hidden ? rest() : wake(); });
  addEventListener('pagehide', keepPlace);
  // A phone call or a refused start: the next tap puts it right.
  addEventListener('pointerdown', () => {
    if (state.on && !document.hidden && (ctx.state !== 'running' || (track && !gap && deck().el.paused))) wake();
  }, true);
}

function wake() {
  ctx.resume()?.catch?.(() => {});
  musicPlay();
}

function rest() {
  keepPlace();
  decks.forEach((d) => d.el.pause());
  ctx.suspend()?.catch?.(() => {});
}

/** Sound on or off, music and effects volumes (0..1). Must first be called from a tap. */
export function setSound(on, music, effects) {
  state.on = !!on;
  state.music = clamp(music);
  state.effects = clamp(effects ?? music);
  if (!state.on && !ctx) return;
  setup();
  if (!ctx) return; // a browser without sound
  const now = ctx.currentTime;
  musicGain.gain.setTargetAtTime(loud(state.music) * 0.9, now, 0.15);
  fxGain.gain.setTargetAtTime(loud(state.effects), now, 0.02);
  master.gain.cancelScheduledValues(now);
  master.gain.setTargetAtTime(state.on ? 1 : 0, now, state.on ? 0.01 : 0.12);
  if (state.on) {
    unlock();
    wake();
    loadShots();
    startAmbience();
  } else {
    setTimeout(() => {
      if (state.on) return;
      stopAmbience();
      rest();
    }, 600);
  }
}

// ── Music ──

const TRACKS = [
  { id: 'hooptie', name: 'Hooptie With The Windows Down', mood: ['calm', 'street'] },
  { id: 'coffee', name: 'Morning Coffee', mood: ['calm'] },
  { id: 'whatever', name: 'Whatever', mood: ['calm'] },
  { id: 'fresh-fit', name: 'Fresh Fit', mood: ['calm', 'street'] },
  { id: 'day-trips', name: 'Day Trips', mood: ['calm', 'street'] },
  { id: 'make-money', name: 'Make Money', mood: ['street', 'tense'] },
  { id: 'never-giving-up', name: 'Never Giving Up', mood: ['calm', 'tense'] },
  { id: 'ugly-truth', name: 'Ugly Truth', mood: ['tense'] },
];
const BY = 'HoliznaCC0';
const MOODS = { table: 'calm', world: 'calm', street: 'street', tension: 'tense' };
const DARK = ['Crackdown', 'Wars', 'Reckoning'];

const decks = [];
const broken = new Set();
let at = 0, track = null, next = null, gap = 0, saved = 0, moodAt = 0;
let recent = store((s) => JSON.parse(s.getItem('ctc_tracks') || '[]')) || [];

const deck = () => decks[at];
const mood = () => MOODS[state.scene] || 'calm';

// Two players: one is heard, the other gets the next track ready. Made and loaded inside a tap, so
// that a phone lets both of them start later on their own.
function unlock() {
  if (decks.length || !ctx.createMediaElementSource) return;
  for (let i = 0; i < 2; i++) {
    const el = new Audio(), g = ctx.createGain();
    el.preload = 'none';
    g.gain.value = 0;
    ctx.createMediaElementSource(el).connect(g).connect(duckGain);
    const d = { el, g, id: '' };
    el.addEventListener('timeupdate', () => d === deck() && watch(d));
    el.addEventListener('ended', () => d === deck() && change(1800));
    el.addEventListener('error', () => { if (d.id) lost(d); });
    el.load();
    decks.push(d);
  }
}

/** The next track for where the player is: the ones heard longest ago first, never the same twice. */
function choose() {
  const m = mood(), ok = TRACKS.filter((t) => t !== track && !broken.has(t.id));
  const fits = ok.filter((t) => t.mood.includes(m) || (m === 'street' && state.dark && t.mood.includes('tense')));
  const pool = (fits.length ? fits : ok).sort((a, b) => recent.lastIndexOf(a.id) - recent.lastIndexOf(b.id));
  return any(pool.slice(0, Math.ceil(pool.length / 2))) || null;
}

function put(d, t) {
  if (d.id === t.id) return;
  d.id = t.id;
  d.el.src = `${DIR}music/${t.id}.mp3`;
}

/** Starts or resumes: where it was before a reload, or a new track. */
function musicPlay() {
  if (!decks.length || !state.on || document.hidden) return;
  if (!state.music) return decks.forEach((d) => d.el.pause());
  if (gap) return;
  if (track) return roll(0.8);
  if (next) { const t = next; next = null; return begin(t); }
  const was = store((s) => JSON.parse(s.getItem('ctc_track') || 'null'));
  const same = was && TRACKS.find((t) => t.id === was.id);
  begin(same || choose(), same ? was.t : 0, 4);
}

function begin(t, from = 0, fade = 2.5) {
  if (!t) return;
  track = t;
  recent = [...recent.filter((x) => x !== t.id), t.id].slice(-TRACKS.length);
  const d = deck();
  d.el.preload = 'auto';
  put(d, t);
  d.g.gain.cancelScheduledValues(0);
  d.g.gain.value = 0;
  if (from > 1) {
    const jump = () => { if (d.id === t.id && from < (d.el.duration || 0) - 12) d.el.currentTime = from; };
    if (d.el.readyState) jump(); else d.el.addEventListener('loadedmetadata', jump, { once: true });
  } else if (d.el.readyState) d.el.currentTime = 0;
  roll(fade);
  keepPlace(from);
  dispatchEvent(new CustomEvent('ctc-track'));
}

function roll(fade) {
  const d = deck(), now = ctx.currentTime;
  d.g.gain.cancelScheduledValues(now);
  d.g.gain.setValueAtTime(d.g.gain.value, now);
  d.g.gain.linearRampToValueAtTime(1, now + fade);
  d.el.play()?.catch?.(() => { /* the next tap tries again */ });
}

// About four times a second while a track plays.
function watch(d) {
  const { currentTime: t, duration } = d.el;
  if (Math.abs(t - saved) > 5) keepPlace();
  if (!next && duration - t < 25 && !navigator.connection?.saveData) {
    next = choose();
    const spare = decks[1 - at];
    if (next) { spare.el.preload = 'auto'; put(spare, next); }
  }
  // Trouble does not wait for the end of a sunny track. Everything else does.
  if (mood() === 'tense' && !track.mood.includes('tense') && t > 40 && duration - t > 20 && performance.now() - moodAt > 8000) change(3000, 2.5);
}

/** Fades out what plays, leaves a short silence, and brings in the next track. */
function change(wait, out = 0) {
  if (gap || !decks.length) return;
  const old = deck(), now = ctx.currentTime;
  if (out) old.g.gain.setTargetAtTime(0, now, out / 4);
  if (next && mood() === 'tense' && !next.mood.includes('tense')) next = null;
  const to = next || choose() || track;
  next = null;
  gap = setTimeout(() => {
    gap = 0;
    old.el.pause();
    at = 1 - at;
    track = null;
    // Hidden or turned off meanwhile: it starts when the player is back.
    if (state.on && state.music && !document.hidden) begin(to); else next = to;
  }, wait);
}

function lost(d) {
  broken.add(d.id);
  d.id = '';
  if (d !== deck()) { next = null; return; }
  if (broken.size < 4) change(5000);
  track = null;
  dispatchEvent(new CustomEvent('ctc-track'));
}

function keepPlace(from) {
  if (!track || !decks.length) return;
  saved = typeof from === 'number' ? from : deck().el.currentTime || 0;
  store((s) => {
    s.setItem('ctc_track', JSON.stringify({ id: track.id, t: Math.round(saved) }));
    s.setItem('ctc_tracks', JSON.stringify(recent));
  });
}

/** What is playing, for the sound panel. Empty when nothing is. */
export const trackName = () => (track && state.on ? `${track.name} · ${BY}` : '');

/** The "next track" button. */
export function nextTrack() {
  if (!state.on || !state.music) return;
  if (gap) { clearTimeout(gap); gap = 0; }
  if (next?.id === track?.id) next = null;
  change(450, 0.5);
}

/** Where the player is: table, world, street, or tension. */
export function setScene(scene) {
  if (!MOODS[scene] || scene === state.scene) return;
  state.scene = scene;
  moodAt = performance.now();
}

/** The era of the campaign: in the hard years the dark tracks join the street's. */
export function setEra(name) {
  state.dark = DARK.includes(name);
}

// The music steps back while something matters, then returns slowly.
let duckEnd = 0;
function duck(depth, secs) {
  const now = ctx.currentTime, floor = state.game ? 0.55 : 1;
  duckEnd = Math.max(duckEnd, now + secs);
  duckGain.gain.cancelScheduledValues(now);
  duckGain.gain.setTargetAtTime(Math.min(depth, floor), now, 0.07);
  duckGain.gain.setTargetAtTime(floor, duckEnd, 0.7);
}

/** A mini game is on the screen: the music sits further back until it is over. */
export function setGame(on) {
  state.game = !!on;
  if (!ctx) return;
  if (!on) { cue('shake', { on: false }); hush(); }
  duck(1, 0);
}

// ── Instruments ──

async function loadShots() {
  if (loading) return;
  loading = true;
  await Promise.all(SHOTS.filter((n) => !samples[n]).map(async (name) => {
    try {
      const res = await fetch(`${DIR}${name}.wav`);
      if (!res.ok) return;
      const raw = await res.arrayBuffer();
      samples[name] = await new Promise((ok, no) => { ctx.decodeAudioData(raw, ok, no); });
    } catch { /* that sound is made up, or left out */ }
  }));
  loading = false;
}

function shot(name, t, { gain = 0.4, rate = 1, freq = 0, dur = 0, out = fxBus, loop = false } = {}) {
  const buf = samples[name];
  if (!buf) {
    if (!loop) hiss(t, { freq: name.startsWith('k') || name.startsWith('d') ? 500 : 2600, dur: 0.06, gain: gain * 0.6, out });
    return null;
  }
  const src = ctx.createBufferSource(), g = ctx.createGain();
  src.buffer = buf;
  src.loop = loop;
  src.playbackRate.value = rate;
  g.gain.setValueAtTime(gain, t);
  if (dur) g.gain.setTargetAtTime(0, t + dur * 0.6, dur * 0.15);
  let node = src;
  if (freq) {
    const f = ctx.createBiquadFilter();
    f.type = 'lowpass';
    f.frequency.value = freq;
    node = src.connect(f);
  }
  node.connect(g).connect(out);
  src.start(t);
  if (dur) src.stop(t + dur * 1.6);
  return { src, g };
}

function hiss(t, { freq, type = 'bandpass', q = 1, dur, gain, out = fxBus, to = 0, attack = 0 }) {
  const src = ctx.createBufferSource(), f = ctx.createBiquadFilter(), g = ctx.createGain();
  src.buffer = noise;
  src.loop = true;
  f.type = type;
  f.Q.value = q;
  f.frequency.setValueAtTime(freq, t);
  if (to) f.frequency.exponentialRampToValueAtTime(to, t + dur);
  g.gain.setValueAtTime(attack ? 0.0001 : gain, t);
  if (attack) g.gain.exponentialRampToValueAtTime(gain, t + attack);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  src.connect(f).connect(g).connect(out);
  src.start(t, Math.random() * 0.5);
  src.stop(t + dur + 0.05);
}

function tone(t, f, dur, gain, { type = 'sine', to = 0, attack = 0.004, out = fxBus } = {}) {
  const o = ctx.createOscillator(), g = ctx.createGain();
  o.type = type;
  o.frequency.setValueAtTime(f, t);
  if (to) o.frequency.exponentialRampToValueAtTime(to, t + dur);
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(gain, t + attack);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  o.connect(g).connect(out);
  o.start(t);
  o.stop(t + dur + 0.03);
}

/** A soft mallet on wood and metal: the voice of every win. */
function mallet(t, midi, gain = 0.16, dur = 0.5, out = fxBus) {
  const f = hz(midi);
  tone(t, f, dur, gain, { out });
  tone(t, f * 2, dur * 0.5, gain * 0.28, { out });
  tone(t, f * 4, 0.09, gain * 0.22, { attack: 0.002, out });
}

/** A knock on wood: taps, ticks and the wait before a result. */
function wood(t, f, gain, out = fxBus) {
  tone(t, f, 0.06, gain, { to: f * 0.82, attack: 0.002, out });
  tone(t, f * 2.42, 0.022, gain * 0.35, { attack: 0.001, out });
}

/** A short soul horn section. */
function horns(t, notes, dur, gain) {
  const f = ctx.createBiquadFilter(), g = ctx.createGain();
  f.type = 'lowpass';
  f.Q.value = 0.9;
  f.frequency.setValueAtTime(500, t);
  f.frequency.linearRampToValueAtTime(2300, t + 0.07);
  f.frequency.exponentialRampToValueAtTime(700, t + dur);
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(gain, t + 0.03);
  g.gain.setValueAtTime(gain, t + dur * 0.55);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  f.connect(g).connect(fxBus);
  for (const n of notes) for (const det of [-7, 7]) {
    const o = ctx.createOscillator(), v = ctx.createGain();
    o.type = 'sawtooth';
    o.frequency.value = hz(n);
    o.detune.value = det;
    v.gain.value = 0.5 / notes.length;
    o.connect(v).connect(f);
    o.start(t);
    o.stop(t + dur + 0.03);
  }
}

const chip = (t, gain = 0.22, out = fxBus) => shot(any(['chip-1', 'chip-2', 'chip-3', 'chip-4']), t, { gain, rate: 0.88 + Math.random() * 0.2, freq: 6000, out });
const thud = (t, gain = 0.4) => shot('kick-dusty', t, { gain });

/** The till: a drawer, two bells a fourth apart, the coins. */
function register(t, gain = 1, out = fxBus) {
  shot('bill', t, { gain: 0.3 * gain, out });
  mallet(t + 0.03, 86, 0.13 * gain, 0.35, out);
  mallet(t + 0.11, 91, 0.16 * gain, 0.75, out);
  tone(t + 0.11, hz(98), 0.4, 0.03 * gain, { out });
  shot('coins', t + 0.1, { gain: 0.2 * gain, freq: 5200, out });
}

// ── What the game asks for ──

const last = {};
let bigEnd = 0; // no second big sound before this one is over
let streak = 0;
let running = []; // what can be cut short: a count, a wait
let shaking = null;

const ready = () => state.on && ctx && state.effects > 0;
const claim = (t, secs) => (t < bigEnd ? false : ((bigEnd = t + secs), true));

/** Something that can be silenced as a whole. */
function group() {
  const g = ctx.createGain();
  g.connect(fxBus);
  const me = {
    out: g,
    stop() {
      running = running.filter((x) => x !== me);
      g.gain.setTargetAtTime(0, ctx.currentTime, 0.02);
      setTimeout(() => g.disconnect(), 250);
    },
  };
  running.push(me);
  return me;
}
function hush() { [...running].forEach((x) => x.stop()); }

const CUES = {
  // Hands
  tap: (t) => { wood(t, any([587, 659, 698]) * (0.98 + Math.random() * 0.04), 0.3); hiss(t, { freq: 2400, dur: 0.018, gain: 0.08 }); },
  page: (t) => shot('card', t, { gain: 0.34, rate: 0.92 + Math.random() * 0.16 }),
  pick: (t) => { chip(t, 0.2); mallet(t + 0.02, 83, 0.09, 0.3); },
  chip: (t, o) => chip(t, 0.26 * (o.v ?? 1)),
  spend: (t) => { wood(t, 494, 0.2); tone(t + 0.02, 392, 0.16, 0.09, { to: 294 }); chip(t + 0.05, 0.12); },
  pay: (t) => { shot('bill', t, { gain: 0.34 }); shot('bill', t + 0.09, { gain: 0.24, rate: 1.12 }); chip(t + 0.17, 0.14); },
  // Dice
  dice: (t, o) => shot(any(['die-1', 'die-2', 'throw-2']), t, { gain: 0.5 * (o.v ?? 0.7), rate: 0.9 + Math.random() * 0.22 }),
  throw: (t) => { shot('throw-1', t, { gain: 0.36 }); hiss(t, { freq: 500, to: 1500, dur: 0.2, gain: 0.05, attack: 0.08 }); },
  shake: (t, o) => {
    if (!o.on || shaking) { shaking?.stop(); shaking = null; }
    if (!o.on) return;
    shaking = group();
    shot('shake', t, { gain: 0.3, rate: 1.05, loop: true, out: shaking.out });
  },
  // Money
  cash: (t, o) => { chip(t, 0.24); chip(t + 0.06, 0.2); mallet(t, rung((o.step ?? 0) + 5), 0.11, 0.3); mallet(t + 0.08, rung((o.step ?? 0) + 7), 0.12, 0.4); },
  kaching: (t) => register(t),
  // Results
  good: () => win('small'),
  won: () => win('good'),
  bad: () => lose(),
  lost: () => lose(),
  backed: (t) => CUES.page(t),
  stamp: (t) => { thud(t, 0.26); shot('bill', t + 0.01, { gain: 0.4, rate: 0.85 }); },
  hit: (t) => { shot('snare-fat', t, { gain: 0.24 }); thud(t, 0.18); },
  miss: (t) => { thud(t, 0.26); wood(t, 220, 0.12); },
  crew: (t) => { thud(t, 0.22); thud(t + 0.13, 0.22); mallet(t + 0.13, 67, 0.08, 0.35); },
  lamp: (t) => { hiss(t, { freq: 4200, q: 3, dur: 0.1, gain: 0.14 }); tone(t, 118, 0.18, 0.09, { type: 'triangle' }); },
  threat: (t) => { duck(0.5, 1.4); tone(t, hz(40), 0.75, 0.28, { type: 'triangle', attack: 0.02 }); tone(t + 0.4, hz(41), 0.95, 0.28, { type: 'triangle', attack: 0.02 }); thud(t, 0.24); thud(t + 0.4, 0.24); },
  police: (t) => {
    duck(0.45, 1.8);
    thud(t, 0.3);
    for (const [d, a, b] of [[0, 494, 740], [0.45, 740, 494], [0.9, 494, 740]]) tone(t + d, a, 0.47, 0.055, { to: b, type: 'triangle', attack: 0.05 });
  },
  // The story and the calendar
  story: (t) => { duck(0.5, 3); shot('card', t, { gain: 0.3, rate: 0.8 }); mallet(t + 0.06, 74, 0.1, 0.8); mallet(t + 0.22, 67, 0.09, 1.1); },
  tick: (t, o) => wood(t, (o.i ?? Math.round(t * 8)) % 2 ? 523 : 659, 0.2),
  day: (t) => {
    duck(0.5, 1);
    shot('card', t, { gain: 0.4, rate: 0.72 });
    thud(t + 0.09, 0.32);
    shot('snare-fat', t + 0.09, { gain: 0.13, freq: 2600 });
    mallet(t + 0.12, 67, 0.09, 0.8);
    mallet(t + 0.12, 74, 0.07, 0.8);
  },
  energy: (t) => { [0, 2, 3, 5].forEach((r, i) => mallet(t + i * 0.055, rung(r + 2), 0.075 + i * 0.012, 0.3)); tone(t, 196, 0.26, 0.06, { to: 392, type: 'triangle' }); },
  respect: (t) => { horns(t, [62, 67], 0.16, 0.14); horns(t + 0.15, [67, 71, 74], 0.42, 0.18); chip(t + 0.15, 0.12); },
  corner: (t) => {
    if (!claim(t, 1)) return CUES.cash(t, {});
    duck(0.4, 1.2);
    thud(t, 0.36);
    shot('snare-fat', t, { gain: 0.16 });
    horns(t + 0.06, [55, 62, 67], 0.2, 0.18);
    horns(t + 0.27, [59, 67, 71, 74], 0.6, 0.24);
    [5, 7, 10].forEach((r, i) => mallet(t + 0.3 + i * 0.07, rung(r), 0.1, 0.45));
    chip(t + 0.32, 0.18);
  },
  rank: (t) => {
    if (!claim(t, 1.8)) return CUES.respect(t);
    duck(0.32, 2);
    thud(t, 0.42);
    [[0, [55, 62, 67]], [0.17, [59, 67, 71]], [0.34, [62, 71, 74]]].forEach(([d, n]) => horns(t + d, n, 0.17, 0.18));
    horns(t + 0.52, [55, 67, 71, 74, 79], 1.05, 0.28);
    thud(t + 0.52, 0.5);
    [5, 7, 8, 10, 12].forEach((r, i) => mallet(t + 0.56 + i * 0.07, rung(r), 0.09, 0.6));
    shot('coins', t + 0.62, { gain: 0.14, freq: 4800 });
  },
  city: (t) => {
    if (!claim(t, 2.6)) return CUES.respect(t);
    duck(0.25, 2.8);
    for (let i = 0; i < 6; i++) shot('snare-fat', t + i * 0.075, { gain: 0.07 + i * 0.028, freq: 3200 });
    [[0.45, [55, 62, 67, 71], 0.28], [0.75, [57, 64, 69, 72], 0.2], [0.97, [55, 67, 71, 74, 79], 1.35]].forEach(([d, n, len]) => { horns(t + d, n, len, 0.27); thud(t + d, 0.42); });
    for (let i = 0; i < 9; i++) mallet(t + 1 + i * 0.06, rung(3 + i), 0.08, 0.6);
    shot('pour', t + 1.05, { gain: 0.24, freq: 5200 });
    register(t + 1.55, 0.7);
  },
};

/** One sound by name. Never the only way something is shown. */
export function cue(kind, opts) {
  if (!ready() || !Object.hasOwn(CUES, kind)) return;
  const t = ctx.currentTime + 0.012;
  // The same sound twice in a blink is one sound.
  if (kind !== 'shake' && t - (last[kind] ?? -1) < 0.045) return;
  last[kind] = t;
  CUES[kind](t, opts || {});
}

/** Money counting up: ticks that climb with the number and end in the till. Call the result to cut it. */
export function count(ms = 600, { bell = true, step = 0, wait = 0 } = {}) {
  if (!ready()) return () => {};
  const g = group(), t = ctx.currentTime + 0.012 + wait / 1000, secs = Math.min(ms, 1800) / 1000;
  const n = Math.max(3, Math.round(secs / 0.058));
  duck(0.45, secs + wait / 1000 + 0.6);
  for (let i = 0; i < n; i++) {
    const p = i / n, at = t + secs * p;
    mallet(at, rung(step + Math.round(p * 10)), 0.07 + p * 0.04, 0.16, g.out);
    if (i % 2 === 0) chip(at, 0.09 + p * 0.05, g.out);
  }
  if (bell) register(t + secs, 0.9, g.out);
  setTimeout(() => running.includes(g) && g.stop(), ms + wait + 1800);
  return g.stop;
}

/** A win: 'small', 'good' or 'huge'. Each win in a row starts one rung higher; a loss starts over. */
export function win(size = 'small', { step } = {}) {
  const up = Math.min(5, step ?? streak);
  if (step === undefined) streak++;
  if (!ready()) return;
  hush();
  const t = ctx.currentTime + 0.012;
  if (t - (last.win ?? -9) < 0.09) return;
  last.win = t;
  // Two at once would only be noise: the second one is a small one.
  if (size !== 'small' && !claim(t, size === 'huge' ? 2 : 0.9)) size = 'small';
  if (size === 'small') {
    duck(0.6, 0.5);
    [0, 2, 4].slice(0, up > 1 ? 3 : 2).forEach((r, i) => mallet(t + i * 0.075, rung(up + r + 2), 0.15, 0.4));
    chip(t, 0.2); chip(t + 0.08, 0.15);
    return;
  }
  if (size === 'good') {
    duck(0.4, 1.1);
    [0, 2, 3, 5].forEach((r, i) => mallet(t + i * 0.07, rung(up + r + 1), 0.13 + i * 0.012, 0.5));
    thud(t, 0.3);
    chip(t, 0.2); chip(t + 0.07, 0.17); chip(t + 0.15, 0.17);
    register(t + 0.3, 0.85);
    return;
  }
  duck(0.25, 2);
  thud(t, 0.5);
  horns(t, [55, 62, 67, 71], 0.24, 0.24);
  horns(t + 0.26, [55, 67, 71, 74], 0.8, 0.27);
  thud(t + 0.26, 0.42);
  // The payout: a run up two octaves over falling chips.
  for (let i = 0; i < 14; i++) mallet(t + 0.3 + i * 0.062, rung(up + Math.round(i * 0.75)), 0.085 + i * 0.003, 0.34);
  shot('pour', t + 0.3, { gain: 0.3, freq: 5600 });
  shot('pour', t + 0.72, { gain: 0.24, rate: 1.1, freq: 5600 });
  register(t + 1.2, 1);
}

/** A loss: short and soft. It stops on a note that wants another one. */
export function lose() {
  streak = 0;
  if (!ready()) return;
  hush();
  const t = ctx.currentTime + 0.012;
  if (t - (last.lose ?? -9) < 1.2) return;
  last.lose = t;
  duck(0.5, 0.7);
  thud(t, 0.18);
  mallet(t + 0.02, 67, 0.12, 0.3);
  mallet(t + 0.17, 64, 0.11, 0.35);
  mallet(t + 0.34, 69, 0.08, 0.5);
}

/**
 * The wait before a result: a low swell, and knocks that come slower and slower over `ms`. It sounds
 * the same whether the result is good or bad. Call what it returns when the result is known.
 */
export function suspense(ms = 1200) {
  if (!ready()) return () => {};
  const g = group(), t = ctx.currentTime + 0.012, secs = ms / 1000;
  duck(0.35, secs + 0.3);
  hiss(t, { freq: 240, to: 900, q: 0.8, dur: secs + 0.25, gain: 0.07, attack: secs * 0.9, out: g.out });
  tone(t, hz(43), secs + 0.2, 0.08, { type: 'triangle', to: hz(50), attack: secs * 0.8, out: g.out });
  for (let at = 0, step = 0.07; at < secs; at += step, step *= 1.2) wood(t + at, 494, 0.1 + 0.08 * (at / secs), g.out);
  setTimeout(() => running.includes(g) && g.stop(), ms + 400);
  return g.stop;
}

// ── The place, under everything, quiet ──

/** Where the player stands: '' (the map), street, store, precinct or suds. */
export function setPlace(name) {
  if (name === place) return;
  place = name;
  if (state.on && ctx) startAmbience();
}

function startAmbience() {
  stopAmbience();
  if (!place) return;
  const nodes = [];
  const loop = (gain, freq) => {
    const src = ctx.createBufferSource(), f = ctx.createBiquadFilter(), g = ctx.createGain();
    src.buffer = noise;
    src.loop = true;
    f.type = 'lowpass';
    f.frequency.value = freq;
    g.gain.value = gain;
    src.connect(f).connect(g).connect(ambBus);
    src.start();
    nodes.push(src);
    return g;
  };
  const hum = (f, gain) => {
    const o = ctx.createOscillator(), g = ctx.createGain();
    o.frequency.value = f;
    g.gain.value = gain;
    o.connect(g).connect(ambBus);
    o.start();
    nodes.push(o);
  };
  const out = ambBus;
  let events = () => {};
  if (place === 'street') {
    loop(0.28, 300);
    // A car goes by, or a horn two streets away.
    events = (t) => (Math.random() < 0.7
      ? hiss(t, { freq: 260, to: 480, q: 0.7, dur: 2.6, gain: 0.16, attack: 1.2, out })
      : [392, 494].forEach((f) => tone(t, f, 0.25, 0.02, { type: 'triangle', attack: 0.03, out })));
  } else if (place === 'store') {
    hum(60, 0.03); hum(120, 0.012);
    loop(0.04, 800);
    events = (t) => { tone(t, 1175, 0.8, 0.03, { out }); tone(t + 0.22, 988, 1, 0.03, { out }); };
  } else if (place === 'precinct') {
    hum(120, 0.012);
    loop(0.04, 700);
    events = (t) => hiss(t, { freq: 1500, q: 3, dur: 0.45, gain: 0.06, attack: 0.05, out });
  } else if (place === 'suds') {
    const g = loop(0.12, 260), lfo = ctx.createOscillator(), depth = ctx.createGain();
    lfo.frequency.value = 0.5;
    depth.gain.value = 0.07;
    lfo.connect(depth).connect(g.gain);
    lfo.start();
    nodes.push(lfo);
  }
  const me = { nodes, timer: 0 };
  const now = () => {
    if (amb !== me) return;
    events(ctx.currentTime + 0.05);
    me.timer = setTimeout(now, 9000 + Math.random() * 12000);
  };
  me.timer = setTimeout(now, 4000 + Math.random() * 4000);
  amb = me;
}

function stopAmbience() {
  if (!amb) return;
  clearTimeout(amb.timer);
  for (const n of amb.nodes) { try { n.stop(); } catch { /* already stopped */ } }
  amb = null;
}
