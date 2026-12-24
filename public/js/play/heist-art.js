// Everything the robbery draws: what can be taken, the eight rooms, and who is on watch.
// Units: one is about a pixel on a small phone. A thing stands on (0, 0) and grows upwards, so y is negative.

import { P, figure, mix } from './corner.js';

export const INK = '#121110', PAPER = '#f6f1e3', RED = '#c8201a', GOLD = '#e3ac2e';
const DRED = '#8f1d16', WOOD = '#8a5a2b', PLANK = '#b07a3e', STEEL = '#949ba0', DARK = '#2b2926', PALE = '#ffd98a';

export function pen(c) {
  const done = (f, l, s) => { if (f) { c.fillStyle = f; c.fill(); } if (l) { c.lineWidth = l; c.strokeStyle = s || INK; c.lineJoin = 'round'; c.stroke(); } };
  return {
    c,
    r(x, y, w, h, f, rad = 0, l = 2.2, s) { c.beginPath(); if (rad) c.roundRect(x, y, w, h, rad); else c.rect(x, y, w, h); done(f, l, s); },
    p(f, pts, l = 2.2, s) { c.beginPath(); for (let i = 0; i < pts.length; i += 2) c.lineTo(pts[i], pts[i + 1]); c.closePath(); done(f, l, s); },
    l(w, s, ...pts) { c.beginPath(); c.moveTo(pts[0], pts[1]); for (let i = 2; i < pts.length; i += 2) c.lineTo(pts[i], pts[i + 1]); c.lineWidth = w; c.strokeStyle = s; c.lineCap = c.lineJoin = 'round'; c.stroke(); },
    o(x, y, r, f, l = 2.2, s, ry = r) { c.beginPath(); c.ellipse(x, y, r, ry, 0, 0, 7); done(f, l, s); },
    a(x, y, r, a, b, w, s) { c.beginPath(); c.arc(x, y, r, a, b); c.lineWidth = w; c.strokeStyle = s; c.lineCap = 'round'; c.stroke(); },
    t(text, x, y, size, f, font = '900', face = '"Libre Franklin",sans-serif') { c.font = `${font} ${size}px ${face}`; c.fillStyle = f; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(text, x, y); },
    at(x, y, turn, go) { c.save(); c.translate(x, y); if (turn) c.rotate(turn); go(); c.restore(); },
  };
}

// ── What can be taken ── [width, height, draw(pen, taken), name in English, name in French]

const bill = (q, x, y, w = 15, f = '#9fbf8a') => { q.r(x, y, w, 7, f, 0, 1.6); q.o(x + w / 2, y + 3.5, 1.8, '#4f7a4a', 0); };
const stack = (q, x, y, n) => { for (let i = 0; i < n; i++) bill(q, x + (i % 2), y - i * 4); };
const bottle = (q, x, y, f, h = 26) => { q.p(f, [x - 5, y, x - 5, y - h * 0.6, x - 2, y - h * 0.74, x - 2, y - h, x + 2, y - h, x + 2, y - h * 0.74, x + 5, y - h * 0.6, x + 5, y], 1.8); q.r(x - 4, y - h * 0.48, 8, 7, PAPER, 0, 1); };
const wheel = (q, x, y, r) => { q.o(x, y, r, DARK); q.o(x, y, r * 0.74, '#d9dcd8', 1.6); for (let i = 0; i < 5; i++) { const a = i * 1.257 - 0.3; q.l(3.4, STEEL, x, y, x + Math.cos(a) * r * 0.6, y + Math.sin(a) * r * 0.6); } q.o(x, y, r * 0.2, GOLD, 1.4); };
const cup = (q, x, y, k) => { q.a(x - 7 * k, y - 21 * k, 4 * k, 1.4, 5, 2, INK); q.a(x + 7 * k, y - 21 * k, 4 * k, -1.9, 1.8, 2, INK); q.p(GOLD, [x - 8 * k, y - 28 * k, x + 8 * k, y - 28 * k, x + 5 * k, y - 14 * k, x + 1.6 * k, y - 11 * k, x + 1.6 * k, y - 6 * k, x - 1.6 * k, y - 6 * k, x - 1.6 * k, y - 11 * k, x - 5 * k, y - 14 * k], 1.8); q.r(x - 6 * k, y - 6 * k, 12 * k, 6 * k, DARK, 0, 1.6); };
const watch = (q, x, y, f) => { q.r(x - 3, y - 12, 6, 24, f, 1, 1.4); q.o(x, y, 6, PAPER, 1.8); q.l(1.3, INK, x, y - 3.6, x, y, x + 2.6, y + 1); };

function safe(q, open, w, h, body = '#4d5a63') {
  const x = -w / 2;
  q.r(x + 4, -5, 9, 5, INK, 0, 0); q.r(-x - 13, -5, 9, 5, INK, 0, 0);
  q.r(x, -h, w, h - 4, body, 3, 2.6);
  if (open) {
    q.r(x + 6, -h + 6, w - 12, h - 16, '#0c0b0a', 0, 2);
    q.l(2, '#4a4640', x + 7, -h / 2 - 2, -x - 7, -h / 2 - 2);
    q.p('#6d7b85', [x + 6, -h + 6, x - 9, -h + 1, x - 9, -7, x + 6, -10], 2.4);
    q.o(x - 2, -h / 2, 3.4, GOLD, 1.6);
    return;
  }
  q.r(x + 5, -h + 5, w - 10, h - 14, '#6d7b85', 2, 2);
  q.l(1.6, 'rgba(246,241,227,.45)', x + 9, -h + 9, -x - 12, -h + 9);
  q.o(-3, -h / 2 - 1, h * 0.21, PAPER, 2.2); q.o(-3, -h / 2 - 1, h * 0.12, DARK, 1.4);
  for (let i = 0; i < 12; i++) { const a = i * 0.5236; q.l(1.2, INK, -3 + Math.cos(a) * h * 0.16, -h / 2 - 1 + Math.sin(a) * h * 0.16, -3 + Math.cos(a) * h * 0.2, -h / 2 - 1 + Math.sin(a) * h * 0.2); }
  q.l(3.4, GOLD, w / 2 - 12, -h / 2 - 8, w / 2 - 12, -h / 2 + 7); q.o(w / 2 - 12, -h / 2, 2.8, GOLD, 1.4);
  q.r(x + 1, -h + 8, 4, 8, STEEL, 0, 1.4); q.r(x + 1, -20, 4, 8, STEEL, 0, 1.4);
}

function crate(q, open, w, h, stamp) {
  const x = -w / 2;
  q.r(x, -h, w, h, open ? '#3a2512' : PLANK, 0, 2.6);
  if (open) { q.l(2.4, '#e2c46f', x + 8, -h + 9, x + 16, -h + 3, x + 24, -h + 10, x + 34, -h + 2, x + 44, -h + 9); q.r(x, -h * 0.55, w, h * 0.55, PLANK, 0, 2.6); q.at(w * 0.3, -h * 0.4, -0.9, () => q.r(-4, -h * 0.55, 7, h * 0.95, '#c08a4a', 0, 2.2)); return; }
  for (let i = 1; i < 4; i++) q.l(1.4, 'rgba(18,17,16,.5)', x + 7, -h + (i * h) / 4, -x - 7, -h + (i * h) / 4);
  q.p('#c08a4a', [x, -h, x + 8, -h, -x, -8, -x, 0, -x - 8, 0, x, -h + 8], 2);
  q.r(x, -h, 7, h, '#c08a4a', 0, 2); q.r(-x - 7, -h, 7, h, '#c08a4a', 0, 2);
  q.r(-24, -h * 0.5 - 7, 48, 14, '#d8b47a', 0, 1.6); q.t(stamp, 0, -h * 0.5 + 0.6, 9, DRED);
}

export const THINGS = {
  till: [62, 54, (q, o) => {
    if (o) { q.r(-31, -15, 62, 15, WOOD, 2); q.r(-27, -14, 54, 8, '#0c0b0a', 0, 1.6); for (const x of [-13, 0, 13]) q.l(1.8, WOOD, x, -14, x, -6); }
    else { q.r(-28, -17, 56, 17, WOOD, 2); q.r(-8, -11, 16, 4.6, GOLD, 2, 1.6); }
    q.p(DRED, [-26, -17, 26, -17, 21, -42, -21, -42]);
    for (let y = 0; y < 3; y++) for (let x = 0; x < 5; x++) q.o(-15 + x * 7.5, -37 + y * 7, 2.3, x === 4 ? GOLD : PAPER, 1.1);
    q.r(-16, -54, 32, 12, DARK, 2); q.t(o ? '0.00' : '$ $ $', 0, -47.4, 8.6, PALE);
  }, 'Cash register', 'Caisse'],
  jukebox: [58, 88, (q, o) => {
    const c = q.c;
    c.beginPath(); c.moveTo(-28, 0); c.lineTo(-28, -58); c.arc(0, -58, 28, Math.PI, 0); c.lineTo(28, 0); c.closePath();
    c.fillStyle = WOOD; c.fill(); c.lineWidth = 2.6; c.strokeStyle = INK; c.stroke();
    q.a(0, -58, 23, Math.PI, 0, 5, o ? '#5b4a34' : GOLD); q.a(0, -58, 17, Math.PI, 0, 4, o ? '#4a2a26' : RED);
    q.l(5, o ? '#5b4a34' : GOLD, -23, -58, -23, -8); q.l(5, o ? '#5b4a34' : GOLD, 23, -58, 23, -8);
    q.r(-14, -62, 28, 17, o ? DARK : '#ffe7ad', 2); q.o(-3, -52, 6, INK, 0); q.o(-3, -52, 2, RED, 0); q.l(1.8, STEEL, 9, -59, 6, -51, 1, -51);
    for (let i = 0; i < 6; i++) q.r(-15 + i * 5, -41, 4, 5, i % 2 ? PAPER : RED, 0, 1);
    if (o) { q.r(-15, -30, 30, 25, '#0c0b0a', 0, 2.2); q.p('#a37040', [15, -30, 27, -26, 27, -2, 15, -5]); }
    else { q.r(-15, -30, 30, 25, '#a37040', 0, 2.2); for (let i = 0; i < 4; i++) q.l(1.8, INK, -10 + i * 7, -26, -10 + i * 7, -10); q.o(0, -7.5, 1.8, GOLD, 1); }
  }, 'Jukebox', 'Juke-box'],
  whisky: [66, 44, (q, o) => {
    if (!o) [-23, -11.5, 0, 11.5, 23].forEach((x, i) => bottle(q, x, -6, ['#7a4526', '#3f6b46', '#b5722c', '#7a4526', '#3f6b46'][i], 34));
    else q.at(18, -10, 1.35, () => bottle(q, 0, 0, '#3f6b46', 26));
    q.r(-32, -8, 64, 8, PLANK, 0, 2.4); q.p(WOOD, [-26, 0, -20, 0, -26, 10], 1.8); q.p(WOOD, [26, 0, 20, 0, 26, 10], 1.8);
  }, 'Good whisky', 'Bon whisky'],
  safe: [48, 48, (q, o) => safe(q, o, 48, 48), 'Safe', 'Coffre'],
  bigsafe: [62, 68, (q, o) => safe(q, o, 62, 68, '#3f4a42'), 'Big safe', 'Gros coffre'],
  tin: [46, 28, (q, o) => {
    q.r(-22, -20, 44, 20, '#3f6b46', 3, 2.4);
    if (o) { q.r(-19, -22, 38, 9, '#0c0b0a', 0, 1.8); q.p('#58895f', [-22, -21, 22, -21, 17, -33, -17, -33]); }
    else { bill(q, -17, -24, 14); q.p('#58895f', [-22, -19, 22, -19, 19, -26, -19, -26]); q.r(-5, -20, 10, 9, GOLD, 1, 1.8); q.l(1.8, INK, 0, -16.5, 0, -14); q.a(0, -26, 6, Math.PI, 0, 2.6, INK); }
  }, 'Cash tin', 'Boîte à fric'],
  radios: [68, 48, (q, o) => {
    const one = (x, y, f) => { q.r(x, y, 30, 15, DARK, 2, 2); q.r(x + 8, y + 3, 14, 5, f, 0, 1); q.o(x + 4.5, y + 7.5, 2.4, STEEL, 1); q.o(x + 25.5, y + 7.5, 2.4, STEEL, 1); for (let i = 0; i < 4; i++) q.r(x + 8 + i * 3.6, y + 10, 2.6, 2.4, PAPER, 0, 0); };
    if (!o) { one(-32, -22, GOLD); one(1, -22, '#7fb2c8'); one(-20, -38, RED); q.l(1.8, RED, 10, -31, 18, -33, 20, -26); q.l(1.8, GOLD, 10, -28, 16, -28, 19, -23); }
    else { q.l(1.8, RED, -14, -7, -8, -14, 2, -8, 8, -13); q.l(1.8, GOLD, -18, -7, -12, -10, -2, -8); }
    q.r(-34, -7, 68, 7, STEEL, 0, 2.4); q.l(2.4, INK, -28, 0, -28, 8); q.l(2.4, INK, 28, 0, 28, 8);
  }, 'Car radios', 'Autoradios'],
  rims: [56, 66, (q, o) => {
    q.l(4, INK, -22, -64, 22, -64);
    if (o) { for (const x of [-14, 14]) q.a(x, -60, 4, 0, 3.1, 2.6, STEEL); return; }
    wheel(q, 13, -46, 15); wheel(q, -13, -40, 16); wheel(q, 8, -17, 16);
  }, 'Chrome rims', 'Jantes chromées'],
  engine: [70, 62, (q, o) => {
    q.l(2.6, INK, 0, -200, 0, -56); for (let y = -196; y < -58; y += 9) q.o(0, y, 2.6, STEEL, 1.4);
    if (o) { q.a(0, -51, 6, -1.4, 2.8, 4, STEEL); return; }
    q.a(0, -52, 5, -3, 1, 3.4, GOLD);
    q.p('#6a6f74', [-26, -8, -30, -30, -20, -40, 20, -40, 30, -30, 26, -8]);
    q.r(-29, -46, 24, 14, DRED, 2); q.r(5, -46, 24, 14, DRED, 2); for (const x of [-24, -17, -10, 10, 17, 24]) q.o(x, -39, 1.8, PALE, 1);
    q.o(0, -20, 10, STEEL); q.o(0, -20, 4, DARK, 1.4); q.o(19, -14, 6, STEEL, 1.8); q.l(2.4, INK, 9, -26, 21, -20); q.l(2.4, INK, 5, -11, 17, -8);
    q.r(-26, -9, 52, 8, DARK, 2);
  }, 'V8 engine', 'Moteur V8'],
  table: [92, 62, (q, o) => {
    q.r(-46, -40, 92, 7, PLANK, 0, 2.4); q.p(WOOD, [-40, -33, -34, -33, -37, 0, -41, 0], 2); q.p(WOOD, [40, -33, 34, -33, 37, 0, 41, 0], 2);
    if (!o) { stack(q, -42, -47, 4); stack(q, -24, -47, 2); stack(q, 27, -47, 3); }
    else q.r(-38, -43, 13, 3, PAPER, 0, 1.4);
    q.r(-3, -51, 26, 11, DARK, 4); q.o(10, -46, 4, PAPER, 1.4); q.r(-6, -57, 32, 6, DARK, 3, 2);
  }, 'Tonight’s bets', 'Paris du soir'],
  cigar: [48, 32, (q, o) => {
    q.r(-22, -16, 44, 16, '#7a4526', 1, 2.4); q.r(-9, -12, 18, 8, GOLD, 1, 1.6);
    q.p('#96582f', [-22, -16, 22, -16, 19, -31, -19, -31]);
    if (o) q.r(-18, -18, 36, 5, '#0c0b0a', 0, 1.4); else for (let i = 0; i < 4; i++) bill(q, -19 + i * 9, -22, 11);
    q.r(-24, 0, 48, 5, WOOD, 0, 2);
  }, 'Cigar box', 'Boîte à cigares'],
  board: [78, 58, (q, o) => {
    if (o) { q.r(-22, -48, 44, 38, STEEL, 2, 2.4); q.r(-17, -43, 34, 28, '#0c0b0a', 0, 2); q.at(6, 2, 0.35, () => { q.r(-38, -2, 76, 13, '#1f2f27', 0, 2.4); }); return; }
    q.r(-39, -58, 78, 54, WOOD, 0, 2.4); q.r(-35, -54, 70, 46, '#1f2f27', 0, 1.6);
    [['LADY', '3', -46], ['ROCKY', '7', -36], ['ACE', '12', -26]].forEach(([a, b, y]) => { q.t(a, -14, y, 8, PAPER, '700'); q.t(b, 20, y, 8.6, PALE); });
    q.a(-1, -17, 8, 0, 7, 1.8, RED); q.t('$', -1, -16.4, 10, RED);
  }, 'Safe behind the board', 'Coffre derrière le tableau'],
  desk: [70, 52, (q, o) => {
    q.r(-35, -44, 70, 8, PLANK, 0, 2.4); q.r(-32, -36, 28, 36, WOOD, 0, 2.4); q.r(4, -36, 28, 36, WOOD, 0, 2.4);
    for (const x of [-29, 7]) for (const y of [-33, -21]) { q.r(x, y, 22, 10, '#a37040', 0, 1.6); q.o(x + 11, y + 5, 1.8, GOLD, 1); }
    if (o) { q.r(4, -34, 30, 12, '#a37040', 0, 2.2); q.r(7, -34, 24, 5, '#0c0b0a', 0, 1.4); } else q.r(14, -31, 8, 7, GOLD, 1, 1.6);
    q.p('#3f6b46', [-28, -52, -12, -52, -9, -46, -31, -46], 1.8); q.l(2, INK, -20, -52, -20, -44);
  }, 'Locked drawer', 'Tiroir fermé'],
  crate: [64, 52, (q, o) => crate(q, o, 64, 52, 'ORANGES'), 'Crate of “oranges”', 'Caisse d’« oranges »'],
  fish: [58, 34, (q, o) => {
    if (!o) { for (const [x, a, f] of [[-15, -0.4, '#8fa8b2'], [3, 0.25, '#a9bcc2'], [17, -0.2, '#8fa8b2']]) q.at(x, -23, a, () => { q.o(0, 0, 12, f, 1.8, INK, 5); q.p(f, [-10, 0, -18, -6, -18, 6], 1.8); q.o(6, -1, 1.4, INK, 0); }); bill(q, -5, -21, 14); }
    q.r(-28, -20, 56, 20, '#d8e2e0', 0, 2.4); q.l(1.6, 'rgba(18,17,16,.45)', -26, -10, 26, -10);
    for (const x of [-20, -6, 9, 21]) q.p('#fff', [x - 5, -20, x, -26, x + 5, -20], 1.4);
  }, 'Fish box', 'Bac à poissons'],
  video: [72, 60, (q, o) => {
    if (!o) { q.r(-26, -56, 38, 25, '#c9a26a', 0, 2.2); q.t('VCR', -7, -43, 10.5, INK); q.r(-34, -31, 34, 25, '#b98f55', 0, 2.2); q.t('TV', -17, -18, 11, INK); q.r(0, -31, 34, 25, '#c9a26a', 0, 2.2); q.t('TV', 17, -18, 11, INK); q.l(2, DRED, -17, -30, -17, -27); }
    else q.r(-26, -11, 20, 4, '#b98f55', 0, 1.6);
    q.r(-36, -7, 72, 7, STEEL, 0, 2.4); q.l(2.6, INK, -32, 0, -32, 9); q.l(2.6, INK, 32, 0, 32, 9);
  }, 'Video recorders', 'Magnétoscopes'],
  bales: [62, 64, (q, o) => {
    if (o) { q.r(-30, -8, 60, 8, WOOD, 0, 2.2); q.l(2, '#d8cfb0', -18, -9, -8, -13, 3, -9); return; }
    for (const [x, y] of [[-30, -28], [0, -28], [-15, -54]]) { q.r(x, y, 30, 22, '#cdbf9c', 4, 2.4); q.l(1.8, DRED, x + 15, y + 1, x + 15, y + 21); q.l(1.8, DRED, x + 2, y + 11, x + 28, y + 11); }
    q.r(-32, -6, 64, 6, WOOD, 0, 2.2);
  }, 'Tied bales', 'Ballots ficelés'],
  gate: [60, 60, (q, o) => {
    q.r(-29, -32, 58, 5, PLANK, 0, 2.2); q.l(3.4, INK, -20, -27, -14, 0); q.l(3.4, INK, 20, -27, 14, 0);
    q.r(-18, -50, 36, 18, RED, 2, 2.4);
    if (o) { q.r(-14, -52, 28, 8, '#0c0b0a', 0, 1.8); } else { q.l(2.6, INK, -7, -46, 7, -46); bill(q, -6, -55, 13); q.t('GATE', 0, -38.5, 9.6, PAPER); }
    q.at(24, -34, 0.2, () => q.r(-5, -6, 10, 6, PALE, 0, 1.4));
  }, 'Ticket money', 'Argent des tickets'],
  locker: [54, 92, (q, o) => {
    q.r(-27, -92, 54, 90, '#4f6f7c', 0, 2.6); q.r(-27, -2, 54, 2, INK, 0, 0);
    q.r(-24, -88, 22, 83, '#6b8d9a', 0, 2); for (let i = 0; i < 3; i++) q.l(2, INK, -19, -81 + i * 5, -8, -81 + i * 5); q.l(3, INK, -6, -48, -6, -40);
    if (o) { q.r(2, -88, 22, 83, '#0c0b0a', 0, 2); q.l(2, STEEL, 4, -70, 22, -70); q.p('#6b8d9a', [24, -88, 36, -84, 36, -1, 24, -5]); }
    else { q.r(2, -88, 22, 83, '#6b8d9a', 0, 2); for (let i = 0; i < 3; i++) q.l(2, INK, 7, -81 + i * 5, 18, -81 + i * 5); q.r(4, -49, 9, 8, GOLD, 1, 1.8); q.a(8.5, -50, 3.4, Math.PI, 0, 2, INK); }
  }, 'Fighter’s locker', 'Casier du boxeur'],
  belt: [78, 44, (q, o) => {
    q.r(-39, -44, 78, 42, WOOD, 0, 2.4); q.r(-34, -39, 68, 32, o ? '#d8cfb0' : DRED, 0, 1.6);
    if (o) { q.l(1.6, INK, -4, -36, 0, -32, -3, -28); return; }
    q.r(-32, -29, 64, 12, INK, 2, 0); q.o(0, -23, 13, GOLD, 2); q.o(0, -23, 7.5, RED, 1.6); q.t('1', 0, -22.4, 10, PAPER); q.r(-28, -29, 10, 12, GOLD, 1, 1.6); q.r(18, -29, 10, 12, GOLD, 1, 1.6);
  }, 'Champion’s belt', 'Ceinture de champion'],
  trophies: [68, 48, (q, o) => {
    if (!o) { cup(q, -19, -7, 1); cup(q, 3, -7, 1.32); cup(q, 23, -7, 0.86); } else q.l(1.4, 'rgba(18,17,16,.4)', -24, -9, -14, -9, 0, -9);
    q.r(-34, -7, 68, 7, WOOD, 0, 2.4); q.p(WOOD, [-28, 0, -22, 0, -28, 9], 1.8); q.p(WOOD, [28, 0, 22, 0, 28, 9], 1.8);
  }, 'Old cups', 'Vieilles coupes'],
  rings: [56, 34, (q, o) => {
    q.p('#3b2147', [-24, 0, 24, 0, 28, -22, -28, -22], 2.4);
    for (let r = 0; r < 2; r++) for (let i = 0; i < 4 - r; i++) { const x = -18 + r * 6 + i * 12, y = -13 + r * 8; if (o) q.l(1.8, INK, x - 3, y, x + 3, y); else { q.a(x, y, 3.6, 0, 7, 2.2, GOLD); q.p('#cfeaf0', [x - 2.6, y - 5, x, y - 8, x + 2.6, y - 5, x, y - 2.4], 1.1); } }
    q.p('rgba(207,234,240,.35)', [-28, -22, 28, -22, 22, -33, -22, -33], 1.8);
  }, 'Wedding rings', 'Alliances'],
  watches: [54, 36, (q, o) => {
    q.r(-26, -34, 52, 34, '#d8cfb0', 2, 2.4);
    for (let i = 0; i < 4; i++) { const x = -18.5 + i * 12.4; if (o) q.l(1.6, 'rgba(18,17,16,.5)', x, -26, x, -8); else watch(q, x, -17, [WOOD, INK, DRED, GOLD][i]); }
  }, 'Watches', 'Montres'],
  guitar: [36, 88, (q, o) => {
    q.o(0, -86, 2.6, STEEL, 1.6);
    if (o) return;
    q.r(-3, -82, 6, 48, '#5b3518', 0, 2); q.r(-5, -90, 10, 12, DARK, 1, 1.8);
    q.o(0, -32, 11.5, '#c9862e', 2.4); q.o(0, -13, 16, '#c9862e', 2.4, INK, 13); q.o(0, -31, 9.5, '#c9862e', 0); q.o(0, -16, 11, '#c9862e', 0);
    q.o(0, -26, 5, DARK, 1.8); q.l(1, PAPER, -1.3, -78, -1.3, -10); q.l(1, PAPER, 1.3, -78, 1.3, -10); q.r(-7, -11, 14, 3.4, DARK, 0, 0);
  }, 'Somebody’s guitar', 'Une guitare'],
  washer: [56, 68, (q, o) => {
    q.r(-28, -68, 56, 66, '#e9ece6', 3, 2.6); q.r(-28, -68, 56, 12, '#7fa6a0', 3, 2.2); q.o(-19, -62, 3.2, PAPER, 1.4); q.o(-9, -62, 3.2, PAPER, 1.4); q.r(4, -65, 19, 6, o ? '#4a4640' : RED, 0, 1.4);
    if (o) { q.o(-2, -30, 19, '#0c0b0a', 2.6); q.o(25, -30, 8, '#bcd6d8', 2.6, INK, 19); return; }
    q.o(0, -30, 21, STEEL, 2.4); q.o(0, -30, 16, '#6f9fb0', 1.8);
    q.c.save(); q.c.beginPath(); q.c.arc(0, -30, 15, 0, 7); q.c.clip(); for (const [x, y, a] of [[-9, -27, 0.5], [3, -34, -0.6], [-4, -20, 0.1], [8, -23, 1], [-10, -39, -0.3]]) q.at(x, y, a, () => bill(q, -7, -3.5, 14)); q.c.restore();
    q.a(-3, -33, 11, 3.4, 4.5, 2.6, 'rgba(255,255,255,.75)');
  }, 'Money in the wash', 'Billets à la machine'],
  shirts: [82, 70, (q, o) => {
    q.l(4, STEEL, -42, -66, 42, -66);
    (o ? [[-4, '#c9d5da']] : [[-29, PAPER], [-9.5, '#9db9c6'], [10, PAPER], [29, '#d9a79b']]).forEach(([x, f]) => {
      q.a(x, -66, 4, -3, 1.2, 1.8, INK); q.p(f, [x - 3, -60, x + 3, -60, x + 13, -53, x + 10, -44, x + 7, -47, x + 7, -14, x - 7, -14, x - 7, -47, x - 10, -44, x - 13, -53], 2);
      q.l(1.2, INK, x, -58, x, -16); if (!o) { q.r(x + 1, -45, 7, 9, GOLD, 0, 1.4); }
    });
  }, 'Shirts with envelopes', 'Chemises à enveloppes'],
  cart: [66, 52, (q, o) => {
    if (!o) { q.o(-13, -40, 13, '#d8cfb0', 2.2); q.o(9, -42, 14, '#cdbf9c', 2.2); q.t('$', 9, -42, 15, DRED); }
    q.p('#5f7f8a', [-30, -36, 30, -36, 25, -8, -25, -8], 2.6); q.l(2, 'rgba(18,17,16,.4)', -13, -33, -11, -11); q.l(2, 'rgba(18,17,16,.4)', 13, -33, 11, -11); q.r(-33, -40, 66, 6, STEEL, 3, 2.2);
    q.o(-18, -4.5, 4.5, DARK, 1.8); q.o(18, -4.5, 4.5, DARK, 1.8);
  }, 'Laundry cart', 'Chariot de linge'],
  bucket: [58, 66, (q, o) => {
    q.o(0, -26, 28, PAPER, 2.4, INK, 5); q.l(4.6, INK, 0, -22, 0, -4); q.o(0, -3, 14, DARK, 0, INK, 3.4);
    if (!o) { q.at(-4, -40, -0.25, () => bottle(q, 0, 2, '#3f6b46', 34)); q.at(6, -40, 0.3, () => { bottle(q, 0, 2, '#2f4f38', 32); q.r(-2.6, -31, 5.2, 9, GOLD, 0, 1.2); }); }
    q.p('#c4cbce', [-13, -46, 13, -46, 9, -28, -9, -28], 2.4); q.l(2, PAPER, -9, -43, -7, -31);
    if (!o) stack(q, 13, -33, 3);
  }, 'VIP table', 'Table VIP'],
  smokes: [54, 88, (q, o) => {
    q.r(-27, -88, 54, 86, '#3b2147', 3, 2.6); q.r(-22, -83, 44, 14, RED, 2, 1.8); q.t('SMOKES', 0, -75.6, 8.6, PAPER);
    if (o) { q.r(-22, -65, 44, 36, '#0c0b0a', 0, 2); q.p('#553266', [-22, -65, -36, -61, -36, -26, -22, -29]); }
    else for (let i = 0; i < 4; i++) { q.r(-21 + i * 11, -65, 9, 24, [PAPER, GOLD, '#7fb2c8', PAPER][i], 0, 1.6); q.r(-21 + i * 11, -59, 9, 6, [RED, INK, PAPER, '#3f6b46'][i], 0, 0); q.o(-16.5 + i * 11, -34, 3, STEEL, 1.4); }
    q.r(-20, -24, 40, 10, '#0c0b0a', 0, 1.8); q.r(12, -40, 8, 3, GOLD, 0, 1);
  }, 'Cigarette machine', 'Distributeur de clopes'],
};

// ── The rooms ── drawn once, behind everything. `q` has its origin on the floor at the left wall.

const soft = 'rgba(18,17,16,.42)', faint = 'rgba(18,17,16,.2)';
const counter = (q, x, w, h, f, top) => { q.r(x, -h, w, h, f, 0, 2.4); for (let i = x + 9; i < x + w - 14; i += 27) q.r(i, -h + 13, 20, h - 21, 'rgba(18,17,16,.16)', 0, 1.6, soft); q.r(x - 5, -h - 2, w + 10, 8, top, 2, 2.4); };
const shelf = (q, x, y, w) => { q.r(x, y, w, 5, '#5b3a1e', 0, 1.8, soft); };
const lampOn = (q, x, y, f = PALE) => { q.l(2, INK, x, -420, x, y - 12); q.p(INK, [x - 6, y - 13, x + 6, y - 13, x + 20, y, x - 20, y], 0); q.a(x, y, 7, 0, Math.PI, 0.1, f); q.o(x, y + 1, 7, f, 0, INK, 5); };

const WALLS = {
  brick(q, x0, x1, top) { for (let y = -10, n = 0; y > top; y -= 12, n++) { q.l(1.2, faint, x0, y, x1, y); for (let x = x0 + (n % 2 ? 0 : 14); x < x1; x += 28) if ((Math.round(x) * 7 + n * 13) % 5 < 3) q.l(1.2, faint, x, y, x, y - 12); } },
  sheet(q, x0, x1, top) { for (let x = x0; x < x1; x += 9) q.l(1.6, x % 18 ? faint : 'rgba(246,241,227,.12)', x, -8, x, top); q.l(3, soft, x0, -150, x1, -150); },
  paper(q, x0, x1, top) { for (let x = x0; x < x1; x += 22) { q.l(5, 'rgba(246,241,227,.09)', x, -60, x, top); for (let y = -76; y > top; y -= 26) q.o(x + 11, y, 2.4, 'rgba(18,17,16,.17)', 0); } q.r(x0, -56, x1 - x0, 56, 'rgba(58,32,14,.62)', 0, 0); q.l(3, soft, x0, -56, x1, -56); for (let x = x0; x < x1; x += 30) q.l(1.4, soft, x, -54, x, -3); },
  tiles(q, x0, x1, top) { for (let y = -14; y > top; y -= 14) q.l(1.1, faint, x0, y, x1, y); for (let x = x0; x < x1; x += 14) q.l(1.1, faint, x, 0, x, top); q.r(x0, -72, x1 - x0, 7, 'rgba(47,111,120,.75)', 0, 0); },
  velvet(q, x0, x1, top) { for (let x = x0, i = 0; x < x1; x += 13, i++) { q.l(6, 'rgba(18,17,16,.2)', x, 0, x + (i % 2 ? 2 : -2), top); q.l(2, 'rgba(255,190,190,.12)', x + 5, 0, x + 5, top); } },
};

const DECOR = {
  bar(q) {
    shelf(q, 96, -150, 74); for (let i = 0; i < 6; i++) q.at(103 + i * 12, -150, 0, () => bottle(q, 0, 0, ['#5b3518', '#2f4a36', '#6e4420'][i % 3], 20 + (i % 2) * 5));
    q.o(256, -142, 17, '#2b2926', 2, soft); q.o(256, -142, 11, '#a33b2a', 1.4, soft); q.o(256, -142, 5, '#2b2926', 1, soft); q.l(1.6, PAPER, 256, -142, 266, -151);
    counter(q, 92, 160, 54, '#5b3518', '#8a5a2b'); for (const x of [180]) { q.o(x, -30, 11, DRED, 2, INK, 4); q.l(3, INK, x, -27, x, 0); q.l(2.4, INK, x - 9, -1, x + 9, -1); }
  },
  garage(q) {
    q.r(168, -178, 60, 44, '#5b4a34', 0, 2, soft); q.l(3, '#c9862e', 178, -170, 178, -146); q.o(178, -172, 4, STEEL, 1.4, soft); q.l(3, STEEL, 192, -172, 192, -148); q.p(STEEL, [186, -174, 198, -174, 196, -166, 188, -166], 1.4, soft); q.a(210, -164, 8, 2, 7, 3, DRED);
    q.p('#4c5a66', [196, -26, 206, -44, 236, -47, 252, -66, 300, -66, 322, -45, 356, -40, 360, -18, 196, -18], 2.4); q.p('#26313a', [241, -47, 256, -61, 274, -61, 274, -46], 1.6); q.p('#26313a', [279, -61, 297, -61, 313, -46, 279, -46], 1.6);
    q.o(228, -17, 15, DARK, 2.2); q.o(334, -17, 15, DARK, 2.2); q.r(200, -36, 9, 7, PALE, 1, 1.4); q.r(198, -14, 0.1, 0.1, INK, 0, 0);
    q.r(96, -44, 86, 7, WOOD, 0, 2.2); q.l(4, '#5b3518', 102, -37, 102, 0); q.l(4, '#5b3518', 176, -37, 176, 0); q.r(108, -14, 26, 14, DRED, 1, 1.8); q.l(2, INK, 108, -7, 134, -7);
  },
  numbers(q) {
    q.o(264, -146, 14, PAPER, 2.2); q.l(2, INK, 264, -154, 264, -146, 270, -142); q.r(292, -160, 46, 58, '#8a5a2b', 0, 2, soft); q.r(297, -155, 36, 48, '#c9b98f', 0, 1, soft); q.p('#6b7a5a', [297, -118, 308, -132, 318, -122, 326, -136, 333, -124, 333, -107, 297, -107], 0);
  },
  docks(q) {
    q.r(238, -168, 116, 72, '#16283c', 0, 2.6, INK); q.o(264, -148, 10, PAPER, 0); q.l(3, INK, 296, -168, 296, -96); q.l(3, INK, 238, -132, 354, -132); q.p('#0c1622', [240, -97, 240, -108, 262, -108, 268, -116, 284, -116, 286, -106, 294, -106, 294, -97], 0);
    q.l(3, INK, 228, -420, 228, -128); q.a(228, -120, 8, -1.5, 3, 4, STEEL); for (const [x, f] of [[238, '#a33b2a'], [300, '#2e6b8a']]) { q.r(x, -62, 60, 62, f, 0, 2.2, INK); for (let i = 1; i < 7; i++) q.l(1.6, faint, x + i * 8.6, -58, x + i * 8.6, -4); }
  },
  gym(q) {
    q.l(3, INK, 282, -420, 282, -160); q.r(268, -160, 28, 78, DRED, 10, 2.4); q.r(268, -140, 28, 6, 'rgba(246,241,227,.7)', 0, 0); q.l(1.8, INK, 282, -82, 282, -74);
    q.r(308, -172, 44, 46, PAPER, 0, 2, soft); q.t('TITLE', 330, -162, 9, DRED); q.t('FIGHT', 330, -153, 9, INK); q.o(323, -139, 5, INK, 0); q.o(337, -139, 5, DRED, 0);
    q.r(150, -22, 146, 22, '#4a4f57', 0, 2.2, INK); q.r(150, -26, 146, 6, '#d8d2c2', 0, 2, INK); for (const x of [156, 290]) q.r(x - 3, -86, 6, 62, DARK, 0, 1.8); for (const [y, f] of [[-76, RED], [-58, PAPER], [-40, RED]]) q.l(3, f, 158, y, 288, y);
  },
  pawn(q) {
    for (let i = 0; i < 9; i++) { const x = 176 + (i % 3) * 28, y = -98 - Math.floor(i / 3) * 27; q.r(x - 12, y - 22, 24, 22, 'rgba(18,17,16,.3)', 0, 1.4, soft); if (i % 4 === 0) watch(q, x, y - 11, WOOD); else if (i % 4 === 1) { q.o(x, y - 9, 7, '#c9a26a', 1.6, soft); q.l(2, '#c9a26a', x, y - 15, x, y - 21); } else if (i % 4 === 2) q.r(x - 8, y - 17, 16, 12, '#6a6f74', 2, 1.4, soft); else q.p('#7f98a8', [x - 7, y - 4, x, y - 19, x + 7, y - 4], 1.4, soft); }
    for (const [x, y] of [[312, -164], [330, -164], [321, -150]]) q.o(x, y, 8, GOLD, 2); q.l(3, INK, 303, -176, 339, -176); q.l(2, INK, 312, -175, 312, -171); q.l(2, INK, 330, -175, 330, -171); q.l(2, INK, 321, -175, 321, -157);
    counter(q, 94, 170, 48, '#4a3a22', '#bcd6d8'); q.r(100, -38, 158, 15, 'rgba(188,214,216,.35)', 0, 1.6);
  },
  wash(q) {
    q.l(7, '#7f9591', 90, -176, 360, -176); q.l(7, '#7f9591', 262, -176, 262, -100); for (const x of [120, 180, 240, 340]) q.r(x, -181, 6, 10, '#5f7a76', 0, 1.6, soft);
    for (const x of [252]) { q.r(x, -54, 32, 54, '#c9d2cc', 2, 2, soft); q.o(x + 16, -24, 11, '#8fb0b4', 1.8, soft); q.o(x + 7, -47, 2, INK, 0); }
    q.r(88, -142, 60, 34, '#2f6f78', 2, 2); q.t('WASH', 118, -131, 11, PAPER); q.t('50¢', 118, -117, 13, PALE);
  },
  club(q) {
    q.l(2, INK, 226, -420, 226, -178); q.o(226, -164, 15, '#c4cbce', 2.2); for (let i = -2; i < 3; i++) { q.a(226, -164 , 15, 0, 0.01, 0.1, INK); q.l(1, soft, 226 + i * 6, -164 - Math.sqrt(225 - i * i * 36) , 226 + i * 6, -164 + Math.sqrt(225 - i * i * 36)); q.l(1, soft, 226 - Math.sqrt(225 - i * i * 36), -164 + i * 6, 226 + Math.sqrt(225 - i * i * 36), -164 + i * 6); }
    for (const [x, y] of [[150, -168], [176, -146], [290, -170], [312, -140], [204, -196], [262, -200], [338, -166], [118, -150]]) q.o(x, y, 3.4, 'rgba(255,217,138,.65)', 0, INK, 2.4);
    counter(q, 90, 66, 52, '#3b2147', GOLD); q.t('COATS', 123, -28, 10, PALE);
  },
};

/** Paints the room on `c`, already scaled: from x0 to x1, up to `top`, with `low` units of floor. */
export function room(c, trade, look, x0, x1, top, low) {
  const q = pen(c);
  q.r(x0, top, x1 - x0, -top, look.wall, 0, 0);
  WALLS[look.skin](q, x0, x1, top);
  q.r(x0, 0, x1 - x0, low, look.floor, 0, 0);
  for (let x = x0 - (x0 % 46); x < x1; x += 46) q.l(1.4, faint, x, 2, x + (x - 180) * 0.16, low);
  q.r(x0, -8, x1 - x0, 8, 'rgba(18,17,16,.55)', 0, 0);
  lampOn(q, 176, Math.min(-206, top + 90));
  DECOR[trade](q);
  // The way out, and the night outside.
  q.r(3, -118, 56, 118, INK, 0, 0); q.r(8, -113, 46, 113, '#24384e', 0, 0); q.r(8, -46, 46, 46, '#182636', 0, 0); q.o(43, -98, 5, PAPER, 0);
  for (const [x, y, w, h] of [[10, -74, 13, 28], [25, -66, 11, 20], [39, -82, 13, 36]]) { q.r(x, y, w, h, '#101b28', 0, 0); for (let i = 0; i < 3; i++) q.r(x + 3 + (i % 2) * 5, y + 5 + i * 7, 2.6, 3.4, PALE, 0, 0); }
  q.p('#c9d2cc', [59, -118, 72, -124, 72, 6, 59, 0], 2.4); q.o(68, -56, 2.6, GOLD, 1.2);
}

// ── Who is on watch ── stage: 0 asleep, 1 stirring, 2 awake, 3 up and about to call

const HE = { ink: INK, paper: PAPER, legs: '#2b2926', tail: 15, skin: '#d8b088', hat: 'fedora', hatFill: '#2b2926', look: 1 };

function zzz(q, x, y, clock, still) {
  for (let i = 0; i < 3; i++) { const k = still ? (i + 0.6) / 3 : (clock * 0.45 + i / 3) % 1; q.c.globalAlpha = Math.min(1, (1 - k) * 2.2); q.at(x + k * 22, y - k * 34, -0.12, () => { q.c.lineWidth = 4; q.c.strokeStyle = INK; q.c.lineJoin = 'round'; q.c.font = `900 ${10 + k * 11}px "Libre Franklin",sans-serif`; q.c.textAlign = 'center'; q.c.strokeText('Z', 0, 0); q.c.fillStyle = PAPER; q.c.fillText('Z', 0, 0); }); }
  q.c.globalAlpha = 1;
}

const bark = (q, x, y, dir, clock, still) => { for (let i = 0; i < 3; i++) { const a = -0.6 + i * 0.5, n = still ? 4 : 3 + Math.abs(Math.sin(clock * 16 + i)) * 5; q.l(6, INK, x + Math.cos(a) * 8 * dir, y + Math.sin(a) * 8, x + Math.cos(a) * (13 + n) * dir, y + Math.sin(a) * (13 + n)); q.l(3, GOLD, x + Math.cos(a) * 8 * dir, y + Math.sin(a) * 8, x + Math.cos(a) * (13 + n) * dir, y + Math.sin(a) * (13 + n)); } };

function dogBody(q, stage, grow, flat, clock, still) {
  const c = q.c, coat = flat || '#6b4a2e', dark = flat || '#4a321e', w = grow * 2;
  const blob = (x, y, rx, ry, f, a = 0) => { c.beginPath(); c.ellipse(x, y, rx + grow, ry + grow, a, 0, 7); c.fillStyle = f; c.fill(); };
  if (stage < 2) {
    const up = stage ? 5 : 0, br = still || stage ? 0 : Math.sin(clock * 2.2) * 0.9;
    q.l(6 + w, dark, 27, -8, 36, -5, 34, -1, 22, -3);
    blob(6, -13 - br / 2, 26, 12.5 + br, coat); blob(20, -10, 12, 10, dark, -0.2); if (!flat) blob(20, -11, 10, 8, coat, -0.2);
    q.l(7 + w, coat, -12, -5, -30, -3); q.l(7 + w, dark, 8, -3, -4, -2);
    blob(-22, -13 - up, 11, 8.5, coat); q.p(coat, [-28, -17 - up, -40, -11 - up, -40, -6 - up, -26, -6 - up], w || 0.1, coat);
    if (stage) q.p(dark, [-20, -21 - up, -12, -33 - up, -9, -18 - up], w || 0.1, dark); else q.p(dark, [-20, -20, -10, -15, -13, -5], w || 0.1, dark);
    if (!flat) { q.o(-40, -10 - up, 2.6, INK, 0); if (stage) { q.o(-26, -16 - up, 3, PAPER, 1.2); q.o(-27, -16 - up, 1.4, INK, 0); } else q.a(-26, -14, 3, 0.4, 2.7, 1.8, INK); q.l(4.5, RED, -13, -20 - up, -11, -7 - up); q.o(-12, -5 - up, 2.4, GOLD, 1); }
    return;
  }
  const jump = stage > 2 && !still ? Math.abs(Math.sin(clock * 9)) * 4 : 0, y = -jump;
  for (const [x, f] of [[18, dark], [-10, dark], [25, coat], [-17, coat]]) q.l(7 + w, f, x, -24 + y, x + (x > 0 ? 3 : -2), -12 + y / 2, x + (x > 0 ? 1 : -4), -3);
  q.l(6 + w, dark, 28, -34 + y, 38, -46 + y + (still ? 0 : Math.sin(clock * 12) * 3));
  blob(4, -30 + y, 26, 12, coat); q.l(17 + w, coat, -14, -34 + y, -24, -46 + y);
  blob(-26, -51 + y, 11.5, 9.5, coat); q.p(dark, [-24, -58 + y, -20, -72 + y, -14, -56 + y], w || 0.1, dark);
  const o = stage > 2 ? 5 : 0;
  q.p(coat, [-31, -57 + y, -48, -52 + y - o / 2, -47, -46 + y - o / 2, -29, -47 + y], w || 0.1, coat); if (o) q.p(coat, [-30, -47 + y, -45, -39 + y, -42, -36 + y, -27, -42 + y], w || 0.1, coat);
  if (!flat) { if (o) { q.p('#7d1410', [-31, -46.5 + y, -45, -47 + y, -43, -40 + y, -30, -43.5 + y], 0); q.p(PAPER, [-44, -48 + y, -41, -48 + y, -42.4, -43.6 + y], 0); q.p(PAPER, [-41, -39.6 + y, -38, -40.6 + y, -39.4, -44 + y], 0); } q.o(-48, -51.5 + y - o / 2, 3, INK, 0); q.o(-31, -54 + y, 3, stage > 2 ? PALE : PAPER, 1.2); q.o(-32, -54 + y, 1.5, INK, 0); q.l(5, RED, -23, -39 + y, -13, -46 + y); q.o(-20, -38 + y, 2.6, GOLD, 1); }
}

// The old man's armchair, from the front, and the old man in it: hat down, hat up, eyes open.
function armchair(q, g, flat) {
  const f = flat || '#7d2f28', r = (x, y, w, h, rad, fill) => q.r(x - g, y - g, w + g * 2, h + g * 2, flat || fill || f, rad + g, flat ? 0 : 2);
  r(-19, -80, 38, 74, 12); r(-27, -40, 13, 38, 6, '#96392f'); r(14, -40, 13, 38, 6, '#96392f'); r(-15, -30, 30, 20, 3, '#96392f'); r(-23, -4, 7, 6, 0, WOOD); r(16, -4, 7, 6, 0, WOOD);
}
function sleeper(q, stage, g, flat, br) {
  const w = g * 2, coat = flat || '#6b6355', skin = flat || '#d9b79a', hat = flat || '#4a4640', legs = flat || DARK, up = stage > 1 ? 0 : stage ? 3 : 7;
  q.l(9 + w, legs, -6, -24, -10, -11, -9, 0); q.l(9 + w, legs, 6, -24, 11, -11, 10, 0); q.l(7 + w, flat || INK, -9, 2, -14, 3); q.l(7 + w, flat || INK, 10, 2, 15, 3);
  q.r(-14 - g, -52 - br - g, 28 + w, 32 + br + w, coat, 9 + g, 0);
  if (!flat) { q.p(PAPER, [-5, -52 - br, 5, -52 - br, 0, -40], 1.4); q.l(3, RED, 0, -48 - br, 0, -36); q.l(1.4, INK, -13, -34, -4, -31); }
  q.l(8 + w, coat, -12, -44 - br, -17, -31, -5, -29); q.l(8 + w, coat, 12, -44 - br, 17, -31, 5, -29); q.o(-3, -29, 4.4 + g, skin, 0); q.o(4, -30, 4.4 + g, skin, 0);
  const y = -66 + up - br, a = stage ? 0 : 0.16;
  q.at(0, y, a, () => {
    q.o(0, 2, 9.5 + g, skin, 0, INK, 11 + g);
    if (!flat) {
      q.l(4.4, '#e9e4d6', -5, 6.6, 0, 5.4, 5, 6.6); q.l(1.8, INK, -2.6, 10, 2.6, 10); q.l(2.6, '#c98f74', 0, 1, 0, 3);
      if (stage) { for (const x of [-4, 4]) { q.o(x, -1.6, 2.7, PAPER, 1); q.o(x - 0.8, -1.6, 1.3, INK, 0); } if (stage < 2) { q.l(3, '#d9b79a', -7, -3.6, -1.4, -3.6); q.l(3, '#d9b79a', 1.4, -3.6, 7, -3.6); } }
    }
    const h = stage ? -7 : -1.6; q.l(5 + w, hat, -14, h, 14, h); q.r(-8.5 - g, h - 12 - g, 17 + w, 12 + w, hat, 4 + g, 0); if (!flat) q.l(3, INK, -8, h - 2.6, 8, h - 2.6);
  });
}

const LAMP = { camera(q, year) {
  if (year < 1990) { q.r(-22, -8, 36, 17, '#cfd3cd', 1, 2.4); q.r(14, -6, 9, 13, DARK, 0, 2); q.l(1.6, soft, -16, -3, 6, -3); q.l(1.6, soft, -16, 2, 6, 2); } else if (year < 2000) { q.r(-17, -6, 28, 13, '#e7e4d8', 3, 2.4); q.p('#cfcabb', [-20, -9, 15, -9, 12, -5, -18, -5], 2); q.o(12, 0.5, 5, DARK, 2); } else { q.r(-14, -11, 28, 8, '#e7e4d8', 2, 2.2); q.c.beginPath(); q.c.arc(0, -3, 12, 0, Math.PI); q.c.closePath(); q.c.fillStyle = 'rgba(20,24,30,.92)'; q.c.fill(); q.c.lineWidth = 2.4; q.c.strokeStyle = INK; q.c.stroke(); q.a(-3, -1, 6, 1.9, 2.8, 1.8, PAPER); }
} };

/** Where the eye of the camera points, in room units, `k` from -1 to 1. */
export const beamAt = (k) => 206 + k * 128;

/** `w`: { who, x, stage, look 0..1, beam -1..1, year, gang } */
export function watcher(c, w, clock, still) {
  const q = pen(c);
  c.save(); c.translate(w.x, w.y || 0);
  if (w.who === 'dog') {
    dogBody(q, w.stage, 4.4, PAPER, clock, still); dogBody(q, w.stage, 2, INK, clock, still); dogBody(q, w.stage, 0, null, clock, still);
    if (!w.stage) zzz(q, -26, -30, clock, still);
    if (w.stage > 2) bark(q, -52, -48, -1, clock, still);
  } else if (w.who === 'old') {
    if (w.stage > 2) { armchair(q, 0, null); figure(c, -14, 4, 0.92, -1, P.call, { ...HE, coat: '#6b6355', hatFill: '#4a4640', skin: '#d9b79a' }); bark(q, -44, -88, -1, clock, still); } else {
      const br = still || w.stage > 1 ? 0 : Math.sin(clock * 2) * 0.8;
      for (const [grow, flat] of [[4.4, PAPER], [2, INK], [0, null]]) { armchair(q, grow, flat); sleeper(q, w.stage, grow, flat, br); }
      if (w.stage < 2) { if (w.calm) zzz(q, -16, -76, clock, still); else for (let k = 0; k < 3; k++) q.o(-20 - k * 8, -78 - k * 2, 2.8, PAPER, 1.8); }
    }
  } else if (w.who === 'bouncer') {
    // A door with a round window: a back turned, then a face.
    const wide = w.stage > 2;
    q.r(-28, -122, 56, 122, DARK, 0, 2.6); q.r(-23, -117, 46, 117, wide ? '#0c0b0a' : '#6e2430', 0, 2.2);
    if (wide) { q.p('#6e2430', [23, -117, 38, -122, 38, 5, 23, 0], 2.4); figure(c, 0, 0, 0.98, -1, P.step, { ...HE, coat: '#2f2c29', hat: 'cap', hatFill: INK, skin: '#a9764e' }); } else {
      const k = w.look;
      q.r(-15, -40, 30, 26, 'rgba(18,17,16,.25)', 0, 1.6); q.o(-16, -58, 2.8, GOLD, 1.4);
      q.o(0, -88, 17.5, GOLD, 2.4); c.save(); c.beginPath(); c.arc(0, -88, 14, 0, 7); c.clip();
      c.fillStyle = k > 0.05 ? '#ffe9b5' : '#5d4a52'; c.fillRect(-15, -104, 30, 32);
      c.fillStyle = '#1c1a18'; c.beginPath(); c.ellipse(0, -68, 16, 9, 0, 0, 7); c.fill();
      const fx = (1 - k) * 9; c.fillStyle = k > 0.5 ? '#a9764e' : '#1c1a18'; c.beginPath(); c.ellipse(fx, -87, 8, 10, 0, 0, 7); c.fill(); q.r(fx - 8.6, -99, 17, 6.6, '#1c1a18', 2, 0);
      if (k > 0.5) { q.l(2.4, INK, fx - 6, -91.6, fx - 1.6, -90); q.l(2.4, INK, fx + 6, -91.6, fx + 1.6, -90); q.o(fx - 3.6, -87.4, 1.9, PAPER, 0); q.o(fx + 3.6, -87.4, 1.9, PAPER, 0); q.o(fx - 3.9, -87.4, 1, INK, 0); q.o(fx + 3.3, -87.4, 1, INK, 0); q.l(1.8, INK, fx - 3, -80.6, fx + 3, -80.6); }
      c.restore(); q.o(0, -88, 14, null, 2);
      if (w.stage > 0) { const sh = still ? 0 : Math.sin(clock * 30) * w.stage * 0.5; for (let i = 0; i < w.stage; i++) q.a(-33 - i * 6 + sh, -58, 7 + i * 4, 2.5, 3.8, 3, PAPER); }
    }
  } else {
    const a = Math.atan2(150, beamAt(w.beam) - w.x);
    q.l(5, INK, 0, -26, 0, -12); q.r(-9, -31, 18, 6, STEEL, 0, 2);
    q.at(0, 0, w.year < 2000 ? a * 0.6 - 0.3 : 0, () => { if (Math.cos(a) < 0 && w.year < 2000) c.scale(1, 1); LAMP.camera(q, w.year); });
    q.o(-4, -5, 2.4, w.stage > 1 || still || (clock * 2) % 2 < 1 ? '#ff4a3d' : '#5b1512', 1);
    if (w.stage > 2) { const g = still ? 0.6 : 0.35 + 0.35 * Math.sin(clock * 14); q.o(26, -22, 8, RED, 2.2); q.o(26, -22, 20, `rgba(255,74,61,${g})`, 0); }
  }
  c.restore();
}

/** What the camera sees, under the people and over the wall. */
export function beam(c, w, hot) {
  const x = beamAt(w.beam), g = c.createLinearGradient(w.x, w.y, x, 0), tint = hot ? '255,110,84' : '190,226,240';
  g.addColorStop(0, `rgba(${tint},.75)`); g.addColorStop(1, `rgba(${tint},.2)`);
  c.fillStyle = g; c.beginPath(); c.moveTo(w.x - 3, w.y + 6); c.lineTo(w.x + 3, w.y + 6); c.lineTo(x + 38, 9); c.lineTo(x - 38, 9); c.closePath(); c.fill();
  c.strokeStyle = `rgba(${tint},.95)`; c.lineWidth = 2.4; c.beginPath(); c.ellipse(x, 9, 38, 6, 0, 0, 7); c.stroke();
}

// ── You, and the people who came along ──

const W1 = [2, -47, 6, -78, 11, -91, 13, -61, 22, -50, -4, -63, -8, -49, 13, -26, 19, 0, -7, -25, -18, -4];
const W2 = [0, -48, 4, -79, 8, -92, 6, -62, 10, -47, -2, -62, -2, -47, 3, -24, 2, 0, 3, -27, -5, -9];
const LOW = [-6, -40, 8, -66, 17, -77, 22, -58, 35, -47, 14, -54, 30, -41, 9, -24, 6, 0, -14, -22, -18, 0];
const HIGH = [0, -48, 4, -80, 6, -94, 18, -94, 26, -113, 13, -98, 19, -119, 6, -24, 9, 0, -5, -24, -9, 0];

/** `m`: { x, dir, pose 'walk' | 'low' | 'high' | 'wait' | 'up', bag 0..160, busy } */
export function you(c, m, clock, still, mate) {
  const b = still ? 0 : clock;
  const j = m.pose === 'walk' ? mix(W1, W2, 0.5 + 0.5 * Math.sin(b * 15)) : m.pose === 'low' ? mix(LOW, P.idle, m.busy && !still ? 0.06 + 0.06 * Math.sin(b * 18) : 0) : m.pose === 'high' ? mix(HIGH, P.idle, m.busy && !still ? 0.05 + 0.05 * Math.sin(b * 18) : 0) : m.pose === 'up' ? P.cheer : P.idle;
  c.save();
  c.translate(m.x, 7 - (m.pose === 'walk' && !still ? Math.abs(Math.cos(b * 15)) * 2.5 : 0));
  if (!mate && m.bag > 0) {
    // The bag on the back: it grows with every handful.
    const r = 9 + m.bag * 0.085, q = pen(c), x = -13 * m.dir - r * 0.42 * m.dir, y = -50;
    q.o(x, y, r + 3.6, PAPER, 0); q.o(x, y, r + 1.4, INK, 0); q.o(x, y, r, '#b8860b', 0); q.a(x, y, r * 0.7, 2.2, 3.6, 2, PALE); q.t('$', x, y + 1, r * 1.05, INK);
  }
  figure(c, 0, 0, mate ? 0.78 : 0.88, m.dir, j, { ...HE, coat: mate ? '#4a4640' : RED, hat: 'cap', hatFill: INK, skin: mate ? '#c9a27c' : '#d8b088', legs: DARK });
  c.restore();
}

/** Keeps a drawing with the cream edge that says "you can take this". */
export function sticker(name, taken, k, d) {
  const [w, h, draw] = THINGS[name], m = 14, up = name === 'engine' ? 200 : h, cv = [0, 0].map(() => document.createElement('canvas'));
  for (const v of cv) { v.width = Math.ceil((w + m * 2) * k * d); v.height = Math.ceil((up + m * 2) * k * d); }
  const [a, out] = cv.map((v) => v.getContext('2d'));
  a.setTransform(k * d, 0, 0, k * d, (w / 2 + m) * k * d, (up + m) * k * d);
  draw(pen(a), taken);
  if (!taken) {
    for (let i = 0; i < 16; i++) out.drawImage(cv[0], Math.cos(i * 0.3927) * 3.1 * k * d, Math.sin(i * 0.3927) * 3.1 * k * d);
    out.globalCompositeOperation = 'source-in'; out.fillStyle = PAPER; out.fillRect(0, 0, cv[1].width, cv[1].height); out.globalCompositeOperation = 'source-over';
  }
  out.drawImage(cv[0], 0, 0);
  return { cv: cv[1], w: w + m * 2, h: up + m * 2, x: -(w / 2 + m), y: -(up + m) };
}
