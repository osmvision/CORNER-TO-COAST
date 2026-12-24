// The stakeout: across the street from the place, at night. Hold to look through the binoculars, stay on
// what gives them away until its ring fills, let go when their man looks up.
// Contract: play(host, opts) -> { found: 0..3 } | null (closed before the first look).

import { GOLD, INK, PAPER, RED, pen } from './heist-art.js';
import { P, bust, cast, figure, mix, ready, spots, walk } from './puppet.js';

const LEVELS = {
  easy: { time: 19, need: 1.6, shown: 3.4, every: 3.5, warn: 0.95, decoys: 1 },
  medium: { time: 17, need: 1.9, shown: 2.8, every: 2.9, warn: 0.8, decoys: 2 },
  hard: { time: 17, need: 2.05, shown: 2.5, every: 2.6, warn: 0.7, decoys: 3 },
};
const COST = 2.5; // seconds of the night lost each time you are seen
const HUSH = 1.6; // and then nothing shows for a moment
const LIVES = 2; // the second time, he crosses the street
export const R = 40; // half the height of what the binoculars show

const mulberry = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const clamp = (x, a, b) => Math.max(a, Math.min(b, x));
const shuffle = (r, list) => list.map((v) => [r(), v]).sort((a, b) => a[0] - b[0]).map((p) => p[1]);

// ── The street: where everything is, in units that keep it the same size to search on every screen ──

const KIND = { stoop: 'stoop', kim: 'shop', goldstar: 'pawn', barber: 'barber', shelter: 'shelter', rialto: 'cinema', cabstand: 'cab', dock9: 'dock', overpass: 'bridge' };
// How high above the pavement each front gives itself away.
const FRONT = { stoop: 12, shop: 44, pawn: 44, barber: 44, shelter: 46, cinema: 42, cab: 24, dock: 40, bridge: 18, club: 62 };

/** Everything the street is made of for a scene of w by h pixels; `spots` are the places something can show. */
export function street(w, h, { corner, seed = 1 } = {}) {
  const r = mulberry((seed | 0) ^ 0x51ee7), k = Math.min(Math.sqrt((w * h) / 200000), w / 330, h / 262);
  const W = w / k, H = h / k, low = H < 330, flip = r() < 0.5;
  const G = H - clamp(H * 0.13, 42, 62), F = low ? 114 : 128, S = low ? 68 : 82, rows = clamp(Math.floor((G - F - 38) / S), 1, 3);
  const bx = W < 480 ? 84 : 104, bw = Math.min(W - bx, 420), cols = bw > 360 ? 4 : 3, top = G - F - rows * S;
  const m = { k, W, H, G, F, S, rows, cols, bx, bw, top, flip, kind: KIND[corner] || 'club', front: bx + bw * 0.3, guard: bx + bw * 0.74, car: W - 78 };
  m.win = (col, row) => ({ x: bx + (bw * (col + 0.5)) / cols, y: G - F - S * (row + 0.5) + 4 });
  const at = shuffle(r, [0, 1, 2, 3].slice(0, cols));
  m.wins = [0, 1, 2].map((i) => ({ col: at[i], row: i % rows }));
  const spots = { roof: { x: bx + bw * (r() < 0.5 ? 0.2 : 0.62), y: top - 16 }, door: { x: 30, y: G - 44 }, crate: { x: 74, y: G + 2 }, car: { x: m.car, y: H - 36 }, front: { x: m.front, y: G - FRONT[m.kind] } };
  m.wins.forEach((v, i) => { spots[`w${i}`] = m.win(v.col, v.row); });
  if (flip) for (const p of Object.values(spots)) p.x = W - p.x;
  return Object.assign(m, { spots });
}

// ── The rules, without any drawing: also played by the test's simulated players ──

const UP = ['lookout', 'nap', 'count'];
const FALSE = ['tv', 'gran'];

export function create({ seed = 1, level = 'medium', first = false } = {}) {
  const r = mulberry(seed | 0), L = LEVELS[level] || LEVELS.medium;
  const ups = shuffle(r, UP), rest = shuffle(r, ['roof', 'door', 'crate', 'car', 'w0', 'w1']);
  // What makes this place this place is always one of the three.
  const real = shuffle(r, ['front', ...rest.slice(0, 2)]);
  const marks = real.map((spot) => ({ spot, what: spot[0] === 'w' ? ups[+spot[1]] : spot, real: true }));
  const free = shuffle(r, ['w2', ...rest.slice(2).filter((s) => s !== 'door')]);
  const tv = shuffle(r, FALSE);
  for (const spot of free.slice(0, L.decoys)) marks.push({ spot, what: spot[0] === 'w' ? tv.pop() || 'tv' : 'cat', real: false });
  for (const m of marks) Object.assign(m, { up: 0, show: 0, fill: 0, rest: 0, noted: false });
  // The first one waits for you: it is how the game is learned.
  Object.assign(marks[0], { up: first ? 9 : 4.5, show: 1 });
  return { r, L, first, marks, t: 0, left: L.time, next: 1.6, on: null, found: 0, seen: 0, hit: false, noted: null, stuck: false, over: false, blown: false,
    guard: { state: 'away', left: first ? 3.4 : 1.9 + r() * 1.1, age: 0, looks: 0 } };
}

/** The thing in the middle of the binoculars, if anything there is giving itself away. */
export function under(s, eye, spots) {
  let best = null, d = R * 0.85;
  for (const m of s.marks) {
    const p = spots[m.spot], far = Math.hypot((p.x - eye.x) / 1.25, p.y - eye.y);
    if (m.show > 0 && !m.noted && far < d) { best = m; d = far; }
  }
  return best;
}

export function step(s, dt, eye, spots) {
  s.hit = false;
  s.noted = null;
  if (s.over) return;
  s.t += dt;
  s.left -= dt;
  if (!eye.on) s.stuck = false;
  const looking = eye.on && !s.stuck, g = s.guard, { r, L } = s;

  g.left -= dt;
  g.age += dt;
  if (g.left <= 0) {
    const late = 1 - 0.3 * clamp(s.t / L.time, 0, 1); // he gets nervous as the night goes on
    if (g.state === 'away') { g.state = 'turn'; g.left = L.warn * (s.first && !g.looks ? 1.5 : 1); }
    else if (g.state === 'turn') { g.state = 'look'; g.left = 0.9 + r() * 0.5; g.looks++; }
    else { g.state = 'away'; g.left = L.every * late * (0.7 + r() * 0.55); }
    g.age = 0;
  }
  if (g.state === 'look' && looking && g.age > 0.1 && g.caught !== g.looks) {
    g.caught = g.looks; // one look costs one time
    s.seen++;
    s.left -= COST;
    s.hit = s.stuck = true;
    s.on = null;
    if (s.seen >= LIVES) { s.over = s.blown = true; return; }
    // Everybody over there keeps still for a while.
    for (const m of s.marks) if (!m.noted) Object.assign(m, { fill: 0, up: 0 });
    s.next = HUSH;
  }

  s.on = looking && !s.stuck ? under(s, eye, spots) : null;
  for (const m of s.marks) {
    if (m.up > 0) m.up -= dt * (m === s.on && m.real ? 0.3 : 1);
    else m.rest -= dt;
    m.show = clamp(m.show + (m.up > 0 ? dt : -dt) * 4, 0, 1);
  }
  if (s.on?.real) {
    s.on.fill += dt / L.need;
    if (s.on.fill >= 1) {
      Object.assign(s.on, { fill: 1, noted: true, up: 0 });
      s.noted = s.on;
      s.on = null;
      if (++s.found === 3) { s.over = true; return; }
      s.next = Math.min(s.next, 0.35);
    }
  }

  s.next -= dt;
  const shown = s.marks.filter((m) => m.up > 0);
  if (s.next <= 0 && shown.length < 2) {
    const can = s.marks.filter((m) => !m.noted && m.up <= 0 && m.rest <= 0 && m.show <= 0);
    const want = !shown.some((m) => m.real) && r() < 0.72;
    const pool = can.filter((m) => m.real === want), m = (pool.length ? pool : can)[Math.floor(r() * (pool.length || can.length))];
    if (m) Object.assign(m, { up: L.shown * (0.85 + r() * 0.3), rest: 0.9 });
    s.next = 0.6 + r() * 0.8;
  }
  if (s.left <= 0) { s.left = 0; s.over = true; }
}

// ── The drawing ──

const WOOD = '#8a5a2b', PLANK = '#b07a3e', STEEL = '#b4bbc0', DARK = '#2b2926', PALE = '#ffd98a', ROOM = '#4a3a2c';
const WALL = { stoop: '#a4523b', shop: '#c08a52', pawn: '#8b8a58', barber: '#6d929a', shelter: '#93788f', cinema: '#a1444e', cab: '#b8924a', dock: '#87909a', bridge: '#8c9a8c', club: '#7a698c' };

const moon = (m) => [m.bx * 0.55, Math.max(26, m.top * 0.42)];

/** The street in full light, still. The night version is this one, darkened. */
function town(q, m) {
  const { c } = q, { W, H, G, F, S, rows, cols, bx, bw, top, kind } = m, end = bx + bw, r = mulberry(11), wall = WALL[kind], bridge = kind === 'bridge';
  const word = (s, x, y, size, f, face) => q.at(x, y, 0, () => { if (m.flip) c.scale(-1, 1); q.t(s, 0, 0, size, f, '900', face); });
  c.save();
  if (m.flip) { c.translate(W, 0); c.scale(-1, 1); }

  // Sky, moon, the rest of the city.
  q.r(-4, -4, W + 8, H + 8, '#56658a', 0, 0);
  q.o(...moon(m), 15, '#f3e8c4', 2.2);
  for (let x = -6; x < W; x += 34) { const y = top + 26 - r() * 44; q.r(x, y, 36, G - y, '#3c4868', 0, 0); for (let i = 0; i < 5; i++) if (r() < 0.5) q.r(x + 6 + (i % 3) * 9, y + 8 + i * 9, 4, 5, '#ffd98a', 0, 0); }

  // The alley and its back door.
  q.r(-4, G - F - 26, bx + 4, F + 30, '#6f675a', 0, 2.6);
  for (let i = 0; i < 9; i++) q.l(1.6, '#544d43', 2 + r() * (bx - 22), G - F - 14 + i * 13, 12 + r() * (bx - 22), G - F - 14 + i * 13);
  q.r(8, G - 84, 44, 84, '#403a33', 0, 2.4); q.r(12, G - 80, 36, 78, '#7d3b2c', 0, 2.2); q.r(17, G - 73, 26, 26, null, 0, 1.6); q.r(17, G - 40, 26, 30, null, 0, 1.6);
  q.p('#d9cfb4', [18, G - 98, 42, G - 98, 48, G - 88, 12, G - 88], 2.2);

  // The next house, on wide screens.
  if (end < W) {
    const y = top + 30;
    q.r(end, y, W - end + 6, G - y, '#77604e', 0, 2.6); q.r(end - 2, y - 8, W - end + 8, 10, '#54422f', 0, 2.2);
    for (let x = end + 20; x + 34 < W; x += 58) { q.r(x, y + 20, 32, 40, '#2f3a48', 0, 2.2); for (let i = 0; i < 5; i++) q.l(2.4, '#9c8d72', x + 2, y + 25 + i * 7, x + 30, y + 25 + i * 7); }
    q.r(end + 14, G - 80, W - end, 80, '#8d8f8c', 0, 2.4); for (let i = 1; i < 9; i++) q.l(1.6, '#5c5e5c', end + 15, G - 80 + i * 9, W, G - 80 + i * 9);
  }

  // The house itself: brick, or freight boxes piled under the road.
  q.r(bx, top, bw + (end >= W ? 8 : 0), G - top, wall, 0, 3);
  if (bridge) for (let i = 0; i <= rows; i++) {
    const y = i ? G - F - S * i : G - F, h = i ? S : F;
    q.r(bx, y, bw, h, ['#8c9a8c', '#a4523b', '#5f7f9a', '#b8924a'][i], 0, 2.6);
    for (let x = bx + 7; x < end; x += 9) q.l(1.8, 'rgba(18,17,16,.3)', x, y + 7, x, y + h - 7);
  } else for (let i = 0; i < (G - top) * bw / 760; i++) { const x = bx + 4 + r() * (bw - 20), y = top + 6 + Math.floor((r() * (G - top - 8)) / 8) * 8; q.r(x, y, 11, 5, r() < 0.5 ? 'rgba(18,17,16,.2)' : 'rgba(246,241,227,.16)', 0, 0); }
  // Halftone shade down one side.
  for (let y = top + 5; y < G; y += 7) for (let i = 0; i < 9; i++) q.o(bx + 5 + i * 7 + (Math.round(y / 7) % 2) * 3.5, y, 2.5 - i * 0.26, 'rgba(18,17,16,.42)', 0);
  if (bridge) {
    q.r(-6, top - 8, W + 12, 14, '#9aa09a', 0, 3);
    for (let x = 10; x < W; x += 26) q.l(2.4, INK, x, top - 8, x, top - 20);
    q.l(3, INK, -4, top - 20, W + 4, top - 20);
  } else { q.r(bx - 6, top - 6, bw + 12, 12, '#e0d5b8', 0, 2.8); for (let x = bx + 4; x < end; x += 16) q.r(x, top + 6, 7, 6, '#e0d5b8', 0, 1.8); }

  const open = m.wins.map((v) => `${v.col}.${v.row}`);
  for (let row = 0; row < rows; row++) for (let col = 0; col < cols; col++) {
    const { x, y } = m.win(col, row), look = r();
    q.r(x - 21, y - 29, 42, 58, '#e0d5b8', 0, 2.4); q.r(x - 17, y - 25, 34, 50, '#26303d', 0, 2);
    if (open.includes(`${col}.${row}`)) { /* nothing hides this one */ }
    else if (look < 0.5) for (let i = 0; i < 4 + Math.floor(r() * 4); i++) q.l(3.4, '#c9bb95', x - 14, y - 21 + i * 6.4, x + 14, y - 21 + i * 6.4);
    else { const f = look < 0.75 ? '#8f3a30' : '#5b7a6a'; q.p(f, [x - 16, y - 24, x - 2, y - 24, x - 8, y + 4, x - 13, y + 24, x - 16, y + 24], 1.6); q.p(f, [x + 16, y - 24, x + 2, y - 24, x + 8, y + 4, x + 13, y + 24, x + 16, y + 24], 1.6); }
    q.r(x - 24, y + 27, 48, 6, '#cdbf9c', 0, 2.2);
  }

  q.r(-4, G, W + 8, H - G + 6, '#6d6a66', 0, 0);
  q.r(-4, G, W + 8, 20, '#b9ae98', 0, 2.6); for (let x = 18; x < W; x += 62) q.l(1.6, '#857b68', x, G + 2, x - 8, G + 18);
  q.r(-4, G + 20, W + 8, 5, '#8d8472', 0, 2);
  q.c.save(); q.c.translate(m.front, G); fronts[kind](q, m, word); q.c.restore();

  // Two crates at the mouth of the alley, the car, and the lamp their man stands under.
  q.r(58, G - 26, 36, 30, PLANK, 0, 2.6); q.l(2, INK, 60, G - 24, 92, G + 2, 92, G - 24, 60, G + 2);
  q.r(64, G - 48, 27, 22, '#c08a4a', 0, 2.4); q.l(2, INK, 65, G - 37, 90, G - 37);
  car(q, m.car, H - 5, '#3f5f73');
  lamp(q, m);
  c.restore();
}

function car(q, x, y, f) {
  q.p(f, [x - 60, y - 9, x - 60, y - 24, x - 36, y - 28, x - 24, y - 46, x + 22, y - 46, x + 36, y - 28, x + 60, y - 23, x + 61, y - 9], 3);
  q.p('#1d242b', [x - 29, y - 27, x - 20, y - 42, x - 2, y - 42, x - 2, y - 27], 2.2); q.p('#1d242b', [x + 3, y - 27, x + 3, y - 42, x + 19, y - 42, x + 28, y - 27], 2.2);
  q.l(2, INK, x, y - 26, x, y - 10); q.r(x + 54, y - 22, 6, 6, PALE, 0, 1.6); q.r(x - 60, y - 21, 5, 6, RED, 0, 1.6);
  for (const o of [-36, 36]) { q.o(x + o, y - 8, 10, INK, 0); q.o(x + o, y - 8, 4.6, STEEL, 1.4); }
}

const LAMP = 34; // from the man to his lamp
function lamp(q, m) {
  const x = m.guard + LAMP, y = m.G - 132;
  q.l(8, INK, x, m.G + 12, x, y, x - 10, y - 9, x - 24, y - 9); q.l(3.4, '#6d6a63', x, m.G + 11, x, y, x - 10, y - 9, x - 24, y - 9);
  q.p(DARK, [x - 34, y - 3, x - 28, y - 13, x - 16, y - 13, x - 10, y - 3], 2.2); q.o(x - 22, y - 1, 7, PALE, 1.8, INK, 4);
}

const glass = (q, x, y, w, h, f = '#2f3d4a') => { q.r(x, y, w, h, f, 0, 2.6); q.l(2, 'rgba(246,241,227,.4)', x + 6, y + h - 8, x + 18, y + 8); };
const doorway = (q, x, f, h = 74) => { q.r(x - 17, -h - 4, 34, h + 4, '#e0d5b8', 0, 2.4); q.r(x - 13, -h, 26, h, f, 0, 2.2); q.r(x - 8, -h + 7, 16, h * 0.42, '#26303d', 0, 1.8); q.o(x + 8, -h * 0.4, 2.2, GOLD, 1.2); };

// (0, 0) is on the pavement under the thing to see.
const shop = (sign, cloth, extra) => (q, m, word) => {
  const y = 8 - m.F;
  q.r(-60, y, 142, 23, INK, 0, 2.6); word(sign, 11, y + 12, 16, PAPER);
  for (let i = 0; i < 10; i++) q.p(i % 2 ? PAPER : cloth, [-60 + i * 14.2, y + 23, -45.8 + i * 14.2, y + 23, -47 + i * 14.6, y + 40, -61.6 + i * 14.6, y + 40], 1.8);
  glass(q, -54, y + 44, 90, -y - 58); q.r(-58, -14, 98, 14, '#6b4a2e', 0, 2.4);
  doorway(q, 62, cloth, 66);
  extra(q, m, word);
};
const fronts = {
  stoop(q, m, word) {
    doorway(q, 0, '#5b2a22', 78); q.r(-21, -92, 42, 12, '#e0d5b8', 0, 2.4); word('114', 0, -86, 10, INK);
    q.r(-26, -34, 52, 40, '#8d7f68', 0, 2.4);
    for (let i = 0; i < 4; i++) q.r(-28 - i * 5, -34 + i * 10, 56 + i * 10, 10, i % 2 ? '#cbbd9d' : '#ddd0b0', 0, 2.2);
    for (const o of [-1, 1]) q.l(3.6, INK, o * 28, -34, o * 28, -62, o * 45, -26, o * 45, 6);
    glass(q, 58, -70, 40, 44); for (let i = 0; i < 4; i++) q.l(2.4, INK, 65 + i * 9, -70, 65 + i * 9, -26);
  },
  shop: shop('GROCERY', '#2f7a55', (q) => { for (let i = 0; i < 5; i++) q.o(-46 + i * 9, -18, 5, ['#e07b2a', '#c8201a', '#8aa63c'][i % 3], 1.6); }),
  pawn: shop('LOANS', '#a8761a', (q, m) => { const y = 46 - m.F; q.l(2.4, INK, 92, y - 20, 92, y); for (const [x, d] of [[84, 6], [100, 6], [92, 17]]) q.o(x, y + d, 7, GOLD, 2.2); }),
  barber: shop('BARBER', '#a8312a', (q, m) => { q.r(86, -76, 13, 44, PAPER, 5, 2.4); for (let i = 0; i < 4; i++) q.p(i % 2 ? '#2f5f9a' : RED, [87, -62 + i * 8, 98, -69 + i * 8, 98, -65 + i * 8, 87, -58 + i * 8], 0); }),
  shelter(q, m, word) {
    q.r(-60, -86, 160, 86, '#7f8280', 0, 2.4); for (let i = 1; i < 10; i++) q.l(1.6, '#565957', -59, -86 + i * 9, 99, -86 + i * 9);
    // The pay phone, then the shelter with its bench.
    q.r(-21, -92, 42, 96, '#a8312a', 2, 2.8); q.r(-15, -74, 30, 66, '#2f3d4a', 0, 2.2); q.r(-18, -89, 36, 12, PAPER, 0, 1.8); word('PHONE', 0, -82.5, 9.5, INK);
    q.r(-7, -58, 14, 20, DARK, 0, 1.8); q.l(3.4, STEEL, -10, -55, -10, -44);
    q.r(32, -80, 70, 10, '#c9bb95', 0, 2.8); for (const x of [35, 97]) q.l(4, INK, x, -70, x, 4); q.r(39, -66, 54, 46, 'rgba(140,175,190,.55)', 0, 2); q.r(39, -20, 54, 6, WOOD, 0, 2.2);
    q.o(67, -90, 11, GOLD, 2.4); word('9', 67, -89, 14, INK);
  },
  cinema(q, m, word) {
    const y = m.F < 120 ? -108 : -130;
    for (const x of [-46, 48, 76]) { q.r(x - 11, -72, 22, 72, '#5b1f26', 0, 2.4); q.r(x - 6, -62, 12, 34, '#2f3d4a', 0, 1.6); }
    q.r(-20, -66, 40, 68, '#d8b04c', 3, 2.6); q.r(-15, -58, 30, 32, '#2f3d4a', 12, 2.2); q.r(-18, -24, 36, 6, WOOD, 0, 2); word('TICKETS', 0, -12, 8, INK);
    q.r(-74, y, 182, 46, PAPER, 0, 3); q.r(-74, y + 46, 182, 7, RED, 0, 2.4);
    word('TONIGHT', 17, y + 14, 18, RED); word('2 BIG PICTURES', 17, y + 33, 12, INK);
    for (let i = 0; i < 19; i++) q.o(-72 + i * 9.9, y + 49.5, 2.4, PALE, 0);
  },
  cab(q, m, word) {
    const y = 8 - m.F;
    q.r(-58, y, 160, 24, GOLD, 0, 2.6); word('CABS', 22, y + 13, 18, INK); q.r(-50, y + 32, 120, -y - 32, '#7f8280', 0, 2.6); for (let i = 1; i < 9; i++) q.l(1.6, '#565957', -49, y + 32 + i * 9, 69, y + 32 + i * 9);
    q.p('#e2ac2c', [-22, -6, -22, -22, 2, -26, 14, -44, 56, -44, 70, -26, 92, -21, 92, -6], 3);
    q.p('#1d242b', [10, -26, 18, -40, 33, -40, 33, -26], 2); q.p('#1d242b', [38, -26, 38, -40, 53, -40, 62, -26], 2); q.r(28, -51, 16, 7, PAPER, 0, 1.8);
    for (let i = 0; i < 22; i++) q.r(-20 + i * 5, i % 2 ? -17 : -13, 5, 4, INK, 0, 0);
    for (const x of [0, 70]) { q.o(x, -4, 10, INK, 0); q.o(x, -4, 4.6, STEEL, 1.4); }
  },
  dock(q, m, word) {
    q.r(-62, -20, 168, 22, '#a39a86', 0, 2.8); for (let i = 0; i < 9; i++) q.p(i % 2 ? INK : GOLD, [-60 + i * 18, -20, -42 + i * 18, -20, -48 + i * 18, -13, -66 + i * 18, -13], 0);
    q.r(44, -94, 58, 74, '#7f8280', 0, 2.6); for (let i = 1; i < 8; i++) q.l(1.6, '#565957', 45, -94 + i * 9, 101, -94 + i * 9); q.r(60, -84, 26, 26, PAPER, 0, 2.2); word('9', 73, -70, 22, INK);
    // The back of a truck, doors shut.
    q.r(-34, -92, 68, 84, '#d9d0b8', 2, 3); q.r(-28, -86, 28, 70, '#b9493a', 0, 2.2); q.r(0, -86, 28, 70, '#b9493a', 0, 2.2);
    for (const x of [-4, 4]) q.l(2.4, INK, x, -82, x, -20); for (const x of [-24, 24]) { q.r(x - 7, -8, 14, 14, INK, 3, 0); q.r(x - 4, -15, 8, 5, RED, 0, 1.4); }
  },
  bridge(q) {
    q.p('#5f7a4a', [-46, 4, 0, -54, 46, 4], 3); q.p('#2a3322', [-13, 4, 0, -36, 13, 4], 2.2); q.l(2, INK, 0, -54, 0, -36); q.l(2, INK, 46, 4, 58, 8);
    q.r(66, -26, 24, 30, '#8a4a2b', 2, 2.6); q.l(2, INK, 67, -17, 89, -17); q.p('#e07b2a', [68, -26, 72, -44, 78, -34, 83, -50, 89, -26], 2); q.p(PALE, [73, -26, 77, -34, 82, -38, 85, -26], 0);
  },
  club(q, m, word) {
    const y = 10 - m.F;
    q.r(-24, -84, 48, 86, '#e0d5b8', 0, 2.6); q.r(-19, -79, 38, 81, '#3d5a45', 0, 2.4); q.r(-10, -68, 20, 12, INK, 0, 2); for (const h of [-46, -26]) q.r(-13, h, 26, 16, null, 0, 1.8); q.o(13, -36, 2.4, GOLD, 1.2);
    q.r(34, -78, 60, 40, '#8fa9ad', 0, 2.6); for (let i = 1; i < 4; i++) { q.l(1.6, INK, 34 + i * 15, -77, 34 + i * 15, -39); q.l(1.6, INK, 35, -78 + i * 10, 93, -78 + i * 10); }
    q.r(-44, y, 88, 24, INK, 4, 2.6); word('SOCIAL CLUB', 0, y + 13, 11.5, '#ff8f7a');
  },
};

// ── What gives them away ──

// Standing, with a long gun across the chest, a telephone at the ear, or a torch held out.
const stand = (...arms) => P.idle.map((v, i) => (i > 5 && i < 14 ? arms[i - 6] : v));
const AIM = stand(-8, -60, 8, -58, 14, -62, 30, -66), PHONE = stand(2, -62, -1, -86, 12, -61, 15, -47), SHINE = stand(-10, -61, -6, -47, 18, -63, 34, -64);
SHINE[23] = 1;
const GRAN = 'lulu_old'; // grey hair at the window
const inWindow = (q, f, go) => { const { c } = q; c.save(); c.beginPath(); c.rect(-16, -24, 32, 48); c.clip(); q.r(-18, -26, 36, 52, f, 0, 0); go(); c.restore(); q.r(-17, -25, 34, 50, null, 0, 2.2); };
const bills = (q, x, y, n = 3) => { for (let i = 0; i < n; i++) { q.r(x + (i % 2), y - i * 4, 15, 6, '#9fbf8a', 0, 1.4); q.o(x + 7.5 + (i % 2), y + 3 - i * 4, 1.6, '#4f7a4a', 0); } };
const ember = (q, x, y) => { q.l(2.6, PAPER, x - 6, y + 1, x, y); q.o(x + 1, y, 2.2, '#ff7a2a', 0); };
const sack = (q, x, y) => { q.p('#c9a860', [x - 11, y + 8, x - 8, y - 6, x - 3, y - 9, x + 3, y - 9, x + 8, y - 6, x + 11, y + 8], 2.4); q.t('$', x, y + 1, 11, INK); };

/** In the light: the drawing of it at (0, 0), how far out it is from 0 to 1, the clock, and two people of the street. */
const LIT = {
  lookout: (q, a, t, [who]) => inWindow(q, ROOM, () => { bust(q.c, -2, -4, 1.15, who, { dir: 1 }); q.r(-20, 16, 40, 12, WOOD, 0, 2.2); ember(q, 11, -1); }),
  nap: (q, a, t, [who]) => inWindow(q, '#d9a94c', () => { q.at(-2, 4, 0.5, () => bust(q.c, 0, 0, 1.1, who, { sleep: true })); q.r(-20, 13, 40, 14, WOOD, 0, 2.2); const z = (t * 0.7) % 1; q.t('z', 9, -4 - z * 5, 11, INK); q.t('z', 12, -14 - z * 5, 8, INK); }),
  count: (q, a, t, [who]) => inWindow(q, '#e8b95a', () => { bust(q.c, 0, -6, 1.1, who); q.r(-20, 14, 40, 14, WOOD, 0, 2.2); bills(q, -15, 10, 3); bills(q, 2, 10, 1 + (Math.floor(t * 3) % 4)); }),
  // Down to the waist: the rest of him is behind the edge of the roof.
  roof: (q, a, t, [who]) => { q.c.save(); q.c.beginPath(); q.c.rect(-40, -40, 80, 50); q.c.clip(); figure(q.c, 0, 36, 0.6, -1, AIM, { who }); q.c.restore(); q.l(5.5, INK, -24, -9, 11, 5); q.l(2.4, STEEL, -24, -9, -3, -0.6); },
  door: (q, a, t, [who]) => { q.r(-18, -36, 36, 78, '#ffd98a', 0, 2.2); q.c.save(); q.c.beginPath(); q.c.rect(-18, -36, 36, 78); q.c.clip(); figure(q.c, 1, 41, 0.72, -1, walk(0.7, 0.8), { who }); q.c.restore(); q.p('#7d3b2c', [18, -36, 18 - 36 * (1 - a) - 8 * a, -36 - 5 * a, 18 - 36 * (1 - a) - 8 * a, 42 + 5 * a, 18, 42], 2.2); },
  crate: (q, a) => q.at(-14 * (1 - a), 5, 0, () => { q.l(9, INK, -30, 3, -14, 1); q.l(5.5, '#6b6355', -30, 3, -15, 1); q.o(-13, 1, 4.6, '#d8b088', 2); q.p(STEEL, [-11, -5, 17, -5, 17, 1, 1, 1, -2, 10, -9, 10, -7, 1, -11, 1], 2.2); }),
  car: (q, a, t, [who, other]) => { q.p(ROOM, [-28, 4, -19, -11, 18, -11, 27, 4], 2.2); bust(q.c, -11, -4, 0.85, who, { deep: 10 }); bust(q.c, 11, -4, 0.85, other, { deep: 10 }); ember(q, 24, -1); q.r(-32, 4, 62, 13, '#3f5f73', 0, 0); q.l(2.2, INK, -32, 4, 31, 4); },
  stoop: (q, a) => { q.r(-20, -4, 40, 9, INK, 0, 0); q.at(0, 4 * a, 0, () => { bills(q, -16, 0, 2); bills(q, 1, 0, 3); }); },
  shop: (q, a, t, [who]) => { bust(q.c, -14, -8, 1.1, who); q.at(8, 8 - a * 8, 0, () => { q.r(-14, -2, 28, 16, STEEL, 2, 2.4); q.p('#dfe3e4', [-14, -2, -10, -11, 18, -11, 14, -2], 2.2); bills(q, -6, -3, 1); }); },
  shelter: (q, a, t, [who]) => { q.c.save(); q.c.beginPath(); q.c.rect(-15, -28, 30, 66); q.c.clip(); q.r(-16, -29, 32, 68, '#d9a94c', 0, 0); figure(q.c, -2, 45, 0.67, 1, PHONE, { who, talk: t > 0, t: t * 1000 }); const [x, y] = spots(who, PHONE).near; q.at(x * 0.67 - 2, 45 + y * 0.67, 0.12, () => q.l(3, INK, 0, -5, 0, 5)); q.c.restore(); q.r(-15, -28, 30, 66, null, 0, 2.2); },
  cinema: (q, a, t, [who]) => { bust(q.c, 0, -4, 1.1, who, { deep: 18 }); q.r(-16, 15, 32, 6, WOOD, 0, 2); q.at(18 - 14 * a, 14, -0.15, () => { q.r(-10, -7, 20, 13, PAPER, 0, 2.2); q.l(1.6, INK, -10, -7, 0, 0, 10, -7); q.r(2, -11, 10, 6, '#9fbf8a', 0, 1.4); }); },
  cab: (q, a) => { q.r(-20, -2, 26, 7, INK, 0, 0); sack(q, -7, -3); q.at(6, -1, 0.95 * a, () => q.r(-28, -5, 28, 5, '#e2ac2c', 0, 2.4)); },
  dock: (q, a) => { q.r(-28, -46, 56, 70, ROOM, 0, 2.2); q.r(-20, 4, 22, 18, PLANK, 0, 2); q.r(0, -6, 22, 28, '#c08a4a', 0, 2); sack(q, -8, -5); q.p('#b9493a', [28, -46, 28 + 12 * a, -50, 28 + 12 * a, 28, 28, 24], 2.2); q.p('#b9493a', [-28, -46, -28 - 12 * a, -50, -28 - 12 * a, 28, -28, 24], 2.2); },
  bridge: (q, a, t, [who]) => { q.p('#e0a94c', [-20 * a - 6, 22, 0, -18, 20 * a + 6, 22], 2.2); q.at(-1, 11, 1.35, () => bust(q.c, 0, 0, 0.9, who, { sleep: true, deep: 11 })); sack(q, 9, 12); },
  club: (q) => { q.r(-10, -6, 20, 12, PALE, 0, 2); for (const x of [-4.5, 4.5]) { q.o(x, 0, 3.4, PAPER, 1.4); q.o(x, 0.4, 1.5, INK, 0); } q.l(2.4, INK, -9, -5, -2, -3); q.l(2.4, INK, 9, -5, 2, -3); },
  cat: (q) => { q.p(DARK, [-9, 13, -8, -2, -8, -13, -3, -8, 3, -8, 8, -13, 8, -2, 11, 13], 2.4); q.l(4, DARK, 10, 12, 18, 6, 17, -2); for (const x of [-3.6, 3.6]) { q.o(x, -3, 2.4, '#b8e05a', 0); q.o(x, -3, 0.9, INK, 0, null, 2.2); } },
  tv: (q) => inWindow(q, '#5b7fa8', () => { q.r(-12, -4, 24, 20, WOOD, 2, 2.2); q.r(-9, -1, 14, 13, '#d5ecff', 3, 1.8); q.l(1.8, INK, 0, -4, -6, -14); q.l(1.8, INK, 0, -4, 7, -13); }),
  gran: (q) => inWindow(q, '#e8c987', () => bust(q.c, 0, -4, 1.15, GRAN)),
};
LIT.pawn = LIT.barber = LIT.shop;

const halo = (c, x, y, r, rgb, a) => { const g = c.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, `rgba(${rgb},${a})`); g.addColorStop(1, `rgba(${rgb},0)`); c.fillStyle = g; c.fillRect(x - r, y - r, r * 2, r * 2); };
const pane = (q, rgb, a) => { q.r(-17, -25, 34, 50, `rgba(${rgb},${0.8 * a})`, 0, 0); halo(q.c, 0, 0, 46, rgb, 0.45 * a); };
const point = (q, x, y, rgb, a) => { halo(q.c, x, y, 26, rgb, 0.7 * a); q.o(x, y, 3, `rgba(${rgb},${a})`, 0); q.o(x, y, 1.4, `rgba(255,250,230,${a})`, 0); };
const star = (q, x, y, a) => { halo(q.c, x, y, 26, '255,236,190', 0.6 * a); q.c.globalAlpha = a; const b = 6 + 6 * a; q.p('#fff6dc', [x, y - b, x + 2, y - 2, x + b, y, x + 2, y + 2, x, y + b, x - 2, y + 2, x - b, y, x - 2, y - 2], 0); q.c.globalAlpha = 1; };
/** In the dark: only a glint, `a` from 0 to 1. Cats have green eyes and the television is blue. */
const GLOW = {
  lookout: (q, a) => point(q, 12, -1, '255,122,42', a), roof: (q, a) => star(q, -16, -7, a), car: (q, a) => { point(q, 24, -1, '255,122,42', a); point(q, -8, 1, '255,160,60', a * 0.7); },
  nap: (q, a) => pane(q, '236,180,80', a * 0.8), count: (q, a) => pane(q, '255,200,90', a), gran: (q, a) => pane(q, '240,205,140', a * 0.85), tv: (q, a) => pane(q, '110,165,230', a * 0.9),
  door: (q, a) => { q.r(-18, -36, 9 * a, 78, `rgba(255,217,138,${a})`, 0, 0); halo(q.c, -14, 0, 44, '255,217,138', 0.5 * a); },
  crate: (q, a) => star(q, 8, 3, a), stoop: (q, a) => star(q, 2, 1, a), shop: (q, a) => star(q, 8, -4, a), cab: (q, a) => star(q, -7, -3, a), dock: (q, a) => star(q, 0, 0, a), bridge: (q, a) => star(q, 5, 8, a), cinema: (q, a) => star(q, 4, 10, a),
  shelter: (q, a) => { q.r(-15, -28, 30, 66, `rgba(255,217,138,${0.55 * a})`, 0, 0); halo(q.c, 0, 0, 42, '255,217,138', 0.4 * a); },
  club: (q, a) => { q.r(-10, -6, 20, 12, `rgba(255,217,138,${a})`, 0, 0); halo(q.c, 0, 0, 34, '255,217,138', 0.55 * a); },
  cat: (q, a) => { halo(q.c, 0, -3, 22, '170,225,90', 0.5 * a); for (const x of [-3.6, 3.6]) q.o(x, -3, 2.6, `rgba(196,240,110,${a})`, 0); },
};
GLOW.pawn = GLOW.barber = GLOW.shop;

// ── The screen ──

const T = {
  en: {
    how: 'Press and stay on what shines. Let go when he looks up.', keys: 'Arrows to move, hold Space to look.', kicker: 'Stakeout', stay: 'Stay on it…', go: 'Let go!', wait: 'He is looking. Stay down.', late: 'The sun is coming up.', got: 'Got it.',
    hit: 'He saw you! Next time he crosses the street.', cat: 'Just a cat.', tv: 'Just a TV.', gran: 'Just a neighbor.', none: 'Still to find', label: 'The street at night. Hold on what shines, let go when the man looks up.',
    what: { lookout: 'Lookout upstairs', nap: 'One asleep upstairs', count: 'Cash upstairs', roof: 'Man on the roof', door: 'Back door open', crate: 'Gun by the crates', car: 'Two in the car', stoop: 'Cash under the steps', shop: 'Cash box out front', shelter: 'Orders by pay phone', cinema: 'Cash at the tickets', cab: 'Bag in the cab', dock: 'Truck left open', bridge: 'Bag in the tent', club: 'Eyes at the door' },
    end: ['You saw nothing', 'Better than nothing', 'Good eyes', 'You know it all'], blown: 'He is coming over!', sum: ['0 out of 3', '1 thing out of 3', '2 things out of 3', '3 out of 3'],
  },
  fr: {
    how: 'Appuie et reste sur ce qui brille. Lâche quand il regarde.', keys: 'Flèches pour bouger, Espace pour regarder.', kicker: 'En planque', stay: 'Reste dessus…', go: 'Lâche\u00a0!', wait: 'Il regarde. Reste caché.', late: 'Le jour se lève.', got: 'C’est noté.',
    hit: 'Il t’a vu\u00a0! La prochaine fois, il traverse.', cat: 'Juste un chat.', tv: 'Juste une télé.', gran: 'Juste une voisine.', none: 'À trouver', label: 'La rue, la nuit. Reste sur ce qui brille, lâche quand l’homme regarde.',
    what: { lookout: 'Guetteur à l’étage', nap: 'Un qui dort là-haut', count: 'Du fric à l’étage', roof: 'Un gars sur le toit', door: 'Porte de derrière', crate: 'Flingue aux caisses', car: 'Deux dans la voiture', stoop: 'Fric sous les marches', shop: 'La caisse en vitrine', shelter: 'Ordres par la cabine', cinema: 'Fric au guichet', cab: 'Sac dans le taxi', dock: 'Camion mal fermé', bridge: 'Sac dans la tente', club: 'Un œil à la porte' },
    end: ['Tu n’as rien vu', 'Mieux que rien', 'Bon œil', 'Tu sais tout'], blown: 'Il traverse la rue\u00a0!', sum: ['0 sur 3', '1 chose sur 3', '2 choses sur 3', '3 sur 3'],
  },
};
for (const w of Object.values(T)) w.what.pawn = w.what.barber = w.what.shop;

const CSS = `
.pl-watch{position:absolute;inset:0;display:grid;grid-template-rows:auto minmax(0,1fr) auto;overflow:hidden;background:var(--ink,#121110);color:var(--paper,#f6f1e3);font:400 16px/1.3 var(--body,Georgia,serif);
 cursor:crosshair;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}
.pl-watch *{box-sizing:border-box}
.pl-watch-top{padding:8px 128px 8px 10px;position:relative;z-index:1}
.pl-watch-sign{min-height:48px;display:flex;align-items:center;gap:9px;padding:5px 10px 5px 8px;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border-bottom:5px solid var(--gang)}
.pl-watch-sign img{width:38px;height:38px;flex:none}
.pl-watch-sign b{display:block;font:italic 900 19px/1.05 var(--display,Georgia,serif);overflow-wrap:anywhere}
.pl-watch-sign span{display:block;font:700 14px/1.2 var(--label,sans-serif)}
.pl-watch-scene{position:relative;min-height:0}
.pl-watch-scene canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
/* The night is a cigarette: when it is gone, so are you. */
.pl-watch-time{position:absolute;left:10px;right:10px;bottom:-5px;height:9px;z-index:2}
.pl-watch-time i{position:absolute;inset:0 auto 0 0;width:var(--n,100%);background:linear-gradient(90deg,#c98a3c 0 34px,var(--paper,#f6f1e3) 34px);border:2px solid var(--ink,#121110);border-right:7px solid #ff7a2a;min-width:7px}
.pl-watch-time.late i{background:var(--red,#c8201a)}
.pl-watch-low{position:relative;z-index:1;width:100%;max-width:680px;margin:0 auto;padding:6px 10px 10px;display:grid;gap:6px}
.pl-watch-say{min-height:42px;margin:0;display:grid;place-items:center;text-align:center;font-size:17px;line-height:1.2;text-wrap:balance}
.pl-watch-say.hot{color:#ffb3a8;font:900 22px/1.1 var(--label,sans-serif)}
.pl-watch-say.good{color:#ffd98a}
.pl-watch-notes{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin:0;padding:0;list-style:none}
.pl-watch-notes li{min-height:48px;margin:0;padding:4px 5px;display:grid;place-items:center;text-align:center;font:800 14px/1.12 var(--label,sans-serif);border:2px dashed rgba(246,241,227,.5);overflow-wrap:break-word}
.pl-watch-notes li.on{background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:2px solid var(--paper,#f6f1e3);box-shadow:inset 0 5px 0 var(--red,#c8201a);padding-top:8px}
.pl-watch:not(.still) .pl-watch-notes li.on{animation:pl-watch-pin .28s cubic-bezier(.2,1.5,.4,1)}
@keyframes pl-watch-pin{from{transform:rotate(-8deg) scale(1.5)}}
.pl-watch-end{position:absolute;left:50%;top:44%;z-index:3;width:min(320px,82%);transform:translate(-50%,-50%) rotate(-3deg);padding:14px 16px;text-align:center;text-wrap:balance;background:var(--paper,#f6f1e3);color:var(--ink,#121110);border:4px solid var(--ink,#121110);box-shadow:8px 8px 0 var(--ink,#121110)}
.pl-watch:not(.still) .pl-watch-end{animation:pl-watch-slam .26s cubic-bezier(.2,1.4,.4,1)}
@keyframes pl-watch-slam{from{opacity:0;transform:translate(-50%,-50%) rotate(-9deg) scale(1.7)}}
.pl-watch-end b{display:block;font:italic 900 32px/1.02 var(--display,Georgia,serif)}
.pl-watch-end.bad b{color:var(--red-text,#9e1711)}
.pl-watch-end span{display:block;margin-top:6px;font:800 17px/1.2 var(--label,sans-serif)}
@media (max-width:374px){.pl-watch-notes{gap:6px}.pl-watch-notes li{font-size:13px;padding-left:3px;padding-right:3px}}
@media (min-width:900px) and (min-height:600px){.pl-watch-top{width:100%;max-width:680px;margin:0 auto;padding-right:10px}}
@media (max-height:480px){.pl-watch-time{right:70px}.pl-watch-top{padding:5px 128px 5px 10px}.pl-watch-sign{min-height:42px;padding-top:2px;padding-bottom:2px}.pl-watch-sign img{width:32px;height:32px}
 .pl-watch-low{max-width:none;grid-template-columns:minmax(0,5fr) minmax(0,7fr);align-items:center;padding:7px 10px 6px}.pl-watch-say{min-height:40px;font-size:15px}.pl-watch-say.hot{font-size:19px}.pl-watch-notes li{min-height:40px}}
`;

const LIFT = 28; // pixels between a finger and what it lights, so that it can be seen
const PACE = 400; // the arrow keys, in units a second

let live = null;
/** Leaves at once: what is noted so far, or null if nothing had started. */
export function stop() { live?.leave(); }

export function play(host, opts = {}) {
  stop();
  return new Promise((resolve) => {
    if (!document.getElementById('pl-watch-css')) {
      const st = document.createElement('style');
      st.id = 'pl-watch-css';
      st.textContent = CSS;
      document.head.append(st);
    }
    const w = T[opts.lang] || T.en, still = !!opts.still, s = create(opts), gang = opts.holder?.color || '#6d6a63', people = cast(opts, 2);
    const cue = (n) => { try { opts.cue?.(n); } catch { /* sound is a bonus */ } };
    const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
    const root = el('div', `pl-watch${still ? ' still' : ''}`), top = el('div', 'pl-watch-top'), sign = el('div', 'pl-watch-sign'), words = el('div'), time = el('div', 'pl-watch-time'), bar = el('i');
    const scene = el('div', 'pl-watch-scene'), cv = el('canvas'), low = el('div', 'pl-watch-low'), say = el('p', 'pl-watch-say'), notes = el('ul', 'pl-watch-notes');
    root.style.setProperty('--gang', gang);
    if (opts.holder?.logo) { const i = el('img'); i.src = opts.holder.logo; i.alt = ''; sign.append(i); }
    words.append(el('b', '', opts.name || opts.title || w.kicker), el('span', '', opts.holder?.name || w.kicker));
    sign.append(words); time.append(bar); top.append(sign, time);
    cv.setAttribute('role', 'img'); cv.setAttribute('aria-label', `${w.label} ${w.keys}`);
    say.setAttribute('role', 'status');
    const slots = [0, 1, 2].map(() => { const li = el('li', '', '?'); li.setAttribute('aria-label', w.none); notes.append(li); return li; });
    scene.append(cv); low.append(say, notes); root.append(top, scene, low); host.append(root);

    const g = cv.getContext('2d'), q = pen(g), eye = { x: 0, y: 0, on: false }, keys = new Set();
    let m = null, art = null, dpr = 1, raf = 0, last = 0, clock = 0, begun = false, running = false, aim = false, finger = null, done = 0, shake = 0, told = null, pop = null;

    function size() {
      const b = scene.getBoundingClientRect();
      if (b.width < 2 || b.height < 2) return;
      const old = m;
      dpr = Math.min(2, window.devicePixelRatio || 1);
      m = street(b.width, b.height, opts);
      eye.x = old ? (eye.x / old.W) * m.W : m.W / 2; eye.y = old ? (eye.y / old.H) * m.H : m.H / 2;
      cv.width = Math.round(b.width * dpr); cv.height = Math.round(b.height * dpr);
      const layer = () => { const c = document.createElement('canvas'); c.width = cv.width; c.height = cv.height; const x = c.getContext('2d'); x.scale(dpr * m.k, dpr * m.k); return x; };
      const lit = layer(), dark = layer();
      town(pen(lit), m);
      dark.drawImage(lit.canvas, 0, 0, m.W, m.H);
      dark.globalCompositeOperation = 'multiply'; dark.fillStyle = '#4a5474'; dark.fillRect(0, 0, m.W, m.H);
      dark.globalCompositeOperation = 'source-over'; dark.fillStyle = 'rgba(12,12,18,.26)'; dark.fillRect(0, 0, m.W, m.H);
      const [mx, my] = moon(m);
      halo(dark, side(mx), my, 46, '226,226,214', 0.5); pen(dark).o(side(mx), my, 14, '#e9e4d2', 0);
      // The light of the lamp their man stands in.
      const x = side(m.guard + LAMP - 22), y = m.G - 132;
      dark.fillStyle = 'rgba(255,217,138,.2)'; dark.beginPath(); dark.moveTo(x - 5, y); dark.lineTo(x + 5, y); dark.lineTo(x + 58, m.G + 14); dark.lineTo(x - 58, m.G + 14); dark.fill();
      dark.beginPath(); dark.ellipse(x, m.G + 13, 58, 7, 0, 0, 7); dark.fill(); halo(dark, x, y, 34, '255,226,150', 0.9);
      art = { lit: lit.canvas, dark: dark.canvas };
      draw();
    }
    const side = (x) => (m.flip ? m.W - x : x);

    const glasses = () => { g.beginPath(); for (const o of [-1, 1]) { g.moveTo(eye.x + o * R * 0.52 + R, eye.y); g.arc(eye.x + o * R * 0.52, eye.y, R, 0, 7); } };
    const whole = (img) => g.drawImage(img, 0, 0, m.W, m.H);
    const name = (k) => (k.what === 'front' ? m.kind : k.what);
    const at = (k, go) => { const p = m.spots[k.spot]; g.save(); g.translate(p.x, p.y); if (k.what === 'cat' && k.spot === 'car') g.translate(0, -23); go(); g.restore(); };

    function man() {
      const { state, age } = s.guard, x = side(m.guard), y = m.G + 11, away = m.flip ? 1 : -1, turned = state !== 'away', u = still ? 1 : clamp(age / 0.16, 0, 1);
      const j = state === 'turn' ? mix(P.idle, P.reach, u) : state === 'look' ? mix(P.reach, SHINE, u) : P.idle;
      const breath = still ? 1 : 1 + 0.012 * Math.sin(clock * 2.4);
      figure(g, x, y, 0.92, turned ? -away : away, j, { who: people.them, coat: gang, hidden: state === 'turn', t: still ? 0 : clock * 1000 }, breath);
      return { x, y, dir: turned ? -away : away, u };
    }

    // First he turns round: a yellow question. Then his torch is in your face.
    function glare(p) {
      const { state } = s.guard;
      if (state === 'away') return;
      const look = state === 'look', [hx, hy] = spots(people.them, SHINE).far, x = p.x + p.dir * hx * 0.92, y = p.y + hy * 0.92;
      if (look) {
        halo(g, x, y, m.W * 0.62 * (still ? 1 : 0.4 + 0.6 * p.u), '255,240,190', 0.75);
        g.fillStyle = 'rgba(255,240,190,.2)'; g.beginPath(); g.moveTo(x, y); g.lineTo(m.W + 40, m.H + 60); g.lineTo(-40, m.H + 60); g.fill();
        q.o(x, y, 13, '#fffbe8', 2.6);
      }
      const b = p.y - 122 - (still || look ? 0 : 5 * Math.abs(Math.sin(clock * 9)));
      q.p(look ? RED : GOLD, [p.x - 6, b + 12, p.x + 6, b + 12, p.x, b + 23], 2.4);
      q.o(p.x, b, 16, look ? RED : GOLD, 3); q.t(look ? '!' : '?', p.x, b + 1.5, 23, look ? PAPER : INK);
    }

    function draw() {
      if (!art) return;
      const jolt = still ? 0 : shake * 7, unit = dpr * m.k;
      g.setTransform(unit, 0, 0, unit, Math.sin(clock * 70) * jolt * dpr, Math.cos(clock * 53) * jolt * dpr);
      whole(art.dark);
      for (const k of s.marks) if (k.show > 0 && !k.noted) at(k, () => GLOW[name(k)](q, still ? 1 : k.show * (0.82 + 0.18 * Math.sin(clock * 6 + k.up))));
      const p = man(), seeing = eye.on && !s.stuck && !done, hot = s.guard.state !== 'away';
      if (seeing) {
        glasses(); g.lineWidth = 13; g.strokeStyle = INK; g.stroke(); g.lineWidth = 7; g.strokeStyle = hot ? RED : PAPER; g.stroke();
        g.save(); glasses(); g.clip();
        whole(art.lit);
        for (const k of s.marks) if (k.show > 0 || k.noted) at(k, () => LIT[name(k)](q, k.noted ? 1 : k.show, still ? 0 : clock, people.others));
        man();
        g.restore();
      } else if (aim && !done) {
        g.save(); g.setLineDash([7, 6]); g.lineWidth = 2; g.strokeStyle = 'rgba(246,241,227,.6)'; g.beginPath(); g.ellipse(eye.x, eye.y, R * 1.4, R, 0, 0, 7); g.stroke(); g.restore();
      }
      for (const k of s.marks) {
        if (!k.real) continue;
        const o = m.spots[k.spot];
        if (k.noted) { q.o(o.x, o.y, 11, PAPER, 2.6); q.l(3.6, RED, o.x - 5, o.y, o.x - 1, o.y + 4, o.x + 6, o.y - 5); }
        else if (k.fill > 0 && (k === s.on || k.show > 0)) { q.a(o.x, o.y, 31, 0, 7, 9, 'rgba(18,17,16,.75)'); q.a(o.x, o.y, 31, 0, 7, 4, 'rgba(246,241,227,.45)'); q.a(o.x, o.y, 31, -1.571, -1.571 + 6.283 * k.fill, 6, GOLD); }
      }
      if (!begun) hint();
      if (pop && !still) { const u = (clock - pop.t) / 0.45; if (u < 1) { q.a(pop.x, pop.y, 31 + u * 34, 0, 7, 9 * (1 - u), PALE); for (let i = 0; i < 8; i++) { const v = i * 0.785 + 0.3, d = 36 + u * 40; q.l(5 * (1 - u), PALE, pop.x + Math.cos(v) * d, pop.y + Math.sin(v) * d, pop.x + Math.cos(v) * (d + 9), pop.y + Math.sin(v) * (d + 9)); } } }
      glare(p);
      if (shake > 0 && !still) { g.fillStyle = `rgba(200,32,26,${shake * 0.5})`; g.fillRect(-20, -20, m.W + 40, m.H + 40); }
    }

    // Before the first press: this is the thing to look at.
    function hint() {
      const o = m.spots[s.marks[0].spot], u = still ? 0.4 : (clock * 0.9) % 1;
      q.a(o.x, o.y, 30 + u * 14, 0, 7, 4, `rgba(255,217,138,${1 - u * 0.8})`);
    }

    function tell() {
      const st = s.guard.state, k = s.on;
      const [text, cls] = done ? ['', ''] : !running ? [aim === 'keys' ? w.keys : w.how, '']
        : told && clock < told.until ? [told.text, told.cls]
        : st !== 'away' ? (eye.on && !s.stuck ? [w.go, 'hot'] : [w.wait, ''])
        : k ? (k.real ? [w.stay, 'good'] : [w[k.what], '']) : s.left < 4 ? [w.late, ''] : [w.how, ''];
      if (say.textContent !== text) say.textContent = text;
      if (say.className !== `pl-watch-say ${cls}`.trim()) say.className = `pl-watch-say ${cls}`.trim();
      time.style.setProperty('--n', `${((s.left / s.L.time) * 100).toFixed(1)}%`);
      time.classList.toggle('late', s.left < 4);
    }

    function tick(dt) {
      const was = s.guard.state;
      step(s, dt, eye, m.spots);
      if (s.guard.state !== was && s.guard.state === 'turn') cue('threat');
      if (s.hit) { shake = 1; told = { text: w.hit, cls: 'hot', until: clock + 1.8 }; cue('bad'); }
      if (s.noted) {
        const li = slots[s.found - 1];
        li.textContent = w.what[name(s.noted)]; li.className = 'on'; li.removeAttribute('aria-label');
        pop = { ...m.spots[s.noted.spot], t: clock };
        told = { text: w.got, cls: 'good', until: clock + 0.9 };
        cue('pick');
      }
      if (s.over) end();
    }

    function end() {
      done = clock;
      eye.on = false;
      const card = el('div', `pl-watch-end${s.blown || !s.found ? ' bad' : ''}`);
      card.setAttribute('role', 'status');
      card.append(el('b', '', s.blown ? w.blown : w.end[s.found]), el('span', '', w.sum[s.found]));
      scene.append(card);
      if (s.found > 1 && !s.blown) cue('good');
    }

    function loop(now) {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(0.05, (now - last) / 1000 || 0);
      last = now;
      if (document.hidden || !m) return;
      clock += dt;
      shake = Math.max(0, shake - dt * 2.6);
      if (done) { if (clock > done + 1.5) return finish(); }
      else {
        const dx = keys.has('ArrowRight') - keys.has('ArrowLeft'), dy = keys.has('ArrowDown') - keys.has('ArrowUp');
        if (dx || dy) { const d = (PACE * dt) / Math.hypot(dx, dy); moveTo(eye.x + dx * d, eye.y + dy * d); }
        if (running) tick(dt);
      }
      tell();
      draw();
    }

    const moveTo = (x, y) => { eye.x = clamp(x, 8, m.W - 8); eye.y = clamp(y, 8, m.H - 6); };
    function follow(e) {
      if (!m) return;
      const b = scene.getBoundingClientRect(), y = e.clientY - b.top;
      // The light sits above a finger, less and less near the bottom so that everything can be reached.
      const lift = e.pointerType === 'touch' ? LIFT * clamp((b.height - y) / LIFT, 0, 1) : 0;
      moveTo((e.clientX - b.left) / m.k, (y - lift) / m.k);
      aim = e.pointerType === 'mouse' && 'mouse';
    }
    function press(on) {
      if (done || eye.on === on) return;
      eye.on = on;
      if (on) { begun = running = true; cue('tap'); }
    }
    const letGo = () => { finger = null; keys.clear(); press(false); };

    const off = [];
    const listen = (t, ev, fn) => { t.addEventListener(ev, fn); off.push(() => t.removeEventListener(ev, fn)); };
    listen(root, 'pointerdown', (e) => {
      if (finger !== null || e.button > 0) return;
      e.preventDefault();
      if (done) { if (clock > done + 0.6) finish(); return; }
      finger = e.pointerId;
      root.setPointerCapture?.(finger);
      follow(e);
      press(true);
    });
    listen(root, 'pointermove', (e) => { if (!done && (e.pointerId === finger || (finger === null && e.pointerType === 'mouse'))) follow(e); });
    for (const ev of ['pointerup', 'pointercancel']) listen(window, ev, (e) => { if (e.pointerId === finger) { finger = null; press(false); } });
    listen(root, 'contextmenu', (e) => e.preventDefault());
    listen(window, 'keydown', (e) => {
      const look = e.key === ' ' || e.key === 'Enter';
      if ((!look && !e.key.startsWith('Arrow')) || e.ctrlKey || e.metaKey || e.altKey) return;
      e.preventDefault();
      if (e.repeat) return;
      if (done) { if (look && clock > done + 0.6) finish(); return; }
      aim = 'keys';
      if (look) press(true); else keys.add(e.key);
    });
    listen(window, 'keyup', (e) => { if (e.key === ' ' || e.key === 'Enter') press(false); else keys.delete(e.key); });
    listen(window, 'blur', letGo);
    // Back from another tab, the night waits for the next press.
    listen(document, 'visibilitychange', () => { if (document.hidden) { letGo(); running = false; } });
    const ro = new ResizeObserver(size);
    ro.observe(scene);

    function close(result) {
      if (live !== me) return;
      live = null;
      cancelAnimationFrame(raf); ro.disconnect(); off.forEach((f) => f()); root.remove();
      resolve(result);
    }
    const finish = () => close({ found: s.found });
    const me = (live = { leave: () => close(begun ? { found: s.found } : null) });
    size();
    ready([people.them, ...people.others, ...(s.marks.some((k) => k.what === 'gran') ? [GRAN] : [])]).then(draw);
    raf = requestAnimationFrame((t) => { last = t; loop(t); });
  });
}
