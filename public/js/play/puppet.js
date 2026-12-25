// The people of the games: cut-out puppets of the same drawn characters as the portraits. Each one is a small
// picture of its parts (public/cast/body/, built by tools/cast/build_bodies.py), hung on a skeleton that
// follows ten joints. Everybody is about 104 units tall, feet at 0, facing right.
//   ready(ids)                                   loads people; figure() draws a dark shape until they are there
//   figure(c, x, y, s, dir, joints, o, breath)   o.who is a portrait's name: 'you', 'p-katrin', 'kim', 'g-3'...
//   P, mix                                       the poses, and the way from one to another
import BODIES from '../../cast/body/parts.js';

const INK = '#121110';
const PAPER = '#f7f0e2';
const PX = 104 / 1597 / 0.42; // units in one pixel of the picture
const EDGE = 4; // the ink line round a person, and the paper line round the ink, in pixels of the picture
const HALO = 11;

/** The people of the street who have no name. */
export const STREET = Object.keys(BODIES).filter((k) => k.startsWith('g-'));

// ── Poses ──

// hip neck head elbowF handF elbowB handB kneeF footF kneeB footB, then: front fist, back fist, eyes shut.
// F is the arm in front of the coat and the leading leg; B is the arm behind it and the trailing leg.
export const P = {
  idle: [0, -47, 1, -79, 4, -92, -9, -62, -5, -47, 9, -61, 12, -47, 5, -24, 8, 0, -5, -24, -9, 0, 0, 0, 0],
  step: [12, -40, 27, -68, 37, -79, 8, -52, 26, -62, 45, -66, 62, -73, 30, -30, 37, 0, -4, -26, -29, 0, 1, 1, 0],
  reach: [-1, -45, 1, -77, 7, -89, -11, -55, 7, -72, 17, -61, 22, -48, 11, -23, 14, 0, -10, -23, -15, 0, 0, 1, 0],
  away: [-3, -47, -8, -79, -13, -92, -28, -80, -15, -96, 4, -62, 5, -47, 2, -24, 6, 0, -9, -24, -11, 0, 0, 0, 0],
  call: [-2, -47, -6, -79, -3, -93, 6, -68, 13, -90, 13, -98, 20, -118, 5, -24, 11, 0, -7, -24, -13, 0, 0, 0, 0],
  hit: [-10, -42, -26, -69, -38, -78, -36, -56, -48, -46, -2, -78, 14, -88, 8, -28, 17, -6, -14, -22, -25, 0, 0, 0, 1],
  shove: [13, -42, 28, -70, 36, -82, 38, -65, 58, -68, 48, -72, 66, -78, 27, -29, 35, 0, -2, -25, -25, 0, 0, 0, 0],
  show: [1, -47, -1, -80, 0, -94, -21, -70, -33, -86, 21, -71, 34, -86, 9, -25, 13, 0, -9, -25, -14, 0, 0, 0, 0],
  dodge: [-13, -39, -27, -68, -28, -82, -20, -58, -5, -66, -5, -64, 10, -76, 4, -26, 13, 0, -22, -22, -30, 0, 0, 0, 0],
  cheer: [0, -47, -1, -79, 0, -93, -16, -94, -14, -116, 14, -94, 18, -116, 5, -24, 9, 0, -5, -24, -9, 0, 1, 1, 0],
};
/** Somebody walking: `p` grows by a full turn for two steps, `wide` is how long they are. */
export function walk(p, wide = 1) {
  const a = Math.cos(p) * wide, up = Math.sin(p) * 6 * wide, hip = -45.6 - (1 - Math.abs(Math.cos(p))) * 1.4;
  return [0, hip, 3 * wide, hip - 32, 7 * wide, hip - 45, -6 + a * 9, -61, -3 + a * 18, -49 - Math.max(0, a) * 5, 8 - a * 9, -61, 11 - a * 18, -49 - Math.max(0, -a) * 5,
    5, -24, a * 16, Math.min(0, up), -5, -24, -a * 16, Math.min(0, -up), 0, 0, 0];
}

// The body leads and the hands follow: how late each joint is on the way to the next pose.
const LATE = [0, 0, 0.04, 0.04, 0.16, 0.16, 0.1, 0.1, 0.24, 0.24, 0.1, 0.1, 0.24, 0.24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

export const mix = (a, b, k) => {
  const lag = Math.sin(Math.PI * k);
  return b.map((v, i) => { const from = a[i] ?? 0; return from + (v - from) * (k - (LATE[i] || 0) * lag); });
};

// ── Pictures ──

const kept = new Map(); // id -> { im, sizes, wait }
// Whole people take room in memory: a phone keeps the last ones met, more than any one game shows.
const CROWD = 14;

/** The puppet of a portrait's name or address, or null when that person has no body. */
export const bodyOf = (face) => {
  const id = String(face || '').split('/').pop().replace(/\.webp.*$/, '');
  return BODIES[id] ? id : null;
};
export const portrait = (id) => `/cast/${id}.webp`;

const canvas = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h });

// The parts in one flat colour, `grow` pixels fatter.
function flat(im, grow, color) {
  const cv = canvas(im.width, im.height), g = cv.getContext('2d');
  if (grow) for (let i = 0, n = Math.max(12, grow * 3); i < n; i++) g.drawImage(im, Math.cos((i / n) * 6.2832) * grow, Math.sin((i / n) * 6.2832) * grow);
  g.drawImage(im, 0, 0);
  g.globalCompositeOperation = 'source-in';
  g.fillStyle = color;
  g.fillRect(0, 0, cv.width, cv.height);
  return cv;
}

// The same picture seen in a coloured light: every tone multiplied by `color`.
function shaded(im, color) {
  const cv = canvas(im.width, im.height), g = cv.getContext('2d');
  g.drawImage(im, 0, 0);
  g.globalCompositeOperation = 'multiply';
  g.fillStyle = color;
  g.fillRect(0, 0, cv.width, cv.height);
  g.globalCompositeOperation = 'destination-in';
  g.drawImage(im, 0, 0);
  return cv;
}

// The picture at the size it is drawn at, or a little over: far away, the fine lines blend instead of breaking up,
// and there is less to paint. With its ink line, its paper line, and what the light makes of it.
function sized(it, scale) {
  const r = scale > 0.7 ? 1 : scale > 0.35 ? 0.5 : 0.25;
  if (it.sizes[r]) return it.sizes[r];
  let im = it.im;
  for (let k = 1; k > r; k /= 2) {
    const cv = canvas(Math.ceil(im.width / 2), Math.ceil(im.height / 2));
    cv.getContext('2d').drawImage(im, 0, 0, im.width / 2, im.height / 2);
    im = cv;
  }
  return (it.sizes[r] = { r, im, ink: flat(im, EDGE * r, INK), halo: flat(im, HALO * r, PAPER), flats: {}, dim: {} });
}

function load(id) {
  let it = kept.get(id);
  if (it) {
    // Seen again: last in line to be let go.
    kept.delete(id);
    kept.set(id, it);
    return it.wait;
  }
  it = { sizes: {} };
  kept.set(id, it);
  if (kept.size > CROWD) kept.delete(kept.keys().next().value);
  const im = new Image();
  it.wait = new Promise((done) => {
    im.onload = () => {
      // A canvas draws faster than a picture that still has to be decoded.
      it.im = canvas(im.width, im.height);
      it.im.getContext('2d').drawImage(im, 0, 0);
      done(true);
    };
    im.onerror = () => { setTimeout(() => kept.delete(id), 5000); done(false); }; // then once more
    im.src = `/cast/body/${id}.webp`;
  });
  return it.wait;
}

/** Loads these people. Resolves when all of them are there or have failed; it never rejects. */
export const ready = (ids) => Promise.all([...new Set(ids)].filter((id) => BODIES[id]).map(load));

/** A drawing in black on white: its outline in ink, and the drawing dyed in any colour. Null if it does not come. */
export async function shapes(url) {
  const im = new Image();
  im.src = url;
  try { await im.decode(); } catch { return null; }
  const done = {};
  return {
    ink: flat(im, 6, INK),
    dyed: (color) => (done[color] ||= (() => {
      const cv = flat(im, 0, color), g = cv.getContext('2d');
      g.globalCompositeOperation = 'multiply';
      g.drawImage(im, 0, 0);
      return cv;
    })()),
  };
}

/** Who plays: you, the other side's face, and people of the street for everybody without one. Nobody twice. */
export function cast(opts = {}, extras = 0) {
  const you = bodyOf(opts.you) || 'you';
  const crew = (opts.crew || []).map((m) => bodyOf(m.body || m.face));
  const used = new Set([you, ...crew]);
  let at = Math.abs(Math.trunc(opts.seed || 1)) % STREET.length;
  const next = () => {
    for (let i = 0; i < STREET.length; i++) { const id = STREET[(at + i) % STREET.length]; if (!used.has(id)) { used.add(id); at += i + 1; return id; } }
    return STREET[at++ % STREET.length];
  };
  const own = bodyOf(opts.who?.body) || bodyOf(opts.who?.face);
  const them = own && own !== you ? own : next();
  used.add(them);
  return { you, them, crew: crew.map((id) => id || next()), others: Array.from({ length: extras }, next) };
}

// ── Bones ──

const turn = (x, y, a) => { const c = Math.cos(a), s = Math.sin(a); return [x * c - y * s, x * s + y * c]; };
const aim = (x, y) => Math.atan2(y, x);

// Where every part goes for these joints: [part, x, y, angle, stretch], in units.
function pose(b, j, breath) {
  const { parts: q, bones } = b;
  const out = {}, len = (k) => Math.hypot(q[k][6], q[k][7]) * PX, own = (k) => aim(q[k][6], q[k][7]);
  const sole = (k) => (q[k][3] - q[k][5]) * PX;
  // Standing, the hip is as high as the legs are long: a low hip bends the knees.
  const tall = (len('ft') + len('fs') + sole('fe') - bones.hf[1] * PX + len('nt') + len('ns') + sole('ne') - bones.hn[1] * PX) / 2;
  const hx = j[0], hy = j[1] * (tall / 47);
  const lean = Math.atan2(j[2] - j[0], j[1] - j[3]) - 0.03;
  out.t = [hx, hy, lean, breath];
  const on = (k) => { const [x, y] = turn(bones[k][0] * PX, bones[k][1] * PX * breath, lean); return [hx + x, hy + y]; };
  const [nx, ny] = on('neck');
  const nod = Math.atan2(j[4] - j[2], j[3] - j[5]) - 0.227;
  out.h = [nx, ny, nod * 0.85, 1];
  // Arms: the joints say which way each bone points, the puppet knows how long it is.
  const arm = (s, at, ex, ey, wx, wy, side) => {
    const [x, y] = on(at), a = aim(ex - (j[2] + side), ey - (j[3] + 7)), f = aim(wx - ex, wy - ey);
    const [kx, ky] = [x + Math.cos(a) * len(`${s}u`), y + Math.sin(a) * len(`${s}u`)];
    out[`${s}u`] = [x, y, a - own(`${s}u`), 1];
    out[`${s}f`] = [kx, ky, f - own(`${s}f`), 1];
    out[`${s}h`] = [kx + Math.cos(f) * len(`${s}f`), ky + Math.sin(f) * len(`${s}f`), f - own(`${s}f`), 1];
  };
  arm('n', 'sn', j[6], j[7], j[8], j[9], -7);
  arm('f', 'sf', j[10], j[11], j[12], j[13], 5);
  // Legs: the feet stay where the pose puts them, and the knees find their place.
  const leg = (s, at, fx, fy, deep) => {
    const [x, y] = out.t[2] ? [hx + bones[at][0] * PX, hy + bones[at][1] * PX] : on(at);
    // Drawn at an angle, one leg is a little longer than the other: both reach the ground.
    const foot = sole(`${s}e`), fit = (tall + deep - foot - bones[at][1] * PX + 0.8) / (len(`${s}t`) + len(`${s}s`));
    const l1 = len(`${s}t`) * fit, l2 = len(`${s}s`) * fit;
    // A foot left far behind stands on its toes.
    const behind = Math.max(0, x - fx - 13) * 0.034, tip = Math.min(0.8, behind + Math.max(0, -fy - 1) * 0.05);
    const ax = fx + tip * 3, ay = fy + deep - foot - Math.sin(tip) * 8;
    let dx = ax - x, dy = ay - y;
    const d = Math.min(l1 + l2 - 0.05, Math.max(Math.abs(l1 - l2) + 1, Math.hypot(dx, dy))), a = aim(dx, dy);
    dx = Math.cos(a) * d; dy = Math.sin(a) * d;
    const up = a - Math.acos(Math.max(-1, Math.min(1, (l1 * l1 + d * d - l2 * l2) / (2 * l1 * d))));
    const [kx, ky] = [x + Math.cos(up) * l1, y + Math.sin(up) * l1];
    out[`${s}t`] = [x, y, up - own(`${s}t`), fit];
    out[`${s}s`] = [kx, ky, aim(x + dx - kx, y + dy - ky) - own(`${s}s`), fit];
    out[`${s}e`] = [x + dx, y + dy, tip, 1];
  };
  // A folded arm shows its forearm, not its elbow.
  out.folded = Math.abs(Math.atan2(Math.sin(out.nf[2] + own('nf') - out.nu[2] - own('nu')), Math.cos(out.nf[2] + own('nf') - out.nu[2] - own('nu')))) > 1.6;
  leg('f', 'hf', j[16], j[17], -1);
  leg('n', 'hn', j[20], j[21], 1.5);
  return out;
}

// ── Drawing ──

const BACK = ['fh', 'ff', 'fu', 'fe', 'fs', 'ft', 'ne', 'ns', 'nt', 't', 'h'];
const FRONT = ['nh', 'nf', 'nu'];
const FOLDED = ['nu', 'nh', 'nf'];

// `r` is the size of the picture: 1, or a half, or a quarter.
function part(c, im, r, q, pad, at, flip = 1) {
  const w = q[2] + 2 * pad, h = q[3] + 2 * pad;
  c.save();
  c.translate(at[0], at[1]);
  c.rotate(at[2]);
  c.scale(PX * flip, PX * at[3]);
  c.drawImage(im, (q[0] - pad) * r, (q[1] - pad) * r, w * r, h * r, -q[4] - pad, -q[5] - pad, w, h);
  c.restore();
}

// Someone who is not loaded yet, or never will be: the same body, in the dark.
function dark(c, b, at, all, grow, color) {
  c.fillStyle = c.strokeStyle = color;
  c.lineCap = c.lineJoin = 'round';
  for (const k of all) {
    const q = b.parts[k], w = q[2] * PX, h = q[3] * PX;
    c.save();
    c.translate(at[k][0], at[k][1]);
    c.rotate(at[k][2]);
    c.beginPath();
    if (k === 't' || k === 'h' || !q[6]) {
      const r = Math.min(w, h) * (k === 't' ? 0.3 : 0.45);
      c.roundRect(-q[4] * PX - grow, -q[5] * PX - grow, w + 2 * grow, h + 2 * grow, r + grow);
      c.fill();
    } else {
      c.lineWidth = w * 0.62 + 2 * grow;
      c.moveTo(0, 0);
      c.lineTo(q[6] * PX, q[7] * PX);
      c.stroke();
    }
    c.restore();
  }
}

const seedOf = (id) => [...id].reduce((n, l) => (n * 31 + l.charCodeAt(0)) % 9973, 7);

// The face over the face: shut eyes when it blinks or takes a blow, an open mouth when it speaks.
function face(c, im, r, b, id, at, o, hurt, flip) {
  const t = o.t ?? 0, q = b.parts;
  if (q.b && (hurt || o.sleep || (t && (t + seedOf(id) * 7) % 3700 < 130))) part(c, im, r, q.b, 0, at.h, flip);
  if (!o.talk && !hurt) return;
  // Lips that move like words: never the same length twice in a row.
  const beat = hurt ? 3 : [2, 0, 3, 1, 0, 2, 3, 0, 1, 2, 0][Math.floor(t / 95) % 11];
  const m = beat && (q[`m${beat}`] || q.m1);
  if (m) part(c, im, r, m, 0, at.h, flip);
}

// Whose side they are on: a kerchief round the neck, in the colour of the gang.
function scarf(c, at, color, sway) {
  c.save();
  c.translate(at.h[0], at.h[1]);
  c.rotate(at.t[2]);
  c.lineJoin = c.lineCap = 'round';
  c.fillStyle = color;
  c.strokeStyle = INK;
  c.lineWidth = 1.1;
  c.beginPath();
  c.moveTo(-6, 3.2);
  c.quadraticCurveTo(0.5, 7.6, 6, 4.2);
  c.quadraticCurveTo(7.4, 6, 6.2, 7.6);
  c.lineTo(5.4 + sway, 14.5);
  c.quadraticCurveTo(-1.5, 11.5, -6.6, 6.4);
  c.closePath();
  c.fill();
  c.stroke();
  // Two folds, and the light on the roll.
  c.lineWidth = 0.7;
  c.beginPath();
  c.moveTo(-5.4, 5.8); c.quadraticCurveTo(0.5, 9.6, 5.8, 7);
  c.moveTo(1.2, 9.2); c.lineTo(3.2 + sway * 0.7, 12);
  c.stroke();
  c.strokeStyle = 'rgba(247,240,226,.45)';
  c.beginPath();
  c.moveTo(-4, 5.2); c.quadraticCurveTo(0.5, 7.8, 4.2, 6);
  c.stroke();
  c.restore();
}

// The coat closes over the hand that is inside it.
function lapel(c, at) {
  c.save();
  c.translate(at.nh[0], at.nh[1]);
  c.rotate(at.t[2] + 0.12);
  c.fillStyle = INK;
  c.beginPath();
  c.moveTo(-1.6, -7);
  c.quadraticCurveTo(2.6, -1, 0.6, 8);
  c.quadraticCurveTo(0.2, 0, -1.6, -7);
  c.fill();
  c.restore();
}

/**
 * One person. o: who (a portrait's name); coat (the colour of their side); look (-1: over the shoulder);
 * hidden (the front hand is inside the coat); t (the game's clock in milliseconds: they blink); talk (true: they speak); sleep (eyes shut);
 * flat (one colour, no face: a shadow; `carve` cuts the front arm out of the body so that it still reads);
 * plain (no paper edge: daylight); shade (the colour of the light on them: a dark room).
 */
export function figure(c, x, y, s, dir, j, o = {}, breath = 1) {
  const id = BODIES[o.who] ? o.who : STREET[0], b = BODIES[id];
  if (!kept.has(id)) load(id);
  const m = c.getTransform(), got = kept.get(id), it = got?.im ? sized(got, Math.hypot(m.a, m.b) * s * PX) : {}, at = pose(b, j, 1 + (breath - 1) * 1.6);
  const flip = o.look === -1 ? -1 : 1;
  const back = BACK, front = (at.folded ? FOLDED : FRONT).filter((k) => !(o.hidden && k === 'nh'));
  const hand = { nh: j[22] > 0.5 ? 'nx' : 'no', fh: j[23] > 0.5 ? 'fx' : 'fo' };
  const body = { bones: b.bones, parts: { ...b.parts, nh: b.parts[hand.nh], fh: b.parts[hand.fh] } }, q = body.parts;
  const lay = (im, all, pad) => { for (const k of all) part(c, im, it.r, q[k], pad, at[k], k === 'h' ? flip : 1); };
  c.save();
  c.translate(x, y);
  c.scale(s * dir, s);
  if (o.flat) {
    const im = it.im && (it.flats[o.flat] ||= flat(it.im, it.r, o.flat));
    const put = (all, pad) => (im ? lay(im, all, 1) : dark(c, body, at, all, 0, o.flat));
    put(back);
    if (o.carve) {
      c.globalCompositeOperation = 'destination-out';
      if (im) lay(it.halo, front, HALO + 1); else dark(c, body, at, front, 1.6, INK);
      c.globalCompositeOperation = 'source-over';
    }
    put(front);
  } else if (!it.im) {
    if (!o.plain) dark(c, body, at, [...back, ...front], 1.7, PAPER);
    dark(c, body, at, [...back, ...front], 0, '#2b2926');
  } else {
    const { im, halo } = o.shade ? (it.dim[o.shade] ||= { im: shaded(it.im, o.shade), halo: shaded(it.halo, o.shade) }) : it;
    if (!o.plain) lay(halo, [...back, ...front], HALO + 1);
    lay(it.ink, [...back, ...front], EDGE + 1);
    lay(im, back, 0);
    face(c, im, it.r, b, id, at, o, j[24] > 0.5, flip);
    if (o.coat) scarf(c, at, o.coat, (at.t[2] - at.h[2]) * 6);
    lay(im, front, 0);
    if (o.hidden) lapel(c, at);
  }
  c.restore();
}

// The middle of the head of somebody standing.
function middle(b) {
  const at = pose(b, P.idle, 1).h, h = b.parts.h, [x, y] = turn((h[2] / 2 - h[4]) * PX, (h[3] / 2 - h[5]) * PX, at[2]);
  return [at[0] + x, at[1] + y];
}

/** Somebody from the chest up, for a window or a small picture: the middle of the head at (x, y). */
export function bust(c, x, y, s, who, o = {}) {
  const [hx, hy] = middle(BODIES[who] || BODIES[STREET[0]]);
  c.save();
  c.beginPath();
  c.rect(x - 60 * s, y - 60 * s, 120 * s, (60 + (o.deep || 24)) * s);
  c.clip();
  figure(c, x - hx * s * (o.dir || 1), y - hy * s, s, o.dir || 1, o.pose || P.idle, { ...o, who });
  c.restore();
}

/** Where the hands, the mouth and the eyes of a person are, in units from their feet, facing right. */
export function spots(who, j) {
  const b = BODIES[who] || BODIES[STREET[0]], at = pose(b, j, 1), { h, m1, b: lids } = b.parts;
  const tip = (k) => { const [x, y] = turn(1, 7, at[k][2]); return [at[k][0] + x, at[k][1] + y]; };
  // The middle of a patch of the face; some faces have none, and theirs is a guess.
  const spot = (q, x, y) => { const [u, v] = q ? turn((q[2] / 2 - q[4]) * PX, (q[3] / 2 - q[5]) * PX, at.h[2]) : turn((h[2] * x - h[4]) * PX, (h[3] * y - h[5]) * PX, at.h[2]); return [at.h[0] + u, at.h[1] + v]; };
  return { near: tip('nh'), far: tip('fh'), mouth: spot(m1, 0.85, 0.8), eyes: spot(lids, 0.8, 0.52) };
}

/** One standing person as a picture of their own, `tall` pixels high: for a street, a list, a map. */
export async function puppetImage(id, tall = 220, o = {}) {
  await ready([id]);
  const s = tall / 116, cv = canvas(Math.ceil(s * 64), Math.ceil(tall)), c = cv.getContext('2d');
  figure(c, cv.width / 2, tall - 6 * s, s, o.dir || 1, o.pose || P.idle, { ...o, who: id });
  return cv;
}
